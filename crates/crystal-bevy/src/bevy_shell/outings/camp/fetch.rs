//! Outbound throws start at the mitt. A return starts where the partner
//! caught the ball, with one aim and one catch decision per rally.
use std::cmp::Ordering;

use crystal_core::input::GameButton;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::{day, partner_id};
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NIGHT, PAPER, RED, SKY};
use super::super::{Action, Visit, scenery};
use super::{habits, member, partner};

#[derive(Clone, Copy)]
enum Phase {
    Ready,
    Flying,
    Paused,
    Dropped,
    Won { gain: u8 },
}

pub(super) struct Fetch {
    phase: Phase,
    lane: i32,
    origin: i32,
    target: i32,
    catches: u8,
    elapsed: u32,
}

impl Default for Fetch {
    fn default() -> Self {
        Self {
            phase: Phase::Ready,
            lane: 2,
            origin: 2,
            target: 2,
            catches: 0,
            elapsed: 0,
        }
    }
}

impl Fetch {
    fn duration(&self) -> u32 {
        145 - u32::from(self.catches) * 10
    }

    pub(super) fn input(&mut self, state: &mut GameState, v: &Visit, b: GameButton) -> Action {
        use GameButton::*;
        match (self.phase, b) {
            (Phase::Paused, A | Start) => self.phase = Phase::Flying,
            (Phase::Paused, _) => {}
            (Phase::Ready | Phase::Dropped | Phase::Won { .. }, A) => {
                let Some(mon) = member(state, v.partner) else {
                    return Action::Back;
                };
                self.catches = 0;
                self.origin = self.lane;
                self.target = (habits::temperament(mon) as i32 + (v.clock % 5) as i32) % 5;
                self.elapsed = 0;
                self.phase = Phase::Flying;
                return Action::Cue("SFX_THROW_BALL");
            }
            (Phase::Flying, Start) => self.phase = Phase::Paused,
            (Phase::Flying, A) if v.text || v.reduced => return self.land(state, v),
            (Phase::Flying | Phase::Ready, Left) => self.lane = (self.lane - 1).max(0),
            (Phase::Flying | Phase::Ready, Right) => self.lane = (self.lane + 1).min(4),
            _ => {}
        }
        Action::Stay
    }

    pub(super) fn tick(&mut self, state: &mut GameState, v: &Visit, ticks: usize) -> Action {
        if v.text || v.reduced || !matches!(self.phase, Phase::Flying) {
            return Action::Stay;
        }
        self.elapsed += ticks as u32;
        if self.elapsed < self.duration() {
            return Action::Stay;
        }
        self.elapsed -= self.duration();
        self.land(state, v)
    }

    fn land(&mut self, state: &mut GameState, v: &Visit) -> Action {
        if self.lane != self.target {
            self.phase = Phase::Dropped;
            return Action::Cue("SFX_QUIT_SLOTS");
        }
        let Some(mon) = state.storage.party.pokemon[v.partner].as_mut() else {
            return Action::Back;
        };
        self.catches += 1;
        if self.catches == 5 {
            let today = day(&state.time);
            let m = state.northstar.partners.entry(partner_id(mon)).or_default();
            let before = mon.happiness;
            m.games = m.games.saturating_add(1);
            if m.last_game != today {
                mon.happiness = mon.happiness.saturating_add(4);
                m.last_game = today;
            }
            self.phase = Phase::Won {
                gain: mon.happiness - before,
            };
            return Action::Cue("SFX_GET_COIN_FROM_SLOTS");
        }
        self.origin = self.lane;
        let step = 1 + (habits::temperament(mon) as i32 + i32::from(self.catches)) % 4;
        self.target = (self.origin + step) % 5;
        Action::Cue("SFX_BALL_POOF")
    }

