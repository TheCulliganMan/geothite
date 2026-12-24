//! Duluth ore boat, stern to the west. The boarding gate lines up with
//! the last square of the timber pier. All dimensions are native pixels.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, CLAY, COPPER, EAVE, GOLD, ICE, IVORY, Ink, LIGHT, LINE, LIT,
    PORCH, Ramp, SLATE, Sprite, TRIM, WALL,
};

const OXIDE: Ramp = [0x421f36, 0x792a38, 0xae3431, 0xd54a32, 0xfd8051];
const ENAMEL: Ramp = [0x29304b, 0x526179, 0x94abb2, 0xede6cd, 0xfffbe8];

impl Sprite {
    pub(super) fn ore_carrier(&mut self) {
        self.depth = WALL;
        self.carrier_hull();
        self.depth = TRIM;
        self.carrier_boom();
        self.carrier_hatches();
        self.engine_room();
        self.wheelhouse();
        self.depth = PORCH;
        self.carrier_gate();
    }

    fn carrier_hull(&mut self) {
        // The bow rises and flares. Round the transom into the boot stripe
        // at the other end, keeping the waterline level through the holds.
        for x in 3i32..479 {
            let top = 76 - (117 - x).max(0).pow(2) / 2200 - (x - 372).max(0).pow(2) / 860;
            let keel = 116 - (35 - x).max(0).pow(2) / 23 - (x - 440).max(0).pow(2) / 27;
            if keel <= top {
                continue;
            }
            self.rect(x, top, 1, keel - top + 1, LINE);
            for y in top + 1..keel {
                let seam = (x + y / 12 % 2 * 14) % 32;
                let ink = match y {
                    _ if y >= keel - 3 => SLATE[0],
                    _ if y >= keel - 5 => SLATE[2],
                    _ if y >= keel - 6 => LINE,
                    _ if y >= keel - 10 => OXIDE[1],
                    _ if y == top + 1 => ENAMEL[4],
                    _ if y == top + 2 => ENAMEL[2],
                    _ if y == top + 3 => OXIDE[0],
                    _ if seam == 0 || y % 12 == 0 => 0x942e32,
                    _ if seam == 1 && y % 4 == 1 => OXIDE[4],
                    _ if x < 25 || x > 459 => OXIDE[2],
                    _ if y < top + 10 => OXIDE[3],
                    _ if (x / 32 + y / 12) % 3 == 0 => 0xba3c33,
                    _ => OXIDE[2],
                };
                self.dot(x, y, ink);
            }
            if x % 3 == 1 {
                self.dot(x, keel + 1, COPPER[1]);
            }
        }
        // Scuppers, streaks of rust and the ladder marks for loaded draft.
        for x in (77..431).step_by(17) {
            let y = if x > 406 { 80 } else { 82 };
            self.rect(x, y, 6, 3, OXIDE[4]);
            self.rect(x, y, 6, 2, LINE);
            let length = 3 + (x * 13) % 11;
            self.rect(x + 1, y + 2, 2, length, 0x95332c);
            self.rect(x + 3, y + 3, 1, length / 2, CLAY[2]);
            self.dot(x + 1, y + length + 2, OXIDE[1]);
        }
        for x in [29, 433] {
            for j in 0..6 {
                self.rect(x, 95 + j * 3, 3 + (j % 2) * 2, 1, IVORY[3]);
            }
        }
        for x in [18, 33, 82, 95, 108, 380, 393, 406, 419] {
            let glass = if self.night && x % 3 != 0 { GOLD | LIT } else { COPPER[2] };
            self.motif(
                x,
                87,
                &[" ooooo ", "o####.o", "o#ooo.o", "o#o=o.o", "o#ooo.o", "o.....o", " ooooo "],
                [LINE, OXIDE[1], glass, OXIDE[4], LIGHT],
            );
        }
        // A recessed hawse and stockless anchor on the near bow.
        self.motif(
            441,
            77,
            &[
                "   ooooooooo   ",
                "  o########.o  ",
                "  o#ooooooo.o  ",
                "   oo.=+.ooo   ",
                "     o#+o      ",
                "     o#+o      ",
                "     o#+o      ",
                "     o#+o      ",
                " oo  o#+o   oo ",
                "o+#ooo#+oooo+#o",
                " o++#######+.o ",
                "  o########.o  ",
                "   ooo==.ooo   ",
                "      ooo      ",
            ],
            [LINE, OXIDE[1], SLATE[1], SLATE[2], ICE],
        );
        // Broken bands of reflected red paint and moving-water highlights.
        for x in (34..440).step_by(11) {
            let y = 117 + x % 3;
            let w = 5 + x % 7;
            self.rect(x, y, w, 1, 0x623e64);
            self.rect(x + 2, y + 1, w - 2, 1, 0x90506a);
            self.rect(x - 2, y + 3, w / 2, 1, COPPER[3]);
            if x % 4 == 0 {
                self.rect(x + 2, y + 5, 7, 1, ICE);
            }
        }
        for x in [30, 81, 98, 140, 219, 303, 378, 396, 425] {
            let glint = if self.night { BRASS | LIT } else { ICE };
            for (dx, dy, w) in [(0, 0, 7), (2, 2, 5), (-1, 5, 4), (1, 8, 2)] {
                self.rect(x + dx, 118 + dy, w, 1, glint);
            }
        }
    }

