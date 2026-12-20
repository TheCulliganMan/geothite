//! Nineteen market squares. The planner works anywhere, while only a local
//! visit can change inventory, earn a stamp or deliver a playbill.
mod districts;
mod market;
mod planner;
mod playbill;
mod stage;
mod street;

use anyhow::Result;
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::Sky;
use crystal_core::state::GameState;

use super::super::northstar_radio;
use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SKY};
use super::{Action, BevyRuntimeShell, Page, Visit, cycle, notice};
use districts::{JOBS, PLACES, shift};
use planner::Tab;
use stage::Show;

pub(in crate::bevy_shell) fn street_shift(map: &str, hour: u8) -> Option<(usize, usize)> {
    PLACES
        .iter()
        .position(|d| d.map == map)
        .map(|town| (town, shift(hour)))
}

pub(super) fn district(map: &str) -> Option<usize> {
    PLACES.iter().position(|d| map.starts_with(d.map))
}

/// The same invitation is visible before entering Towns and at the venue.
pub(super) fn headline(state: &GameState, map: &str) -> String {
    let home = district(map);
    if let Some((_, to)) = state.northstar.mail_route {
        let to = usize::from(to);
        return if home == Some(to) {
            format!("DELIVER TO {}", PLACES[to].host)
        } else {
            format!("TO {}", PLACES[to].name)
        };
    }
    let Some(town) = home else {
        let live = PLACES
            .iter()
            .enumerate()
            .filter(|(i, _)| stage::live(state, *i))
            .count();
        return format!("{live} LIVE SHOWS  SEE TIMES");
    };
    if stage::live(state, town) && !stage::stamped(state, town) {
        return format!("{} LIVE", PLACES[town].festival);
    }
    if shift(state.time.registers.hours) == 2 {
        return format!("{}  ¥80", PLACES[town].dish);
    }
    if market::sold(state, town) {
        format!("SAY HI TO {}", PLACES[town].host)
    } else {
        market::special(state, town)
    }
}

enum Mode {
    Plaza,
    Menu,
    Stall,
    Friend(playbill::VisitHost),
    Stage(Show),
    Schedule(Tab),
}

pub(super) struct Town {
    home: Option<usize>,
    town: usize,
    door: usize,
    mode: Mode,
    stock: usize,
}

const VENUES: [&str; 4] = ["CAFE", "MARKET", "SAY HI", "STAGE"];

impl Town {
    pub(super) fn new(shell: &BevyRuntimeShell, v: &mut Visit) -> Self {
        let home = district(&v.map);
        let town = home.unwrap_or_else(|| {
            // The order of stamp slots differs from road numbering in the north.
            let road = northstar_radio::local_road(&v.map);
            PLACES
                .iter()
                .position(|d| northstar_radio::local_road(d.map) == road)
                .unwrap_or(0)
        });
        if let Some(i) = home {
            v.art.load(&shell.asset_root, PLACES[i].partner, false);
        }
        Self {
            home,
            town,
            door: 0,
            mode: if home.is_none() {
                Mode::Schedule(Tab::Shows)
            } else {
                Mode::Plaza
            },
            stock: 0,
        }
    }

    pub(super) fn schedule(&mut self) {
        self.mode = Mode::Schedule(Tab::Shows);
    }

    fn plaza(&self, c: &mut Canvas, state: &GameState) {
        let i = self.town;
        let d = &PLACES[i];
        let period = shift(state.time.registers.hours);
        let route = state.northstar.mail_route;
        c.rect(0, 94, 160, 36, NAVY);
        for (j, name) in VENUES.iter().enumerate() {
            let x = 2 + j as i32 * 39;
            if j == self.door {
                c.rect(x, 96, 39, 11, GOLD);
                c.middle(x + 20, 98, name, NIGHT);
                c.0.labels.push(format!("SELECTED {name}"));
            } else {
                c.middle(x + 20, 98, name, SKY);
            }
        }
        let title = match self.door {
            0 => d.dish,
            1 if period == 5 => "NIGHT MARKET",
            1 => "TRAVELING CART",
            2 => d.host,
            _ => d.festival,
        };
        let tip = match self.door {
            0 if period == 5 => "CLOSED UNTIL 05:00".into(),
            0 => market::meal_offer(state, i),
            1 if market::sold(state, i) => "SOLD OUT UNTIL TOMORROW".into(),
            1 => market::special(state, i),
            2 => match route {
                Some((_, to)) if usize::from(to) == i => "DELIVER PLAYBILL HERE".into(),
                Some((_, to)) => format!("TO {}", PLACES[usize::from(to)].name),
                None => JOBS[period].into(),
            },
            _ => stage::offer(state, i),
        };
        c.center(110, title, PAPER);
        c.center(120, &tip, MINT);
        c.footer("L/R  A GO  SEL DATES  B");
    }
}

