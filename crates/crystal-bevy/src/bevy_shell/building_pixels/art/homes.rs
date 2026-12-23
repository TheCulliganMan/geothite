//! Distinct roof profiles for the river towns, forest, and north shore.
use super::{
    BEAM, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, Kind, LINE, LIT, PORCH, SNOW, STONE,
    Sprite, TRIM,
};

mod profiles;

impl Sprite {
    pub(super) fn cottage(&mut self, c: i32, end: i32, y: i32) {
        if self.h <= 32 {
            self.bungalow(c, end, y);
        } else if self.kind == Kind::Inn {
            self.guesthouse(c, end, y);
        } else if self.kind == Kind::Lodge {
            self.cabin(c, end, y);
        } else {
            self.townhouse(c, end, y);
        }
        self.depth = EAVE;
    }

    // The smallest homes have only twelve rows of roof. Give the potter
    // a glazed jug and the gardener a trellis without shrinking the entry.
    fn bungalow(&mut self, c: i32, end: i32, y: i32) {
        if self.w == 32 || self.is_site("MN_DULUTH_X_POINTGARDENHOME") {
            self.slope(3, y);
            for x in (5..self.w - 3).step_by(8) {
                self.greenery(x, 10 + (x / 8) % 2, 1);
            }
            self.planter(6, self.h - 1);
        } else if self.is_site("MN_DULUTH_X_POTTERYHOUSE") {
            self.slope(3, y);
            self.chimney(end);
            self.motif(
                c - 7,
                0,
                &[
                    "    oooooo    ",
                    "    o++++o    ",
                    "     o#=o     ",
                    "   oo###=oo   ",
                    "  o+####==.o  ",
                    " o+####===..o ",
                    " o++#+##+#++o ",
                    " o=###+##+==o ",
                    "  o####===.o  ",
                    "   o##===.o   ",
                    "   oooooooo   ",
                ],
                super::CLAY,
            );
        } else if self.is_site("MN_DULUTH_X_TERRACEHOME") {
            for x in 0..self.w {
                let top = if (10..35).contains(&x) { 1 } else { 4 };
                self.rect(x, top, 1, y - top + 2, self.wall[2]);
                self.courses(x, top, 1, &[LINE, self.wall[4], self.wall[3], BEAM]);
                if x % 5 == 0 {
                    self.rect(x, top + 4, 2, 4, self.wall[1]);
                }
            }
            self.courses(0, y - 2, self.w, &[LINE, self.roof[3], self.roof[1], LINE]);
            self.greenery(46, 7, 1);
        } else if self.is_site("MnR15LakeCabin") {
            self.shakes(y);
            self.sunburst(c, 7, 5);
            self.chimney(end);
        } else if self.is_site("MN_DULUTH_X_SANDHOUSE") {
            self.slope(4, y);
            for x in [12, 34, 50] {
                self.courses(x, 2, 4, &[LINE, IVORY[4], BRASS, LINE]);
            }
            self.sunburst(c, 8, 5);
        } else {
            self.slope(2, y);
            self.chimney(end);
            self.cross_gable(c, 0, y, 14);
            self.window(c - 3, 6, 7, 6, false);
        }
    }