    fn carrier_boom(&mut self) {
        // Stays and signal cable from the aft gantry to the foremast.
        for x in 132..=402 {
            let y = 10 + (x - 132) * (402 - x) / 1000;
            self.dot(x, y, LINE);
            if (x - 134) % 19 == 0 {
                self.rect(x, y, 1, 4, LINE);
                self.courses(x - 1, y + 2, 3, &[LINE, LIGHT | LIT, BRASS, LINE]);
            }
        }
        self.girder((69, 44), (132, 7), LINE);
        self.girder((132, 7), (260, 25), LINE);
        self.girder((132, 8), (208, 41), LINE);
        self.brace((111, 66), (132, 8), SLATE);
        self.brace((132, 8), (149, 69), SLATE);
        self.courses(124, 9, 17, &[LINE, GOLD, CLAY[2], LINE]);
        self.courses(129, 3, 7, &[LINE, BERRY[3] | LIT, BERRY[2] | LIT, LINE]);
        self.rect(131, 7, 3, 3, LINE);
        self.brace((354, 68), (402, 6), SLATE);
        self.girder((364, 69), (402, 6), LINE);
        // The unloading conveyor is stowed above the first four hatches.
        for i in 0..8 {
            let x = 134 + i * 16;
            let y = 61 - i * 5;
            self.girder((x, y), (x + 8, y - 11), LINE);
            self.girder((x + 8, y - 11), (x + 16, y - 5), LINE);
            self.girder((x + 1, y), (x + 9, y - 10), BRASS);
            self.girder((x + 9, y - 10), (x + 16, y - 4), BRASS);
        }
        for y in [53, 62] {
            self.brace((134, y), (262, y - 40), CEDAR);
        }
        self.rect(259, 13, 8, 16, LINE);
        self.rect(260, 14, 6, 13, SLATE[2]);
        self.courses(259, 14, 8, &[GOLD, BRASS, BEAM]);
        self.courses(260, 23, 6, &[LINE, SLATE[4], LINE]);
        self.rect(126, 51, 18, 23, LINE);
        self.rect(127, 52, 16, 20, CEDAR[2]);
        self.rect(129, 55, 11, 6, SLATE[1]);
        self.courses(124, 50, 22, &[LINE, GOLD, CLAY[2], LINE]);
    }

