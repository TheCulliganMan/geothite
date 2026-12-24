//! Lake-facing homes. Work dries on the upstairs galleries and the open
//! porches shelter the same oak doors and lamps as the rest of the city.

use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT,
    PINE, PLUM, PORCH, SLATE, SNOW, STONE, Sprite, TRIM,
};

impl Sprite {
    pub(super) fn duluth_home(&mut self) -> bool {
        if self.h != 64 {
            return false;
        }
        if self.is_site("MN_DULUTH_WEAVER_HOME") {
            self.weaver_home();
        } else if self.is_site("MN_DULUTH_PRINT_FLAT") {
            self.print_flat();
        } else if self.is_site("MN_DULUTH_ORCHARD_HOUSE") {
            self.orchard_house();
        } else if self.is_site("MN_DULUTH_LAKEVIEW_FLAT") {
            self.lakeview_flat();
        } else if self.is_site("MN_DULUTH_PILOT_HOUSE") {
            self.pilot_house();
        } else if self.is_site("MN_DULUTH_BICYCLE_HOUSE") {
            self.bicycle_house();
        } else if self.is_site("MN_DULUTH_CLOCKMAKER_HOME") {
            self.clockmaker_home();
        } else if self.is_site("MN_DULUTH_RAIL_FLAT") {
            self.rail_flat();
        } else if self.is_site("MN_DULUTH_MUSIC_HOUSE") {
            self.music_house();
        } else if self.is_site("MN_DULUTH_GLASS_HOUSE") {
            self.glass_house();
        } else if self.is_site("MN_DULUTH_X_POTTERYHOUSE") {
            self.pottery_house();
        } else if self.is_site("MN_DULUTH_HISTORY_HOUSE") {
            self.history_house();
        } else {
            return false;
        }
        self.entry(self.double);
        if self.door + 8 == self.w {
            // The pilot enters at the east lot line. Turn the jamb inwards
            // so the complete sixteen-pixel threshold stays on the warp.
            self.depth = TRIM;
            self.rect(self.w - 2, 47, 1, 13, IVORY[2]);
            self.rect(self.w - 1, 46, 1, 14, LINE);
        }
        true
    }

    // Timber porch on tapered piers, with a deep rail to catch the snow.
    fn lake_porch(&mut self, posts: &[i32]) {
        self.depth = PORCH;
        for &x in posts {
            self.rect(x - 2, 36, 5, 24, LINE);
            self.rect(x - 1, 36, 3, 20, IVORY[2]);
            self.rect(x - 1, 37, 2, 19, IVORY[4]);
            self.courses(x - 3, 54, 7, &[LINE, STONE[4], STONE[2], STONE[2], STONE[1], LINE]);
            for i in 0..4 {
                self.rect(x - 1 - i, 42 - i, 3 + 2 * i, 1, IVORY[3]);
            }
        }
        let p = self.roof;
        let cap = if self.snow { SNOW } else { p[4] };
        self.courses(1, 33, self.w - 2, &[LINE, cap, p[2], p[1], LINE, IVORY[4], BEAM]);
    }

    fn lake_rail(&mut self, left: i32, right: i32, y: i32) {
        self.depth = PORCH;
        for x in (left + 1..right).step_by(4) {
            self.rect(x, y, 2, 9, LINE);
            self.rect(x, y + 2, 1, 6, self.wall[4]);
        }
        self.courses(left, y, right - left, &[LINE, self.wall[4], BEAM]);
        self.courses(left, y + 8, right - left, &[LINE, self.roof[3], self.roof[1], LINE]);
    }

    fn weaver_home(&mut self) {
        self.roof = PLUM;
        self.wall = IVORY;
        self.front(12);
        self.slope(2, 12);
        self.chimney(48);
        self.lake_porch(&[5, 36, 57]);
        self.lake_rail(4, 59, 25);
        // Wool rug folded over the rail, with a cream fringe.
        self.rect(11, 24, 21, 15, LINE);
        for x in 0i32..19 {
            for y in 0i32..13 {
                let d = (x - 9).abs() + (y - 6).abs();
                let ink = match (x, y, d) {
                    (0 | 18, _, _) | (_, 1 | 11, _) | (_, _, 5) => IVORY[4],
                    (_, _, 0..=2) => GOLD,
                    (_, _, 3..=4) => PLUM[1],
                    _ => BERRY[2],
                };
                self.dot(12 + x, 25 + y, ink);
            }
            if x % 2 == 0 {
                self.rect(12 + x, 38, 1, 2, IVORY[4]);
            }
        }
    }

