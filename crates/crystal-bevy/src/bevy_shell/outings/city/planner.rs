//! A read-only festival passport. Browsing a district never loads its
//! actors or grants access to its counters.
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY};
use super::super::{Action, notice};
use super::districts::PLACES;
use super::{market, playbill, stage};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Shows,
    Market,
    Mail,
}

impl Tab {
    pub(super) fn cycle(self, back: bool) -> Self {
        match (self, back) {
            (Self::Shows, false) | (Self::Mail, true) => Self::Market,
            (Self::Market, false) | (Self::Shows, true) => Self::Mail,
            (Self::Mail, false) | (Self::Market, true) => Self::Shows,
        }
    }

    pub(super) fn jump(self, state: &GameState, town: &mut usize) -> Action {
        if let Self::Mail = self {
            let Some((_, to)) = state.northstar.mail_route else {
                return notice("NO PLAYBILL YET", "USE SAY HI IN TOWN");
            };
            *town = usize::from(to);
            return Action::Stay;
        }
        // Prefer a new stamp available right now. When all the remaining
        // shows are rehearsing, browse those to plan a later visit.
        let start = *town;
        let mut next = (1..=PLACES.len()).map(|delta| (start + delta) % PLACES.len());
        let found = match self {
            Self::Shows => {
                let mut missing = next.filter(|&i| !stage::stamped(state, i));
                missing
                    .clone()
                    .find(|&i| i != start && stage::live(state, i))
                    .or_else(|| missing.next())
            }
            Self::Market => next.find(|&i| !market::sold(state, i)),
            Self::Mail => None,
        };
        if found == Some(start) {
            if self == Self::Shows {
                return notice("LAST STAMP TO EARN", PLACES[start].festival);
            }
            return notice("LAST CART IN STOCK", PLACES[start].name);
        }
        if let Some(i) = found {
            *town = i;
            Action::Stay
        } else if self == Self::Shows {
            notice("ALL 19 STAMPS!", "LIVE ENCORES PAY DAILY")
        } else {
            notice("ALL CARTS SOLD OUT", "TRY AGAIN TOMORROW")
        }
    }

    pub(super) fn draw(self, c: &mut Canvas, state: &GameState, i: usize, local: bool) {
        for (tab, x, title) in [
            (Self::Shows, 28, "SHOWS"),
            (Self::Market, 80, "MARKET"),
            (Self::Mail, 132, "MAIL"),
        ] {
            if self == tab {
                c.frame(x - 25, 17, 50, 13, GOLD, GOLD);
                c.middle(x, 20, title, NIGHT);
                c.0.labels.push(format!("SELECTED {title}"));
            } else {
                c.middle(x, 20, title, SKY);
            }
            if tab == Self::Mail && state.northstar.mail_route.is_some() && self != tab {
                c.star(x + 18, 22, 3, GOLD);
                c.0.labels.push("PLAYBILL IN HAND".into());
            }
        }
        c.frame(3, 32, 154, 80, SEA, NAVY);
        let shortcut = match self {
            Self::Shows => {
                shows(c, state, i);
                "SEL MISSING"
            }
            Self::Market => {
                market::schedule(c, state, i);
                "SEL IN STOCK"
            }
            Self::Mail => {
                playbill::schedule(c, state, i);
                "SEL ROUTE"
            }
        };
        c.text(5, 118, shortcut, MINT);
        c.text(96, 118, if local { "A VISIT" } else { "AWAY" }, SKY);
        c.footer("L/R TOWN  U/D PAGE  B OUT");
    }
}

fn shows(c: &mut Canvas, state: &GameState, i: usize) {
    let count = state.northstar.festival_stamps.count_ones();
    let earned = stage::stamped(state, i);
    c.center(38, &format!("< {} >", PLACES[i].festival), GOLD);
    c.center(49, &stage::offer(state, i), PAPER);
    c.center(60, stage::hours(state, i), SKY);
    c.rect(10, 71, 140, 1, SEA);
    for town in 0..PLACES.len() {
        let x = 17 + town as i32 * 7;
        if stage::stamped(state, town) {
            c.star(x, 80, 3, GOLD);
        } else {
            c.frame(
                x - 2,
                78,
                5,
                5,
                if stage::live(state, town) { MINT } else { SEA },
                NIGHT,
            );
        }
        if town == i {
            c.rect(x - 3, 85, 7, 1, RED);
            c.rect(x - 1, 86, 3, 1, RED);
        }
    }
    let status = if earned { "STAMPED" } else { "MISSING" };
    c.center(90, &format!("{count}/19 STAMPS  {status}"), MINT);
    let goal = match count {
        0..=3 => "4 STAMPS FOR CABIN FLAG",
        4..=18 => "19TH STAMP PAYS ¥10000",
        _ => "ALL 19 STAMPS EARNED!",
    };
    c.center(101, goal, PAPER);
}
