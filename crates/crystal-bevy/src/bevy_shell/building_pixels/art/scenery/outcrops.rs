//! Mississippi limestone and the darker iron-bearing rock of the Range.

use super::super::{
    BERRY, BRASS, CLAY, GOLD, ICE, LIGHT, LINE, LIT, PINE, PORCH, Ramp, SLATE, SNOW, Sprite,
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

    pub(super) fn bluff(&mut self) {
        // Broken, slightly overhanging crown above a succession of widening
        // sandstone benches. Keep a deep vertical fissure down the east face.
        let stone = [0x493344, 0x875254, 0xc4805b, 0xeeb979, 0xffe4a1];
        for (y, west, east, height) in [
            (4, 20, 32, 7), (7, 32, 40, 6), (10, 19, 41, 11), (20, 22, 40, 9),
            (28, 21, 42, 13), (40, 19, 43, 10), (49, 15, 46, 9), (57, 9, 52, 11),
            (67, 6, 56, 10), (76, 2, 61, 12), (87, 0, 63, 14), (100, 0, 64, 15),
        ] {
            self.strata(y, west, east, height, stone);
            if self.snow {
                // Powder catches the limestone crown and each real shelf,
                // but the vertical fissure and warm sandstone face survive.
                for x in west+2..east-1 {let depth=2+(x.div_euclid(4)+y)%3;
                    self.rect(x,y+1,1,depth.min(height-2),SNOW);
                    self.dot(x,y+1+depth.min(height-2),ICE);
                }
            }
        }
        for (x, y, h) in [(31, 10, 11), (32, 21, 8), (30, 28, 14), (31, 41, 9)] {
            self.rect(x, y, 2, h, stone[1]);
            self.rect(x + 1, y, 1, h - 2, stone[0]);
            self.rect(x + 2, y + 2, 1, h - 4, stone[3]);
        }
        for (x, y) in [(19, 59), (42, 58), (32, 77), (11, 88), (51, 88), (41, 102)] {
            self.greenery(x, y, 2);
        }
        for (x, bottom, size) in [(8, 86, 3), (54, 95, 4), (22, 113, 3), (43, 120, 2), (7, 125, 4), (56, 126, 3)] {
            self.rect(x - 1, bottom - 10, 3, 10, PINE[0]);
            for j in 0..size {
                let top = bottom - 10 - (size - j) * 6;
                for dy in 0..10 {
                    let r = dy * (j + 5) / 8;
                    self.rect(x - r, top + dy, 2 * r + 1, 1, PINE[0]);
                    self.rect(x-r+1,top+dy,r*2-1,1,if self.snow{0x6d94a5}else{PINE[2]});
                    self.rect(x-r+1,top+dy,r,1,if self.snow && dy%3!=2{SNOW}else{PINE[3]});
                }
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