    fn print_flat(&mut self) {
        self.roof = SLATE;
        self.wall = BRICK;
        self.front(26);
        self.slope(3, 26);
        // Sloping north-light glazing over the print bench.
        for y in 0..15 {
            let left = 16 - y / 3;
            self.rect(left, 7 + y, 64 - 2 * left, 1, LINE);
            for x in left + 1..63 - left {
                let pane = match x % 8 {
                    0 => LINE,
                    1 => SLATE[3],
                    _ if y == 0 || (x + y) % 15 <= 1 => COPPER[4],
                    _ if y < 7 => COPPER[3],
                    _ => COPPER[2],
                };
                self.dot(x, 7 + y, pane);
            }
        }
        self.courses(10, 21, 44, &[LINE, SLATE[4], SLATE[1], LINE]);
        self.depth = TRIM;
        self.rect(6, 29, 48, 1, BEAM);
        for (x, color) in [(9, LAKE), (22, CLAY), (35, PINE)] {
            self.rect(x, 30, 11, 10, LINE);
            self.rect(x + 1, 30, 9, 9, IVORY[4]);
            for dx in -3i32..=3 {
                let h = 5 - dx.abs();
                self.rect(x + 5 + dx, 38 - h, 1, h, color[2]);
            }
            self.dot(x + 8, 32, BERRY[2]);
            self.courses(x + 4, 28, 2, &[BEAM, CEDAR[4], BEAM]);
        }
    }

    fn orchard_house(&mut self) {
        self.roof = CLAY;
        self.wall = IVORY;
        self.front(30);
        self.slope(7, 30);
        self.cross_gable(21, 1, 30, 19);
        self.depth = PORCH;
        // The fruit tree is trained against the sunny end of the house.
        self.rect(47, 15, 4, 44, BEAM);
        self.rect(48, 15, 1, 42, CEDAR[3]);
        for y in [17, 25, 33] {
            self.courses(36, y, 25, &[BEAM, CEDAR[3], LINE]);
            for x in [39, 47, 55] {
                self.greenery(x + y % 3, y + 1, 2);
                if !self.snow {
                    self.rect(x, y - 3, 3, 3, BERRY[2]);
                    self.dot(x, y - 3, BERRY[4]);
                    self.dot(x + 1, y - 4, BEAM);
                }
            }
        }
        self.courses(6, 36, 30, &[LINE, CLAY[4], CLAY[2], BEAM, LINE]);
    }

    fn lakeview_flat(&mut self) {
        self.roof = SLATE;
        self.wall = STONE;
        self.front(10);
        // Stepped brownstone coping on the high side of the street.
        for x in 1..63 {
            let top = (x / 16) * 2;
            let cap = if self.snow { SNOW } else { STONE[4] };
            self.rect(x, top, 1, 14 - top, BRICK[2]);
            self.courses(x, top, 1, &[LINE, cap, STONE[2], BEAM]);
            if x % 4 < 2 {
                self.courses(x, top + 4, 1, &[BRICK[4], BRICK[1]]);
            }
        }
        self.courses(1, 10, 62, &[LINE, STONE[4], STONE[2], SLATE[1]]);
        self.depth = TRIM;
        for x in [3, 30, 56] {
            self.rect(x, 13, 5, 20, BRICK[2]);
            self.rect(x, 13, 1, 19, BRICK[4]);
            self.rect(x + 4, 13, 1, 19, BRICK[1]);
            self.courses(x - 1, 30, 7, &[LINE, STONE[4], STONE[2], LINE]);
        }
        for (x, h, stone) in [(14, 4, CLAY), (20, 7, PLUM), (25, 5, COPPER)] {
            self.rect(x, 32 - h, 5, h, LINE);
            self.rect(x + 1, 31 - h, 3, h, stone[2]);
            self.rect(x + 1, 32 - h, 1, h - 2, stone[4]);
        }
        self.courses(8, 32, 23, &[LINE, STONE[4], STONE[2], BEAM]);
    }

    fn pilot_house(&mut self) {
        self.roof = LAKE;
        self.wall = IVORY;
        self.front(29);
        self.slope(9, 29);
        self.pier_flag(56, 2);
        // Enclosed watch deck with glazing right around both corners.
        self.rect(10, 8, 37, 20, LINE);
        self.rect(11, 8, 35, 19, IVORY[3]);
        for x in [12, 20, 28, 36] {
            self.window(x, 10, 8, 12, false);
        }
        for dx in -22i32..=22 {
            let y = 1 + dx.abs() / 4;
            self.rect(28 + dx, y, 1, 9 - y, LAKE[1]);
            self.courses(28 + dx, y, 1, &[LINE, LAKE[4], LAKE[2], LINE]);
        }
        self.lake_rail(5, 52, 21);
        self.courses(3, 35, 61, &[LINE, IVORY[4], LAKE[2], LAKE[1], LINE]);
        for x in [7, 25, 43] {
            self.rect(x, 39, 3, 21, LINE);
            self.rect(x + 1, 39, 1, 19, IVORY[4]);
        }
    }

