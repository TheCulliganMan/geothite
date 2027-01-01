//! The four signed treatments keep their actual footprints and sight lines.
use super::{
    CORAL, DEEP, GOLD, INK, JADE, MILK, MINT, OAK, PAPER, PEARL, RED, RUSSET, SAND, SEA, SHADE,
    SILVER, STEEL, TEAL, WINE, Ward,
};

impl Ward {
    pub(super) fn exam_bay(&mut self) {
        self.cabinet(32, 32, 96);
        self.cot(34);
        self.cot(77);
        // A hanging saline bag and a curved line to the low exam cot.
        self.fill(122, 23, 2, 31, STEEL);
        self.fill(122, 23, 1, 29, MILK);
        self.bands(115, 22, 10, &[DEEP, SILVER]);
        self.fill(116, 24, 1, 21, TEAL);
        self.panel(113, 25, 7, 11, DEEP, PAPER);
        self.fill(114, 30, 5, 5, SEA);
        self.fill(115, 29, 1, 4, PAPER);
        self.fill(113, 44, 4, 1, TEAL);
        self.bands(119, 51, 7, &[PEARL, STEEL, DEEP]);
    }

    fn cot(&mut self, x: i32) {
        self.panel(x, 34, 39, 18, DEEP, MILK);
        self.panel(x + 2, 36, 12, 14, SILVER, PAPER);
        for a in [x + 2, x + 12] {
            self.fill(a, 36, 2, 2, MILK);
            self.fill(a, 48, 2, 2, MILK);
            self.fill(a, 40, 2, 6, MILK);
        }
        self.fill(x + 4, 47, 8, 2, MILK);
        self.panel(x + 15, 34, 23, 18, TEAL, SEA);
        self.fill(x + 16, 35, 21, 2, MINT);
        self.fill(x + 16, 48, 21, 3, JADE);
        self.fill(x + 16, 35, 2, 16, PEARL);
        self.fill(x + 20, 35, 1, 16, TEAL);
        self.fill(x + 35, 35, 1, 15, JADE);
        self.paw(x + 27, 42, TEAL);
        self.bands(x + 2, 50, 12, &[PAPER, STEEL, DEEP]);
        self.bands(x + 24, 50, 12, &[PAPER, STEEL, DEEP]);
    }

    fn cabinet(&mut self, x: i32, y: i32, w: i32) {
        self.fill(x + 2, y + 4, w, 30, SHADE);
        self.panel(x, y, w, 32, INK, STEEL);
        self.panel(x + 1, y + 1, w - 2, 19, TEAL, MILK);
        self.bands(x + 1, y + 20, w - 2, &[PAPER, JADE, DEEP]);
        for i in (x + 2..x + w - 2).step_by(16) {
            self.panel(i, y + 23, 13, 8, DEEP, SILVER);
            self.fill(i + 1, y + 24, 11, 4, PEARL);
            self.fill(i + 4, y + 25, 5, 2, STEEL);
        }
    }

    fn scope(&mut self, x: i32, y: i32, w: i32) {
        self.panel(x, y, w, 21, INK, STEEL);
        self.panel(x + 2, y + 2, w - 4, 16, INK, 0x144559);
        let mut previous = 0;
        for i in 3..w - 3 {
            let t = i % 19;
            let rise: i32 =
                [0, 0, 0, 1, 2, 1, 0, 0, -1, 2, 6, 3, -3, -4, -1, 0, 1, 1, 0][t as usize];
            self.fill(
                x + i,
                y + 10 - rise.max(previous),
                1,
                (rise - previous).abs() + 1,
                SEA,
            );
            previous = rise;
        }
        self.fill(x + 4, y + 4, 4, 1, GOLD);
        for i in [5, 9, 13] {
            self.fill(x + i, y + 18, 2, 1, MINT);
        }
    }

    pub(super) fn telemetry(&mut self) {
        self.cabinet(160, 32, 64);
        self.scope(162, 31, 35);
        for x in [202, 214] {
            self.disc(x, 40, 5, DEEP);
            self.disc(x, 40, 4, RED);
            self.fill(x - 3, 40, 7, 4, MILK);
            self.fill(x - 4, 39, 9, 2, INK);
            self.disc(x, 40, 2, INK);
            self.disc(x, 40, 1, PAPER);
            self.fill(x - 2, 37, 2, 1, CORAL);
            self.bands(x - 4, 47, 9, &[DEEP, JADE, DEEP]);
        }
    }

