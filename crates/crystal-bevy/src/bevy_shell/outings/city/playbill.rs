//! One playbill can travel with the trainer. The planner shows the same
//! address and prize the host offers, without accepting the job.
use crystal_core::input::GameButton;
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY};
use super::super::{Action, Visit, notice};
use super::districts::PLACES;

fn destination(state: &GameState, town: usize) -> usize {
    if let Some((_, to)) = state.northstar.mail_route {
        return usize::from(to);
    }
    // The first delivery links neighbors. Later tours travel further.
    let step = 1 + (usize::from(state.northstar.deliveries) / 3).min(4);
    if town + step < PLACES.len() {
        town + step
    } else {
        town - step
    }
}

fn payment(state: &GameState) -> u32 {
    let next = state.northstar.deliveries.saturating_add(1);
    let prize = if next % 5 == 0 { 2000 } else { 500 };
    prize.min(999999u32.saturating_sub(state.money))
}

fn mail(state: &mut GameState, town: usize) -> Action {
    let to = destination(state, town);
    let d = &PLACES[to];
    let paid = payment(state);
    let book = &mut state.northstar;
    if book.mail_route.is_none() {
        book.mail_route = Some((town as u8, to as u8));
        return notice(format!("PLAYBILL FOR {}", d.host), d.name);
    }
    if to != town {
        return notice(format!("SEE {} IN", d.host), d.name);
    }
    book.mail_route = None;
    book.deliveries = book.deliveries.saturating_add(1);
    state.money += paid;
    notice(
        "PLAYBILL DELIVERED",
        format!("{} THANKS YOU  +¥{paid}", d.host),
    )
}

pub(super) struct VisitHost {
    row: usize,
    returning: bool,
}

impl VisitHost {
    pub(super) fn new(state: &GameState, town: usize) -> Self {
        Self {
            row: usize::from(state.northstar.local_stories[town] % 2),
            returning: false,
        }
    }

    pub(super) fn cancel_return(&mut self) -> bool {
        std::mem::take(&mut self.returning)
    }

    pub(super) fn input(&mut self, state: &mut GameState, town: usize, b: GameButton) -> Action {
        use GameButton::*;
        if self.returning {
            if b == A {
                self.returning = false;
                state.northstar.mail_route = None;
                return notice("BILL RETURNED", "NO PENALTY");
            }
            return Action::Stay;
        }
        match b {
            A => {
                let count = &mut state.northstar.local_stories[town];
                *count = count.saturating_add(1);
                self.row = 1 - self.row;
            }
            Start => return mail(state, town),
            Select => {
                self.returning = state
                    .northstar
                    .mail_route
                    .is_some_and(|(_, to)| usize::from(to) != town);
            }
            _ => {}
        }
        Action::Stay
    }

    pub(super) fn draw(&self, c: &mut Canvas, v: &Visit, state: &GameState, town: usize) {
        let d = &PLACES[town];
        let to = destination(state, town);
        let paid = payment(state);
        let active = state.northstar.mail_route.is_some();
        let card = if self.returning {
            RED
        } else if active {
            GOLD
        } else {
            SKY
        };
        // A small stationer's card below the conversation. The postmark
        // changes when a bill is in hand and at the receiving booth.
        c.frame(3, 49, 154, 47, MINT, NIGHT);
        if let Some(image) = v.art.portrait(d.partner, false, v.time() / 21) {
            c.portrait(image, 23, 91, 38);
        } else {
            c.walker(v.art.get(d.partner, false), 23, 90, 2, 3, v.time() / 14);
        }
        c.text(44, 55, &format!("{} + {}", d.host, d.partner), GOLD);
        c.text(44, 69, d.story[self.row * 2], PAPER);
        c.text(44, 80, d.story[self.row * 2 + 1], PAPER);
        c.frame(3, 97, 154, 32, card, NAVY);
        for x in (5..156).step_by(6) {
            c.rect(x, 98, 3, 1, card);
            c.rect(x, 127, 3, 1, card);
        }
        if self.returning {
            c.center(104, "RETURN THIS PLAYBILL?", RED);
            c.center(115, PLACES[to].name, PAPER);
            c.footer("A RETURN    B KEEP");
            return;
        }
        let title = if to == town {
            "DELIVER HERE".into()
        } else {
            format!("TO {}", PLACES[to].name)
        };
        let action = if !active {
            "TAKE"
        } else if to == town {
            "DELIVER"
        } else {
            "ROUTE"
        };
        c.center(104, &title, PAPER);
        c.center(115, &format!("START {action}   ¥{paid}"), card);
        c.footer(if active && to != town {
            "A TALK  SEL RETURN  B OUT"
        } else {
            "A TALK    B BACK"
        });
    }
}

pub(super) fn schedule(c: &mut Canvas, state: &GameState, town: usize) {
    let book = &state.northstar;
    let from = book
        .mail_route
        .map_or(town, |(sender, _)| usize::from(sender));
    let to = destination(state, town);
    let status = if book.mail_route.is_none() {
        "SAY HI TO PICK UP"
    } else if to == town {
        "DELIVER AT SAY HI"
    } else {
        "PLAYBILL IN HAND"
    };
    c.center(38, status, GOLD);
    c.center(49, &format!("FROM {}", PLACES[from].name), PAPER);
    c.center(60, &format!("TO {}", PLACES[to].name), MINT);
    c.center(
        71,
        &format!("FIND {} + {}", PLACES[to].host, PLACES[to].partner),
        SKY,
    );
    c.center(
        85,
        &format!("PAY ¥{}  SENT {}", payment(state), book.deliveries),
        GOLD,
    );
    c.center(98, "EVERY FIFTH PAYS ¥2000", PAPER);
}
