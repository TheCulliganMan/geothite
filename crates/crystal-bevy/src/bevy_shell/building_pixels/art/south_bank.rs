//! St. Paul's two river trades and the gathering hall at the west bridge.

use super::{
    BEAM, BERRY, BRASS, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT, PINE,
    PORCH, SLATE, STONE, Sprite, TRIM, WALL, SNOW, ICE,
};

impl Sprite {
    pub(super) fn south_bank(&mut self) -> bool {
        if self.is_site("MN_SPX_ANGLER_HOUSE") {
            self.canoe_shop();
        } else if self.is_site("MN_SPX_BOAT_COOP") {
            self.boat_coop();
        } else if self.is_site("MN_SPX_WESTSIDE_COMMUNITY") {
            self.west_side_hall();
        } else {
            return false;
        }
        self.entry(self.double);
        true
    }

    // The Angler House owner supplies the canoe. Mount a cedar hull over
    // the actual threshold so the outfitter is visible from the east walk.
    fn canoe_shop(&mut self) {
        let c = self.door;
        self.roof = PINE;
        self.wall = CEDAR;
        self.front(13);
        self.slope(3, 13);
        self.chimney(self.w - 12);
        self.depth = PORCH;
        for dx in [-12, 12] {
            self.rect(c + dx - 1, 5, 3, 12, LINE);
            self.rect(c + dx, 6, 1, 10, CEDAR[3]);
            self.lantern(c + dx, 17);
        }
        for dx in -21i32..=21 {
            let bow = (dx.abs() - 13).max(0);
            let top = 5 - bow * bow / 13;
            let bottom = 13 - bow * bow / 6;
            self.rect(c + dx, top, 1, bottom - top + 1, LINE);
            if bow < 8 {
                self.rect(c + dx, top + 1, 1, bottom - top - 1, CEDAR[1]);
                self.courses(c + dx, top + 1, 1, &[LIGHT, CEDAR[3]]);
                if bottom - top >= 6 {
                    self.courses(c + dx, top + 4, 1, &[BERRY[3], CEDAR[2]]);
                }
                if dx % 6 == 0 {
                    self.dot(c + dx, top + 2, GOLD | LIT);
                }
            }
        }
    }

    // Two curved metal sheds share the little work yard. Riveted hoops
    // on the roofs echo the ribs of the boats under repair.
    fn boat_coop(&mut self) {
        self.roof = BERRY;
        self.wall = COPPER;
        self.front(13);
        for center in [16, 48] {
            for dx in -16i32..16 {
                let x = center + dx;
                let top = 1 + dx * dx / 24;
                self.rect(x, top, 1, 16 - top, LINE);
                self.rect(x, top + 1, 1, 12 - top, BERRY[if dx < 0 { 3 } else { 2 }]);
                if dx % 6 == 0 {
                    self.rect(x, top + 1, 1, 12 - top, BERRY[1]);
                    self.dot(x, top + 2, GOLD);
                }
                self.courses(x, top, 1, &[LINE, BERRY[4]]);
                // The actual two barrel roofs have separate snow crowns,
                // not a white rectangle crossing their seam or anchor sign.
                if self.snow && dx.abs() < 14 {
                    let pad = 2 + (14 - dx.abs()) / 5 + i32::from(x % 7 < 3);
                    let lip = (top + pad).min(11);
                    for y in top + 1..lip {
                        self.dot(x, y, if y == lip - 1 { ICE } else { SNOW });
                    }
                }
            }
            self.courses(center - 16, 12, 32, &[LINE, IVORY[4], COPPER[2], LINE]);
        }
        self.depth = PORCH;
        self.motif(
            39,
            1,
            &[
                "     ooooo     ",
                "    o+#=+#o    ",
                "    o#ooo#o    ",
                "     o#+#o     ",
                "  oooo#+#oooo  ",
                "  o+++++####o  ",
                "  oooo#+#oooo  ",
                " oo  o#+#o  oo ",
                "o+#o o#+#o o+#o",
                "o+++oo#+#oo+##o",
                " o+#oo#+#oo#=o ",
                "  o+++#++##=o  ",
                "   oo#++#=oo   ",
                "     oo#oo     ",
                "       o       ",
            ],
            [LINE, BEAM, BRASS, GOLD, LIGHT | LIT],
        );
        self.lantern(10, 16);
    }

