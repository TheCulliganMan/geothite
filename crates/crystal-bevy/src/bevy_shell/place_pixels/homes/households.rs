use super::super::stairs;
use super::{
    COPPER, CREAM, HONEY, ICE, INK, LEAF, LIME, OAK, PINE, PINK, RED, ROSE, Room, SKY, STEEL, SUN,
    WALNUT, WHEAT, WHITE,
};

impl Room {
    pub(super) fn kitchen(&mut self) {
        self.window(34, 35, false);
        self.window(91, 35, false);
        self.clock(80);
        self.cabinet(1, 9, 31, 22, false);
        for (x, c) in [(5, RED), (12, SUN), (19, LEAF), (26, SKY)] {
            self.panel(x - 2, 5, 6, 7, INK, c);
            self.fill(x - 1, 4, 4, 2, CREAM);
            self.fill(x - 1, 8, 4, 2, WHITE);
            self.dot(x, 7, ICE);
        }
        self.panel(5, 14, 23, 6, INK, STEEL);
        self.fill(6, 15, 21, 1, ICE);
        self.fill(8, 16, 16, 2, SKY);
        self.fill(15, 12, 2, 5, CREAM);
        self.cabinet(128, 7, 31, 25, true);
        self.cabinet(128, 32, 31, 31, true);
        // A looped throw hanging from a brass hook on the end of the case.
        self.panel(144, 32, 11, 18, INK, ROSE);
        self.fill(146, 34, 7, 14, RED);
        self.fill(146, 35, 2, 13, PINK);
        for b in [36, 46] {
            self.fill(145, b, 9, 1, WHEAT);
        }
        for i in (146..154).step_by(2) {
            self.fill(i, 49, 1, 2, CREAM);
        }
        self.panel(147, 29, 5, 5, INK, CREAM);
        self.dot(149, 31, SUN);
        self.plant(135, 36, WHITE);
        self.table(16, 42, 32, 22);
        // Gingham cloth, one tin for the clinic and one for the hungry kid.
        for a in 18..46 {
            for b in 44..55 {
                self.dot(
                    a,
                    b,
                    [CREAM, PINK, RED][((a / 3) % 2 + (b / 3) % 2) as usize],
                );
            }
        }
        for (x, c, trim) in [(19, ROSE, RED), (33, PINE, LEAF)] {
            self.panel(x + 3, 42, 6, 4, INK, HONEY);
            self.panel(x + 1, 44, 10, 8, INK, c);
            self.panel(x + 1, 44, 10, 5, INK, trim);
            self.fill(x + 2, 45, 8, 1, CREAM);
            self.fill(x + 5, 48, 2, 2, WHEAT);
        }
    }

    pub(super) fn recovery(&mut self) {
        self.window(34, 36, false);
        self.window(91, 35, false);
        self.cabinet(1, 10, 31, 22, false);
        self.plant(9, 17, PINK);
        self.plant(23, 16, WHITE);
        self.panel(73, 1, 15, 14, INK, HONEY);
        self.panel(75, 3, 11, 10, WALNUT, CREAM);
        for (a, b) in [(78, 6), (82, 9), (79, 10)] {
            self.disk(a, b, 1, LEAF);
        }
        self.disk(81, 6, 1, ROSE);
        self.cabinet(128, 8, 31, 24, true);
        self.cabinet(144, 31, 15, 32, true);
        self.plant(151, 34, PINK);
        // The closed stair has the same one-square opening as an oak house stair.
        self.panel(128, 31, 16, 18, WALNUT, OAK);
        self.fill(129, 32, 14, 2, COPPER);
        self.fill(129, 45, 14, 1, HONEY);
        for (y, row) in stairs::closed_steps(false).iter().enumerate() {
            let start = (48 + y) * self.width as usize + 128;
            self.pixels[start..start + row.len()].copy_from_slice(row);
        }
        self.bed(16, 39, 17, 41);
        self.cabinet(33, 48, 15, 16, false);
        self.lamp(40, 51);
    }

