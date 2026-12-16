//! Farmyard silhouettes sit on the blocked side of each field boundary.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, GOLD, ICE, IVORY, LINE, LIT, PINE, PORCH, SLATE, Sprite,
};

impl Sprite {
    fn yard(&mut self, top: i32) {
        for y in top..self.h {
            let edge = 1 + (self.h - y) / 9;
            for x in edge..self.w - edge {
                let fleck = (x / 3 * 13 + y * 19 + x / 7 * 23) % 71;
                self.dot(
                    x,
                    y,
                    match fleck {
                        0..=2 => IVORY[2],
                        3..=6 => 0xf8de89,
                        _ if y < top + 4 => CEDAR[2],
                        _ if y % 11 == 0 => 0xdfb065,
                        _ => 0xe7bf73,
                    },
                );
            }
        }
    }

    fn fence(&mut self, base: i32) {
        for y in [base - 13, base - 7] {
            self.courses(2, y, self.w - 4, &[BEAM, IVORY[4], IVORY[2], BEAM]);
        }
        let count = (self.w - 8) / 14;
        for n in 0..=count {
            let x = 4 + (self.w - 9) * n / count;
            self.rect(x - 2, base - 16, 5, 17, LINE);
            self.rect(x - 1, base - 15, 3, 15, CEDAR[2]);
            self.rect(x - 1, base - 15, 1, 14, CEDAR[4]);
            self.courses(x - 2, base - 17, 5, &[LINE, IVORY[4], BEAM]);
            for y in [base - 12, base - 6] {
                self.dot(x, y, LINE);
            }
        }
    }

    pub(super) fn paddock(&mut self) {
        let (w, h) = (self.w, self.h);
        self.yard(18);
        self.fence(25);
        for x in [4, w - 6] {
            for y in (24..h - 2).step_by(12) {
                self.rect(x - 1, y - 11, 4, 13, BEAM);
                self.rect(x, y - 11, 2, 13, IVORY[3]);
                self.courses(x - 2, y - 9, 6, &[LINE, IVORY[4], CEDAR[2], BEAM]);
            }
        }
        // Feed rack with split timber supports, hay and a hanging brass bell.
        let y = h / 2;
        for x in [13, 35] {
            self.rect(x - 2, y - 13, 5, 28, BEAM);
            self.rect(x - 1, y - 12, 2, 26, CEDAR[3]);
        }
        for x in 11..=37i32 {
            let top = y - 7 + (x - 24).abs() / 3 + x % 3;
            self.rect(x, top, 1, y + 11 - top, GOLD);
            self.rect(x, top, 1, 5, IVORY[4]);
            if x % 4 == 0 {
                self.rect(x, y + 1, 2, 10, BEAM);
            }
        }
        for dy in [0, 9] {
            self.courses(10, y + dy, 29, &[LINE, CEDAR[4], CEDAR[2], BEAM]);
        }
        self.courses(9, y - 16, 36, &[LINE, BERRY[3], BERRY[2], BERRY[1], LINE]);
        self.motif(
            38,
            y - 11,
            &[
                "   o   ", "   o   ", "  ooo  ", " o+#=o ", " o##=o ", "o+###=o", "ooooooo",
                "   =   ",
            ],
            [LINE, BEAM, BRASS, GOLD, IVORY[4]],
        );
        let trough = w - 33;
        self.rect(trough, h - 31, 23, 12, LINE);
        self.courses(
            trough + 1,
            h - 30,
            21,
            &[SLATE[4], COPPER[1], COPPER[2], ICE, SLATE[1]],
        );
        self.rect(trough + 1, h - 25, 21, 5, SLATE[3]);
        self.rect(trough + 3, h - 25, 5, 5, SLATE[4]);
        if w > 80 {
            self.straw_bale(w - 34, 16);
            self.straw_bale(w - 51, 18);
        }
        self.depth = PORCH;
        self.fence(h - 4);
        for x in [9, w / 2, w - 11] {
            self.greenery(x, h - 1, 1);
        }
    }

    fn tire(&mut self, x: i32, y: i32, r: i32) {
        for j in -r..=r {
            for i in -r..=r {
                let d = i * i + j * j;
                if d > r * r {
                    continue;
                }
                let ink = match d {
                    0..=4 => BEAM,
                    _ if d < (r / 2 - 1).pow(2) => BRASS,
                    _ if d < (r / 2 + 1).pow(2) => IVORY[4],
                    _ if d > (r - 1).pow(2) => LINE,
                    _ if (i + j.abs()) % 5 == 0 => SLATE[2],
                    _ if i + j < 0 => SLATE[1],
                    _ => LINE,
                };
                self.dot(x + i, y + j, ink);
            }
        }
        self.dot(x - 1, y - 1, ICE);
    }

    pub(super) fn tractor(&mut self) {
        let y = self.h - 10;
        let trailer = self.w > 100;
        let x = if trailer { 44 } else { 10 };
        let body = if trailer { PINE } else { BERRY };
        self.yard(y - 24);
        self.fence(y - 24);
        self.courses(x + 1, y - 1, 68, &[0xad7352, 0xc69159, 0xdca760]);
        if trailer {
            self.rect(20, y - 11, 37, 4, LINE);
            self.rect(6, y - 32, 35, 21, LINE);
            for row in 0..4 {
                self.courses(
                    7,
                    y - 31 + row * 5,
                    33,
                    &[GOLD, BRASS, BRASS, CEDAR[2], BEAM],
                );
            }
            for col in [10, 22, 34] {
                self.rect(col, y - 31, 3, 20, CEDAR[1]);
                self.rect(col, y - 31, 1, 20, CEDAR[4]);
            }
            self.tire(23, y - 9, 9);
        }
        self.rect(x + 11, y - 24, 53, 15, LINE);
        self.rect(x + 12, y - 47, 27, 30, LINE);
        self.rect(x + 14, y - 45, 22, 22, COPPER[1]);
        self.rect(x + 16, y - 44, 19, 11, COPPER[3]);
        for i in 0..8 {
            self.rect(x + 17 + i, y - 37 - i, 3, 1, ICE);
        }
        self.rect(x + 27, y - 45, 3, 20, LINE);
        self.courses(x + 9, y - 50, 33, &[LINE, IVORY[4], body[3], body[2], LINE]);
        self.rect(x + 51, y - 43, 5, 20, LINE);
        self.rect(x + 52, y - 42, 2, 17, SLATE[3]);
        self.courses(x + 50, y - 45, 8, &[LINE, SLATE[4], LINE]);
        self.rect(x + 29, y - 29, 39, 17, LINE);
        self.rect(x + 30, y - 28, 37, 15, body[2]);
        self.courses(
            x + 30,
            y - 28,
            36,
            &[body[4], body[3], body[3], body[2], IVORY[4]],
        );
        for col in (46..63).step_by(3) {
            self.rect(x + col, y - 21, 2, 6, body[0]);
        }
        self.rect(x + 62, y - 26, 4, 3, GOLD | LIT);
        self.rect(x + 34, y - 12, 11, 5, LINE);
        self.rect(x + 35, y - 11, 9, 2, SLATE[3]);
        self.tire(x + 17, y - 15, 15);
        self.tire(x + 58, y - 10, 10);
        for i in -16i32..=16 {
            self.courses(
                x + 17 + i,
                y - 34 + i * i / 30,
                1,
                &[LINE, body[4], body[2], LINE],
            );
        }
        for x in [6, 18, self.w - 11] {
            self.greenery(x, self.h - 2, 1);
        }
    }
}
