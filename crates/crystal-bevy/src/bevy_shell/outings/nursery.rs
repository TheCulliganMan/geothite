//! Two independently staffed Day Cares. Their windows, pair planner and
//! family book travel with the trainer. A transfer requires the right room.
mod desk;
mod records;
mod rooms;

use anyhow::Result;
use crystal_core::day_care::{BEMIDJI_DAY_CARE, MANKATO_DAY_CARE};
use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::weather::Sky;
use crystal_core::state::{DayCareState, GameState};
use crystal_core::systems::special_routines;

use super::super::visible_dvs_are_shiny;
use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SEA, SKY};
use super::{Action, BevyRuntimeShell, Page, Visit, cycle, notice};

const KEYS: [&str; 2] = [MANKATO_DAY_CARE, BEMIDJI_DAY_CARE];
const ROOMS: [&str; 2] = ["MANKATO", "BEMIDJI"];
const MAPS: [&str; 2] = ["MnMankato", "MnBemidji"];
const TABS: [&str; 4] = ["DESK", "PAIR", "EGGS", "TREE"];

#[derive(Clone, Copy, Eq, PartialEq)]
enum View {
    Window,
    Desk,
    Party,
    Confirm,
    Planner,
    Traits,
    Incubator,
    Book,
    Inheritance,
}

pub(super) struct Nursery {
    view: View,
    site: usize,
    tab: usize,
    desk: usize,
    slot: usize,
    candidates: [usize; 2],
    focus: usize,
    egg: usize,
    entry: usize,
    history: Vec<usize>,
    return_to_egg: bool,
    vacant: DayCareState,
}

fn short(name: &str, len: usize) -> String {
    name.replace('_', " ").chars().take(len).collect()
}

fn label(mon: &Pokemon) -> String {
    if mon.is_egg {
        return "EGG".into();
    }
    let name = if mon.nickname.is_empty() {
        &mon.species.id
    } else {
        &mon.nickname
    };
    short(name, 10)
}

fn resident(site: &DayCareState, desk: usize) -> Option<&Pokemon> {
    match desk {
        0 => site.man.pokemon.as_ref(),
        1 => site.lady.pokemon.as_ref(),
        _ => None,
    }
}

fn partner(state: &GameState, slot: usize) -> Option<&Pokemon> {
    state.storage.party.pokemon.get(slot)?.as_ref()
}

fn steps(counter: u8) -> u16 {
    if counter == 0 {
        256
    } else {
        u16::from(counter)
    }
}

pub(super) fn waiting(state: &GameState) -> Option<usize> {
    KEYS.iter().position(|&site| {
        state
            .day_care_locations
            .get(site)
            .is_some_and(|care| care.egg_present)
    })
}

pub(super) fn report(state: &GameState) -> [String; 2] {
    let party = &state.storage.party.pokemon;
    let carried = party.iter().flatten().filter(|m| m.is_egg).count();
    if let Some(i) = waiting(state) {
        let both = state
            .day_care_locations
            .get(KEYS[i ^ 1])
            .is_some_and(|c| c.egg_present);
        let place = if both {
            "BOTH SITES".into()
        } else {
            ROOMS[i].to_owned()
        };
        let hint = if party.iter().all(Option::is_some) {
            "FREE A PARTY SLOT"
        } else {
            "PICK UP AT DAY CARE"
        };
        [format!("EGG READY  {place}"), hint.into()]
    } else {
        let title = if carried > 0 {
            format!("{carried} IN THE INCUBATOR")
        } else {
            "TRY THE PAIR PLANNER".into()
        };
        [
            title,
            format!("FAMILY RECORDS  {}", state.northstar.families.len()),
        ]
    }
}

impl Nursery {
    pub(super) fn new(shell: &BevyRuntimeShell, visit: &mut Visit) -> Self {
        let state = shell.shell.session().state();
        let preferred = KEYS
            .iter()
            .position(|&site| state.current_day_care_id() == Some(site))
            .or_else(|| waiting(state))
            .unwrap_or_else(|| usize::from(visit.map.starts_with("MnBemidji")));
        let screen = Self {
            view: View::Window,
            site: preferred,
            tab: 0,
            desk: 0,
            slot: 0,
            candidates: [0, 1],
            focus: 0,
            egg: 0,
            entry: state.northstar.families.len().saturating_sub(1),
            history: Vec::new(),
            return_to_egg: false,
            vacant: DayCareState::default(),
        };
        screen.load(shell, visit);
        screen
    }

    fn care<'a>(&'a self, state: &'a GameState) -> &'a DayCareState {
        state
            .day_care_locations
            .get(KEYS[self.site])
            .unwrap_or(&self.vacant)
    }

