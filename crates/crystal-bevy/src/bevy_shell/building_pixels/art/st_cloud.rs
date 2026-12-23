//! St. Cloud. The cutter's porch, shop samples and campus colonnade use
//! the same flecked pink granite. Keep the working doors on the shared sill.

use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, LIGHT, LINE, LIT, PINE,
    PLUM, PORCH, SLATE, SNOW, STONE, Sprite, TRIM,
};

impl Sprite {
    pub(super) fn st_cloud(&mut self) -> bool {
        if self.is_site("MN_ST_CLOUD_CAMPUS_LIBRARY") {
            self.campus_library();
        } else if self.is_site("MN_ST_CLOUD_STUDENT_FLAT") {
            self.student_flat();
        } else if self.is_site("MN_ST_CLOUD_STONE_WORKS") {
            self.stone_works();
        } else if self.is_site("MN_ST_CLOUD_RIVER_CAFE") {
            self.river_cafe();
        } else if self.is_site("MN_ST_CLOUD_DEPOT_DUPLEX") {
            self.depot_duplex();
        } else if self.is_site("MN_ST_CLOUD_CUTTER_HOME") {
            self.cutter_home();
        } else if self.is_site("MN_ST_CLOUD_BRIDGE_HOUSE") {
            self.bridge_house();
        } else {
            return false;
        }
        self.entry(self.double);
        true
    }