    fn townhouse(&mut self, c: i32, end: i32, y: i32) {
        if self.is_site("MN_BRAINERD_PADDLE_HOME") {
            self.shakes(y);
            self.shed_dormer(c, y);
            self.veranda();
        } else if self.is_site("MN_BRAINERD_GROWER_HOME") {
            self.slope(9, y);
            self.winter_garden(c, y);
            self.greenery(end, y + 4, 4);
        } else if self.is_site("MN_BRAINERD_COACH_HOUSE") {
            self.slope(11, y);
            self.cross_gable(c, 1, y, 21);
            self.medal(c, y - 10);
            self.pennants_over_porch(c + 17, self.w - 2, y + 3);
        } else if self.is_site("MN_BRAINERD_QUILT_HOUSE") {
            self.slope(6, y);
            self.chimney(end);
            self.cross_gable(c, 0, y, 19);
            self.sunburst(c, y - 10, 7);
            self.veranda();
        } else if self.is_site("MN_BRAINERD_CREEL_HOME") {
            self.shakes(y);
            self.dormer(c - 8, y - 5);
            self.dormer(end - 2, y - 7);
            self.greenery(end, y + 3, 2);
        } else if self.is_site("MN_WINONA_HOME_1F") {
            self.river_cottage(c, end, y);
        } else if self.is_site("MN_DULUTH_HILL_HOUSE") {
            self.slope(10, y);
            self.turret(end, y);
            self.cross_gable(c, 2, y, 16);
            self.veranda();
        } else if self.is_site("MN_MINNEAPOLIS_MILL_WORKERS_HOUSE") {
            self.row_house(y);
        } else if self.is_site("MN_MINNEAPOLIS_GARDENERS_HOME")
            || self.is_site("MN_DULUTH_X_HILLGARDENHOUSE")
            || self.is_site("MN_MINNEAPOLIS_GARDEN_FLAT")
        {
            self.slope(9, y);
            if self.is_site("MN_MINNEAPOLIS_GARDEN_FLAT") {
                self.shed_dormer(c, y);
                self.greenery(c + 14, y, 3);
                self.greenery(c - 15, y + 2, 2);
                self.veranda();
            } else {
                self.winter_garden(c, y);
                if self.is_site("MN_DULUTH_X_HILLGARDENHOUSE") {
                    self.chimney(end);
                    self.veranda();
                }
            }
            self.greenery(end, y + 4, 4);
        } else if self.is_site("MN_MINNEAPOLIS_COOPERATIVE_FLAT")
            || self.is_site("MN_ROCHESTER_CLERK_HOUSE")
            || self.is_site("MN_MINNEAPOLIS_MILL_FOREMAN_HOME")
        {
            self.brownstone(c, y);
            if self.is_site("MN_MINNEAPOLIS_MILL_FOREMAN_HOME") {
                self.oriel(end, y);
            }
        } else if self.is_site("MN_MINNEAPOLIS_ARRIVAL_INFO")
            || self.is_site("MN_DULUTH_X_TRAININGANNEX")
        {
            self.slope(8, y);
            for x in (15..self.w - 8).step_by(25) {
                if x.abs_diff(c) > 26 {
                    self.dormer(x, y - 6);
                }
            }
            self.cross_gable(c, 0, y, 23);
            self.medal(c, y - 10);
            self.veranda();
            if self.w > 96 {
                self.pennants_over_porch(c + 22, self.w - 7, 31);
            }
        } else if self.is_site("MN_BEMIDJI_HERITAGE_HOUSE") {
            self.slope(13, y);
            self.cross_gable(c, 1, y, 18);
            self.cross_gable(end, 8, y, 12);
            if self.w > 80 {
                self.dormer(self.w / 2 - 5, y - 7);
            }
            self.veranda();
        } else if self.is_site("MN_DULUTH_X_FOREMANHOME") || self.is_site("MN_BEMIDJI_SHELF_HOUSE")
        {
            self.slope(8, y);
            self.chimney(end);
            self.shed_dormer(c, y);
            self.veranda();
        } else if self.is_site("MN_SPX_TRANSIT_HERITAGE_HOUSE") {
            self.shakes(y);
            self.roundel(c, y - 10);
            self.oriel(end, y);
        } else if self.is_site("MN_ROCHESTER_PATIENT_HOUSE") {
            self.slope(4, y);
            self.dormer(c, y - 4);
            self.dormer(end - 3, y - 8);
            self.veranda();
            self.greenery(end - 5, y + 3, 1);
        } else {
            self.slope(13, y);
            self.chimney(end);
            self.cross_gable(c, 1, y, 22);
            if self.seed.is_multiple_of(2) {
                self.roundel(c, y - 10);
            } else {
                self.veranda();
            }
        }
    }