    pub(super) fn workshop(&mut self) {
        self.window(70, 37, false);
        self.panel(47, 1, 19, 15, INK, OAK);
        self.panel(49, 2, 15, 13, WALNUT, CREAM);
        self.line(51, 13, 61, 4, LEAF);
        self.line(52, 5, 60, 12, SKY);
        for (x, y) in [(52, 12), (56, 8), (61, 4)] {
            self.disk(x, y, 1, ROSE);
        }
        self.cabinet(1, 6, 30, 26, true);
        self.cabinet(31, 17, 16, 15, false);
        self.panel(31, 6, 16, 16, INK, STEEL);
        self.panel(32, 7, 14, 11, INK, SKY);
        self.fill(34, 14, 10, 3, LEAF);
        self.line(35, 12, 38, 9, WHITE);
        self.dot(44, 19, RED);
        self.cabinet(112, 16, 16, 16, false);
        self.line(116, 18, 123, 3, INK);
        self.panel(112, 11, 16, 11, INK, STEEL);
        self.disk(116, 16, 3, INK);
        self.disk(116, 16, 1, SKY);
        self.fill(121, 13, 5, 2, SUN);
        self.fill(121, 17, 4, 1, ICE);
        self.cabinet(128, 17, 63, 15, true);
        self.panel(138, 1, 40, 18, INK, WALNUT);
        for x in (140..177).step_by(4) {
            for y in (3..18).step_by(4) {
                self.dot(x, y, COPPER);
            }
        }
        for x in [149, 166] {
            for (r, c) in [(5, INK), (4, ICE), (3, WALNUT)] {
                self.disk(x, 13, r, c);
            }
            for (a, b) in [(0, 3), (3, 0)] {
                self.line(x - a, 13 - b, x + a, 13 + b, STEEL);
            }
            self.dot(x, 13, WHITE);
        }
        for (x, y, a, b) in [
            (149, 13, 155, 7),
            (149, 13, 158, 13),
            (155, 7, 158, 13),
            (155, 7, 163, 7),
            (158, 13, 163, 7),
            (162, 5, 166, 13),
        ] {
            self.line(x, y + 1, a, b + 1, RED);
            self.line(x, y, a, b, WHEAT);
        }
        self.panel(152, 4, 6, 3, INK, OAK);
        self.fill(162, 4, 5, 1, ICE);
        self.disk(158, 13, 1, INK);
        self.dot(158, 13, SUN);
        self.cabinet(176, 35, 15, 28, false);
        self.panel(181, 34, 3, 15, INK, SUN);
        self.panel(179, 33, 8, 3, INK, RED);
        self.line(184, 45, 187, 47, INK);
        self.fill(187, 41, 1, 7, INK);
        self.fill(179, 48, 8, 1, INK);
        self.bed(1, 60, 15, 39);
        self.cabinet(1, 102, 15, 23, false);
        self.plant(8, 105, LIME);
        self.table(113, 46, 30, 32);
        self.panel(116, 49, 23, 15, PINE, 0x408576);
        for (r, c) in [(5, INK), (4, ICE), (3, PINE)] {
            self.disk(123, 56, r, c);
        }
        self.line(131, 59, 136, 52, INK);
        self.line(132, 59, 137, 52, ICE);
        self.disk(136, 52, 1, ICE);
        self.dot(136, 51, PINE);
        self.panel(120, 63, 16, 6, INK, ROSE);
        self.fill(121, 64, 14, 2, RED);
        self.fill(126, 65, 4, 1, WHEAT);
    }