    fn bicycle_house(&mut self) {
        self.roof = PINE;
        self.wall = CEDAR;
        self.front(12);
        self.slope(3, 12);
        self.chimney(10);
        self.lake_rail(3, 43, 26);
        // The bicycle is stored on the west balcony, clear of the door.
        self.motif(
            9,
            18,
            &[
                "               oooo   ",
                "     oooo      o  o   ",
                "       #       #      ",
                "       #+++++++#      ",
                "  ooo + #    +  #ooo  ",
                " o...+o #   +  o.#..o ",
                "o...+..o # +  o..#...o",
                "o..+++++++o   o...#..o",
                "o......o      o......o",
                " o....o        o....o ",
                "  oooo          oooo  ",
            ],
            [LINE, SLATE[3], BEAM, BERRY[3], GOLD],
        );
        self.courses(3, 30, 40, &[LINE, PINE[4], PINE[2], PINE[1], LINE]);
        for x in [5, 37] {
            self.rect(x, 35, 4, 24, PINE[0]);
            self.rect(x + 1, 35, 2, 23, PINE[3]);
        }
    }

    fn clockmaker_home(&mut self) {
        self.roof = CLAY;
        self.wall = BRICK;
        self.front(28);
        self.slope(8, 28);
        self.dormer(48, 22);
        // Small clock inset into a round-headed dormer.
        for dx in -15i32..=15 {
            let top = 1 + dx * dx / 15;
            self.rect(self.door + dx, top, 1, 33 - top, CEDAR[1]);
            self.courses(self.door + dx, top, 1, &[LINE, CLAY[4], CLAY[2], BEAM, LINE]);
        }
        for dx in -10i32..=10 {
            for dy in -10i32..=10 {
                let ink = match dx * dx + dy * dy {
                    0..=39 => IVORY[4],
                    40..=55 if dx == 0 || dy == 0 => LINE,
                    40..=55 => IVORY[3],
                    56..=67 | 85..=100 => LINE,
                    68..=84 => GOLD,
                    _ => continue,
                };
                self.dot(self.door + dx, 18 + dy, ink);
            }
        }
        self.rect(self.door, 13, 1, 6, LINE);
        self.rect(self.door, 18, 4, 1, LINE);
        self.dot(self.door, 18, BRASS);
        self.courses(7, 31, 35, &[LINE, CEDAR[4], CEDAR[2], BEAM, LINE]);
    }

