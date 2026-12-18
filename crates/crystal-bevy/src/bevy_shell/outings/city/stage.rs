//! Each district teaches one figure per day. The guide walks through the
//! response one step at a time, while a full take is always from memory.
use crystal_core::input::GameButton;
use crystal_core::northstar::day;
use crystal_core::northstar::weather::Sky;
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, wave};
use super::super::{Action, Visit, notice, scenery};
use super::districts::PLACES;

fn all_day(state: &GameState, town: usize) -> bool {
    matches!(state.time.day_of_week, 0 | 6) || (day(&state.time) as usize + town) % 4 == 0
}

pub(super) fn live(state: &GameState, town: usize) -> bool {
    let hour = state.time.registers.hours;
    hour < 5 || (17..22).contains(&hour) || all_day(state, town)
}

pub(super) fn stamped(state: &GameState, town: usize) -> bool {
    state.northstar.festival_stamps & (1 << town) != 0
}

pub(super) fn hours(state: &GameState, town: usize) -> &'static str {
    if all_day(state, town) {
        "ALL DAY FESTIVAL"
    } else {
        "LIVE 00-05 AND 17-22"
    }
}

fn paid_today(state: &GameState, town: usize) -> bool {
    state.northstar.last_stage[town] == day(&state.time)
}

fn prize(state: &GameState, town: usize) -> u32 {
    let award = if stamped(state, town) {
        200
    } else if state.northstar.festival_stamps.count_ones() == 18 {
        10000
    } else {
        1000
    };
    award.min(999999u32.saturating_sub(state.money))
}

pub(super) fn offer(state: &GameState, town: usize) -> String {
    if !live(state, town) {
        return if state.time.registers.hours >= 22 {
            "REHEARSAL  LIVE AT 00:00".into()
        } else {
            "REHEARSAL  LIVE AT 17:00".into()
        };
    }
    if paid_today(state, town) {
        return "LIVE   PAID TODAY".into();
    }
    let badge = if stamped(state, town) {
        "ENCORE"
    } else {
        "NEW STAMP"
    };
    format!("LIVE  {badge}  ¥{}", prize(state, town))
}

