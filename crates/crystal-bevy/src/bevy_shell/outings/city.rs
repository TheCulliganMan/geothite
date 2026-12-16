//! Nineteen market squares, with shared opening hours, traveling shows and
//! deliveries. The planner works anywhere. Transactions require a local visit.
mod districts;
mod stage;
mod street;

use anyhow::Result;
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;
use crystal_core::northstar::{day, weather::Sky};
use crystal_core::state::GameState;

use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY};
use super::{Action, BevyRuntimeShell, Page, Visit, cycle, notice};
use districts::{HOURS, JOBS, PLACES, STOCK, shift};
use stage::Show;

pub(in crate::bevy_shell) fn street_shift(map: &str, hour: u8) -> Option<(usize, usize)> {
    PLACES
        .iter()
        .position(|d| d.map == map)
        .map(|town| (town, shift(hour)))
}

enum Mode {
    Plaza,
    Menu,
    Stall,
    Friend(usize),
    Stage(Show),
    Schedule,
}

pub(super) struct Town {
    home: Option<usize>,
    town: usize,
    door: usize,
    mode: Mode,
    stock: usize,
}

const VENUES: [&str; 4] = ["CAFE", "MARKET", "SAY HI", "STAGE"];

fn stock(state: &GameState, town: usize, index: usize) -> usize {
    // Three daily staples plus a visiting merchant's changing stock.
    let n = day(&state.time) as usize + town + shift(state.time.registers.hours);
    match index {
        0 => n % 2,
        1 => 2 + n % 2,
        2 => 4 + n % 2,
        _ => 6 + n % 4,
    }
}

impl Town {
    pub(super) fn new(shell: &BevyRuntimeShell, v: &mut Visit) -> Self {
        let home = PLACES.iter().position(|d| v.map.starts_with(d.map));
        let town = home.unwrap_or_else(|| {
            let road = super::super::northstar_radio::local_road(&v.map).unwrap_or(1);
            usize::from(road.saturating_sub(1)).min(18)
        });
        for d in &PLACES {
            v.art.load(&shell.asset_root, d.partner, false);
        }
        Self {
            home,
            town,
            door: 0,
            mode: if home.is_none() {
                Mode::Schedule
            } else {
                Mode::Plaza
            },
            stock: 0,
        }
    }

    fn live(&self, state: &GameState) -> bool {
        let hour = state.time.registers.hours;
        let day = day(&state.time) as usize;
        (17..22).contains(&hour)
            || state.time.day_of_week == 0
            || state.time.day_of_week == 6
            || (day + self.town) % 4 == 0
            || hour < 5
    }

    fn price(&self, state: &GameState) -> u32 {
        if shift(state.time.registers.hours) == 2 {
            80
        } else {
            120
        }
    }

    fn eat(&self, state: &mut GameState) -> Action {
        let price = self.price(state);
        if state.money < price {
            return notice("SHORT ON CASH", "NO CHARGE");
        }
        let today = day(&state.time);
        let repeat = state.northstar.patronage[self.town] == today;
        let mut healed = 0u32;
        let mut served = 0;
        for mon in state
            .storage
            .party
            .pokemon
            .iter_mut()
            .flatten()
            .filter(|p| !p.is_egg && p.hp > 0)
        {
            let amount = (mon.max_hp / 3 + 1).min(mon.max_hp.saturating_sub(mon.hp));
            mon.hp += amount;
            healed += u32::from(amount);
            served += 1;
            if !repeat {
                mon.happiness = mon.happiness.saturating_add(2);
            }
        }
        if served == 0 || (repeat && healed == 0) {
            return notice("NOBODY IS HUNGRY", "NO CHARGE");
        }
        state.money -= price;
        state.northstar.patronage[self.town] = today;
        notice(
            PLACES[self.town].dish,
            format!("TEAM +{healed} HP  -¥{price}"),
        )
    }

    fn buy(&self, shell: &mut BevyRuntimeShell) -> Action {
        let state = shell.shell.session_mut().state_mut();
        let today = day(&state.time);
        let (id, label, price) = STOCK[stock(state, self.town, self.stock)];
        if state.northstar.orders[self.town] == today {
            return notice("SOLD OUT", "NEW STOCK TOMORROW");
        }
        let Ok(item) = shell.runtime.data().item(id) else {
            return notice("NOT IN STOCK", "TRY ANOTHER STALL");
        };
        if state.money < price {
            return notice("SHORT ON CASH", "NO CHARGE");
        }
        if !matches!(state.bag.add_item(item, 1), Ok(true)) {
            return notice("PACK FULL", "NO CHARGE");
        }
        state.northstar.orders[self.town] = today;
        state.money -= price;
        notice(format!("{label} IN PACK"), "THANKS FOR STOPPING BY")
    }

