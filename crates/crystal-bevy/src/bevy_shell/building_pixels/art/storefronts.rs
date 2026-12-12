//! Compact counters, craftsmen's signs and the fair barns.
use super::{
    BEAM, BERRY, BRASS, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, Kind, LIGHT, LINE, LIT, PINE, PLUM,
    PORCH, SLATE, STONE, Sprite,
};

const LETTER: &[&str] = &[
    "ooooooooooooooooo",
    "o#+++++++++++++#o",
    "o#o+++++++++++o#o",
    "o##oo+++++++oo##o",
    "o####oo+++oo####o",
    "o###==#ooo#==###o",
    "o##=#########=##o",
    "o#=###########=#o",
    "o=#############=o",
    "o===============o",
    "ooooooooooooooooo",
];
const STRAWBERRY: &[&str] = &[
    "  oo  ooo   ",
    " oo##o##ooo ",
    "o+=+###=++#o",
    "o#++##+###=o",
    "o#+#####+#=o",
    " o###+###=o ",
    " o#+###=#=o ",
    "  o##+=#=o  ",
    "   o###=o   ",
    "    o==o    ",
    "     oo     ",
];
const PIE: &[&str] = &[
    "      +    +     ",
    "     +    +      ",
    "      +    +     ",
    "    ooooooooo    ",
    "  oo#++##++##oo  ",
    " o+#=.+##=.+##+o ",
    "o++##=+##=+###++o",
    "o===============o",
    " o+#=#+=#+=#+=#o ",
    "  o#########==o  ",
    "   ooooooooooo   ",
];
const LOOM: &[&str] = &[
    "  ooooooooo  ",
    " o+++++++++o ",
    "  o#ooooo#o  ",
    "  o+####=#o  ",
    "  o##+===#o  ",
    "  o#===###o  ",
    "  o===#+##o  ",
    "  o###+===ooo",
    "  o+====##o  ",
    "  o#ooooo#o  ",
    " o#########o ",
    "  ooooooooo  ",
];
const SPROUT: &[&str] = &[
    "          ooo",
    "       ooo++o",
    "oooo  o+##=#o",
    "o++#oo+#==#o ",
    "o=##+o#==oo  ",
    " o==##=oo    ",
    "  ooo#o      ",
    "    o#o      ",
    "  ooooooo    ",
    "   o###o     ",
    "   o===o     ",
    "    ooo      ",
];

impl Sprite {
    pub(super) fn mail_sign(&mut self, x: i32, y: i32) {
        for i in 0..3 {
            self.courses(
                x - 17 + i * 3,
                y - 4 + i * 3,
                35 - i * 6,
                &[LINE, GOLD, BEAM],
            );
        }
        self.motif(
            x - 8,
            y - 5,
            LETTER,
            [LINE, BEAM, BRASS, IVORY[3], LIGHT | LIT],
        );
    }

    pub(super) fn kiosk(&mut self, c: i32, end: i32, y: i32) {
        let awning = matches!(self.kind, Kind::Fair | Kind::Glasshouse | Kind::Bakery);
        if awning {
            self.canopy(y);
        } else {
            self.slope(1, y);
        }
        self.depth = PORCH;
        if self.kind == Kind::Harbor {
            self.pier_flag(end, 1);
            self.skylight(c, 3);
        } else if self.kind == Kind::Books || self.kind == Kind::Shop {
            self.medal(end - 1, 10);
        } else if self.is_site("MN_SPX_FAIR_FESTIVAL_MAIL") {
            self.mail_sign(self.w / 2, 8);
        } else {
            let x = end - 2;
            self.courses(x - 10, 0, 21, &[LINE, IVORY[4], BEAM]);
            self.rect(x - 9, 2, 19, 15, LINE);
            self.rect(x - 8, 3, 17, 13, self.roof[0]);
            self.courses(x - 8, 15, 17, &[BRASS, LINE]);
            if self.kind == Kind::Glasshouse {
                self.sprout_sign(x, 3);
            } else if self.is_site("MN_SPX_FAIR_BERRY_SNACK") {
                self.motif(
                    x - 6,
                    3,
                    STRAWBERRY,
                    [LINE, BEAM, BERRY[1], BERRY[2], LIGHT],
                );
                self.rect(x - 3, 4, 4, 2, PINE[3]);
                self.rect(x, 3, 2, 3, PINE[2]);
            } else if self.kind == Kind::Bakery {
                if self.is_site("MN_SPX_FAIR_FOOD_HALL") {
                    self.pie_sign(x, 3);
                } else {
                    self.display(x - 7, 12, 15);
                }
            } else if self.is_site("MN_SPX_FAIR_CRAFT_HOUSE") {
                self.loom_sign(x, 3);
            } else {
                self.rect(x - 1, 4, 3, 2, LIGHT | LIT);
                self.rect(x - 1, 7, 3, 6, LIGHT | LIT);
                self.rect(x - 2, 7, 2, 1, LIGHT | LIT);
                self.rect(x - 3, 12, 7, 2, LIGHT | LIT);
            }
        }
        self.depth = EAVE;
    }

    pub(super) fn sprout_sign(&mut self, x: i32, y: i32) {
        self.motif(x - 6, y, SPROUT, [LINE, PINE[0], PINE[2], PINE[3], PINE[4]]);
    }