    fn carrier_hatches(&mut self) {
        self.courses(112, 70, 267, &[LINE, SLATE[4], SLATE[2], SLATE[2], SLATE[1], LINE]);
        for x in (143..365).step_by(28) {
            for j in 0..12 {
                let inset = (7 - j).max(0) / 2;
                self.rect(x + inset, 58 + j, 27 - inset * 2, 1, LINE);
                let ink = match j {
                    0 | 8 | 11 => LINE,
                    1 | 7 => ENAMEL[4],
                    9..=10 => SLATE[1],
                    _ => SLATE[3],
                };
                self.rect(x + inset + 1, 58 + j, 25 - inset * 2, 1, ink);
            }
            for dx in [6, 13, 20] {
                self.rect(x + dx, 60, 2, 6, SLATE[2]);
                self.rect(x + dx, 59, 1, 5, SLATE[4]);
            }
            for dx in [2, 22] {
                self.courses(x + dx, 66, 3, &[SLATE[0], BRASS, SLATE[0]]);
            }
        }
        self.ship_rail(110, 382, 76);
        for x in [137, 218, 302, 373] {
            self.rect(x - 1, 54, 3, 23, LINE);
            self.rect(x, 55, 1, 20, ENAMEL[2]);
            self.courses(x - 3, 52, 7, &[LINE, ENAMEL[3], LINE]);
            self.courses(x - 2, 55, 5, &[LIGHT | LIT, GOLD | LIT, LINE]);
        }
        for x in [155, 330] {
            for y in (72..109).step_by(4) {
                self.courses(x, y, 8, &[SLATE[0], SLATE[4]]);
            }
            for dx in [0, 7] {
                self.rect(x + dx, 68, 2, 41, LINE);
                self.rect(x + dx, 69, 1, 39, ENAMEL[2]);
            }
        }
    }

    fn ship_rail(&mut self, left: i32, right: i32, deck: i32) {
        for x in (left..=right).step_by(7) {
            self.rect(x, deck - 8, 2, 9, LINE);
            self.rect(x, deck - 7, 1, 7, ENAMEL[3]);
        }
        self.courses(left, deck - 8, right - left + 1, &[LINE, ENAMEL[4]]);
        self.rect(left, deck - 4, right - left + 1, 1, ENAMEL[2]);
    }

    fn engine_room(&mut self) {
        // A slightly raked, banded funnel with a dark flared cap.
        for j in 0..35 {
            let x = 35 + j / 6;
            let band = match j {
                0..=6 | 29..=34 => SLATE,
                12..=21 => ENAMEL,
                _ => OXIDE,
            };
            self.rect(x, 4 + j, 30, 1, LINE);
            self.rect(x + 1, 4 + j, 28, 1, band[2]);
            self.rect(x + 3, 4 + j, 17, 1, band[3]);
            self.rect(x + 5, 4 + j, 3, 1, band[4]);
            self.rect(x + 25, 4 + j, 4, 1, band[1]);
        }
        self.courses(33, 3, 34, &[LINE, SLATE[3], SLATE[1], LINE]);
        if self.night || self.snow {
            self.fixtures.chimneys.push([49, 4]);
        }
        for x in [22, 77, 92] {
            self.rect(x, 25, 6, 25, LINE);
            self.rect(x + 1, 26, 4, 22, ENAMEL[2]);
            self.rect(x + 1, 26, 2, 22, ENAMEL[4]);
            self.rect(x - 4, 23, 9, 8, LINE);
            self.rect(x - 3, 24, 7, 6, OXIDE[3]);
            self.rect(x - 4, 23, 2, 9, LINE);
        }
        self.ship_cabin(20, 37, 81, 15);
        self.ship_cabin(11, 52, 103, 19);
        self.ship_rail(7, 118, 70);
        self.courses(6, 70, 113, &[LINE, ENAMEL[4], OXIDE[3], OXIDE[2], OXIDE[1], LINE]);
    }