    pub(super) fn draw(&self, c: &mut Canvas, mon: &Pokemon, v: &Visit) {
        let stepped = v.text || v.reduced;
        scenery::shore(c, v.sky, v.time());
        c.header("FETCH", &format!("CATCH {}/5", self.catches));
        let target = at(self.target);
        let flying = matches!(self.phase, Phase::Flying | Phase::Paused);
        let pct = if stepped {
            75
        } else {
            100 * self.elapsed as i32 / self.duration() as i32
        };
        let start = if self.catches == 0 {
            at(2)
        } else {
            at(self.origin)
        };
        let x = if flying {
            start + (target - start) * pct.min(42) / 42
        } else {
            target
        };
        let facing = if x < target {
            3
        } else if x > target {
            2
        } else {
            0
        };
        c.oval(x, 67, 16, 3, NIGHT);
        let step = if flying { pct / 7 } else { v.time() / 25 };
        c.walker(v.art.partner(mon), x, 66, 2, facing, step);
        for lane in 0..5 {
            let color = if lane == self.target && flying {
                GOLD
            } else {
                SKY
            };
            c.oval(at(lane), 110, 13, 5, NIGHT);
            c.oval(at(lane), 110, 11, 3, color);
            c.oval(at(lane), 110, 8, 2, NIGHT);
        }
        let mitt = at(self.lane);
        c.oval(mitt, 107, 10, 7, [133, 62, 44]);
        for dx in [-8, -3, 2, 7] {
            c.oval(mitt + dx, 104, 2, 5, [194, 103, 57]);
        }
        c.rect(mitt - 7, 109, 15, 2, GOLD);
        if flying {
            for dx in [-13, 13] {
                c.rect(target + dx, 97, 2, 14, GOLD);
            }
            // Draw the ball on top of the mitt and the actor at each handoff.
            let (bx, by) = if pct < 50 {
                arc(at(self.origin), 103, target, 59, pct * 2)
            } else {
                arc(target, 59, target, 103, (pct - 50) * 2)
            };
            ball(c, bx, by);
            if !stepped {
                c.meter(
                    20,
                    17,
                    120,
                    pct,
                    100,
                    if self.lane == self.target { MINT } else { GOLD },
                );
            }
        }
        let result = match self.phase {
            Phase::Ready => {
                ball(c, mitt, 96);
                "CATCH IN THE GOLD RING".to_owned()
            }
            Phase::Paused => "PAUSED".to_owned(),
            Phase::Dropped => {
                ball(c, target, 107);
                format!("LANDED IN LANE {}", self.target + 1)
            }
            Phase::Won { gain } => {
                partner::heart(c, x, 27, true);
                if gain == 0 {
                    "FIVE IN A ROW!".to_owned()
                } else {
                    format!("PERFECT!  BOND +{gain}")
                }
            }
            Phase::Flying => String::new(),
        };
        if !result.is_empty() {
            c.frame(9, 74, 142, 17, GOLD, NIGHT);
            c.center(79, &result, PAPER);
        }
        c.rect(0, 117, 160, 13, NIGHT);
        if flying {
            let hint = match self.lane.cmp(&self.target) {
                Ordering::Less => "RIGHT >",
                Ordering::Greater => "< LEFT",
                Ordering::Equal if stepped => "A CATCH",
                Ordering::Equal => "ON AIM",
            };
            c.center(
                120,
                &format!("MITT {}  {}  AIM {}", self.lane + 1, hint, self.target + 1),
                GOLD,
            );
        } else {
            c.center(
                120,
                &mon.nickname.chars().take(12).collect::<String>(),
                MINT,
            );
        }
        c.footer(match self.phase {
            Phase::Ready => "L/R MOVE  A THROW  B BACK",
            Phase::Paused => "A RESUME  B BACK",
            Phase::Dropped | Phase::Won { .. } => "A PLAY AGAIN  B BACK",
            Phase::Flying if stepped => "L/R MOVE  A CATCH  B BACK",
            Phase::Flying => "L/R MOVE START PAUSE B OUT",
        });
    }
}

fn at(lane: i32) -> i32 {
    24 + 28 * lane
}

fn arc(x: i32, y: i32, end_x: i32, end_y: i32, pct: i32) -> (i32, i32) {
    let height = pct * (100 - pct) / 60;
    (
        x + (end_x - x) * pct / 100,
        y + (end_y - y) * pct / 100 - height,
    )
}

fn ball(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x, y, 5, 5, NIGHT);
    c.oval(x, y, 4, 4, RED);
    c.rect(x - 3, y + 1, 7, 2, PAPER);
    c.rect(x - 4, y, 9, 1, NIGHT);
    c.oval(x, y, 1, 1, PAPER);
}
