//! Cabin deeds, decorating, sharing and visits all use the same floor plan.
mod interior;
mod invitation;
mod pieces;
mod screens;
mod social;
mod trophies;
mod workshop;
pub(super) use trophies::Trophies;

use anyhow::Result;
use crystal_core::input::GameButton;
use crystal_core::northstar::{Cabin as Home, Furniture, day};
use crystal_core::state::GameState;

use super::daybook::Shortcut;
use super::{Action, BevyRuntimeShell, Canvas, Destination, Page, Visit, cycle, notice};
use invitation::VisitCard;
use workshop::{GOODS, ROOMS, SITES};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Mode {
    Porch,
    Deed,
    Walk,
    Desk,
    Finish,
    AddRoom,
    Edit,
    Catalog,
    Price,
    Write,
    Read,
    Notes,
    Friends,
    Forget,
    Thank,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Tile {
    x: u8,
    y: u8,
}

const DOOR: Tile = Tile { x: 4, y: 4 };
const DESK: [&str; 9] = [
    "DECORATE",
    "WALLS AND FLOOR",
    "CHANGE ROOM",
    "BUILD A WING",
    "INVITE FRIEND",
    "ENTER CARD",
    "VISIT FRIEND",
    "GUESTBOOK",
    "BACK TO FIELD",
];

impl Tile {
    fn offset(self, direction: u8) -> Option<Tile> {
        let (dx, dy) = [(0, 1), (0, -1), (-1, 0), (1, 0)][direction as usize];
        let (x, y) = (i32::from(self.x) + dx, i32::from(self.y) + dy);
        ((0..9).contains(&x) && (0..5).contains(&y)).then_some(Tile {
            x: x as u8,
            y: y as u8,
        })
    }

    fn pixels(self) -> (i32, i32) {
        (16 + 16 * i32::from(self.x), 61 + 16 * i32::from(self.y))
    }

    fn piece(self, home: &Home, room: u8) -> Option<usize> {
        home.at(room, self.x, self.y)
    }
}

struct Pet {
    slot: usize,
    at: Tile,
    from: Tile,
    facing: u8,
    stride: u8,
}

pub(super) struct Cabin {
    mode: Mode,
    plot: usize,
    room: u8,
    player: Tile,
    from: Tile,
    dir: u8,
    stride: u8,
    pets: Vec<Pet>,
    cursor: Tile,
    moving: Option<usize>,
    held: Option<Furniture>,
    placement_error: Option<&'static str>,
    selection: usize,
    kind: usize,
    wall: u8,
    boards: u8,
    dim: bool,
    guest: Option<VisitCard>,
    code: String,
    keypad: usize,
    offset: usize,
    note: usize,
    beat: u32,
}

impl Cabin {
    pub(super) fn listing(map: &str) -> String {
        let Some(plot) = super::access::deed(map) else {
            return "VISIT A CABIN TOWN".into();
        };
        let (name, price, _) = SITES[plot];
        format!("{name}  ¥{price}")
    }

    pub(super) fn home_name(home: &Home) -> &'static str {
        SITES[home.plot as usize].0
    }

    pub(super) fn visits(&mut self) {
        self.friends();
    }

    pub(super) fn new(shell: &mut BevyRuntimeShell, visit: &mut Visit) -> Self {
        let state = shell.shell.session_mut().state_mut();
        workshop::award(state);
        let mut cabin = Self::open(state);
        cabin.plot = super::access::deed(&visit.map).unwrap_or(0);
        cabin
    }

    fn open(state: &GameState) -> Self {
        let mut ui = Self {
            mode: Mode::Porch,
            plot: 0,
            room: 0,
            player: DOOR,
            from: DOOR,
            dir: 1,
            stride: 0,
            pets: vec![],
            cursor: DOOR,
            moving: None,
            held: None,
            placement_error: None,
            selection: 0,
            kind: 0,
            wall: 0,
            boards: 0,
            dim: false,
            guest: None,
            code: String::new(),
            keypad: 0,
            offset: 0,
            note: 0,
            beat: 0,
        };
        if state.northstar.cabin.owned {
            ui.arrive(state, 0);
        }
        ui
    }

    fn home<'a>(&'a self, state: &'a GameState) -> &'a Home {
        self.guest
            .as_ref()
            .map_or(&state.northstar.cabin, |card| &card.cabin)
    }

    fn arrive(&mut self, state: &GameState, room: u8) {
        self.mode = Mode::Walk;
        self.room = room;
        self.player = DOOR;
        self.from = DOOR;
        self.dir = 1;
        self.stride = 0;
        self.pets.clear();
        self.selection = 0;
        self.beat = 0;
        for (i, slot) in state.storage.party.pokemon.iter().enumerate() {
            if !slot.as_ref().is_some_and(|m| !m.is_egg) {
                continue;
            }
            let position = (0..45)
                .map(|n| (n * 7 + i * 13 + 10) % 45)
                .map(|idx| Tile {
                    x: (idx % 9) as u8,
                    y: (idx / 9) as u8,
                })
                .find(|p| {
                    *p != DOOR
                        && p.piece(self.home(state), room).is_none()
                        && self.pets.iter().all(|pet| pet.at != *p)
                });
            if let Some(at) = position {
                self.pets.push(Pet {
                    slot: i,
                    at,
                    from: at,
                    facing: 0,
                    stride: 0,
                });
            }
        }
    }

    fn leave_guest(&mut self, state: &GameState) {
        self.guest = None;
        self.dim = false;
        if state.northstar.cabin.owned {
            self.arrive(state, 0);
        } else {
            self.mode = Mode::Porch;
        }
    }

    fn move_to(&mut self, state: &GameState, dir: u8) -> Action {
        let turning = self.dir != dir;
        self.dir = dir;
        let rooms = self.home(state).rooms;
        if self.player.y == 3 && rooms > 1 && matches!((self.player.x, dir), (0, 2) | (8, 3)) {
            let room = cycle(self.room as usize, rooms as usize, dir == 2);
            self.arrive(state, room as u8);
            return Action::Cue("SFX_ENTER_MENU");
        }
        if let Some(next) = self.player.offset(dir)
            && next.piece(self.home(state), self.room).is_none()
        {
            if let Some(pet) = self.pets.iter_mut().find(|pet| pet.at == next) {
                // Turn to greet a partner. A second step still lets you pass.
                if turning {
                    return Action::Stay;
                }
                pet.from = pet.at;
                pet.at = self.player;
                pet.facing = dir ^ 1;
                pet.stride = 7;
            }
            self.from = self.player;
            self.player = next;
            self.stride = 7;
        }
        Action::Stay
    }

    fn inspect(&mut self, state: &mut GameState, v: &mut Visit) -> Action {
        let Some(tile) = self.player.offset(self.dir) else {
            return notice(ROOMS[self.room as usize], "START OPENS THE DESK");
        };
        if let Some(pet) = self.pets.iter().find(|pet| pet.at == tile)
            && let Some(mon) = &state.storage.party.pokemon[pet.slot]
        {
            if self.guest.is_none() {
                v.partner = pet.slot;
                return Action::Go(Destination::Partners);
            }
            return notice(
                mon.nickname.clone(),
                match pet.facing {
                    1 => "WATCHES THE WATER",
                    2 | 3 => "IS LOOKING FOR A TOY",
                    _ => "WANTS TO SIT WITH YOU",
                },
            );
        }
        let home = self.home(state);
        let Some(i) = tile.piece(home, self.room) else {
            return notice("FACE A PIECE TO USE IT", "START OPENS THE DESK");
        };
        let kind = home.floor[i].kind;
        let (name, _, hint) = GOODS[kind as usize];
        if self.guest.is_none() {
            match kind {
                4 | 16..=23 => return Action::Shortcut(Shortcut::Trophies),
                9 => return Action::Go(Destination::Forecast),
                10 => return Action::Shortcut(Shortcut::Album),
                11 => return Action::Shortcut(Shortcut::Cook),
                13 => return Action::Shortcut(Shortcut::Log),
                _ => {}
            }
        }
        let log = &state.northstar;
        let note = match kind {
            0 if self.guest.is_some() => "THE QUILT IS HANDMADE".into(),
            0 => {
                let today = day(&state.time);
                if home.last_nap == today {
                    return notice(name, "RESTED TODAY");
                }
                let mut count = 0;
                for mon in state
                    .storage
                    .party
                    .pokemon
                    .iter_mut()
                    .flatten()
                    .filter(|m| !m.is_egg)
                {
                    mon.happiness = mon.happiness.saturating_add(2);
                    count += 1;
                }
                if count == 0 {
                    return notice(name, "BRING A PARTNER");
                }
                state.northstar.cabin.last_nap = today;
                state.sync_party_from_storage();
                format!("{} PARTNERS RESTED", count)
            }
            1 => "A CHAIR BY THE WATER".into(),
            2 => "A POT OF WARM TEA".into(),
            3 => {
                self.dim = !self.dim;
                return Action::Cue("SFX_SWITCH_POCKETS");
            }
            4 => format!("{} FESTIVAL STAMPS", log.festival_stamps.count_ones()),
            5 => "BIRCH LOGS CRACKLE".into(),
            6 => return Action::Cue("SFX_LEVEL_UP"),
            7 => format!(
                "{:02}:{:02}  {}",
                v.sky.hour,
                state.time.registers.minutes,
                v.sky.season_name()
            ),
            8 => format!(
                "PINBALL BEST {}",
                log.arcade.best.iter().max().unwrap_or(&0)
            ),
            9 => format!("{}  {}", v.sky.weather.name(), v.sky.season_name()),
            10 => log
                .photos
                .last()
                .map(|p| format!("{}  {} STARS", p.name, p.stars))
                .unwrap_or_else(|| "TAKE A PHOTO FIRST".into()),
            11 => format!("{}/4 RECIPES", log.recipes.count_ones()),
            13 => format!("{} LANDED", log.fishing.landed),
            _ => hint.into(),
        };
        notice(name, note)
    }

    fn edit(&mut self, state: &mut GameState) -> Action {
        workshop::award(state);
        self.mode = Mode::Edit;
        self.held = None;
        self.placement_error = None;
        self.moving = None;
        self.cursor = self.player;
        Action::Stay
    }

    fn preview(&self) -> Option<Furniture> {
        self.held.map(|item| Furniture {
            x: self.cursor.x,
            y: self.cursor.y,
            ..item
        })
    }

    fn decorate(&mut self, state: &mut GameState, b: GameButton) -> Action {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        let home = &mut state.northstar.cabin;
        match self.mode {
            Mode::Catalog => match b {
                B => self.mode = Mode::Edit,
                Up => self.kind = cycle(self.kind, GOODS.len(), true),
                Down => self.kind = cycle(self.kind, GOODS.len(), false),
                Left => self.kind = (self.kind + 18) % GOODS.len(),
                Right => self.kind = (self.kind + 6) % GOODS.len(),
                A => {
                    let kind = self.kind as u8;
                    if home.available(kind) != 0 {
                        self.pick(kind);
                    } else if kind >= 16 {
                        return notice(
                            if home.goods[self.kind] == 1 {
                                "ALREADY DISPLAYED"
                            } else {
                                "TROPHY LOCKED"
                            },
                            GOODS[self.kind].2,
                        );
                    } else {
                        self.mode = Mode::Price;
                    }
                }
                _ => {}
            },
            Mode::Price => match b {
                B => self.mode = Mode::Catalog,
                A if state.money < GOODS[self.kind].1 => {
                    return notice("NOT ENOUGH MONEY", "B TO CHANGE PIECE");
                }
                A => self.pick(self.kind as u8),
                _ => {}
            },
            _ => match b {
                Left | Right | Up | Down => {
                    if let Some(next) = self.cursor.offset(direction(b)) {
                        self.cursor = next;
                    }
                }
                B if self.held.take().is_some() => self.moving = None,
                B => self.arrive(state, self.room),
                A => {
                    if let Some(item) = self.preview() {
                        if let Err(reason) =
                            workshop::install(home, &mut state.money, item, self.moving)
                        {
                            return notice(reason, "MOVE OR B TO CANCEL");
                        }
                        self.held = None;
                        self.moving = None;
                        return Action::Cue("SFX_POKEBALLS_PLACED_ON_TABLE");
                    } else if let Some(i) = self.cursor.piece(home, self.room) {
                        self.moving = Some(i);
                        self.held = Some(home.floor[i]);
                    } else {
                        self.mode = Mode::Catalog;
                    }
                }
                Select => {
                    if let Some(item) = self.held.as_mut() {
                        item.rotation = (item.rotation + 1) % 4;
                    } else if let Some(i) = self.cursor.piece(home, self.room) {
                        home.floor[i].rotation = (home.floor[i].rotation + 1) % 4;
                    }
                }
                Start if self.held.is_none() => {
                    if let Some(i) = self.cursor.piece(home, self.room) {
                        home.floor.remove(i);
                        return Action::Cue("SFX_STOP_SLOT");
                    }
                }
                Start => {}
            },
        }
        Action::Stay
    }

    fn pick(&mut self, kind: u8) {
        self.mode = Mode::Edit;
        self.moving = None;
        self.held = Some(Furniture {
            room: self.room,
            x: self.cursor.x,
            y: self.cursor.y,
            rotation: 0,
            kind,
        });
    }

    fn host(&mut self, state: &mut GameState, b: GameButton) -> Action {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        let home = &mut state.northstar.cabin;
        let r = self.room as usize;
        match self.mode {
            Mode::Porch => match b {
                Left | Up | Right | Down => {
                    return notice("LOCAL DEEDS ONLY", "VISIT THE TOWN TO BUY");
                }
                B => return Action::Back,
                A => self.mode = Mode::Deed,
                Select => self.keyboard(),
                Start => self.friends(),
            },
            Mode::Deed => match b {
                B => self.mode = Mode::Porch,
                A => {
                    if state
                        .overworld
                        .snapshot_identity()
                        .and_then(|(map, ..)| super::access::deed(map))
                        != Some(self.plot)
                        || !state
                            .flags
                            .is_event_flag_set("EVENT_MN_DELIVERED_ROCHESTER_PARCEL")
                            .unwrap_or(false)
                    {
                        return notice("VISIT IN PERSON", "DELIVER IVY'S MAIL FIRST");
                    }
                    let price = SITES[self.plot].1;
                    if state.money < price {
                        return notice("NOT ENOUGH MONEY", "B TO GO BACK");
                    }
                    state.money -= price;
                    let mut deed = workshop::furnished(self.plot);
                    deed.bookmarks = std::mem::take(&mut home.bookmarks);
                    *home = deed;
                    workshop::award(state);
                    self.arrive(state, 0);
                    return notice("THE KEYS ARE YOURS", "START DESK  SELECT BUILD");
                }
                _ => {}
            },
            Mode::Desk => match b {
                Up | Left => self.selection = cycle(self.selection, DESK.len(), true),
                Right | Down => self.selection = cycle(self.selection, DESK.len(), false),
                B | Start => self.mode = Mode::Walk,
                Select => return self.edit(state),
                A => match self.selection {
                    0 => return self.edit(state),
                    1 => {
                        self.mode = Mode::Finish;
                        self.wall = home.walls[r];
                        self.boards = home.boards[r];
                    }
                    2 if home.rooms == 1 => return notice("ONE ROOM SO FAR", "TRY BUILD A WING"),
                    2 => self.arrive(state, (self.room + 1) % state.northstar.cabin.rooms),
                    3 if home.rooms >= 3 => {
                        return notice("ALL ROOMS COMPLETE", "USE THE SIDE DOORS");
                    }
                    3 => self.mode = Mode::AddRoom,
                    4 => {
                        self.code = invitation::invite(&state.player_name, home);
                        self.offset = 0;
                        self.mode = Mode::Write;
                    }
                    5 => self.keyboard(),
                    6 => self.friends(),
                    7 => {
                        self.mode = Mode::Notes;
                        self.offset = 0;
                    }
                    _ => return Action::Field,
                },
            },
            Mode::Finish => match b {
                Up | Down => self.wall = cycle(self.wall as usize, 6, b == Up) as u8,
                Left | Right => self.boards = cycle(self.boards as usize, 6, b == Left) as u8,
                B => self.mode = Mode::Desk,
                A => {
                    home.walls[r] = self.wall;
                    home.boards[r] = self.boards;
                    self.mode = Mode::Walk;
                }
                _ => {}
            },
            Mode::AddRoom => match b {
                B => self.mode = Mode::Desk,
                A => {
                    let cost = u32::from(home.rooms) * 1600;
                    if state.money < cost {
                        return notice("NOT ENOUGH MONEY", "THE PLANS CAN WAIT");
                    }
                    state.money -= cost;
                    let room = home.rooms;
                    home.rooms += 1;
                    self.arrive(state, room);
                    return notice("YOUR WING IS READY", "USE THE SIDE DOORS");
                }
                _ => {}
            },
            _ => {}
        }
        Action::Stay
    }
}