    pub(super) fn treadmill(&mut self) {
        self.fill(34, 100, 64, 30, SHADE);
        self.panel(32, 96, 64, 32, INK, STEEL);
        self.panel(34, 98, 60, 26, DEEP, MILK);
        self.panel(38, 101, 46, 19, INK, TEAL);
        for x in (40..82).step_by(5) {
            self.fill(x, 102, 2, 17, JADE);
        }
        for x in [48, 60, 72] {
            self.paw(x, 110, MINT);
        }
        self.panel(82, 97, 11, 27, INK, SILVER);
        self.panel(78, 93, 17, 13, INK, DEEP);
        for i in 0..4 {
            self.fill(81 + i * 3, 101 - i, 2, 2 + i, SEA);
        }
        self.fill(85, 111, 5, 5, RED);
        for y in [97, 119] {
            self.bands(36, y, 40, &[INK, PAPER, SILVER, STEEL, DEEP]);
            for x in [36, 71] {
                self.bands(x, y, 5, &[INK, CORAL, RED, WINE, INK]);
            }
        }
    }

    pub(super) fn weights(&mut self) {
        self.cabinet(192, 96, 64);
        for (i, (shade, color)) in [(WINE, RED), (OAK, GOLD), (TEAL, JADE)]
            .into_iter()
            .enumerate()
        {
            let x = 196 + i as i32 * 19;
            self.bands(x + 1, 105, 16, &[INK, PAPER, SILVER, STEEL, INK]);
            for a in [x + 1, x + 12] {
                self.panel(a, 100, 5, 14, INK, shade);
                self.fill(a + 1, 101, 3, 9, color);
                self.fill(a + 1, 102, 3, 2, PEARL);
            }
        }
    }

    pub(super) fn carts(&mut self) {
        self.cabinet(32, 160, 32);
        self.scope(34, 159, 28);
        self.cabinet(224, 160, 32);
        self.panel(231, 154, 14, 9, INK, RED);
        self.panel(226, 158, 28, 21, INK, WINE);
        self.fill(227, 159, 26, 17, RED);
        self.fill(227, 160, 26, 2, CORAL);
        self.cross(240, 168, 2, PEARL);
    }

    fn fern(&mut self, x: i32, y: i32) {
        self.panel(x - 6, y - 7, 13, 9, RUSSET, OAK);
        self.bands(x - 7, y - 8, 15, &[INK, SAND, GOLD, RUSSET]);
        for (dx, dy) in [(-5, -12), (6, -13), (-2, -18), (3, -17), (0, -11)] {
            self.disc(x + dx, y + dy, 5, 0x22404c);
            self.disc(x + dx, y + dy - 1, 4, 0x459356);
            self.fill(x + dx - 2, y + dy - 4, 3, 2, 0xb1dc58);
            self.fill(x + dx - 3, y + dy - 2, 2, 2, 0x82bc56);
        }
    }

    pub(super) fn reception(&mut self) {
        // The front return is solid on either side of the original carpet.
        for x in [16, 160] {
            self.panel(x, 192, 112, 32, INK, TEAL);
            self.bands(
                x,
                211,
                112,
                &[
                    INK, PEARL, SAND, OAK, RUSSET, RED, CORAL, RED, WINE, DEEP, INK,
                ],
            );
            for j in (x + 2..x + 110).step_by(8) {
                self.fill(j, 193, 7, 18, JADE);
            }
            for j in 0..3 {
                let left = x + 28 + j * 19;
                self.panel(left, 192, 19, 19, INK, RUSSET);
                self.panel(left + 1, 193, 17, 7, WINE, RED);
                self.panel(left + 1, 199, 17, 10, WINE, CORAL);
                self.fill(left + 2, 201, 15, 5, RED);
                for dx in [0, 16] {
                    self.panel(left + dx, 198, 3, 10, RUSSET, SAND);
                }
            }
            self.fern(x + 13, 208);
            self.fern(x + 98, 208);
        }
    }
}
