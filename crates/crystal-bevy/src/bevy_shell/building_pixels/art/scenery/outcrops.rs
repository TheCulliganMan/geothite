//! The iron-bearing rock and mine headframe of the Range.

use super::super::{
    BERRY, BRASS, CLAY, GOLD, ICE, LIGHT, LINE, LIT, PORCH, Ramp, SLATE, SNOW, Sprite,
};

impl Sprite {
    fn strata(&mut self, y: i32, left: i32, right: i32, height: i32, rock: Ramp) {
        for row in 0..height {
            let edge = i32::from(row < 2 || row + 2 >= height);
            let mut x = left + edge;
            while x < right - edge {
                let span = (6 + (y + x * 3).rem_euclid(11)).min(right - edge - x);
                let shift = i32::from((y + x) % 3 == 0 && row > height / 2);
                let tone = match row {
                    0 => 0,
                    1 => 4,
                    2 => 3,
                    _ if row + 1 == height => 0,
                    _ if row + 3 >= height || x > right - 9 => 1,
                    _ if x < left + 12 => 3,
                    _ => 2,
                };
                self.rect(x, y + row, span, 1, rock[tone]);
                if row > 2 && row < height - 2 {
                    self.dot(x + shift, y + row, rock[1]);
                    if row == 3 {
                        self.rect(x + 2, y + row, span / 2, 1, rock[3]);
                    }
                }
                x += span;
            }
        }
    }

    pub(super) fn hoist(&mut self) {
        let ore = [0x302638, 0x633341, 0x984336, 0xdb7142, 0xfca160];
        for (y, x, right) in [(45, 48, 64), (53, 4, 64), (61, 0, 64), (69, 0, 63), (77, 0, 64), (85, 0, 64)] {
            self.strata(y, x, right, 9, ore);
        }
        for x in [10, 44] {
            self.courses(x, 69, 12, &[LINE, SNOW, ICE, SLATE[2], SLATE[1], LINE]);
        }
        self.brace((15, 69), (24, 14), CLAY);
        self.brace((50, 69), (38, 14), CLAY);
        self.brace((15, 66), (42, 38), SLATE);
        self.brace((20, 38), (49, 66), SLATE);
        self.brace((20, 38), (42, 38), CLAY);
        self.brace((22, 22), (42, 38), SLATE);
        self.brace((39, 22), (20, 38), SLATE);
        for x in [26, 36] {
            self.rect(x, 12, 1, 49, LINE);
            self.rect(x + 1, 13, 1, 48, BRASS);
        }
        self.girder((30, 4), (0, 37), LINE);
        self.girder((30, 6), (0, 39), LINE);
        self.rect(14, 19, 34, 6, LINE);
        self.courses(15, 20, 32, &[SNOW, ICE, CLAY[2], CLAY[1]]);
        for x in 20..=42i32 {
            for y in 2..=22i32 {
                let r = (x - 31).pow(2) + (y - 12).pow(2);
                let ink = match r {
                    0..=4 => GOLD,
                    5..=12 | 45..=58 | 87..=110 => LINE,
                    59..=86 => CLAY[3],
                    13..=44 if x == 31 || y == 12 || (x - 31).abs() == (y - 12).abs() => LINE,
                    _ => continue,
                };
                self.dot(x, y, ink);
            }
        }
        self.lantern(42, 16);
        self.depth = PORCH;
        self.courses(23, 53, 18, &[LINE, CLAY[3], CLAY[1], LINE]);
        self.rect(25, 57, 14, 8, LINE);
        for x in (26..39).step_by(3) {
            self.rect(x, 57, 2, 7, SLATE[2]);
            self.dot(x, 57, ICE);
        }
        self.rect(4, 80, 56, 3, LINE);
        for x in (4..60).step_by(7) {
            self.rect(x, 78, 3, 7, LINE);
            self.rect(x, 79, 2, 5, BRASS);
        }
        self.courses(4, 80, 56, &[ICE, SLATE[1]]);
        self.rect(40, 72, 3, 8, LINE);
        self.rect(40, 74, 2, 3, BERRY[3] | LIT);
        self.dot(40, 74, LIGHT | LIT);
        self.drift(0, 88, 26);
        self.drift(44, 86, 18);
    }
}