    pub(super) fn studio(&mut self) {
        self.window(34, 30, false);
        self.window(69, 26, false);
        self.cabinet(1, 6, 30, 26, true);
        self.cabinet(96, 7, 31, 25, true);
        self.cabinet(1, 33, 31, 30, true);
        // Framed family portrait on the water, with a red streak.
        self.panel(1, 24, 31, 24, INK, HONEY);
        self.panel(3, 26, 27, 20, WALNUT, CREAM);
        self.fill(5, 28, 23, 16, SKY);
        for x in 5..28 {
            let h = x * x % 5;
            self.fill(x, 33 - h, 1, h + 3, LEAF);
            self.fill(x, 36, 1, 2, LIME);
            if x % 3 == 0 {
                self.fill(x, 40 + x % 3, 2, 1, ICE);
            }
        }
        for (x, y, c) in [(11, 32, ROSE), (16, 34, SUN), (21, 32, STEEL)] {
            self.disk(x, y, 2, INK);
            self.fill(x - 1, y, 3, 2, WHEAT);
            self.fill(x - 2, y + 2, 5, 4, c);
        }
        self.line(8, 41, 24, 38, RED);
        self.line(10, 41, 23, 39, ROSE);
        // Drying line, three pegs and a ribbon.
        self.line(29, 10, 64, 17, INK);
        self.line(64, 17, 99, 10, INK);
        for (a, b, c) in [(38, 12, LEAF), (59, 16, STEEL), (82, 13, ROSE)] {
            self.panel(a, b, 11, 12, WALNUT, WHITE);
            self.fill(a + 2, b + 2, 7, 7, c);
            self.disk(a + 5, b + 4, 1, WHEAT);
            self.fill(a + 5, b - 1, 2, 3, HONEY);
        }
        self.bed(112, 33, 15, 43);
        self.cabinet(112, 79, 15, 23, false);
        self.cabinet(112, 102, 15, 23, true);
        self.plant(119, 85, PINK);
        self.cabinet(1, 101, 15, 24, false);
        self.plant(8, 103, RED);
        self.table(32, 58, 32, 22);
        self.panel(34, 60, 10, 12, WALNUT, WHITE);
        self.fill(36, 62, 6, 7, SKY);
        self.fill(36, 66, 6, 3, LEAF);
        self.panel(50, 58, 6, 4, INK, STEEL);
        self.panel(46, 60, 13, 9, INK, STEEL);
        self.fill(47, 61, 11, 2, ICE);
        self.dot(48, 61, RED);
        for (r, c) in [(4, INK), (3, WHEAT), (2, INK), (1, PINE)] {
            self.disk(53, 65, r, c);
        }
        self.dot(52, 64, WHITE);
        self.dot(54, 66, SKY);
        for s in [-1, 1] {
            self.disk(110 + 4 * s, 6, 3, ROSE);
            self.disk(110 + 4 * s, 5, 2, RED);
            for i in 0..2 {
                self.line(110 + s * i, 7, 110 + s * (4 + i), 15, RED);
            }
        }
        self.disk(110, 7, 1, SUN);
    }

    pub(super) fn tearoom(&mut self) {
        self.window(32, 61, true);
        self.cabinet(1, 7, 30, 25, true);
        self.cabinet(96, 9, 31, 23, true);
        self.cabinet(96, 33, 31, 30, false);
        self.panel(102, 36, 19, 20, INK, STEEL);
        self.panel(104, 39, 15, 13, WALNUT, INK);
        self.fill(105, 50, 13, 1, ROSE);
        for (x, h) in [(108, 5), (111, 8), (115, 4)] {
            for i in 0..h {
                let r = i * 2 / h + 1;
                self.fill(
                    x - r,
                    50 - h + i,
                    r * 2,
                    1,
                    if i > h / 2 { SUN } else { RED },
                );
            }
        }
        self.fill(101, 35, 21, 2, HONEY);
        self.fill(103, 53, 17, 1, COPPER);
        self.plant(103, 28, WHITE);
        self.bed(1, 28, 15, 36);
        self.cabinet(1, 101, 15, 24, false);
        self.plant(8, 104, WHEAT);
        self.cabinet(112, 68, 15, 31, true);
        self.cabinet(112, 100, 15, 25, false);
        self.plant(119, 74, PINK);
        self.plant(119, 105, WHITE);
        for (a, b) in [(9, 5), (21, 3), (80, 5)] {
            self.fill(a, 0, 1, b + 6, WALNUT);
            for (x, y) in [(-2, 2), (2, 3), (-2, 5), (1, 7), (0, 10)] {
                self.disk(a + x, b + y, 2, PINE);
                self.disk(a + x - 1, b + y - 1, 1, LEAF);
                self.dot(a + x, b + y - 2, LIME);
            }
        }
        self.table(66, 62, 28, 31);
        self.panel(69, 65, 22, 18, PINE, LEAF);
        self.panel(70, 66, 20, 16, ICE, PINE);
        self.disk(84, 71, 3, INK);
        self.disk(84, 71, 2, PINE);
        self.line(78, 72, 72, 67, INK);
        self.line(78, 73, 72, 68, ICE);
        for (r, c) in [(4, INK), (3, SKY), (2, WHITE)] {
            self.disk(79, 71, r, c);
        }
        self.fill(76, 72, 7, 1, PINE);
        self.panel(76, 66, 7, 3, INK, SKY);
        self.dot(79, 65, SUN);
        for a in [75, 85] {
            self.disk(a, 78, 2, ICE);
            self.panel(a - 2, 76, 5, 4, INK, WHITE);
            self.fill(a - 1, 77, 3, 1, OAK);
        }
        for i in 0..6 {
            self.dot(72 + (i / 2) % 2, 60 + i, WHITE);
        }
    }
}