    // The stepped entrance pavilion sits off center beside a long hall.
    // Keep the painted river low enough to see it while walking the block.
    fn west_side_hall(&mut self) {
        let c = self.door;
        let w = self.w;
        self.roof = CLAY;
        self.wall = IVORY;
        self.fixtures.eave = Some(29);
        self.depth = WALL;
        self.rect(2, 24, w - 4, 71, LINE);
        self.rect(3, 25, w - 6, 67, IVORY[3]);
        self.courses(3, 90, w - 6, &[BEAM, STONE[4], STONE[2], STONE[1]]);
        for x in [5, 69, 91, 113, 135] {
            self.window(x, 34, 15, 17, false);
        }
        self.window(5, 68, 15, 18, true);
        self.bridge_mural(71, 64);
        self.depth = EAVE;
        self.slope(7, 26);
        self.courses(2, 54, w - 4, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        self.pennants_over_porch(64, 109, 52);
        self.pennants_over_porch(109, 155, 52);
        for x in [66, w - 6] {
            self.lantern(x, 66);
        }

        for dx in -24i32..=24 {
            let x = c + dx;
            let top = match dx.abs() {
                0..=7 => 1,
                8..=15 => 5,
                16..=20 => 10,
                _ => 16,
            };
            self.rect(x, top, 1, 95 - top, LINE);
            if dx.abs() < 24 {
                self.rect(x, top + 1, 1, 92 - top, IVORY[3]);
            }
            self.courses(x, top, 1, &[LINE, CLAY[4], CLAY[2], CLAY[1], BEAM]);
            if self.snow && dx.abs() < 24 {
                // Shaped masonry crest, leave the clay fascia below.
                self.dot(x, top + 1, SNOW);
                self.dot(x, top + 2, ICE);
                if dx.abs() % 7 < 3 { self.dot(x, top + 2, SNOW); }
            }
        }
        for x in [c - 23, c + 18] {
            self.rect(x, 21, 6, 73, BEAM);
            self.rect(x + 1, 21, 4, 72, IVORY[2]);
            self.rect(x + 1, 21, 2, 72, IVORY[4]);
            for y in [20, 63, 87] {
                self.courses(x - 1, y, 8, &[LINE, IVORY[4], CLAY[2], BEAM]);
            }
        }
        self.sunburst(c, 18, 10);
        for x in [c - 12, c, c + 12] {
            self.window(x - 4, 34, 9, 20, false);
        }
        self.depth = PORCH;
        for x in (c - 18..=c + 18).step_by(3) {
            self.rect(x, 51, 1, 7, LINE);
            self.dot(x, 52, GOLD);
        }
        self.courses(c - 19, 49, 39, &[LINE, COPPER[3], LINE]);
        self.courses(
            c - 21,
            57,
            43,
            &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE],
        );
        for x in [c - 16, c + 16] {
            self.planter(x, 95);
        }
    }

    fn bridge_mural(&mut self, left: i32, top: i32) {
        self.depth = TRIM;
        self.rect(left - 2, top - 2, 82, 28, BEAM);
        self.rect(left - 1, top - 1, 80, 26, IVORY[4]);
        for u in 0i32..78 {
            let x = left + u;
            let bank = 3 + u.min(77 - u) / 3 + (u / 5) % 2;
            self.rect(x, top, 1, 16, CLAY[4]);
            if (u - 46).abs() <= 6 {
                let radius = 6 - (u - 46).abs().pow(2) / 8;
                self.rect(x, top + 7 - radius, 1, radius * 2, LIGHT);
            }
            self.rect(x, top + bank, 1, 16 - bank, PINE[2]);
            self.rect(x, top + 16, 1, 8, LAKE[2]);
            for v in [17, 19, 22] {
                if (u + v * 3) % 11 < 6 {
                    self.dot(
                        x,
                        top + v,
                        if (u - 46).abs() < 6 { GOLD } else { COPPER[4] },
                    );
                }
            }
            let arch = (u % 26 - 13).abs();
            let underside = 10 + arch * arch / 15;
            self.rect(x, top + 8, 1, underside - 8, SLATE[1]);
            self.courses(x, top + underside - 2, 1, &[STONE[3], SLATE[0]]);
            self.courses(x, top + 7, 1, &[SLATE[0], BERRY[2]]);
        }
    }
}