    fn wheelhouse(&mut self) {
        self.rect(400, 5, 4, 36, LINE);
        self.rect(401, 6, 2, 34, ENAMEL[3]);
        for (y, span) in [(9, 7), (17, 11), (23, 16)] {
            self.courses(402 - span, y, span * 2, &[LINE, ENAMEL[3], LINE]);
        }
        self.courses(399, 2, 6, &[LINE, LIGHT | LIT, GOLD | LIT, LINE]);
        self.pier_flag(439, 15);
        self.ship_cabin(379, 56, 81, 17);
        self.ship_cabin(385, 42, 68, 15);
        self.ship_cabin(383, 27, 67, 16);
        self.ship_rail(375, 462, 70);
        self.courses(374, 70, 89, &[LINE, ENAMEL[4], OXIDE[2], OXIDE[1], LINE]);
        self.rect(455, 57, 6, 13, LINE);
        self.courses(453, 56, 10, &[LINE, SLATE[3], LINE]);
        self.courses(455, 59, 6, &[BERRY[3] | LIT, BERRY[2] | LIT, LINE]);
        self.girder((457, 61), (474, 64), LINE);
    }

    fn ship_cabin(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.depth = EAVE;
        self.rect(x, y, width, height, LINE);
        self.rect(x + 1, y + 1, width - 2, height - 1, ENAMEL[3]);
        self.rect(x + width - 7, y + 1, 6, height - 2, ENAMEL[2]);
        self.courses(x - 3, y, width + 6, &[LINE, ENAMEL[4], SLATE[1], LINE]);
        self.courses(x + 1, y + height - 4, width - 2, &[OXIDE[3], OXIDE[2], OXIDE[1]]);
        for u in (x + 4..x + width - 7).step_by(9) {
            let lit = self.night && (u + y) % 5 != 0;
            let glass: Ink = if lit { GOLD | LIT } else { COPPER[2] };
            let shine = if lit { LIGHT | LIT } else { ICE };
            self.rect(u, y + 4, 7, height - 9, LINE);
            self.rect(u + 1, y + 5, 5, height - 11, glass);
            self.rect(u + 1, y + 5, 4, 1, shine);
            self.dot(u + 1, y + 6, shine);
            self.rect(u, y + height - 5, 7, 1, ENAMEL[2]);
        }
    }

    fn carrier_gate(&mut self) {
        let c = self.door;
        // A hawser runs to the pier, away from the boarding square.
        for i in 0..48 {
            let x = 21 - i * i / 140;
            self.rect(x, 80 + i, 4, 1, LINE);
            self.rect(x + 1, 80 + i, 2, 1, if i % 3 == 0 { BRASS } else { IVORY[3] });
        }
        self.courses(17, 78, 12, &[LINE, ENAMEL[4], SLATE[2], LINE]);
        self.rect(c - 13, 89, 26, 31, LINE);
        self.rect(c - 11, 90, 22, 27, ENAMEL[2]);
        self.rect(c - 9, 93, 18, 27, SLATE[0]);
        self.courses(c - 12, 89, 24, &[LINE, ENAMEL[4], GOLD, OXIDE[1]]);
        for i in 0..5 {
            let r = 4 + i;
            self.courses(c - r, 101 + 3 * i, r * 2, &[BRASS, CEDAR[1], LINE]);
        }
        self.courses(c - 5, 95, 10, &[GOLD | LIT, LIGHT | LIT, BRASS]);
        for x in [c - 15, c + 14] {
            self.lantern(x, 95);
        }
        for y in (116..128).step_by(3) {
            self.courses(c - 12, y, 24, &[CEDAR[4], CEDAR[3], CEDAR[1]]);
        }
        for x in [c - 13, c + 9] {
            self.rect(x, 110, 4, 18, LINE);
            self.rect(x + 1, 111, 2, 17, ENAMEL[3]);
            self.courses(x, 111, 4, &[GOLD, OXIDE[2], LINE]);
        }
    }
}