fn direction(b: GameButton) -> u8 {
    match b {
        GameButton::Up => 1,
        GameButton::Left => 2,
        GameButton::Right => 3,
        _ => 0,
    }
}

#[cfg(test)]
pub(super) fn tour(shell: &BevyRuntimeShell, visit: &mut Visit) -> Vec<Vec<u8>> {
    let mut state = shell.shell.session().state().clone();
    state.northstar.cabin = workshop::furnished(0);
    let mut ui = Cabin::open(&state);
    ui.arrive(&state, 0);
    (0..108)
        .map(|i| {
            visit.clock = i * 2;
            if let Some(key) = match i {
                13 | 23 => Some(GameButton::Up),
                33 | 43 => Some(GameButton::Right),
                53 => Some(GameButton::Down),
                _ => None,
            } {
                ui.move_to(&mut state, direction(key));
            }
            if i == 68 {
                ui.edit(&mut state);
            }
            let mut canvas = Canvas::new(true);
            ui.screen(&mut canvas, &state, visit);
            canvas.0.pixels()
        })
        .collect()
}

#[cfg(test)]
pub(super) fn previews(
    shell: &BevyRuntimeShell,
    visit: &mut Visit,
) -> Vec<(&'static str, Vec<u8>)> {
    let mut state = shell.shell.session().state().clone();
    state.money = 12000;
    state.northstar.cabin = workshop::furnished(0);
    let mut ui = Cabin::open(&state);
    ui.cursor = Tile { x: 3, y: 2 };
    ui.kind = 5;
    ui.code = invitation::invite(&state.player_name, &state.northstar.cabin);
    [
        ("cabin-lake", Mode::Porch),
        ("cabin", Mode::Walk),
        ("cabin-edit", Mode::Edit),
        ("cabin-shop", Mode::Catalog),
        ("cabin-card", Mode::Write),
    ]
    .into_iter()
    .map(|(name, mode)| {
        let mut canvas = Canvas::new(true);
        ui.mode = mode;
        ui.screen(&mut canvas, &state, visit);
        (name, canvas.0.pixels())
    })
    .collect()
}

