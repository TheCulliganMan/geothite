//! Six real party members share the shore. Play, affection and cooking earn
//! separate daily friendship bonuses, so changing screens cannot farm them.
mod fetch;
mod finds;
pub(in crate::bevy_shell) mod habits;
mod kitchen;
mod lakeside;
mod partner;

use anyhow::Result;
use crystal_assets::music_revisions::games as music;
use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::{Memories, day, partner_id};
use crystal_core::state::GameState;

use super::canvas::{Canvas, PAPER};
use super::{Action, BevyRuntimeShell, Destination, Page, Visit, cycle};
use fetch::Fetch;
use kitchen::Kitchen;
use partner::Reaction;

const ACTIVITIES: [&str; 5] = ["PET", "PLAY", "COOK", "PHOTO", "FINDS"];

enum Mode {
    Shore,
    Close,
    Pet { hand: i32, strokes: u8 },
    Kitchen(Kitchen),
    Play(Fetch),
    Finds { region: usize },
}

pub(super) struct Camp {
    mode: Mode,
    direct: bool,
    choice: usize,
    reaction: Option<Reaction>,
    from_shore: bool,
}

pub(super) fn member(state: &GameState, i: usize) -> Option<&Pokemon> {
    state
        .storage
        .party
        .pokemon
        .get(i)?
        .as_ref()
        .filter(|p| !p.is_egg)
}

pub(super) fn select_partner(state: &GameState, visit: &mut Visit, back: bool) {
    visit.partner = next_member(state, visit.partner, back);
}

fn next_member(state: &GameState, mut i: usize, back: bool) -> usize {
    let count = state.storage.party.pokemon.len();
    for _ in 0..count {
        i = cycle(i, count, back);
        if member(state, i).is_some() {
            break;
        }
    }
    i
}

fn memory(state: &GameState, m: &Pokemon) -> Memories {
    state
        .northstar
        .partners
        .get(&partner_id(m))
        .cloned()
        .unwrap_or_default()
}

/// Current favorite, including learned preferences after three meals.
pub(super) fn favorite_dish(state: &GameState, mon: &Pokemon) -> &'static str {
    kitchen::RECIPES[habits::favorite(mon, &memory(state, mon))]
}

impl Camp {
    pub(super) fn new(shell: &BevyRuntimeShell, v: &mut Visit, direct: bool) -> Self {
        // A nursery transfer can remove the teammate last seen at camp.
        let state = shell.shell.session().state();
        if member(state, v.partner).is_none() {
            select_partner(state, v, false);
        }
        Self {
            mode: if direct { Mode::Close } else { Mode::Shore },
            direct,
            choice: 0,
            reaction: None,
            from_shore: false,
        }
    }

    pub(super) fn cook(&mut self) {
        self.from_shore = matches!(self.mode, Mode::Shore);
        self.mode = Mode::Kitchen(Kitchen::default());
    }

    pub(super) fn finds(&mut self) {
        self.choice = ACTIVITIES.len() - 1;
        self.mode = Mode::Finds { region: 0 };
    }

    pub(super) fn fetch(&mut self) {
        self.choice = 1;
        self.mode = Mode::Play(Fetch::default());
    }

    fn close(&mut self) -> Action {
        self.mode = Mode::Close;
        Action::Stay
    }

    fn pet(&mut self, state: &mut GameState, v: &Visit) -> Action {
        let today = day(&state.time);
        let Some(mon) = state.storage.party.pokemon[v.partner].as_mut() else {
            return Action::Back;
        };
        let id = partner_id(mon);
        let m = state.northstar.partners.entry(id).or_default();
        let before = mon.happiness;
        if m.last_pet != today {
            mon.happiness = mon.happiness.saturating_add(3);
            m.last_pet = today;
        }
        m.affection = m.affection.saturating_add(1);
        self.reaction = Some(Reaction {
            since: v.clock,
            gain: mon.happiness - before,
        });
        self.mode = Mode::Close;
        Action::Cue("SFX_CAUGHT_MON")
    }
}