    fn mail(&mut self, state: &mut GameState) -> Action {
        let town = self.town;
        let book = &mut state.northstar;
        if let Some((_, to)) = book.mail_route {
            if usize::from(to) == town {
                book.mail_route = None;
                book.deliveries = book.deliveries.saturating_add(1);
                let pay = if book.deliveries % 5 == 0 { 2000 } else { 500 };
                let paid = pay.min(999999u32.saturating_sub(state.money));
                state.money += paid;
                return notice("PLAYBILL DELIVERED", format!("THANK YOU  +¥{paid}"));
            }
            return notice("PLAYBILL FOR", PLACES[usize::from(to)].name);
        }
        // The first delivery links neighbors. Later tours travel further.
        let step = 1 + (usize::from(book.deliveries) / 3).min(4);
        let next = if town + step < PLACES.len() {
            town + step
        } else {
            town - step
        };
        book.mail_route = Some((town as u8, next as u8));
        notice("TAKE THIS PLAYBILL TO", PLACES[next].name)
    }
}

impl Page for Town {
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
        let state = shell.shell.session_mut().state_mut();
        let i = self.town;
        let hour = state.time.registers.hours;
        if let Mode::Stage(game) = &mut self.mode {
            if b == B {
                self.mode = Mode::Plaza;
                return Ok(Action::Stay);
            }
            let action = game.input(state, i, v, b);
            if game.done() {
                self.mode = Mode::Plaza;
            }
            return Ok(action);
        }
        if b == B {
            if matches!(self.mode, Mode::Plaza) || self.home.is_none() {
                return Ok(Action::Back);
            }
            self.town = self.home.unwrap_or(0);
            self.mode = Mode::Plaza;
            return Ok(Action::Stay);
        }
        match self.mode {
            Mode::Plaza => match b {
                Left | Right | Up | Down => self.door = cycle(self.door, 4, matches!(b, Left | Up)),
                Start | Select => self.mode = Mode::Schedule,
                A => {
                    self.mode = match self.door {
                        0 if !(5..22).contains(&hour) => {
                            return Ok(notice("CAFE OPENS AT 5", "TRY THE NIGHT MARKET"));
                        }
                        0 => Mode::Menu,
                        1 => Mode::Stall,
                        2 => Mode::Friend(state.northstar.local_stories[i] as usize % 2),
                        _ => Mode::Stage(Show::new(i, self.live(state), hour, v.clock)),
                    }
                }
                B => {}
            },
            Mode::Schedule => match b {
                Left | Right | Up | Down => {
                    self.town = cycle(i, PLACES.len(), matches!(b, Left | Up))
                }
                A | Select | Start => {
                    if self.home != Some(i) {
                        return Ok(notice("VISIT THIS DISTRICT IN", PLACES[i].name));
                    }
                    self.mode = Mode::Plaza;
                }
                B => {}
            },
            Mode::Menu if b == A => {
                self.mode = Mode::Plaza;
                return Ok(self.eat(state));
            }
            Mode::Stall => match b {
                Left | Right | Up | Down => {
                    self.stock = cycle(self.stock, 4, matches!(b, Left | Up))
                }
                A => return Ok(self.buy(shell)),
                _ => {}
            },
            Mode::Friend(row) => {
                if b == A {
                    state.northstar.local_stories[i] =
                        state.northstar.local_stories[i].saturating_add(1);
                    self.mode = Mode::Friend(1 - row);
                }
                if b == Select
                    && state
                        .northstar
                        .mail_route
                        .is_some_and(|(_, to)| usize::from(to) != i)
                {
                    state.northstar.mail_route = None;
                    return Ok(notice("BILL RETURNED", "NO PENALTY"));
                }
                if b == Start {
                    return Ok(self.mail(state));
                }
            }
            _ => {}
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let today = day(&state.time);
        let hour = state.time.registers.hours;
        let shift = shift(hour);
        let i = self.town;
        let d = &PLACES[i];
        let book = &state.northstar;
        let sky = Sky::at(&state.time, d.map);
        let show = self.live(state);
        let local = self.home == Some(i);
        if let Mode::Stage(game) = &self.mode {
            game.draw(c, v, i, sky);
            return;
        }
        street::panorama(c, v, sky, i, self.door, shift, show);
        c.header(
            d.name,
            &format!("{hour:02}:{:02}", state.time.registers.minutes),
        );
        match self.mode {
            Mode::Plaza => {
                c.rect(0, 94, 160, 36, NAVY);
                for (j, name) in VENUES.iter().enumerate() {
                    let x = 2 + j as i32 * 39;
                    if j == self.door {
                        c.rect(x, 96, 39, 11, GOLD);
                    }
                    c.middle(x + 20, 98, name, if j == self.door { NIGHT } else { SKY });
                }
                c.center(
                    110,
                    match self.door {
                        0 if shift == 5 => "CLOSED UNTIL 5",
                        0 => d.dish,
                        1 if shift == 5 => "NIGHT MARKET",
                        1 => "TODAY'S TRAVELING CART",
                        2 => d.host,
                        _ => d.festival,
                    },
                    PAPER,
                );
                let note = match self.door {
                    2 => JOBS[shift],
                    3 if !show => "REHEARSAL  LIVE AT 17",
                    3 => "LIVE SHOW   WIN A STAMP",
                    _ => HOURS[shift],
                };
                c.center(120, note, MINT);
                c.footer("L/R  A GO  SEL DATES  B");
            }
            Mode::Schedule => {
                c.frame(2, 40, 156, 89, GOLD, NIGHT);
                c.center(45, &format!("< {} >", d.festival), GOLD);
                c.center(56, if show { "ON NOW" } else { "REHEARSAL NOW" }, MINT);
                c.center(67, "17-22 DAILY  WEEKENDS", PAPER);
                c.center(78, "05-22 CAFE   12-14 DEAL", SKY);
                c.center(89, "22-05 NIGHT MARKET", SKY);
                c.center(
                    101,
                    &format!(
                        "STAMPS {}/19  MAIL {}",
                        book.festival_stamps.count_ones(),
                        book.deliveries.min(999)
                    ),
                    GOLD,
                );
                if let Some((_, to)) = book.mail_route {
                    c.center(114, &format!("TO {}", PLACES[to as usize].name), PAPER);
                } else {
                    c.center(
                        114,
                        if book.festival_stamps & (1 << i) != 0 {
                            "STAMPED"
                        } else {
                            "STAMP NEEDED"
                        },
                        PAPER,
                    );
                }
                c.footer(if local {
                    "L/R TOWN  A VISIT  B BACK"
                } else {
                    "L/R TOWN   B BACK"
                });
            }
            Mode::Menu => {
                c.frame(3, 53, 154, 75, GOLD, NAVY);
                c.center(58, d.dish, GOLD);
                street::plate(c, i);
                c.center(97, "1/3 HP   DAILY BOND", PAPER);
                c.center(
                    108,
                    &format!("PRICE ¥{}  HAVE ¥{}", self.price(state), state.money),
                    MINT,
                );
                c.footer("A ORDER   B BACK");
            }
            Mode::Stall => {
                c.frame(5, 49, 150, 80, SKY, NAVY);
                c.center(54, &format!("ONE PER DAY  ¥{}", state.money), MINT);
                for j in 0..4 {
                    let (_, label, price) = STOCK[stock(state, i, j)];
                    c.text(
                        13,
                        67 + j as i32 * 12,
                        &format!(
                            "{} {:12} ¥{price}",
                            if self.stock == j { ">" } else { " " },
                            label
                        ),
                        if self.stock == j { GOLD } else { PAPER },
                    );
                }
                if book.orders[i] == today {
                    c.center(117, "SOLD OUT TODAY", RED);
                }
                c.footer("UP/DN    A BUY     B BACK");
            }
            Mode::Friend(row) => {
                c.frame(3, 68, 154, 61, MINT, NIGHT);
                c.center(73, &format!("{} + {}", d.host, d.partner), GOLD);
                c.center(86, d.story[row * 2], PAPER);
                c.center(96, d.story[row * 2 + 1], PAPER);
                let tip = match book.mail_route {
                    None => "START TAKE A PLAYBILL",
                    Some((_, to)) if to as usize == i => "START DELIVER PLAYBILL",
                    _ => "START ROUTE  SEL RETURN",
                };
                c.center(112, tip, MINT);
                c.footer("A TALK    B BACK");
            }
            Mode::Stage(_) => {}
        }
    }
}