    fn cabin(&mut self, c: i32, end: i32, y: i32) {
        let w = self.w;
        if self.door < 0
            || self.is_site("MN_TALL_TALE_FOREST_GATE")
            || self.is_site("MN_R19_DETROIT_GATE")
        {
            let center = w / 2;
            self.shakes(y);
            for x in [10, w - 11] {
                self.rect(x - 3, 10, 7, y - 5, BEAM);
                self.rect(x - 2, 10, 3, y - 7, CEDAR[3]);
                self.courses(x - 5, 8, 11, &[LINE, CEDAR[4], CEDAR[2], LINE]);
            }
            self.cross_gable(center, 0, y, 19);
            self.medal(center, y - 10);
            self.veranda();
        } else if self.is_site("MN_NORTH_SHORE_SMOKEHOUSE") {
            self.shakes(y);
            for x in [end - 7, end + 3] {
                self.chimney(x);
            }
            self.motif(
                c - 8,
                y - 12,
                &[
                    "    ooooo     o",
                    "  oo++++#oo  o#o",
                    " o+#o#####ooo##o",
                    "o###o====###==.o",
                    " o=====..ooo==.o",
                    "  oo...oo   o=o",
                    "    ooo      o",
                ],
                [LINE, BEAM, BRASS, GOLD, IVORY[4]],
            );
        } else if self.is_site("MN_BRAINERD_RANGER_STATION")
            || self.is_site("MN_WINONA_FIELD_STATION")
            || self.is_site("MN_DULUTH_X_HILLRANGER")
            || self.is_site("MN_R12_RANGER_HUT")
        {
            if self.is_site("MN_BRAINERD_RANGER_STATION") {
                self.shakes(y);
                self.medal(c, y - 11);
            } else {
                self.slope(8, y);
                self.trade_sign(c, y - 11);
            }
            self.watchtower(end, y);
            if w >= 96 {
                self.dormer(if c == 40 { 14 } else { 52 }, y - 5);
            }
            self.veranda();
        } else if self.is_site("MN_DULUTH_X_BEACHSHELTER")
            || self.is_site("MN_MINNEAPOLIS_LAKE_CABIN")
        {
            self.shakes(y);
            self.sunburst(c, y - 12, 9);
            self.veranda();
            self.pennants_over_porch(5, w - 6, y - 3);
            if w >= 96 {
                self.dormer(21, y - 8);
            }
        } else if self.is_site("MN_RAINY_RIVER_WARMING_HUT") {
            self.warming_hut(c, y);
        } else if self.is_site("MnR06NeedleCabin")
            || self.is_site("MN_BEMIDJI_NORTH_HOUSE")
        {
            self.slope(12, y);
            self.chimney(end);
            self.timber_frame(c, y);
            if w >= 90 {
                self.trade_sign(end, y - 9);
            }
        } else if self.is_site("MN_BOUNDARY_WATERS_SURVEY_SHELTER")
            || self.is_site("MN_RYANS_HOUSE")
        {
            self.shakes(y);
            self.chimney(end);
            if self.is_site("MN_RYANS_HOUSE") {
                self.roundel(c, y - 10);
            } else {
                self.dormer(c, y - 2);
            }
        } else {
            self.slope(if self.h == 48 { 5 } else { 10 }, y);
            self.chimney(end);
            self.chalet(c, y);
            if w >= 80 {
                self.trade_sign(end, y - 10);
            }
            if self.h > 48 {
                self.veranda();
            }
        }
    }

    fn warming_hut(&mut self, c: i32, y: i32) {
        self.roof = super::BERRY;
        self.slope(8, y);
        self.chimney(81);
        self.timber_frame(c, y);
        // A warm bank of glass over the wood stove and two striped snow poles
        // distinguish the refuge from a private cabin even in the daylight.
        self.rect(40, 37, 43, 30, LINE);
        for i in 0..4 {
            let x = 42 + i * 10;
            self.rect(x, 39, 9, 25, BRASS | LIT);
            self.rect(x + 1, 40, 7, 22, GOLD | LIT);
            self.rect(x + 1, 43, 3, 14, IVORY[4] | LIT);
            self.rect(x, 47, 9, 2, BEAM);
            if self.night {
                self.fixtures.pane(x, 39, 9, 25);
            }
        }
        self.courses(38, 64, 47, &[LINE, SNOW, ICE, BEAM, LINE]);
        self.rect(59, 47, 4, 11, LINE);
        self.rect(54, 55, 14, 10, LINE);
        self.motif(56, 56, &[
            "    +     ", "    #     ", "  + ##    ", "  # ## #  ",
            " ##+###=# ", " =#+##+=# ", " ==##=##= ", "  ======  ",
        ], [LINE, BEAM, super::BERRY[2] | LIT, BRASS | LIT, IVORY[4] | LIT]);
        self.fixtures.eave = Some(y + 2);
        for x in [5, 90] {
            self.rect(x - 2, 36, 5, 55, LINE);
            for i in 0..9 {
                self.rect(x - 1, 36 + 6 * i, 3, 6, if i % 2 == 0 { SNOW } else { super::BERRY[2] });
            }
            self.lantern(x, 29);
            self.courses(x - 3, 88, 7, &[SNOW, ICE, BEAM]);
        }
    }