fn award(state: &mut GameState, town: usize) -> Action {
    if paid_today(state, town) {
        return notice("ENCORE!", "ALREADY PAID TODAY");
    }
    let fresh = !stamped(state, town);
    let paid = prize(state, town);
    state.money += paid;
    let log = &mut state.northstar;
    log.last_stage[town] = day(&state.time);
    log.festival_stamps |= 1 << town;
    let count = log.festival_stamps.count_ones();
    let title = match (fresh, count) {
        (false, _) => "ENCORE!",
        (true, 4) => "CABIN FLAG EARNED!",
        (true, 19) => "ALL 19 FESTIVAL STAMPS!",
        _ => "NEW FESTIVAL STAMP",
    };
    notice(title, format!("{count}/19 SHOWS  +¥{paid}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Watch,
    Guide,
    Perform,
    Done,
}

pub(super) struct Show {
    notes: Vec<u8>,
    current: usize,
    attempts: u8,
    rule: usize,
    phase: Phase,
    live: bool,
    preview: u32,
    miss: Option<usize>,
}

const RULES: [&str; 4] = [
    "COPY LEFT TO RIGHT",
    "PLAY BACKWARDS",
    "SWAP LEFT AND RIGHT",
    "PLAY OPPOSITE DIRECTIONS",
];
const NOTES: [&str; 4] = ["UP", "RIGHT", "DOWN", "LEFT"];

impl Show {
    pub(super) fn new(i: usize, state: &GameState, clock: u32) -> Self {
        // Rehearsing before the evening show teaches that evening's routine.
        let mut seed = 31 * i + 7 * day(&state.time) as usize + 11;
        let notes = (0..(4 + i / 5))
            .map(|_| {
                seed = (seed * 483 + 37) % 997;
                (seed % 4) as u8
            })
            .collect();
        Self {
            notes,
            rule: i % 4,
            live: live(state, i),
            current: 0,
            attempts: 2,
            phase: Phase::Watch,
            preview: clock,
            miss: None,
        }
    }

    pub(super) fn done(&self) -> bool {
        self.phase == Phase::Done
    }

    fn source(&self, i: usize) -> usize {
        if self.rule == 1 {
            self.notes.len() - i - 1
        } else {
            i
        }
    }

    fn wanted(&self, i: usize) -> u8 {
        let n = self.notes[self.source(i)];
        match self.rule {
            2 => (4 - n) % 4,
            3 => (n + 2) % 4,
            _ => n,
        }
    }

    fn replay(&mut self, clock: u32) {
        self.phase = Phase::Watch;
        self.current = 0;
        self.preview = clock;
        self.miss = None;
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
            self.replay(v.clock);
            return Action::Stay;
        }
        if self.phase == Phase::Watch {
            self.phase = match b {
                A => Phase::Perform,
                Start => Phase::Guide,
                _ => return Action::Stay,
            };
            self.miss = None;
            return Action::Stay;
        }
        let key = match b {
            Up => 0,
            Right => 1,
            Down => 2,
            Left => 3,
            _ => return Action::Stay,
        };
        let wanted = self.wanted(self.current);
        if wanted != key {
            if self.phase == Phase::Guide {
                self.miss = Some(self.current);
            } else {
                self.attempts -= 1;
                let step = self.current;
                if self.attempts == 0 {
                    self.phase = Phase::Done;
                    return notice("MISSED THE CUE", correction(step, wanted));
                }
                self.replay(v.clock);
                self.miss = Some(step);
            }
            return Action::Cue("SFX_QUIT_SLOTS");
        }
        self.miss = None;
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
        if self.phase == Phase::Guide {
            self.replay(v.clock);
            return notice("GUIDE COMPLETE", "TRY IT FROM MEMORY!");
        }
        self.phase = Phase::Done;
        if self.live {
            award(state, town)
        } else {
            notice("REHEARSAL COMPLETE", hours(state, town))
        }
    }

    fn dancer(&self, v: &Visit) -> u8 {
        match self.phase {
            Phase::Watch => {
                let elapsed = if v.reduced || v.text {
                    0
                } else {
                    v.clock.wrapping_sub(self.preview)
                };
                self.notes[(elapsed as usize / 48) % self.notes.len()]
            }
            Phase::Guide => self.wanted(self.current),
            _ if self.current > 0 => self.wanted(self.current - 1),
            _ => 2,
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, v: &Visit, town: usize, sky: Sky) {
        let t = v.time();
        let place = &PLACES[town];
        scenery::shore(c, sky, t);
        let status = match self.phase {
            Phase::Guide => "GUIDE",
            _ if self.live => "LIVE",
            _ => "PRACTICE",
        };
        c.header(place.festival, status);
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
        let note = self.dancer(v);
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
        c.frame(43, 15, 74, 12, SEA, NIGHT);
        c.center(18, place.partner, PAPER);
        c.center(79, RULES[self.rule], MINT);
        self.score(c, v);
    }

    fn score(&self, c: &mut Canvas, v: &Visit) {
        let n = self.notes.len();
        let watching = self.phase == Phase::Watch;
        let guide = self.phase == Phase::Guide;
        let mut visible = Vec::with_capacity(n);
        for (i, &original) in self.notes.iter().enumerate() {
            let x = 80 - (n as i32 - 1) * 10 + i as i32 * 20;
            let active = if watching {
                !v.reduced && !v.text && (v.clock.wrapping_sub(self.preview) as usize / 48) % n == i
            } else {
                i == self.current
            };
            let missed = self.miss.is_some_and(|step| {
                if watching {
                    self.source(step) == i
                } else {
                    step == i
                }
            });
            let border = if missed {
                RED
            } else if active {
                GOLD
            } else {
                SEA
            };
            c.frame(x - 9, 91, 18, 18, border, if active { NAVY } else { NIGHT });
            if watching || i < self.current || (guide && active) {
                let arrow = if watching { original } else { self.wanted(i) };
                let ink = if active {
                    GOLD
                } else if watching {
                    PAPER
                } else {
                    MINT
                };
                draw_arrow(c, x, arrow, ink);
                visible.push(NOTES[arrow as usize]);
            } else if !c.0.pixels.is_empty() {
                c.middle(x, 96, "?", SKY);
            }
        }
        if !visible.is_empty() {
            c.0.labels.push(visible.join(" "));
        }
        if let Some(step) = self.miss {
            let tip = correction(step, self.wanted(step));
            if guide {
                c.center(116, &tip, RED);
            } else {
                c.center(116, &format!("{tip}  1 TRY"), RED);
            }
        } else if guide {
            let source = NOTES[self.notes[self.source(self.current)] as usize];
            let answer = NOTES[self.wanted(self.current) as usize];
            c.center(116, &format!("{source} → {answer}  NO PRIZE"), GOLD);
        } else {
            let step = if watching {
                "WATCH".into()
            } else {
                format!("NOTE {}/{}", self.current + 1, n)
            };
            c.center(116, &format!("{step}   TRIES {}", self.attempts), GOLD);
        }
        c.footer(if watching {
            "A PLAY  START GUIDE  B"
        } else {
            "D PAD    SEL WATCH   B"
        });
    }
}

fn correction(step: usize, wanted: u8) -> String {
    format!("STEP {} NEEDS {}", step + 1, NOTES[wanted as usize])
}

fn draw_arrow(c: &mut Canvas, x: i32, arrow: u8, ink: [u8; 3]) {
    let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][arrow as usize];
    for side in -1..=1 {
        c.line(
            x + side * dy - dx * 5,
            100 + side * dx - dy * 5,
            x + side * dy + dx * 4,
            100 + side * dx + dy * 4,
            ink,
        );
    }
    for side in [-1, 1] {
        for head in 4..=6 {
            c.line(
                x + head * dx,
                100 + head * dy,
                x + side * head * dy,
                100 + side * head * dx,
                ink,
            );
        }
    }
}