impl Page for Cabin {
    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        let state = shell.shell.session_mut().state_mut();
        let action = match self.mode {
            Mode::Walk => match button {
                Up | Down | Left | Right => self.move_to(state, direction(button)),
                A => self.inspect(state, visit),
                Start if self.guest.is_some() => {
                    self.note = 0;
                    self.mode = Mode::Thank;
                    Action::Stay
                }
                Select if self.guest.is_some() => {
                    self.arrive(state, (self.room + 1) % self.home(state).rooms);
                    Action::Stay
                }
                Select => self.edit(state),
                Start => {
                    self.mode = Mode::Desk;
                    self.selection = 0;
                    Action::Stay
                }
                B if self.guest.is_some() => {
                    self.leave_guest(state);
                    Action::Stay
                }
                B => Action::Back,
            },
            Mode::Porch | Mode::Desk | Mode::AddRoom | Mode::Finish | Mode::Deed => {
                self.host(state, button)
            }
            Mode::Edit | Mode::Catalog | Mode::Price => {
                let result = self.decorate(state, button);
                // Run the full walkway check on cursor changes, never on
                // animation frames. Committing still rechecks the live plan.
                self.placement_error = self.preview().and_then(|item| {
                    workshop::placement(&state.northstar.cabin, state.money, item, self.moving)
                        .err()
                });
                result
            }
            _ => self.social(state, button),
        };
        if visit.reduced || visit.text {
            self.stride = 0;
            for pet in &mut self.pets {
                pet.stride = 0;
            }
        }
        Ok(action)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, visit: &Visit) {
        self.screen(c, shell.shell.session().state(), visit);
    }

    fn tick(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        ticks: usize,
    ) -> Result<Action> {
        if self.mode == Mode::Walk && !visit.reduced && !visit.text {
            self.stride = self.stride.saturating_sub(ticks as u8);
            self.advance_pets(shell.shell.session().state(), ticks as u8);
        }
        Ok(Action::Stay)
    }
}