    // The river hotel has two oriels. The hillside hostel stretches a row
    // of lanterns between its dormers, and the lookout has a glazed tower.
    fn guesthouse(&mut self, c: i32, end: i32, y: i32) {
        let w = self.w;
        if self.is_site("MN_BOUNDARY_ROOT_BEER_CABIN") {
            self.shakes(y);
            self.motif(
                end - 14,
                3,
                &[
                    "   ooo ooo     ",
                    " oo+++o+++o    ",
                    "o++#++++#+o    ",
                    "o####+####ooo  ",
                    " o======.o++o  ",
                    " o+==#==.o  o  ",
                    " o+==#==.o  o  ",
                    " o+==#==.o  o  ",
                    " o+==#==.oooo  ",
                    " o.......o     ",
                    " o+++++++o     ",
                    " ooooooooo     ",
                ],
                [LINE, BEAM, BRASS, GOLD, SNOW],
            );
        } else if self.is_site("MN_MINNEAPOLIS_RIVER_INN") {
            self.slope(8, y);
            self.turret(14, y);
            self.turret(w - 15, y);
            self.shed_dormer(w / 2 - 11, y);
            self.cross_gable(c, 1, y, 19);
        } else if self.is_site("MN_DULUTH_X_HILLSIDEHOSTEL_1F") {
            self.shakes(y);
            for x in [15, 66, 90, 114] {
                self.dormer(x, y - 6);
            }
            self.pennants_over_porch(4, w - 5, y);
        } else if self.is_site("MN_DULUTH_X_LOOKOUTLODGE_1F") {
            self.slope(10, y);
            self.watchtower(end, y);
            self.chimney(12);
            self.cross_gable(c, 1, y, 22);
        } else {
            self.slope(11, y);
            self.cross_gable(c, 1, y, 21);
            self.turret(end, y);
        }
        self.veranda();
        self.medal(c, y - 10);
    }

    fn roundel(&mut self, c: i32, y: i32) {
        // Wheel window with alternating stained glass.
        for dx in -8i32..=8 {
            for dy in -8i32..=8 {
                let rr = dx * dx + dy * dy;
                let spoke = dx == 0 || dy == 0 || dx.abs() == dy.abs();
                let glass = if self.night {
                    if dy < 0 { GOLD | LIT } else { BRASS | LIT }
                } else if dx * dy < 0 {
                    COPPER[2]
                } else {
                    COPPER[3]
                };
                let ink = match rr {
                    0..=2 => GOLD | LIT,
                    3..=29 if !spoke => glass,
                    39..=54 if dx + dy < 1 => IVORY[4],
                    39..=54 => BRASS,
                    _ if rr <= 68 => LINE,
                    _ => continue,
                };
                self.dot(c + dx, y + dy, ink);
            }
        }
    }

    fn chalet(&mut self, c: i32, y: i32) {
        let r = c.min(self.w - c - 1).min(27);
        self.depth = PORCH;
        self.cross_gable(c, 1, y, r);
        if self.h > 48 && self.seed % 3 != 2 {
            self.roundel(c, y - 10);
        }
        // Tapered verge boards and log ends stand clear of the roof behind.
        for side in [-1, 1] {
            for i in 0..r {
                let x = c + side * i;
                let top = 1 + i * (y - 2) / r;
                let edge = if self.snow {
                    SNOW
                } else if side < 0 {
                    self.roof[4]
                } else {
                    self.roof[3]
                };
                self.courses(x, top, 1, &[LINE, edge, self.roof[2], self.roof[1], LINE]);
                if self.snow {
                    self.courses(x, top, 1, &[SNOW, SNOW, ICE]);
                }
            }
            for j in 0..7 {
                self.rect(c + side * (r - 7 - j), y - 2, 1, 8 - j, BEAM);
                self.dot(c + side * (r - 7 - j), y + 4 - j, CEDAR[4]);
            }
        }
        self.depth = EAVE;
    }