impl Page for Camp {
    fn animated(&self, visit: &Visit) -> bool {
        !visit.reduced && !matches!(self.mode, Mode::Finds { .. })
    }

    fn music(&self) -> Option<&'static music::Game> {
        match &self.mode {
            Mode::Kitchen(_) => Some(&music::CAMP_KITCHEN),
            Mode::Pet { .. } => Some(&music::PETTING),
            Mode::Play(_) => Some(&music::FETCH),
            Mode::Close | Mode::Shore | Mode::Finds { .. } => None,
        }
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        b: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        let state = shell.shell.session_mut().state_mut();
        if member(state, v.partner).is_none() {
            return Ok(Action::Back);
        }
        self.reaction = None;
        let action = match &mut self.mode {
            Mode::Shore => match b {
                B => Action::Back,
                A => self.close(),
                Select => Action::Go(Destination::Camera),
                Start => {
                    self.cook();
                    Action::Stay
                }
                _ => {
                    select_partner(state, v, matches!(b, Left | Up));
                    Action::Stay
                }
            },
            Mode::Close => match b {
                B if self.direct => Action::Back,
                B => {
                    self.mode = Mode::Shore;
                    Action::Stay
                }
                Left | Right => {
                    select_partner(state, v, b == Left);
                    Action::Stay
                }
                Up | Down => {
                    self.choice = cycle(self.choice, ACTIVITIES.len(), b == Up);
                    Action::Stay
                }
                Select => Action::Go(Destination::Camera),
                A | Start => {
                    match self.choice {
                        0 => {
                            self.mode = Mode::Pet {
                                hand: 0,
                                strokes: 0,
                            }
                        }
                        1 => self.fetch(),
                        2 if self.direct => return Ok(Action::Shortcut(super::Shortcut::Cook)),
                        2 => self.cook(),
                        3 => return Ok(Action::Go(Destination::Camera)),
                        _ => self.finds(),
                    }
                    Action::Stay
                }
            },
            Mode::Pet { hand, strokes } => match b {
                B => self.close(),
                Left | Right | A => {
                    let side = if b == Left || (b == A && *hand >= 0) {
                        -1
                    } else {
                        1
                    };
                    if *hand != side {
                        *strokes += 1;
                        *hand = side;
                    }
                    if *strokes >= 5 {
                        self.pet(state, v)
                    } else {
                        Action::Cue("SFX_MENU")
                    }
                }
                _ => Action::Stay,
            },
            Mode::Play(game) => {
                if b == B {
                    self.close()
                } else {
                    game.input(state, v, b)
                }
            }
            Mode::Kitchen(k) => {
                if b == B && !k.cooking() {
                    self.mode = if self.from_shore {
                        Mode::Shore
                    } else {
                        Mode::Close
                    };
                    Action::Stay
                } else {
                    k.input(state, v, b)
                }
            }
            Mode::Finds { region } => match b {
                B => self.close(),
                Left | Right => {
                    *region = cycle(*region, finds::PLACES.len(), b == Left);
                    Action::Stay
                }
                Up | Down => {
                    select_partner(state, v, b == Up);
                    Action::Stay
                }
                A | Start | Select => {
                    *region = 0;
                    Action::Stay
                }
            },
        };
        Ok(action)
    }

    fn tick(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        ticks: usize,
    ) -> Result<Action> {
        if let Mode::Play(game) = &mut self.mode {
            return Ok(game.tick(shell.shell.session_mut().state_mut(), v, ticks));
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let Some(mon) = member(state, v.partner) else {
            c.center(60, "THE EGGS ARE RESTING", PAPER);
            c.footer("B BACK");
            return;
        };
        match &self.mode {
            Mode::Shore => lakeside::draw(c, state, v),
            Mode::Play(game) => game.draw(c, mon, v),
            Mode::Kitchen(k) => k.draw(c, state, v),
            Mode::Finds { region } => finds::draw(c, state, mon, v, *region),
            Mode::Pet { hand, strokes } => partner::pet(c, mon, v, *hand, *strokes),
            Mode::Close => partner::draw(c, state, mon, v, self.choice, self.reaction.as_ref()),
        }
    }
}