impl Page for Town {
    fn animated(&self, visit: &Visit) -> bool {
        !visit.reduced && !matches!(self.mode, Mode::Schedule(_))
    }

    fn music(&self) -> Option<&'static games::Game> {
        matches!(self.mode, Mode::Stage(_)).then_some(&games::TOWN_STAGE)
    }

    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        v: &mut Visit,
        b: GameButton,
    ) -> Result<Action> {
        use GameButton::*;
        let i = self.town;
        if b == B {
            if let Mode::Friend(host) = &mut self.mode
                && host.cancel_return()
            {
                return Ok(Action::Stay);
            }
            if let Some(home) = self.home
                && !matches!(self.mode, Mode::Plaza)
            {
                self.town = home;
                self.mode = Mode::Plaza;
                return Ok(Action::Stay);
            }
            return Ok(Action::Back);
        }
        let state = shell.shell.session_mut().state_mut();
        match &mut self.mode {
            Mode::Plaza => match b {
                Left | Right | Up | Down => {
                    self.door = cycle(self.door, VENUES.len(), matches!(b, Left | Up));
                }
                Start | Select => self.schedule(),
                A => {
                    self.mode = match self.door {
                        0 if !market::open(state) => {
                            return Ok(notice("CAFE OPENS AT 05:00", "TRY THE NIGHT MARKET"));
                        }
                        0 => Mode::Menu,
                        1 => Mode::Stall,
                        2 => Mode::Friend(playbill::VisitHost::new(state, i)),
                        _ => Mode::Stage(Show::new(i, state, v.clock)),
                    }
                }
                B => {}
            },
            Mode::Schedule(tab) => match b {
                Left | Right => self.town = cycle(i, PLACES.len(), b == Left),
                Up | Down => *tab = tab.cycle(b == Up),
                Select => return Ok(tab.jump(state, &mut self.town)),
                A | Start => {
                    if self.home != Some(i) {
                        return Ok(notice("VISIT IN PERSON", PLACES[i].name));
                    }
                    self.mode = Mode::Plaza;
                }
                B => {}
            },
            Mode::Menu if b == A => {
                self.mode = Mode::Plaza;
                return Ok(market::eat(state, i));
            }
            Mode::Stall => match b {
                Left | Right | Up | Down => {
                    self.stock = cycle(self.stock, 4, matches!(b, Left | Up))
                }
                A => return Ok(market::buy(shell, i, self.stock)),
                _ => {}
            },
            Mode::Friend(host) => return Ok(host.input(state, i, b)),
            Mode::Stage(game) => {
                let action = game.input(state, i, v, b);
                if game.done() {
                    self.mode = Mode::Plaza;
                }
                return Ok(action);
            }
            _ => {}
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let i = self.town;
        let d = &PLACES[i];
        let sky = Sky::at(&state.time, d.map);
        if let Mode::Stage(game) = &self.mode {
            game.draw(c, v, i, sky);
            return;
        }
        if !matches!(self.mode, Mode::Schedule(_)) {
            street::panorama(c, v, sky, i, self.door, state);
        }
        let clock = &state.time.registers;
        c.header(d.name, &format!("{:02}:{:02}", clock.hours, clock.minutes));
        match &self.mode {
            Mode::Plaza => self.plaza(c, state),
            Mode::Schedule(tab) => tab.draw(c, state, i, self.home == Some(i)),
            Mode::Menu => market::menu(c, state, i, v.time()),
            Mode::Stall => market::stall(c, shell, i, self.stock),
            Mode::Friend(host) => host.draw(c, v, state, i),
            Mode::Stage(_) => {}
        }
    }
}
