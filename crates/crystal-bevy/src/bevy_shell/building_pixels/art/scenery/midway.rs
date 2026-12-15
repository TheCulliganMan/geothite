//! The wheel sits west of the quiz counter. Twelve upright enclosed
//! gondolas are suspended from the pin joints of two concentric rims.

use super::super::{
    BERRY, BRASS, COPPER, GOLD, IVORY, LAKE, LIGHT, LINE, LIT, PLUM, PORCH, SLATE, Sprite,
};

impl Sprite {
    pub(super) fn midway(&mut self) {
        let pins = [
            (31, 7), (44, 10), (53, 19), (57, 32), (53, 45), (44, 54),
            (31, 57), (18, 54), (9, 45), (5, 32), (9, 19), (18, 10),
        ];
        let hub = (31, 32);
        for &(x, y) in &pins {
            self.girder((x, y), hub, LINE);
            self.girder((x + 1, y), (32, 32), IVORY[3]);
        }
        for x in 3..=59i32 {
            for y in 4..=60i32 {
                let r = (x - 31).pow(2) + (y - 32).pow(2);
                let ink = match r {
                    463..=521 | 651..=696 => GOLD | LIT,
                    427..=462 | 522..=555 | 614..=650 | 697..=734 => LINE,
                    _ => continue,
                };
                self.dot(x, y, ink);
            }
        }
        for i in 0..12 {
            let (x, y) = pins[i];
            let (u, v) = pins[(i + 1) % 12];
            let inner = ((x + u + 16) * 2 / 5, (y + v + 16) * 2 / 5);
            self.girder((x, y), inner, BERRY[2]);
            self.girder(inner, (u, v), BERRY[2]);
            self.dot((x + u) / 2, (y + v) / 2, LIGHT | LIT);
        }
        self.brace((12, 71), hub, LAKE);
        self.brace((50, 71), hub, LAKE);
        self.brace((18, 60), (44, 60), SLATE);
        self.depth = PORCH;
        for (i, (x, y)) in pins.into_iter().enumerate() {
            let p = [BERRY, COPPER, PLUM, LAKE][i % 4];
            let glass = if self.night { GOLD | LIT } else { 0xbdedee };
            self.motif(
                x - 4,
                y - 2,
                &[
                    "   ooo   ", "   o+o   ", "  oo.oo  ", " oo###oo ", "o#######o",
                    " o++o++o ", " o++o++o ", "o#######o", "o#=====.o", " o.....o ", "  ooooo  ",
                ],
                [LINE, p[1], p[2], p[3], glass],
            );
        }
        self.motif(
            25,
            26,
            &[
                "    ooooo    ", "  oo##+##oo  ", " o#==+++==#o ", " o#==+++==#o ",
                "o#==+++++==#o", "o#+++++++++#o", "o+++++#+++++o", "o#+++++++++#o",
                "o#==+++++==#o", " o#==+++==#o ", " o#==+++==#o ", "  oo##+##oo  ", "    ooooo    ",
            ],
            [LINE, BRASS, BERRY[2], GOLD, LIGHT | LIT],
        );
        // A striped ticket awning and a closed picket fence at the foot of
        // the ride, aligned with the row of booths on its east side.
        self.rect(4, 69, 56, 22, LINE);
        for x in 5_i32..59 {
            let p = if x / 6 % 2 == 0 { BERRY } else { IVORY };
            let hem = 79 - (x % 6 - 2).abs() / 2;
            self.rect(x, 70, 1, hem - 70, p[3]);
            self.courses(x, hem - 2, 1, &[p[2], p[1], LINE]);
        }
        self.courses(3, 68, 58, &[LINE, GOLD, BERRY[2], BERRY[1]]);
        for x in (6..59).step_by(5) {
            self.dot(x, 69, LIGHT | LIT);
            self.rect(x, 81, 3, 9, SLATE[2]);
            self.rect(x, 81, 1, 8, SLATE[4]);
            self.dot(x + 1, 81, GOLD | LIT);
        }
        self.courses(2, 84, 60, &[LINE, IVORY[4], BRASS, LINE]);
        self.courses(1, 90, 62, &[LINE, LAKE[3], LAKE[1], LINE]);
    }
}
