//! The registration desk, scouting and exchange counters. Navigation and
//! purchases are independent of the cosmetic clock.
use std::collections::HashMap;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, GameDataSet};
use crystal_core::input::GameButton;
use crystal_core::models::Pokemon;
use crystal_core::northstar::frontier::{FrontierRecords, Tour, Venue};
use crystal_core::state::GameState;
use crystal_runtime::RuntimeOverworldSession;
use image::RgbaImage;

use super::super::{pokemon_overworld_art, visible_pokemon_is_shiny};
use super::Entrance;
use super::league::{self, Round};

pub(super) struct Prize {
    pub id: &'static str,
    pub label: &'static str,
    pub price: u32,
    pub medals: usize,
    pub hint: &'static str,
}

pub(super) const PRIZES: [Prize; 9] = [
    Prize {
        id: "MAX_REVIVE",
        label: "MAX REVIVE",
        price: 5,
        medals: 0,
        hint: "FULL HP AFTER A FAINT",
    },
    Prize {
        id: "RARE_CANDY",
        label: "RARE CANDY",
        price: 8,
        medals: 0,
        hint: "GAIN A LEVEL",
    },
    Prize {
        id: "PP_UP",
        label: "PP UP",
        price: 10,
        medals: 0,
        hint: "RAISE A MOVE'S MAX PP",
    },
    Prize {
        id: "QUICK_CLAW",
        label: "QUICK CLAW",
        price: 14,
        medals: 1,
        hint: "MAY LET YOU MOVE FIRST",
    },
    Prize {
        id: "FOCUS_BAND",
        label: "FOCUS BAND",
        price: 18,
        medals: 2,
        hint: "MAY SURVIVE A KNOCKOUT",
    },
    Prize {
        id: "SCOPE_LENS",
        label: "SCOPE LENS",
        price: 24,
        medals: 3,
        hint: "MORE CRITICAL HITS",
    },
    Prize {
        id: "LEFTOVERS",
        label: "LEFTOVERS",
        price: 30,
        medals: 4,
        hint: "HEAL A LITTLE EACH TURN",
    },
    Prize {
        id: "LUCKY_EGG",
        label: "LUCKY EGG",
        price: 36,
        medals: 5,
        hint: "MORE EXP WHEN HELD",
    },
    Prize {
        id: "MASTER_BALL",
        label: "MASTER BALL",
        price: 120,
        medals: 6,
        hint: "ALL SIX MEDALS REQUIRED",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Closed,
    Map,
    Guide,
    Case,
    Shop,
    Confirm,
    Draft,
    Lineup,
    Scout,
    Bracket,
    Swap,
    Retire,
    Result,
}

pub(super) enum Action {
    Close,
    Launch,
    Buy,
    Confirm,
    Move,
    Blocked,
    None,
}

pub(super) struct ResultCard {
    pub win: bool,
    pub payout: u32,
    pub boss: bool,
    pub streak: u32,
    pub first: bool,
    pub champion: bool,
}

pub(in crate::bevy_shell) struct Session {
    pub(in crate::bevy_shell) return_to: Option<super::super::outings::Session>,
    pub(super) page: Page,
    pub(super) venue: Venue,
    pub(super) cursor: usize,
    pub(super) order: Vec<usize>,
    pub(super) team: Vec<Pokemon>,
    pub(super) opponent: Option<Round>,
    pub(super) trade: Vec<Pokemon>,
    pub(super) bracket: Vec<String>,
    pub(super) offer: usize,
    pub(super) ore: bool,
    pub(super) notice: Option<&'static str>,
    pub(super) result: Option<ResultCard>,
    pub(super) campaign: Option<Box<RuntimeOverworldSession>>,
    pub(super) art: HashMap<(String, bool), RgbaImage>,
}

impl Session {
    pub(super) fn open(state: &GameState, entrance: Entrance) -> Self {
        let ready = super::available(state);
        let venue = state
            .northstar
            .frontier
            .tour
            .as_ref()
            .map_or(Venue::Lodge, |t| t.venue);
        let mut session = Self::desk(ready, venue);
        if ready {
            session.page = match entrance {
                Entrance::Map => Page::Map,
                Entrance::Medals => Page::Case,
                Entrance::Exchange => Page::Shop,
            };
        }
        session
    }

    pub(super) fn desk(ready: bool, venue: Venue) -> Self {
        Self {
            return_to: None,
            page: if ready { Page::Map } else { Page::Closed },
            venue,
            cursor: 0,
            order: vec![],
            team: vec![],
            opponent: None,
            trade: vec![],
            bracket: vec![],
            offer: 0,
            ore: false,
            notice: None,
            result: None,
            campaign: None,
            art: HashMap::new(),
        }
    }

    pub(super) fn cache(&mut self, root: &AssetRoot) {
        if !matches!(
            self.page,
            Page::Lineup | Page::Draft | Page::Swap | Page::Scout
        ) {
            return;
        }
        for mon in self
            .team
            .iter()
            .chain(&self.trade)
            .chain(self.opponent.iter().flat_map(|r| &r.team))
        {
            let shiny = visible_pokemon_is_shiny(mon);
            let key = (mon.species.id.clone(), shiny);
            self.art.entry(key).or_insert_with(|| {
                pokemon_overworld_art::walker(root, &mon.species.id, shiny).unwrap_or_default()
            });
        }
    }

    fn load(&mut self, data: &GameDataSet, records: &FrontierRecords) -> Result<()> {
        let tour = records.tour.as_ref().context("no Frontier registration")?;
        self.team = tour
            .team
            .iter()
            .map(|card| league::partner(data, card, false))
            .collect::<Result<_>>()?;
        self.ore = false;
        self.opponent = Some(league::round(data, tour, tour.wins, false)?);
        self.order.clear();
        self.trade.clear();
        self.bracket.clear();
        self.cursor = self.team.iter().position(|m| m.hp > 0).unwrap_or(0);
        if tour.venue == Venue::Lab && tour.wins > 0 && !tour.swapped {
            self.trade = league::round(data, tour, tour.wins - 1, false)?
                .team
                .iter()
                .map(|mon| league::partner(data, &league::register(mon), true))
                .collect::<Result<_>>()?;
        }
        self.page = if tour.venue == Venue::Grandstand {
            self.bracket = league::bracket(data, tour)?;
            Page::Bracket
        } else {
            Page::Lineup
        };
        Ok(())
    }

    pub(super) fn message(&mut self, note: &'static str) -> Action {
        self.notice = Some(note);
        Action::Blocked
    }

    pub(super) fn press(
        &mut self,
        data: &GameDataSet,
        state: &mut GameState,
        button: GameButton,
    ) -> Action {
        if self.notice.take().is_some() {
            return Action::Move;
        }
        match self.update(data, state, button) {
            Ok(action) => action,
            Err(err) => {
                bevy::log::warn!("Frontier desk: {err:#}");
                self.page = Page::Map;
                self.message("TEAM DATA UNAVAILABLE")
            }
        }
    }

    fn step(&mut self, direction: isize, len: usize) {
        self.cursor = (self.cursor as isize + direction).rem_euclid(len as isize) as usize;
    }

    fn choose(&mut self, count: usize) -> Action {
        if let Some(i) = self.order.iter().position(|&idx| idx == self.cursor) {
            self.order.remove(i);
        } else if self.order.len() < count {
            self.order.push(self.cursor);
        } else {
            return self.message("A REMOVES A SELECTION");
        }
        Action::Confirm
    }

    fn cycle(&mut self, delta: isize) {
        let idx = (self.venue as isize + delta).rem_euclid(6) as usize;
        self.venue = Venue::ALL[idx];
    }

    fn update(
        &mut self,
        data: &GameDataSet,
        state: &mut GameState,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        if state.link_session.link_mode != 0 {
            return Ok(Action::Close);
        }
        let desk = &state.northstar.frontier;
        let mut action = Action::Move;
        match self.page {
            Page::Closed => return Ok(Action::Close),
            Page::Map => match button {
                A => self.page = Page::Guide,
                B => return Ok(Action::Close),
                Start => self.page = Page::Case,
                Select => {
                    self.page = Page::Shop;
                    self.cursor = 0;
                }
                Left => self.cycle(-1),
                Right => self.cycle(1),
                Up | Down => self.cycle(3),
            },
            Page::Case => match button {
                B | Start => self.page = Page::Map,
                A => self.page = Page::Guide,
                Left => self.cycle(-1),
                Right => self.cycle(1),
                Up | Down => self.cycle(3),
                Select => {
                    self.page = Page::Shop;
                    self.cursor = 0;
                }
            },
            Page::Guide => match button {
                B => self.page = Page::Map,
                Select if desk.tour.is_some() => self.page = Page::Retire,
                Start => self.page = Page::Case,
                Left | Up => self.cycle(-1),
                Right | Down => self.cycle(1),
                A => {
                    if let Some(tour) = &desk.tour {
                        if tour.venue != self.venue {
                            self.venue = tour.venue;
                            return Ok(self.message("FINISH THIS COURSE FIRST"));
                        }
                        self.load(data, desk)?;
                    } else {
                        self.team = league::draft(data, state, self.venue)?;
                        if self.team.len() < self.venue.party_size() {
                            return Ok(self.message("NEED MORE NON-MAIL PALS"));
                        }
                        self.cursor = 0;
                        self.order.clear();
                        self.page = Page::Draft;
                    }
                }
                _ => action = Action::None,
            },
            Page::Retire => match button {
                B => self.page = Page::Guide,
                A => {
                    state.northstar.frontier.retire();
                    self.page = Page::Map;
                    self.team.clear();
                    self.opponent = None;
                    self.trade.clear();
                    self.order.clear();
                    self.art.clear();
                    self.notice = Some("RETIRED. BP KEPT.");
                }
                _ => action = Action::None,
            },
            Page::Draft => match button {
                B => self.page = Page::Guide,
                Up | Left => self.step(-1, self.team.len()),
                Right | Down => self.step(1, self.team.len()),
                A => action = self.choose(self.venue.party_size()),
                Select => self.order.clear(),
                Start => {
                    if self.order.len() != self.venue.party_size() {
                        return Ok(self.message("FILL ALL ENTRY SLOTS"));
                    }
                    let tour = Tour {
                        venue: self.venue,
                        seed: league::seed(state, self.venue),
                        wins: 0,
                        team: self
                            .order
                            .iter()
                            .map(|&i| league::register(&self.team[i]))
                            .collect(),
                        swapped: false,
                    };
                    let desk = &mut state.northstar.frontier;
                    desk.tour = Some(tour);
                    if let Err(err) = self.load(data, desk) {
                        desk.tour = None;
                        return Err(err);
                    }
                    let record = &mut desk.results[self.venue as usize];
                    record.starts = record.starts.saturating_add(1);
                    action = Action::Confirm;
                }
            },
            Page::Bracket => match button {
                A | Start => self.page = Page::Lineup,
                B => self.page = Page::Map,
                _ => action = Action::None,
            },
            Page::Lineup => {
                let tour = desk.tour.as_ref().context("course registration")?;
                match button {
                    B => self.page = Page::Map,
                    Up => self.step(-1, self.team.len()),
                    Down => self.step(1, self.team.len()),
                    Left | Right if self.venue == Venue::Mine => {
                        self.ore = !self.ore;
                        self.opponent = Some(league::round(data, tour, tour.wins, self.ore)?);
                    }
                    Left | Right if self.venue == Venue::Grandstand => self.page = Page::Bracket,
                    Left | Right if !self.trade.is_empty() => {
                        self.offer = 0;
                        self.page = Page::Swap;
                    }
                    Select => {
                        self.offer = 0;
                        self.page = Page::Scout;
                    }
                    A if self.venue == Venue::Grandstand => action = self.choose(4),
                    A if self.team[self.cursor].hp == 0 => {
                        return Ok(self.message("PICK A FIT LEAD"));
                    }
                    A => {
                        self.team.swap(0, self.cursor);
                        if let Some(tour) = state.northstar.frontier.tour.as_mut() {
                            tour.team.swap(0, self.cursor);
                        }
                        self.cursor = 0;
                        action = Action::Confirm;
                    }
                    Start if self.venue == Venue::Grandstand && self.order.len() != 4 => {
                        return Ok(self.message("PICK FOUR IN ORDER"));
                    }
                    Start => action = Action::Launch,
                    _ => action = Action::None,
                }
            }
            Page::Scout => match button {
                B | Select | A => self.page = Page::Lineup,
                _ => {
                    let n = self.opponent.as_ref().context("match preview")?.team.len();
                    self.offer = match button {
                        Left | Up => (self.offer + n - 1) % n,
                        _ => (self.offer + 1) % n,
                    };
                }
            },
            Page::Swap => match button {
                Left => self.offer = (self.offer + self.trade.len() - 1) % self.trade.len(),
                Right => self.offer = (self.offer + 1) % self.trade.len(),
                Up => self.step(-1, self.team.len()),
                Down => self.step(1, self.team.len()),
                B => self.page = Page::Lineup,
                A => {
                    let offer = &self.trade[self.offer];
                    if self.team.iter().any(|m| m.species.id == offer.species.id) {
                        return Ok(self.message("ALREADY ON YOUR TEAM"));
                    }
                    let tour = state
                        .northstar
                        .frontier
                        .tour
                        .as_mut()
                        .context("rental registration")?;
                    tour.team[self.cursor] = league::register(offer);
                    tour.swapped = true;
                    self.load(data, &state.northstar.frontier)?;
                    self.notice = Some("RENTAL SWAPPED");
                    action = Action::Confirm;
                }
                _ => action = Action::None,
            },
            Page::Shop => match button {
                Up | Left => self.step(-1, PRIZES.len()),
                Right | Down => self.step(1, PRIZES.len()),
                B => self.page = Page::Map,
                Start => self.page = Page::Case,
                A => {
                    let prize = &PRIZES[self.cursor];
                    if desk.medals() < prize.medals {
                        return Ok(self.message("EARN MORE MEDALS"));
                    }
                    if desk.points < prize.price {
                        return Ok(self.message("NOT ENOUGH BP"));
                    }
                    self.page = Page::Confirm;
                }
                _ => action = Action::None,
            },
            Page::Confirm => match button {
                B => self.page = Page::Shop,
                A => {
                    self.page = Page::Shop;
                    let prize = &PRIZES[self.cursor];
                    let Some(item) = data.items.get(prize.id) else {
                        return Ok(self.message("ITEM UNAVAILABLE"));
                    };
                    if desk.medals() < prize.medals || desk.points < prize.price {
                        return Ok(self.message("CHECK MEDALS AND BP"));
                    }
                    let mut bag = state.bag.clone();
                    if !bag.add_item(item, 1).unwrap_or(false) {
                        return Ok(self.message("PACK FULL. BP KEPT."));
                    }
                    state.bag = bag;
                    state.northstar.frontier.points -= prize.price;
                    self.notice = Some("PLACED IN PACK");
                    action = Action::Buy;
                }
                _ => action = Action::None,
            },
            Page::Result => match button {
                A if desk.tour.is_some() => self.load(data, desk)?,
                A | B => self.page = Page::Map,
                Start => self.page = Page::Case,
                _ => action = Action::None,
            },
        }
        Ok(action)
    }
}
