//! A resident performs a short figure. The house rule changes between
//! districts. Rehearsals teach the entire figure without consuming a prize.
use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, wave};
use super::super::{Action, Visit, notice, scenery};
use super::districts::PLACES;
use crystal_core::input::GameButton;
use crystal_core::northstar::{day, weather::Sky};
use crystal_core::state::GameState;

pub(super) struct Show {
    notes: Vec<u8>,
    current: usize,
    attempts: u8,
    rule: usize,
    ready: bool,
    live: bool,
    over: bool,
    preview: u32,
}

const RULES: [&str; 4] = [
    "COPY LEFT TO RIGHT",
    "PLAY BACKWARDS",
    "SWAP LEFT AND RIGHT",
    "PLAY OPPOSITE DIRECTIONS",
];
const NOTES: [&str; 4] = ["UP", "RIGHT", "DOWN", "LEFT"];

impl Show {
    pub(super) fn new(i: usize, live: bool, hour: u8, clock: u32) -> Self {
        let mut seed = 31 * i + 7 * hour as usize + 11;
        let notes = (0..(4 + i / 5))
            .map(|_| {
                seed = (seed * 483 + 37) % 997;
                (seed % 4) as u8
            })
            .collect();
        Self {
            notes,
            rule: i % 4,
            live,
            current: 0,
            attempts: 2,
            ready: false,
            over: false,
            preview: clock,
        }
    }

    pub(super) fn done(&self) -> bool {
        self.over
    }

    fn wanted(&self, i: usize) -> u8 {
        let n = self.notes[i];
        match self.rule {
            1 => self.notes[self.notes.len() - i - 1],
            2 => (4 - n) % 4,
            3 => (n + 2) % 4,
            _ => n,
        }
    }

    pub(super) fn input(
        &mut self,
        state: &mut GameState,
        town: usize,
        v: &Visit,
        b: GameButton,
    ) -> Action {
        use GameButton::*;
        if b == Select {
            self.ready = false;
            self.current = 0;
            self.preview = v.clock;
            return Action::Stay;
        }
        if !self.ready {
            if b == A {
                self.ready = true;
            }
            return Action::Stay;
        }
        let key = match b {
            Up => 0,
            Right => 1,
            Down => 2,
            Left => 3,
            _ => return Action::Stay,
        };
        if self.wanted(self.current) != key {
            self.attempts -= 1;
            if self.attempts == 0 {
                self.over = true;
                return notice("MISSED THE CUE", "TRY A NEW TAKE");
            }
            self.current = 0;
            self.ready = false;
            self.preview = v.clock;
            return Action::Cue("SFX_QUIT_SLOTS");
        }
        self.current += 1;
        if self.current < self.notes.len() {
            return Action::Cue(
                [
                    "SFX_SWITCH_POCKETS",
                    "SFX_HIT_END_OF_EXP_BAR",
                    "SFX_POKEBALLS_PLACED_ON_TABLE",
                    "SFX_JUMP_OVER_LEDGE",
                ][key as usize],
            );
        }
        self.over = true;
        if !self.live {
            return notice("REHEARSAL COMPLETE", "SHOW OPEN 17-22 DAILY");
        }
        let log = &mut state.northstar;
        let today = day(&state.time);
        if log.last_stage[town] == today {
            return notice("ENCORE!", "ALREADY PAID TODAY");
        }
        log.last_stage[town] = today;
        let fresh = log.festival_stamps & (1 << town) == 0;
        log.festival_stamps |= 1 << town;
        let new_count = log.festival_stamps.count_ones();
        let award = if fresh && new_count == 19 {
            10000
        } else if fresh {
            1000
        } else {
            200
        };
        let paid = award.min(999999u32.saturating_sub(state.money));
        state.money += paid;
        notice(
            if fresh {
                "NEW FESTIVAL STAMP"
            } else {
                "ENCORE!"
            },
            format!("{new_count}/19 SHOWS  +¥{paid}"),
        )
    }

    pub(super) fn draw(&self, c: &mut Canvas, v: &Visit, town: usize, sky: Sky) {
        let t = v.time();
        let place = &PLACES[town];
        scenery::shore(c, sky, t);
        c.header(place.festival, if self.live { "LIVE" } else { "PRACTICE" });
        for i in 0..6 {
            c.rect(0, 14 + i * 9, 10 + (5 - i) * 4, 10, [125, 37, 67]);
            c.rect(130 + i * 4, 14 + i * 9, 31 - i * 4, 10, [125, 37, 67]);
            c.rect(0, 15 + i * 9, 6 + (5 - i) * 4, 3, RED);
            c.rect(134 + i * 4, 15 + i * 9, 27 - i * 4, 3, RED);
        }
        c.rect(0, 68, 160, 62, NIGHT);
        for i in 0..10 {
            c.rect(i * 16, 68, 15, 6, [132, 79, 70]);
            c.rect(i * 16, 68, 15, 1, GOLD);
            c.star(
                i * 16 + 8,
                72,
                1,
                if (t / 13 + i) % 2 == 0 { MINT } else { GOLD },
            );
        }
        let dancer = if self.ready {
            self.current * 4 / self.notes.len()
        } else {
            (v.clock.wrapping_sub(self.preview) as usize / 48) % self.notes.len()
        };
        let note = self.notes[dancer.min(self.notes.len() - 1)];
        c.oval(80, 65, 20, 3, NAVY);
        c.walker(
            v.art.get(place.partner, false),
            80,
            67 - wave(t, 13, 6),
            2,
            [1, 3, 0, 2][note as usize],
            t / 7,
        );
        c.star(55, 42 - wave(t, 20, 8), 3, GOLD);
        c.star(105, 38 + wave(t, 20, 8), 3, PAPER);
        c.center(79, RULES[self.rule], MINT);
        let n = self.notes.len();
        for (i, &arrow) in self.notes.iter().enumerate() {
            let x = 80 - (n as i32 - 1) * 10 + i as i32 * 20;
            let shown = !self.ready || i < self.current;
            let active = if self.ready {
                i == self.current
            } else {
                i == dancer
            };
            c.frame(
                x - 9,
                91,
                18,
                18,
                if active { GOLD } else { SEA },
                if active { NAVY } else { NIGHT },
            );
            if shown {
                let a = if self.ready { self.wanted(i) } else { arrow };
                let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][a as usize];
                let ink = if self.ready {
                    MINT
                } else if active {
                    GOLD
                } else {
                    PAPER
                };
                c.line(x - dx * 5, 100 - dy * 5, x + dx * 5, 100 + dy * 5, ink);
                for side in [-1, 1] {
                    c.line(
                        x + 5 * dx,
                        100 + 5 * dy,
                        x + side * dy,
                        100 + side * dx,
                        ink,
                    );
                }
            } else {
                c.middle(x, 96, "?", SKY);
            }
        }
        if !self.ready {
            c.0.labels.push(
                self.notes
                    .iter()
                    .map(|n| NOTES[*n as usize])
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        c.center(
            116,
            &format!("NOTE {}/{}   TRIES {}", self.current + 1, n, self.attempts),
            GOLD,
        );
        c.footer(if self.ready {
            "D PAD    SEL WATCH   B"
        } else {
            "A TAKE THE STAGE   B BACK"
        });
    }
}