    fn load(&self, shell: &BevyRuntimeShell, visit: &mut Visit) {
        let state = shell.shell.session().state();
        for site in state.day_care_locations.values() {
            for mon in [site.man.pokemon.as_ref(), site.lady.pokemon.as_ref()]
                .into_iter()
                .flatten()
            {
                visit.art.load_mon(&shell.asset_root, mon);
            }
        }
        if let Some(family) = state.northstar.families.get(self.entry) {
            for (species, dvs) in family
                .parents
                .iter()
                .zip(family.parent_dvs)
                .chain([(&family.child, family.child_dvs)])
            {
                visit
                    .art
                    .load(&shell.asset_root, species, visible_dvs_are_shiny(dvs));
            }
        }
    }

    pub(super) fn pair(&mut self, state: &GameState) {
        self.tab = 1;
        self.show_tab(state);
    }

    pub(super) fn eggs(&mut self, state: &GameState) {
        self.tab = 2;
        self.show_tab(state);
    }

    fn show_tab(&mut self, state: &GameState) {
        self.focus = 0;
        self.return_to_egg = false;
        self.history.clear();
        self.view = match self.tab {
            0 => {
                self.desk = usize::from(self.care(state).egg_present) * 2;
                View::Desk
            }
            1 => {
                self.candidates = self.matches(state).first().copied().unwrap_or([0, 1]);
                View::Planner
            }
            2 => View::Incubator,
            _ => View::Book,
        };
    }

    fn window(&self, c: &mut Canvas, state: &GameState, visit: &Visit) {
        let care = self.care(state);
        let sky = Sky::at(&state.time, MAPS[self.site]);
        let here = state.current_day_care_id() == Some(KEYS[self.site]);
        draw_window(c, self.site, self.tab, care, visit, sky, here);
    }
}

pub(super) fn draw_window(
    c: &mut Canvas,
    site: usize,
    tab: usize,
    care: &DayCareState,
    visit: &Visit,
    sky: Sky,
    here: bool,
) {
    rooms::paint(c, site, sky, care, visit);
    c.header(
        if site == 0 {
            "MANKATO GLASSHOUSE"
        } else {
            "BEMIDJI LODGE"
        },
        if here { "HERE" } else { "REMOTE" },
    );
    c.rect(0, 91, 160, 39, NIGHT);
    let standing = match (&care.man.pokemon, &care.lady.pokemon) {
        _ if care.egg_present => "EGG READY AT THE DESK".to_owned(),
        (None, None) => "TWO OPEN SPACES".to_owned(),
        (Some(mon), None) | (None, Some(mon)) => format!("{}  ONE SPACE", label(mon)),
        _ if special_routines::day_care_threshold(care.compatibility_score) == 0 => {
            "NO EGGS WITH THIS PAIR".to_owned()
        }
        _ => format!("NEXT CHECK IN {} STEPS", steps(care.steps_until_next_egg)),
    };
    c.center(94, &standing, PAPER);
    for (i, text) in TABS.into_iter().enumerate() {
        let x = 2 + i as i32 * 39;
        let on = i == tab;
        c.frame(
            x,
            104,
            38,
            13,
            if on { GOLD } else { SEA },
            if on { GOLD } else { NAVY },
        );
        c.middle(x + 19, 107, text, if on { NIGHT } else { MINT });
    }
    let hint = match tab {
        0 if !here => "VISIT TO LEAVE OR PICK UP",
        0 => "LEAVE OR PICK UP HERE",
        1 => "COMPARE COMPATIBLE PAIRS",
        2 => "CHECK CARRIED EGGS",
        _ => "FOLLOW YOUR FAMILY TREE",
    };
    c.center(120, hint, SKY);
    c.footer("L/R SITE  U/D TAB  A OPEN");
}

impl Page for Nursery {
    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, visit: &Visit) {
        let state = shell.shell.session().state();
        match self.view {
            View::Window => self.window(c, state, visit),
            View::Desk | View::Party | View::Confirm => self.draw_desk(c, shell, visit),
            View::Planner | View::Traits => self.draw_planner(c, state, visit),
            View::Incubator => self.draw_incubator(c, shell, visit),
            View::Book | View::Inheritance => self.draw_book(c, state, visit),
        }
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        match self.view {
            View::Window => match button {
                B | Start => return Ok(Action::Back),
                Left | Right => self.site ^= 1,
                Up | Down => self.tab = cycle(self.tab, TABS.len(), button == Up),
                A | Select => {
                    if button == Select {
                        self.tab = 3;
                    }
                    self.show_tab(shell.shell.session().state());
                }
            },
            View::Desk | View::Party | View::Confirm => {
                return self.press_desk(shell, visit, button);
            }
            View::Planner | View::Traits | View::Book | View::Incubator | View::Inheritance => {
                return Ok(self.press_records(shell, visit, button));
            }
        }
        Ok(Action::Stay)
    }
}
