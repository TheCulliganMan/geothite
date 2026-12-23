//! Storage, workshops and the prisoner loading dock.

use super::super::{
    AMBER, BLUE, CORAL, DARK, GOLD, INK, IRON, LIGHT, MINT, Plan, RED, RUST, SLATE, STEEL, TEAL,
    WHITE,
};

impl Plan<'_> {
    pub(super) fn cargo(&mut self) {
        self.lane(3, 3, 3, 17, 0xa8b5b9);
        self.lane(6, 8, 8, 2, 0xa8b5b9);
        self.lane(10, 16, 12, 2, 0xa8b5b9);
        self.lane(24, 8, 3, 12, 0xa8b5b9);
        self.badge(192, 25);
        for (i, j, w) in [
            (6, 6, 3),
            (14, 6, 3),
            (14, 8, 1),
            (6, 10, 1),
            (10, 10, 3),
            (18, 10, 3),
            (6, 12, 1),
            (18, 12, 1),
            (6, 14, 3),
            (16, 14, 2),
            (22, 14, 1),
            (8, 18, 1),
            (12, 18, 5),
        ] {
            for k in 0..w {
                let paint = if (i + j + 2 * k) % 6 == 0 {
                    SLATE
                } else {
                    0xbe7140
                };
                self.crate_box(i * 16 + k * 32, j * 16, paint);
            }
        }
        // A confiscated handset is still transmitting inside an open case.
        self.bevel(192, 224, 32, 32, [GOLD, RUST, DARK]);
        self.rect(195, 227, 26, 19, INK);
        self.bevel(201, 227, 14, 16, [WHITE, TEAL, DARK]);
        self.rect(204, 229, 8, 6, MINT);
        self.rect(207, 237, 3, 3, RED);
        for u in [197, 217] {
            self.rect(u, 231, 2, 6, GOLD);
        }
        self.terminal(224, 224);
        self.shutter(8, 16, false);
        self.shutter(22, 6, false);
        self.breaker(352, 256, !self.solid(22, 6));
        for x in [320, 384] {
            self.grille(x, 32, 32, 64);
        }
        self.grille(352, 32, 32, 32);
        self.stripes(352, 40, 32, 7, GOLD);
        self.stripes(64, 316, 64, 5, GOLD);
        self.stripes(160, 287, 190, 5, GOLD);
        self.pipe(64, 324, 352, false, IRON);
    }

    fn files(&mut self, x: i32, y: i32, w: i32) {
        self.bevel(x, y, w, 32, [STEEL, SLATE, INK]);
        for v in [y + 3, y + 16] {
            self.rect(x + 2, v, w - 4, 12, DARK);
            for u in (x + 4..x + w - 5).step_by(5) {
                let paint = match (u / 5 + v) % 6 {
                    0 => RED,
                    1 => TEAL,
                    2 => 0x9a7557,
                    _ => BLUE,
                };
                self.rect(u, v + 1, 4, 10, paint);
                self.rect(u, v + 3, 3, 3, LIGHT);
                self.rect(u, v + 8, 3, 1, INK);
            }
            self.rect(x + 1, v + 12, w - 2, 1, STEEL);
        }
    }

    pub(super) fn records(&mut self) {
        self.lane(2, 12, 16, 2, 0xc3bec2);
        self.lane(14, 3, 4, 9, 0xc3bec2);
        self.lane(20, 4, 9, 3, 0xc3bec2);
        self.lane(23, 14, 5, 6, 0xc3bec2);
        self.lane(4, 16, 14, 2, 0xc3bec2);
        self.badge(112, 9);
        for (x, y, w) in [
            (4, 8, 64),
            (10, 8, 64),
            (2, 10, 128),
            (4, 14, 32),
            (4, 18, 64),
            (10, 18, 64),
            (12, 14, 96),
            (20, 12, 160),
        ] {
            self.files(x * 16, y * 16, w);
        }
        for y in (32..352).step_by(32) {
            self.cabinet(288, y, 32);
        }
        self.desk(64, 32, 64);
        self.desk(384, 32, 32);
        // Loose pages sticking out of the shredder.
        self.bevel(160, 224, 32, 32, [STEEL, SLATE, DARK]);
        self.rect(164, 234, 24, 5, INK);
        self.rect(169, 221, 14, 15, WHITE);
        for v in [224, 227, 230, 233] {
            self.rect(171, v, 10, 1, BLUE);
        }
        for u in (165..189).step_by(3) {
            self.rect(u, 241, 2, 9 + u % 5, LIGHT);
        }
        self.bevel(386, 193, 28, 30, [LIGHT, TEAL, SLATE]);
        self.rect(389, 196, 22, 22, INK);
        for x in [392, 402] {
            self.rect(x, 200, 6, 3, CORAL);
        }
        self.rect(390, 203, 20, 4, CORAL);
        for row in 1..5 {
            self.rect(390 + row * 2, 205 + row * 2, 20 - row * 4, 2, CORAL);
        }
        self.rect(393, 202, 3, 2, WHITE);
    }

    pub(super) fn maintenance(&mut self) {
        self.lane(4, 3, 8, 4, 0xb2bbb5);
        self.lane(3, 7, 3, 7, 0xb2bbb5);
        self.lane(12, 14, 4, 7, 0xb2bbb5);
        self.lane(20, 15, 9, 5, 0xb2bbb5);
        self.badge(80, 8);
        for (x, y, w, h) in [
            (224, 32, 32, 64),
            (224, 128, 32, 64),
            (160, 192, 320, 32),
            (288, 224, 32, 128),
        ] {
            self.rect(x, y, w, h, INK);
            for (k, metal) in [(3, RUST), (17, TEAL)] {
                if h > w {
                    self.pipe(x + k, y, h, true, metal);
                } else {
                    self.pipe(x, y + k, w, false, metal);
                }
            }
        }
        for x in [160, 224, 288, 384, 448] {
            self.turbine(x, 192, AMBER);
        }
        for (x, y) in [(240, 58), (240, 159), (304, 245), (304, 316), (351, 209)] {
            self.valve(x, y);
        }
        self.desk(352, 32, 96);
        self.cabinet(64, 224, 32);
        self.cabinet(96, 224, 32);
        self.turbine(96, 256, TEAL);
        self.turbine(128, 256, AMBER);
        self.turbine(384, 128, AMBER);
        self.cabinet(288, 96, 32);
        self.terminal(320, 96);
        // Badge dies, stamped brass blanks and the handle of the press.
        self.bevel(96, 128, 64, 32, [LIGHT, BLUE, IRON]);
        self.rect(99, 132, 58, 18, DARK);
        for x in [106, 119, 132] {
            self.disc(x, 140, 5, RUST);
            self.disc(x, 139, 4, GOLD);
            self.rect(x - 2, 138, 5, 3, AMBER);
            self.dot(x - 2, 136, WHITE);
        }
        self.rect(141, 135, 11, 11, STEEL);
        self.rect(145, 123, 4, 17, IRON);
        self.disc(147, 124, 4, RED);
        self.stripes(98, 151, 59, 6, GOLD);
    }

    pub(super) fn transfer(&mut self) {
        self.lane(8, 6, 8, 4, 0x8395ab);
        self.lane(8, 12, 12, 6, 0x8395ab);
        self.lane(20, 3, 9, 3, 0x8395ab);
        self.lane(22, 16, 6, 4, 0x8395ab);
        self.badge(160, 8);
        self.desk(96, 64, 96);
        self.grille(256, 32, 32, 64);
        self.grille(256, 128, 32, 64);
        self.grille(256, 192, 224, 32);
        self.grille(320, 224, 32, 32);
        self.grille(320, 288, 32, 64);
        self.grille(352, 96, 64, 32);
        self.grille(160, 160, 64, 32);
        self.grille(64, 160, 64, 32);
        self.rect(164, 165, 18, 13, LIGHT);
        self.rect(164, 165, 18, 3, RED);
        self.rect(167, 170, 11, 2, SLATE);
        self.rect(167, 174, 8, 1, SLATE);
        self.stripes(258, 188, 220, 6, GOLD);
        self.stripes(64, 218, 64, 6, GOLD);
        self.stripes(132, 224, 5, 64, GOLD);
        // Roller bed leading into the freight lift, crates still strapped down.
        self.bevel(64, 224, 64, 64, [LIGHT, SLATE, INK]);
        for y in (227..284).step_by(6) {
            self.rect(68, y, 56, 5, DARK);
            self.rect(68, y + 1, 56, 1, STEEL);
            self.rect(68, y + 2, 56, 2, BLUE);
        }
        self.crate_box(81, 235, 0xb6643b);
        for x in [256, 368, 448] {
            self.bevel(x, 199, 16, 16, [STEEL, INK, DARK]);
            self.rect(x + 3, 205, 10, 4, CORAL);
        }
    }
}