    pub(super) fn shed_dormer(&mut self, c: i32, y: i32) {
        let p = self.roof;
        self.depth = PORCH;
        self.rect(c - 16, y - 17, 33, 19, LINE);
        self.rect(c - 15, y - 16, 31, 17, self.wall[2]);
        for dx in [-10, 0, 10] {
            self.window(c + dx - 4, y - 13, 9, 11, false);
        }
        for dx in -19i32..=19 {
            let top = y - 22 + (dx.abs() - 13).max(0);
            let x = c + dx;
            self.rect(x, top, 1, y - 13 - top, LINE);
            self.rect(
                x,
                top + 1,
                1,
                y - 16 - top,
                p[if dx % 5 == 1 { 1 } else { 2 }],
            );
            self.dot(x, top + 1, p[4]);
        }
        self.courses(c - 18, y - 16, 37, &[LINE, p[3], p[0]]);
        self.courses(c - 16, y, 33, &[LINE, self.wall[4], BEAM]);
        if self.snow {
            self.drift(c - 13, y - 22, 27);
            self.drift(c - 17, y - 16, 35);
        }
        self.depth = EAVE;
    }

    fn oriel(&mut self, c: i32, y: i32) {
        let p = if self.wall == super::BRICK {
            COPPER
        } else {
            self.roof
        };
        self.depth = PORCH;
        for dx in -12i32..=12 {
            let face = match dx {
                -12 | 12 | -8 | 8 => LINE,
                -11..=-9 => self.wall[4],
                -7..=7 => self.wall[3],
                _ => self.wall[2],
            };
            let bevel = (dx.abs() - 8).max(0) / 2;
            self.rect(c + dx, y - 14, 1, self.h - y + 13 - bevel, face);
            self.courses(
                c + dx,
                self.h - 5 - bevel,
                1,
                &[LINE, STONE[3], STONE[2], STONE[1], LINE],
            );
        }
        self.window(c - 6, self.h - 23, 13, 14, !self.snow);
        for dx in [-11, 9] {
            self.rect(c + dx, self.h - 23, 3, 14, LINE);
            self.rect(
                c + dx + 1,
                self.h - 22,
                1,
                11,
                if self.night { BRASS | LIT } else { COPPER[3] },
            );
        }
        self.turret(c, y);
        // Bell roof. Wide lower courses flare out over two tiers of windows.
        for j in 0..=16 {
            let r = 1 + (j * 7 + j * j) / 27;
            for dx in -r..=r {
                let ink = match dx * 8 / r {
                    -8 | 8 => LINE,
                    -7..=-4 if j % 4 != 0 => p[4],
                    -3..=-1 => p[3],
                    0 => p[1],
                    1..=4 if j % 4 != 0 => p[2],
                    _ => p[1],
                };
                self.dot(c + dx, j + 1, ink);
            }
        }
        self.courses(c - 13, 17, 27, &[LINE, p[4], p[2], LINE]);
        self.courses(c - 1, 0, 3, &[LINE, GOLD, BRASS, LINE]);
        self.courses(c - 13, y + 2, 27, &[LINE, IVORY[4], p[2], p[0], LINE]);
        if self.snow {
            self.drift(c - 12, 17, 25);
        }
        self.depth = EAVE;
    }

    fn veranda(&mut self) {
        let (w, h) = (self.w, self.h);
        let y = h - 27;
        let p = self.roof;
        self.depth = TRIM;
        for x in [4, w - 9] {
            for (dx, shade) in [0, 4, 3, 1, 0].into_iter().enumerate() {
                self.rect(x + dx as i32, y + 3, 1, 22, CEDAR[shade]);
            }
            self.courses(x - 1, y + 4, 7, &[LINE, CEDAR[3], BEAM]);
        }
        self.depth = PORCH;
        for x in 1..w - 1 {
            let shift = (4 - x.min(w - 1 - x)).max(0);
            self.rect(x, y - 3 + shift, 1, 7 - shift, LINE);
            self.rect(
                x,
                y - 2 + shift,
                1,
                4 - shift,
                p[if x % 8 == 0 { 1 } else { 2 }],
            );
            self.dot(x, y - 2 + shift, p[3]);
            if x % 5 == 2 {
                self.dot(x, y + 2, BRASS);
            }
        }
        self.courses(1, y + 1, w - 2, &[p[1], p[0], BEAM]);
        if self.snow {
            self.drift(2, y - 3, w - 4);
        }
        self.depth = EAVE;
    }
}