    fn rail_flat(&mut self) {
        self.roof = COPPER;
        self.wall = BRICK;
        self.front(14);
        self.slope(2, 14);
        self.chimney(48);
        self.depth = PORCH;
        // Riveted canopy with a miniature locomotive on the transom shelf.
        self.courses(1, 33, 62, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        for x in (3..62).step_by(5) {
            self.dot(x, 35, GOLD);
        }
        self.motif(
            10,
            25,
            &[
                "  ooo    ooooo                  ",
                "   o     o+++o                  ",
                "  oooooooo+.+o  ooooooo ooooooo ",
                " o=======o###o  o=====o o=====o ",
                " o=======o###o  o=====o o=====o ",
                "oooooooooooooooooooooooooooooooo",
                "  o+o  o+o o+o   o+oo+o  o+oo+o ",
                "   o    o   o     o  o    o  o  ",
            ],
            [LINE, BEAM, CLAY[2], COPPER[3], IVORY[4]],
        );
        for x in [4, 37] {
            self.rect(x, 38, 3, 21, SLATE[0]);
            self.rect(x + 1, 38, 1, 19, COPPER[3]);
            for i in 0..6 {
                self.courses(x + 1 + i, 43 - i, 2, &[COPPER[0], COPPER[3]]);
            }
        }
    }

    // Half-timbered music room. The tall leaded casements follow the
    // pitch of the roof, above a long porch with ivory spindle work.
    fn music_house(&mut self) {
        self.roof = SLATE;
        self.wall = IVORY;
        self.front(29);
        self.slope(8, 29);
        self.chimney(84);
        self.cross_gable(70, 5, 29, 17);
        for dx in -26i32..=26 {
            let x = 29 + dx;
            let y = 1 + dx.abs() * 9 / 10;
            self.rect(x, y, 1, 31 - y, IVORY[3]);
            if dx % 8 == 0 {
                self.rect(x, y, 1, 31 - y, BEAM);
            }
            let cap = if self.snow { SNOW } else { SLATE[4] };
            self.courses(x, y, 1, &[LINE, cap, SLATE[2], SLATE[1], LINE, IVORY[4], BEAM]);
        }
        for dx in -2i32..=2 {
            let height = 17 - dx.abs() * 5;
            self.window(27 + dx * 7, 29 - height, 5, height, false);
        }
        self.courses(6, 29, 47, &[LINE, CEDAR[4], BEAM, LINE]);
        self.lake_porch(&[6, 24, 43, 68, 88]);
        for x in (6..89).step_by(4) {
            self.courses(x, 35, 3, &[IVORY[4], IVORY[3], IVORY[2], BEAM]);
        }
    }

    fn glass_house(&mut self) {
        self.roof = COPPER;
        self.wall = BRICK;
        self.front(30);
        self.slope(9, 30);
        self.turret(19, 30);
        self.chimney(84);
        let c = self.door;
        for dx in -24i32..=24 {
            let y = dx.abs() * dx.abs() / 25;
            self.rect(c + dx, y, 1, 36 - y, BRICK[2]);
            let top = if self.snow { SNOW } else { COPPER[4] };
            self.courses(c + dx, y, 1, &[LINE, top, COPPER[2], LINE, STONE[4], BEAM]);
        }
        // Rose window with dark leading and a band of amber border glass.
        let glow = if self.night { LIT } else { 0 };
        for dx in -14i32..=14 {
            for dy in -14i32..=14 {
                let radius = dx * dx + dy * dy;
                let ink = match radius {
                    0..=6 => LIGHT | glow,
                    7..=11 | 91..=106 | 130..=145 | 170..=196 => LINE,
                    12..=90 if dx == 0 || dy == 0 || dx.abs() == dy.abs() => LINE,
                    12..=90 => {
                        let pane = match (dx > 0, dy > 0, dx.abs() > dy.abs()) {
                            (true, _, true) | (false, _, false) => COPPER,
                            (_, true, _) => PLUM,
                            _ => BERRY,
                        };
                        pane[if radius < 52 { 4 } else { 3 }] | glow
                    }
                    107..=129 => GOLD | glow,
                    146..=169 => STONE[3],
                    _ => continue,
                };
                self.dot(c + dx, 20 + dy, ink);
            }
        }
        self.courses(31, 35, 51, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        for x in [4, 74] {
            self.courses(x, 35, 18, &[LINE, COPPER[4], COPPER[2], LINE]);
        }
    }

    fn pottery_house(&mut self) {
        self.roof = CLAY;
        self.wall = BRICK;
        self.front(29);
        self.slope(6, 29);
        self.chimney(48);
        self.chimney(57);
        self.shed_dormer(23, 24);
        self.depth = PORCH;
        // Three glazes on a shelf under the kiln flues.
        for (x, y, glaze) in [(29, 28, COPPER), (39, 24, IVORY), (49, 26, PLUM)] {
            self.rect(x - 3, y, 7, 4, LINE);
            self.courses(x - 2, y, 5, &[glaze[4], glaze[2], glaze[1]]);
            for j in y + 3..36 {
                let r = if j == y + 3 || j == 35 { 3 } else { 4 };
                self.rect(x - r, j, 2 * r + 1, 1, LINE);
                self.rect(x - r + 1, j, 2 * r - 1, 1, glaze[2]);
                self.dot(x - r + 2, j, glaze[4]);
            }
        }
        self.courses(21, 36, 37, &[LINE, CEDAR[4], CEDAR[2], BEAM]);
    }

    // Brick history room with an ore carrier worked into the upper frieze.
    fn history_house(&mut self) {
        self.roof = LAKE;
        self.wall = BRICK;
        self.front(27);
        self.slope(4, 27);
        self.depth = EAVE;
        self.rect(9, 9, 46, 20, LINE);
        self.rect(10, 10, 44, 18, COPPER[1]);
        self.courses(7, 7, 50, &[LINE, STONE[4], STONE[2], LINE]);
        self.courses(7, 28, 50, &[LINE, STONE[4], STONE[2], BEAM]);
        for x in [16, 40] {
            self.courses(x, 15, 8, &[LINE, IVORY[4], SLATE[1], IVORY[3], LINE]);
            self.rect(x + 2, 12, 3, 3, LINE);
            self.dot(x + 3, 13, BERRY[3]);
        }
        for x in (25..40).step_by(5) {
            self.courses(x, 18, 4, &[LINE, STONE[3]]);
        }
        for dx in -19i32..=19 {
            let y = 20 + (dx.abs() - 14).max(0) / 3;
            self.courses(32 + dx, y, 1, &[LIGHT, BERRY[2], BERRY[1], LINE, LAKE[3]]);
        }
        self.courses(6, 34, 33, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
    }
}