    pub(super) fn pie_sign(&mut self, c: i32, y: i32) {
        self.motif(c - 8, y, PIE, [LINE, CLAY[1], CLAY[2], GOLD, LIGHT | LIT]);
    }
    fn loom_sign(&mut self, c: i32, y: i32) {
        self.motif(c - 6, y, LOOM, [LINE, BEAM, PLUM[2], BERRY[3], LIGHT | LIT]);
    }
    fn skylight(&mut self, c: i32, y: i32) {
        self.rect(c - 8, y, 17, 10, LINE);
        self.courses(c - 9, y, 19, &[LINE, IVORY[4], BEAM]);
        for x in [-6, -1, 4] {
            self.rect(
                c + x,
                y + 3,
                3,
                6,
                if self.night { GOLD | LIT } else { COPPER[3] },
            );
            self.rect(
                c + x,
                y + 3,
                3,
                2,
                if self.night { BRASS | LIT } else { COPPER[1] },
            );
        }
    }
    pub(super) fn shop_roof(&mut self, c: i32, end: i32, y: i32) {
        let shed = self.is_site("MnR02ToolShed");
        let tools = self.workshop();
        let crafts = self.is_site("MN_SPX_LOWERTOWN_CRAFTS");
        let outdoors = self.is_site("MN_DULUTH_X_LAKEOUTFITTER")
            || self.is_site("MN_DULUTH_X_HILLSUPPLIES")
            || self.is_site("MN_DULUTH_X_POINTOUTFITTER");
        let dock =
            self.is_site("MN_DULUTH_X_DOCKSUPPLIES") || self.is_site("MN_DULUTH_HARBOR_WORKSHOP");
        if shed || crafts {
            self.slope(11, y);
            self.cross_gable(c, 1, y, 23);
            self.chimney(end);
            if crafts {
                self.loom_sign(c, y - 15);
            } else {
                self.medal(c, y - 9);
            }
        } else if tools {
            if self.is_site("MN_DULUTH_X_TOOLEXCHANGE") {
                self.slope(8, y);
                self.turret(end, y);
                self.shed_dormer(c, y);
            } else {
                self.factory(y);
            }
            if dock {
                self.pier_flag(14, 1);
            }
            if self.is_site("MN_SPX_EAST_WORKSHOP") {
                self.chimney(14);
                self.courses(2, y + 1, self.w - 4, &[LINE, BRASS, BEAM]);
                for x in [14, self.w - 16] {
                    self.rect(x, y + 3, 4, self.h - y - 34, SLATE[1]);
                }
            }
            self.trade_sign(c, y - 9);
        } else if outdoors {
            let p = self.roof;
            self.slope(11, y);
            let lake = self.is_site("MN_DULUTH_X_LAKEOUTFITTER");
            if lake {
                self.pier_flag(end, 2);
            } else {
                self.chimney(end);
            }
            let d = if self.is_site("MN_DULUTH_X_POINTOUTFITTER") {
                c - 14
            } else {
                c
            };
            self.cross_gable(d, 1, y, 24);
            // Snow-capped twin ridges above the door.
            self.rect(d - 11, y - 15, 23, 13, LINE);
            for i in 0..21i32 {
                let row = (i - 6).abs().min((i - 13).abs() - 3);
                let x = d + i - 10;
                self.rect(
                    x,
                    y - 10 + row,
                    1,
                    8 - row,
                    p[if i < 6 || (10..13).contains(&i) { 3 } else { 1 }],
                );
                self.dot(x, y - 10 + row, IVORY[4]);
                if row < 1 {
                    self.dot(x, y - 9 + row, IVORY[3]);
                }
            }
            self.courses(d - 11, y - 3, 23, &[LINE, BRASS, LINE]);
            if lake {
                self.dormer(16, y - 4);
            }
        } else {
            self.slope(6, y);
            if dock {
                self.pier_flag(end, 1);
            } else if self.w > 68 {
                self.shed_dormer(end.clamp(19, self.w - 20), y - 2);
            } else {
                self.dormer(end, y - 4);
            }
            if self.is_site("MN_MINNEAPOLIS_TOOL_FLAT") {
                self.medal(c, y - 10);
            } else {
                self.trade_sign(c, y - 11);
            }
        }
    }

    pub(super) fn barn_wings(&mut self, y: i32) {
        let dairy = self.is_site("MN_FAIR_DAIRY");
        if dairy {
            for c in [self.w - 42, self.w - 19] {
                for dx in -11i32..=11 {
                    let top = 1 + dx * dx / 14;
                    let x = c + dx;
                    let band = if dx < -5 {
                        4
                    } else if dx < 4 {
                        3
                    } else {
                        2
                    };
                    self.rect(x, top, 1, self.h - top - 2, LINE);
                    if dx.abs() < 11 {
                        self.rect(x, top + 1, 1, 11 - top, SLATE[band - 1]);
                        self.rect(x, 13, 1, self.h - 17, STONE[band]);
                        for row in (14..self.h - 4).step_by(10) {
                            self.courses(x, row, 1, &[STONE[1], STONE[4]]);
                        }
                    }
                }
                self.courses(c - 11, 10, 23, &[LINE, STONE[4], BEAM]);
            }
            self.trade_sign(self.door, y - 10);
        } else {
            let x = self.w - 22;
            self.rect(x - 8, 5, 17, y - 6, LINE);
            self.rect(x - 7, 6, 15, y - 8, CEDAR[3]);
            self.skylight(x, 10);
            for d in -11i32..=11 {
                self.courses(
                    x + d,
                    1 + d.abs() / 2,
                    1,
                    &[LINE, SLATE[3], SLATE[2], SLATE[1], LINE],
                );
            }
            if self.h > 64 {
                self.cross_gable(self.door, 9, y, 18);
            } else {
                self.window(self.door - 8, 12, 17, 11, false);
            }
        }
    }
}