    fn granite_post(&mut self, x: i32, top: i32) {
        self.rect(x, top, 7, 62 - top, LINE);
        self.rect(x + 1, top, 5, 61 - top, STONE[2]);
        self.rect(x + 1, top, 2, 60 - top, STONE[3]);
        for y in (top + 4..57).step_by(6) {
            self.rect(x + 1, y, 5, 1, STONE[1]);
            self.dot(x + 2, y + 2, STONE[4]);
            self.dot(x + 4, y + 3, STONE[1]);
        }
        for y in [top, 57] {
            self.courses(x - 1, y, 9, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        }
    }

    // Raised copper pediment and an open book above the reading room.
    fn campus_library(&mut self) {
        self.roof = COPPER;
        self.wall = STONE;
        self.front(23);
        self.slope(7, 23);
        for dx in -28i32..=28 {
            let y = dx.abs() * 2 / 3;
            self.rect(self.door + dx, y, 1, 24 - y, COPPER[1]);
            let rim = if self.snow { SNOW } else { COPPER[4] };
            self.courses(
                self.door + dx,
                y,
                1,
                &[LINE, rim, COPPER[2], LINE, STONE[3]],
            );
        }
        for dx in -12i32..=12 {
            let x = self.door + dx;
            let y = 10 + (dx.abs() - 7).pow(2) / 15;
            self.rect(x, y, 1, 11, LINE);
            if dx != 0 && dx.abs() < 12 {
                self.rect(x, y + 1, 1, 7, LIGHT | LIT);
                self.courses(x, y + 8, 1, &[BRASS, GOLD]);
                if (3..=9).contains(&dx.abs()) {
                    self.courses(x, y + 3, 1, &[STONE[2], LIGHT | LIT, STONE[2]]);
                }
            }
        }
        self.courses(1, 24, 94, &[LINE, STONE[4], STONE[2], BEAM, LINE]);
        self.depth = TRIM;
        self.rect(8, 29, 79, 30, STONE[2]);
        for x in [11, 26, 73] {
            self.window(x, 33, 12, 22, false);
            self.display(x, 54, 12);
        }
        self.window(50, 31, 13, 7, false);
        for x in [3, 39, 66, 86] {
            self.granite_post(x, 27);
        }
        self.courses(37, 26, 38, &[LINE, LIGHT, STONE[3], BEAM]);
    }

    // North-light sawteeth over the engraving floor. Cut blocks at center,
    // a slab suspended from the overhead travelling beam at right.
    fn stone_works(&mut self) {
        self.roof = SLATE;
        self.wall = BRICK;
        self.front(25);
        // The railway pier occupies the last sixteen pixels behind the eave.
        for x in [3, 28, 53] {
            for dx in 0..25 {
                let y = 20 - dx * 3 / 4;
                let pane = if dx % 6 == 0 { SLATE[0] } else { COPPER[2] };
                self.rect(x + dx, y, 1, 25 - y, pane);
                self.courses(x + dx, y, 1, &[LINE, SLATE[4], SLATE[2], LINE, COPPER[4]]);
                if self.snow {
                    self.courses(x + dx, y, 1, &[SNOW, SNOW]);
                }
            }
            self.rect(x + 22, 4, 3, 21, SLATE[0]);
            self.rect(x + 23, 4, 1, 20, SLATE[2]);
        }
        self.courses(1, 24, 94, &[LINE, SLATE[3], SLATE[1], LINE]);
        self.depth = TRIM;
        for x in [7, 34, 53, 72] {
            self.window(x, 32, 16, 23, false);
        }
        self.depth = PORCH;
        for (x, y) in [(35, 49), (52, 49), (43, 39)] {
            self.rect(x, y, 19, 11, LINE);
            self.rect(x + 1, y + 1, 17, 9, STONE[2]);
            self.courses(x + 1, y + 1, 17, &[STONE[4], STONE[3]]);
            self.rect(x + 14, y + 3, 4, 7, STONE[1]);
            for dx in [2, 5, 9, 11] {
                self.dot(x + dx, y + 4 + dx % 4, STONE[1]);
                self.dot(x + dx + 1, y + 5 + dx % 4, STONE[4]);
            }
        }
        self.courses(34, 28, 60, &[LINE, GOLD, CLAY[2], BEAM, LINE]);
        self.courses(74, 31, 10, &[LINE, BRASS, GOLD, LINE]);
        for dx in -8i32..=8 {
            self.dot(79 + dx, 35 + dx.abs(), LINE);
        }
        self.rect(69, 43, 21, 13, LINE);
        self.rect(70, 44, 19, 11, STONE[3]);
        self.courses(72, 46, 15, &[STONE[1], STONE[4]]);
        self.courses(74, 50, 11, &[STONE[1], STONE[4]]);
        for x in [71, 87] {
            self.rect(x, 43, 2, 13, SLATE[0]);
        }
    }

    // A red canvas valance and a steaming coffee cup above the bread case.
    fn river_cafe(&mut self) {
        self.roof = BERRY;
        self.wall = IVORY;
        self.front(28);
        self.slope(4, 28);
        self.chimney(15);
        self.motif(
            30,
            6,
            &[
                "     +   +   +     ",
                "    +   +   +      ",
                "     +   +   +     ",
                "   oooooooooooo    ",
                " oo++++++++++++oo  ",
                " o+oooooooooooo+oo ",
                " o#+..........+#++o",
                " o##++++++++++#oo#o",
                " o##++++++++++#oo#o",
                " o=##++++++++#=##o ",
                "  o=##++++++##ooo  ",
                "   o=########o     ",
                "ooooo========oooooo",
                " o##++++++++++++#o ",
                "  ooooooooooooooo  ",
            ],
            [LINE, BEAM, BRASS, IVORY[3], LIGHT | LIT],
        );
        self.depth = PORCH;
        for x in 2i32..62 {
            let cloth = if (x - 2) / 6 % 2 == 0 { BERRY } else { IVORY };
            let hem = 39 - ((x - 2) % 6 - 2).abs() / 2;
            self.rect(x, 29, 1, hem - 29, cloth[3]);
            self.courses(x, 29, 1, &[LINE, cloth[4]]);
            self.courses(x, hem - 2, 1, &[cloth[2], cloth[1], LINE]);
        }
        if self.snow {
            self.drift(3, 30, 58);
        }
    }

    // Brick walk-up with a stepped parapet and a shared iron balcony.
    fn student_flat(&mut self) {
        self.roof = PLUM;
        self.wall = BRICK;
        self.front(9);
        for x in 2i32..62 {
            let y = (x - 32).abs() / 11 * 3;
            self.rect(x, y, 1, 12 - y, BRICK[2]);
            let cap = if self.snow { SNOW } else { STONE[4] };
            self.courses(x, y, 1, &[LINE, cap, STONE[2], BEAM]);
        }
        self.courses(1, 9, 62, &[LINE, PLUM[3], PLUM[1], LINE]);
        self.pennants_over_porch(6, 57, 9);
        self.depth = PORCH;
        for x in (7..58).step_by(5) {
            self.rect(x, 27, 2, 8, LINE);
            self.dot(x, 26, GOLD);
        }
        self.courses(6, 27, 53, &[SLATE[3], LINE]);
        self.courses(4, 34, 56, &[LINE, STONE[3], STONE[1], LINE]);
        self.greenery(43, 35, 2);
    }

    // Twin upstairs bays over a single covered stoop.
    fn depot_duplex(&mut self) {
        self.roof = PINE;
        self.wall = IVORY;
        self.front(26);
        self.slope(6, 26);
        self.chimney(31);
        for x in [16, 45] {
            self.cross_gable(x, 1, 26, 14);
        }
        self.depth = PORCH;
        for x in [4, 35, 56] {
            self.rect(x, 36, 4, 25, LINE);
            self.rect(x + 1, 36, 2, 23, CEDAR[3]);
            self.courses(x - 1, 54, 6, &[LINE, LIGHT, CEDAR[2], CEDAR[1], LINE]);
        }
        self.courses(
            1,
            33,
            62,
            &[LINE, PINE[4], PINE[2], PINE[1], LINE, IVORY[4], BEAM],
        );
        for x in (4..60).step_by(6) {
            self.courses(x, 38, 3, &[CEDAR[2], BEAM, LINE]);
        }
    }

    fn cutter_home(&mut self) {
        self.roof = CLAY;
        self.wall = STONE;
        self.front(29);
        self.slope(7, 29);
        self.chimney(51);
        self.cross_gable(24, 1, 29, 21);
        self.depth = TRIM;
        for x in [2, 34, 55] {
            self.granite_post(x, 36);
        }
        self.depth = EAVE;
        for dx in -20i32..=20 {
            let y = 32 + dx.abs() / 4;
            self.courses(22 + dx, y, 1, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        }
        self.courses(20, 32, 5, &[LINE, STONE[4], BRASS, GOLD, BEAM, LINE]);
    }

    // The tender's glazed lookout sits on an exposed diagonal truss.
    fn bridge_house(&mut self) {
        self.roof = COPPER;
        self.wall = IVORY;
        self.front(27);
        self.slope(7, 27);
        self.dormer(17, 21);
        self.turret(44, 27);
        self.depth = PORCH;
        for x in 3i32..61 {
            let y = 32 + ((x - 3) % 12 - 6).abs();
            self.rect(x, 31, 1, 9, COPPER[1]);
            self.courses(x, y, 1, &[IVORY[3], CEDAR[2], BEAM]);
        }
        for y in [30, 38] {
            self.courses(2, y, 60, &[LINE, COPPER[4], LINE]);
        }
    }
}
