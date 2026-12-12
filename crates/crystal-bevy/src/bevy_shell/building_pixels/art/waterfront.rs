//! Boat sheds, sailing clubs and fishing cabins. The skiff stays on the
//! wider side of the door, even when the whole elevation faces the other way.
use super::{
    BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PINE, PORCH,
    SLATE, SNOW, Sprite,
};

const SLOOP: &[&str] = &[
    "          o###o       ",
    "         +o           ",
    "       +++o=#         ",
    "      ++++o=##        ",
    "    ++++++o=###       ",
    "  oooooooooooooooooo  ",
    "   o==###########=o   ",
    "    oooooooooooooo    ",
    " +++   +++++    ++++  ",
];

impl Sprite {
    pub(super) fn pier_flag(&mut self, x: i32, y: i32) {
        let dir = if x < self.w / 2 { 1 } else { -1 };
        self.rect(x - 1, y, 3, 15, LINE);
        self.rect(x, y + 1, 1, 13, CEDAR[3]);
        self.dot(x, y + 1, GOLD);
        for i in 1..=11 {
            let top = y + 2 + i / 5;

            self.rect(x + i * dir, top, 1, 8, LINE);
            self.rect(x + i * dir, top + 1, 1, 6, BERRY[2]);
            self.rect(
                x + i * dir,
                top + 3,
                1,
                2,
                if i <= 7 { LIGHT } else { BERRY[1] },
            );
        }
    }

    pub(super) fn harbor_roof(&mut self, c: i32, end: i32, y: i32) {
        let cyan = self.is_site("MN_MINNEAPOLIS_RIVER_NATURALIST")
            || self.is_site("MN_PINE_COUNTRY_FISHING_GURU_HOUSE");
        let canoe = self.is_site("MN_DETROIT_LAKES_CANOE_CABIN");
        let club = self.is_site("MN_DULUTH_X_SAILORCLUB_1F");
        let builder = self.is_site("MN_DULUTH_X_BOATBUILDER");
        let tower =
            self.is_site("MN_DULUTH_X_LAKESIDEHOME") || self.is_site("MN_DULUTH_X_BOATCLUB_1F");
        let masted = self.w > 64 || self.is_site("MN_DULUTH_HARBOR_HOUSE");
        let cabin = self.is_site("MN_DRIFTLESS_FISHING_GURU_HOUSE")
            || self.is_site("MN_DULUTH_X_FISHERCOTTAGE");
        self.roof = if cyan {
            PINE
        } else if club || canoe {
            BERRY
        } else if builder || cabin {
            SLATE
        } else if tower {
            COPPER
        } else {
            LAKE
        };
        let p = self.roof;
        if builder {
            // A long copper keel over the bays of the boatyard.
            for x in 1..self.w - 1 {
                let edge = x.min(self.w - 1 - x);
                let top = 3 + (21 - edge).max(0).pow(2) / 18;
                self.rect(x, top, 1, y - top, LINE);
                self.rect(
                    x,
                    top + 1,
                    1,
                    y - top - 2,
                    if x % 9 < 2 { CEDAR[1] } else { CEDAR[2] },
                );
                self.courses(x, top, 1, &[LINE, IVORY[4], CEDAR[3], CEDAR[1], LINE]);
            }
            for x in (22..self.w - 10).step_by(18) {
                self.porthole(x, y - 10);
            }
            self.chimney(self.w - 16);
            return;
        }
        self.slope(if tower || canoe || club { 12 } else { 6 }, y);
        if self.w > 64 {
            for x in (16..self.w - 10).step_by(28) {
                if (x - c).abs() > 24 && (x - end).abs() > 12 {
                    self.dormer(x, y - 4);
                }
            }
        }
        if tower {
            self.turret(end, y);
        } else if cabin {
            self.chimney(end);
        } else if masted || canoe {
            self.pier_flag(end, 1);
        } else {
            self.dormer(end, y - 4);
        }
        if club || self.is_site("MN_MINNEAPOLIS_BOAT_HOUSE") {
            self.sailcloth(self.w / 2, y);
        } else if masted || canoe {
            self.cross_gable(c, 1, y, 21);
            if canoe {
                self.porthole(c, y - 10);
            } else {
                self.trade_sign(c, y - 10);
            }
        } else if self.is_site("MN_MINNEAPOLIS_RIVER_NATURALIST") {
            self.shed_dormer(c, y);
            self.greenery(c - 15, y, 3);
            self.greenery(c + 14, y, 2);
        } else {
            if self.h > 48 {
                if cyan || cabin {
                    self.cross_gable(c, 1, y, 22);
                } else if self.is_site("MN_MINNEAPOLIS_ANGLER_HOME") {
                    self.shed_dormer(c, y - 2);
                }
            }
            self.depth = PORCH;
            self.rect(c - 12, y - 16, 25, 13, LINE);
            self.rect(c - 11, y - 15, 23, 10, p[1]);
            self.motif(
                c - 11,
                y - 15,
                SLOOP,
                [
                    LINE,
                    p[1],
                    if cyan { BERRY[2] } else { COPPER[2] },
                    if cyan { BERRY[4] } else { COPPER[4] },
                    SNOW,
                ],
            );
            self.courses(c - 13, y - 5, 27, &[LINE, BRASS, LINE]);
        }
        self.depth = EAVE;
    }

    fn porthole(&mut self, c: i32, y: i32) {
        for a in -7i32..=7 {
            for b in -7i32..=7 {
                let ink = match a * a + b * b {
                    0..=18 if a + b == -2 => {
                        if self.night {
                            LIGHT | LIT
                        } else {
                            ICE
                        }
                    }
                    0..=18 if self.night => GOLD | LIT,
                    0..=18 => COPPER[2],
                    19..=26 | 43..=52 => LINE,
                    27..=42 if a + b <= 0 => IVORY[3],
                    27..=42 => BRASS,
                    _ => continue,
                };
                self.dot(c + a, y + b, ink);
            }
        }
    }

    fn sailcloth(&mut self, x: i32, y: i32) {
        self.depth = PORCH;
        for dy in 0..21 {
            let left = x - 2 - dy * 6 / 5;
            self.rect(left, dy + 3, x - left - 1, 1, LINE);
            self.rect(
                left + 2,
                dy + 3,
                x - left - 4,
                1,
                if dy % 6 == 5 { IVORY[3] } else { LIGHT },
            );
            if dy > 5 {
                self.rect(x + 2, dy + 3, dy, 1, LINE);
                self.rect(
                    x + 3,
                    dy + 3,
                    dy - 3,
                    1,
                    if dy % 6 == 0 { ICE } else { SNOW },
                );
            }
        }
        self.rect(x - 1, 1, 3, y - 4, LINE);
        self.rect(x, 1, 1, y - 4, BRASS);
        self.courses(x + 1, 1, 9, &[LINE, BERRY[2], BERRY[3], LINE]);
        for row in 0..6 {
            self.rect(
                x - 29 + row,
                y - 7 + row,
                56 - row * 2,
                1,
                [LINE, IVORY[4], BERRY[3], BERRY[1], BERRY[1], LINE][row as usize],
            );
        }
        self.depth = EAVE;
    }
}
