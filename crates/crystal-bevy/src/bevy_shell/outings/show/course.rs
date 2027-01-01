//! A step-driven figure eight. The partner follows the last track, cuts
//! corners when excited and pauses when anxious. No real-time deadline.
use crystal_core::input::GameButton;

pub(super) type Point = (i32, i32);
const TRACK: [Point; 13] = [
    (0, 0),
    (-2, -2),
    (-4, -2),
    (-4, 1),
    (-2, 2),
    (0, 0),
    (2, -2),
    (4, -2),
    (4, 1),
    (2, 2),
    (0, 0),
    (0, -2),
    (0, 2),
];

#[derive(Default)]
pub(super) struct Course {
    pub trainer: Point,
    pub partner: Point,
    pub index: usize,
    pub steps: usize,
    pub strikes: u8,
    pub mood: i32,
    pub side: i32,
    pub message: &'static str,
    pub facing: u8,
    rank: usize,
    pace: usize,
    mirror: i32,
}

impl Course {
    pub fn start(rank: usize, seed: usize, nature: usize) -> Self {
        Self {
            trainer: (0, 2),
            partner: (1, 2),
            side: 1,
            rank,
            pace: nature + seed % 3,
            mirror: if seed % 2 == 1 && rank > 0 { -1 } else { 1 },
            ..Self::default()
        }
    }
    pub fn target(&self) -> Point {
        let (x, y) = TRACK[self.index];
        (x * self.mirror, y)
    }
    pub fn instruction(&self) -> &'static str {
        if self.trainer != self.target() {
            return if self.mood == 0 {
                "Walk to the gold mark"
            } else if self.mood > 0 {
                "Rushing! A to steady"
            } else {
                "Hesitant! A encourage"
            };
        }
        if self.mood != 0 {
            return "A settle your partner";
        }
        match self.index {
            5 => "Select to switch sides",
            10 => "A recall to your side",
            11 => "A stop at judging line",
            12 => "A pose together",
            2 | 7 if self.rank >= 2 => "Select to switch sides",
            _ => "A greet the judge",
        }
    }
    pub fn score(&self) -> u8 {
        30u8.saturating_sub(self.strikes.min(30))
    }
    fn settle(&mut self) {
        self.partner = (self.trainer.0 + self.side, self.trainer.1);
        self.mood = 0;
    }
    pub fn input(&mut self, key: GameButton) -> bool {
        use GameButton::{A, Down, Left, Right, Select, Up};
        let (x, y) = self.trainer;
        self.message = "";
        if matches!(key, A | Select) {
            if key == A && self.mood != 0 {
                self.settle();
                self.message = "Back in step";
                return false;
            }
            let switch = self.index == 5 || (matches!(self.index, 2 | 7) && self.rank >= 2);
            if self.trainer == self.target() && (key == Select) == switch {
                if switch {
                    self.side *= -1;
                }
                self.settle();
                self.message = match self.index {
                    5 => "Clean crossing",
                    10 => "Perfect recall",
                    11 => "Steady now",
                    _ => "Good teamwork",
                };
                if self.index == 12 {
                    return true;
                }
                self.index += 1;
            } else if self.trainer == self.target() {
                self.strikes = self.strikes.saturating_add(1);
                self.message = "Watch the judge";
            } else {
                self.settle();
                self.message = "At your side";
            }
            return false;
        }
        let (dx, dy, facing) = match key {
            Left => (-1, 0, 2),
            Right => (1, 0, 3),
            Up => (0, -1, 1),
            Down => (0, 1, 0),
            _ => return false,
        };
        let next = (x + dx, y + dy);
        if next.0.abs() > 4 || next.1.abs() > 2 {
            return false;
        }
        if next.0.abs() == 2 && next.1 == 0 {
            self.strikes = self.strikes.saturating_add(1);
            self.message = "Circle the cone";
            return false;
        }
        if self.mood != 0 {
            self.strikes = self.strikes.saturating_add(2);
            self.message = "Lost rhythm -2";
            self.mood = 0;
        }
        self.facing = facing;
        self.steps += 1;
        self.partner = self.trainer;
        self.trainer = next;
        if (self.steps + self.pace) % (8 - self.rank) == 0 {
            self.mood = if (self.steps / (8 - self.rank) + self.pace) % 2 == 0 {
                1
            } else {
                -1
            };
            if self.mood > 0 {
                self.partner = ((next.0 + dx).clamp(-5, 5), (next.1 + dy).clamp(-3, 3));
            }
        }
        if self.trainer == self.target() && self.mood == 0 && !switch_point(self.index) {
            self.index += 1;
        }
        false
    }
}

fn switch_point(index: usize) -> bool {
    matches!(index, 2 | 5 | 7 | 10..=12)
}
