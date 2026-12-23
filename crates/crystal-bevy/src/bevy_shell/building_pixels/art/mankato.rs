//! Mankato's bluff homes, college and riverfront businesses. The hall is
//! six squares across. The other lots each fit a four-square frontage.

use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT,
    PINE, PLUM, PORCH, SLATE, SNOW, STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(super) fn mankato(&mut self) -> bool {
        if self.is_site("MN_MANKATO_STONE_HOUSE") {
            self.masons_cottage();
        } else if self.is_site("MN_MANKATO_MUSIC_HOUSE") {
            self.music_porch();
        } else if self.is_site("MN_MANKATO_STUDENT_HOUSE") {
            self.student_flats();
        } else if self.is_site("MN_MANKATO_CAMPUS_HALL") {
            self.campus_hall();
        } else if self.is_site("MN_MANKATO_PRESS") {
            self.letterpress();
        } else if self.is_site("MN_MANKATO_BAKERY") {
            self.pie_bakery();
        } else if self.is_site("MN_MANKATO_RIVER_HOUSE") {
            self.pond_bungalow();
        } else if self.is_site("MN_MANKATO_WEAVER_HOUSE") {
            self.weavers_balcony();
        } else if self.is_site("MN_MANKATO_SEED_HOUSE") {
            self.seedling_house();
        } else if self.is_site("MN_MANKATO_BOAT_HOUSE") {
            self.canoe_works();
        } else {
            return false;
        }
        self.entry(self.double);
        true
    }

    // Pale cut stone at the corners and a broad, battered chimney stack.
    fn masons_cottage(&mut self) {
        self.wall = STONE;
        self.roof = SLATE;
        self.front(32);
        self.slope(5, 32);
        self.cross_gable(self.door, 0, 32, 21);
        for row in 0..7 {
            let span = 5 + 3 * (row % 2);
            for x in [3, 61 - span] {
                self.courses(
                    x,
                    32 + row * 4,
                    span,
                    &[STONE[4], STONE[3], STONE[2], STONE[1]],
                );
                self.rect(x + span - 1, 32 + row * 4, 1, 4, STONE[1]);
            }
        }
        self.chimney(50);
        for row in 0..7 {
            let half = 4 + row / 2;
            let y = 4 + row * 4;
            self.courses(
                50 - half,
                y,
                2 * half + 1,
                &[LINE, STONE[4], STONE[3], STONE[2]],
            );
            self.rect(50 - half, y, 1, 4, LINE);
            self.rect(49 + half, y, 2, 4, STONE[1]);
            self.rect(47 + 4 * (row % 2), y + 1, 1, 3, STONE[1]);
        }
        self.courses(41, 31, 18, &[LINE, STONE[4], STONE[2], LINE]);
        for dx in -12i32..=12 {
            let y = 36 + dx * dx / 17;
            self.courses(self.door + dx, y, 1, &[STONE[1], STONE[4], STONE[2], BEAM]);
        }
        self.courses(self.door - 2, 35, 5, &[BEAM, STONE[4], STONE[3], STONE[2], BEAM]);
    }

    fn music_porch(&mut self) {
        self.wall = IVORY;
        self.roof = BERRY;
        self.front(27);
        self.slope(6, 27);
        self.dormer(14, 22);
        self.cross_gable(41, 1, 27, 18);
        self.depth = PORCH;
        for x in [4, 35, 57] {
            self.rect(x, 36, 4, 25, LINE);
            self.rect(x + 1, 37, 2, 22, IVORY[4]);
            self.courses(
                x - 1,
                54,
                6,
                &[LINE, IVORY[4], IVORY[2], BERRY[2], BERRY[1], LINE],
            );
            for i in 0..6 {
                self.rect(x + 1 - i, 41 - i, 2 + 2 * i, 1, IVORY[4]);
            }
        }
        self.courses(1, 31, 62, &[LINE, BERRY[4], BERRY[3], BERRY[2], BERRY[1], LINE]);
        for x in (3..60).step_by(4) {
            self.courses(x, 37, 3, &[IVORY[4], IVORY[2], BEAM]);
        }
        // Brass eighth notes on the curved head of the porch.
        self.motif(
            16,
            25,
            &[
                "       ooooooo",
                "   oooo######o",
                "  o####+++##=o",
                "  o##=ooooo#=o",
                "  o#=o    o#=o",
                "  o#=o    o#=o",
                "  o#=o  ooo#=o",
                " oo#=o o+#==.o",
                "o+##=o o##..o ",
                "o##=.o  oooo  ",
                " oooo         ",
            ],
            [LINE, BEAM, BRASS, GOLD | LIT, LIGHT | LIT],
        );
    }

    fn student_flats(&mut self) {
        self.wall = BRICK;
        self.roof = PLUM;
        self.front(14);
        self.slope(1, 14);
        self.depth = PORCH;
        for x in [7, 32, 57] {
            self.rect(x - 2, 15, 4, 19, BEAM);
            self.rect(x - 1, 15, 2, 19, BRICK[4]);
            self.courses(x - 3, 15, 6, &[LINE, IVORY[3], BRICK[1]]);
        }
        self.courses(2, 34, 60, &[LINE, IVORY[4], BRICK[2], BEAM, LINE]);
        for x in (6..59).step_by(5) {
            self.rect(x, 27, 2, 7, LINE);
            self.rect(x, 28, 1, 5, SLATE[3]);
        }
        self.courses(4, 26, 56, &[LINE, SLATE[4], LINE]);
        self.college_banner(32, 20);
    }

    // A matching violet and gold pennant hangs on the students' balcony.
    fn college_banner(&mut self, center: i32, top: i32) {
        self.courses(center - 6, top, 13, &[LINE, GOLD, BEAM]);
        for dx in -4i32..=4 {
            let h = 16 - dx.abs();
            let x = center + dx;
            self.rect(x, top + 3, 1, h, PLUM[0]);
            self.rect(x, top + 3, 1, h - 2, if dx < 0 { PLUM[2] } else { PLUM[1] });
            self.rect(x, top + h, 1, 2, GOLD);
            if dx.abs() <= 2 {
                self.rect(x, top + 5 + dx.abs(), 1, 5 - 2 * dx.abs(), LIGHT);
            }
        }
    }

    fn campus_hall(&mut self) {
        self.wall = BRICK;
        self.roof = SLATE;
        self.fixtures.eave = Some(26);
        self.depth = WALL;
        self.rect(2, 22, 92, 41, LINE);
        self.rect(3, 24, 90, 35, BRICK[3]);
        for row in 0..8 {
            let y = 26 + row * 4;
            self.rect(3, y, 90, 1, BRICK[2]);
            for x in (6 + (row % 2) * 5..92).step_by(10) {
                self.rect(x, y, 1, 4, BRICK[2]);
            }
        }
        self.courses(3, 58, 90, &[BEAM, STONE[4], STONE[3], STONE[2], STONE[1]]);
        self.depth = EAVE;
        self.slope(8, 22);
        self.courses(1, 23, 94, &[LINE, STONE[4], STONE[2], BEAM]);
        self.depth = TRIM;
        for c in [12, 68, 84] {
            self.window(c - 5, 34, 11, 21, false);
            for dx in -7i32..=7 {
                let y = 29 + dx * dx / 7;
                self.courses(c + dx, y, 1, &[BEAM, STONE[4], STONE[3], LINE]);
            }
            self.courses(c - 1, 28, 3, &[BEAM, LIGHT, GOLD, BRASS, BEAM]);
        }
        // The clock tower rises directly over the entrance, one half-bay
        // west of center. Graduated stone copings cap the stepped parapet.
        let c = self.door;
        self.depth = EAVE;
        for dx in -16i32..=16 {
            let top = 1 + (dx.abs() / 6) * 5;
            self.rect(c + dx, top, 1, 41 - top, LINE);
            let brick = if dx < 0 { BRICK[3] } else { BRICK[2] };
            self.rect(c + dx, top + 1, 1, 39 - top, brick);
            self.courses(c + dx, top, 1, &[LINE, STONE[4], STONE[2], BEAM]);
        }
        for x in [c - 17, c + 12] {
            self.rect(x, 15, 6, 47, LINE);
            self.rect(x + 1, 16, 4, 44, STONE[2]);
            self.rect(x + 1, 17, 2, 43, STONE[4]);
            self.courses(
                x - 1,
                56,
                8,
                &[LINE, STONE[4], STONE[3], STONE[2], BEAM, LINE],
            );
        }
        for dy in -11i32..=11 {
            for dx in -11i32..=11 {
                let ink = match dx * dx + dy * dy {
                    0..=55 => LIGHT | LIT,
                    56..=72 if dx == 0 || dy == 0 => LINE,
                    56..=72 => GOLD | LIT,
                    73..=91 => LINE,
                    92..=114 => BRASS,
                    115..=129 => BEAM,
                    _ => continue,
                };
                self.dot(c + dx, 20 + dy, ink);
            }
        }
        self.rect(c - 1, 14, 2, 8, LINE);
        for i in 0..5 {
            self.rect(c + i, 20 + i, 2, 1, LINE);
        }
        self.courses(
            c - 15,
            33,
            31,
            &[LINE, STONE[4], STONE[2], PLUM[1], GOLD, PLUM[0]],
        );
        self.depth = PORCH;
        for x in [c - 16, c + 16] {
            self.college_banner(x, 19);
        }
    }

    fn letterpress(&mut self) {
        self.wall = BRICK;
        self.roof = COPPER;
        self.front(11);
        self.rect(2, 4, 60, 8, LINE);
        self.rect(3, 5, 58, 6, BRICK[2]);
        for x in (4..60).step_by(6) {
            self.courses(x, 5, 3, &[BRICK[4], BRICK[3], BRICK[3], BRICK[1], BEAM]);
        }
        for (x, w, y) in [(0, 64, 3), (15, 34, 0)] {
            self.courses(x, y, w, &[LINE, STONE[4], STONE[2], BEAM]);
        }
        self.courses(1, 10, 62, &[LINE, STONE[3], STONE[1], LINE]);
        self.depth = PORCH;
        self.rect(2, 28, 60, 13, LINE);
        self.rect(3, 29, 58, 10, COPPER[1]);
        self.courses(3, 29, 58, &[COPPER[4], COPPER[2]]);
        self.courses(3, 38, 58, &[BRASS, BEAM]);
        for x in [9, 54] {
            self.rect(x - 1, 33, 3, 3, BRASS);
            self.dot(x, 34, LIGHT);
        }
        self.motif(
            17,
            31,
            &[
                "####  ####  #####  ####  ####",
                "#   # #   # #     #     #    ",
                "#   # #   # #     #     #    ",
                "####  ####  ####   ###   ### ",
                "#     # #   #         #     #",
                "#     #  #  #         #     #",
                "#     #   # ##### ####  #### ",
            ],
            [LINE, BEAM, BRASS, LIGHT | LIT, GOLD],
        );
    }

    fn pie_bakery(&mut self) {
        self.wall = BRICK;
        self.roof = CLAY;
        self.front(24);
        self.slope(5, 24);
        self.chimney(13);
        self.chimney(50);
        self.depth = PORCH;
        self.rect(19, 10, 26, 21, LINE);
        self.rect(20, 11, 24, 19, BERRY[1]);
        self.courses(18, 9, 28, &[LINE, LIGHT, BRASS, BEAM]);
        self.pie_sign(32, 14);
        for x in 2..62 {
            let phase = (x - 2) % 6;
            let p = if (x - 2) / 6 % 2 == 0 { BERRY } else { IVORY };
            let drop = (phase.min(5 - phase) + 1) / 2;
            self.rect(x, 31, 1, 10 + drop, LINE);
            self.rect(x, 32, 1, 5, p[3]);
            self.rect(x, 32, 1, 2, if self.snow { SNOW } else { p[4] });
            self.rect(x, 37, 1, 3 + drop, p[2]);
        }
    }

    fn pond_bungalow(&mut self) {
        self.wall = CEDAR;
        self.roof = LAKE;
        self.front(32);
        self.slope(5, 32);
        self.chimney(53);
        self.shed_dormer(27, 25);
        self.courses(1, 33, 62, &[LINE, IVORY[4], CEDAR[3], CEDAR[1], BEAM]);
        for x in [5, 36, 56] {
            self.rect(x, 38, 4, 23, BEAM);
            self.rect(x + 1, 38, 2, 22, CEDAR[3]);
            for j in 0..6 {
                self.rect(x - 4 + j, 38 + j, 12 - 2 * j, 1, CEDAR[2]);
            }
        }
        for x in (38..56).step_by(4) {
            self.rect(x, 53, 2, 8, BEAM);
            self.rect(x, 54, 1, 6, IVORY[3]);
        }
        self.courses(36, 52, 24, &[LINE, IVORY[4], CEDAR[1]]);
    }

    fn weavers_balcony(&mut self) {
        self.wall = IVORY;
        self.roof = PLUM;
        self.front(15);
        self.slope(4, 15);
        self.chimney(12);
        self.depth = PORCH;
        // A woven blanket draped over the upstairs rail, with loose fringe.
        self.courses(6, 27, 52, &[LINE, CEDAR[4], CEDAR[2], BEAM]);
        self.rect(6, 31, 52, 3, BEAM);
        for x in (7..56).step_by(5) {
            self.rect(x, 31, 2, 3, CEDAR[3]);
        }
        self.rect(29, 26, 25, 16, LINE);
        for dx in 0i32..23 {
            for dy in 0i32..14 {
                let diamond = (dx % 8 - 3).abs() + (dy - 6).abs();
                let ink = match (dy, diamond) {
                    (0 | 12, _) | (_, 3) => LIGHT,
                    (2 | 10, _) | (_, 0..=2) => BERRY[2],
                    _ => PLUM[1],
                };
                self.dot(30 + dx, 27 + dy, ink);
            }
            if dx % 2 == 0 {
                self.rect(30 + dx, 41, 1, 2, IVORY[4]);
            }
        }
    }

    fn seedling_house(&mut self) {
        self.wall = IVORY;
        self.roof = PINE;
        self.front(29);
        self.slope(5, 29);
        self.cross_gable(20, 1, 29, 18);
        // A lean-to full of starts. Sloped panes echo the greenhouse.
        self.depth = PORCH;
        for x in 36..61 {
            let top = 11 + (x - 36) / 2;
            self.rect(x, top, 1, 32 - top, BEAM);
            self.rect(x, top + 2, 1, 28 - top, COPPER[2]);
            self.rect(x, top + 2, 1, 4, COPPER[4]);
            self.dot(x, top + 1, IVORY[4]);
            if (x - 36) % 8 == 0 {
                self.rect(x, top + 1, 1, 30 - top, LINE);
            }
        }
        self.window(37, 31, 22, 20, false);
        for x in [42, 53] {
            self.courses(x - 3, 46, 7, &[LINE, CLAY[4], CLAY[3], CLAY[2], CLAY[1], LINE]);
            self.sprout_sign(x, 36);
        }
        self.courses(35, 51, 26, &[LINE, IVORY[4], CEDAR[2], BEAM]);
    }

    fn canoe_works(&mut self) {
        self.wall = CEDAR;
        self.roof = COPPER;
        self.front(30);
        self.slope(2, 30);
        self.cross_gable(31, 0, 28, 28);
        self.depth = PORCH;
        // Crossed ash paddles behind a red canoe hung from the loft.
        for side in [-1, 1] {
            for j in -10i32..=10 {
                let x = 31 + side * j;
                let half = if j < -4 { 2 } else { 1 };
                self.rect(x - half, 18 + j, half * 2 + 1, 1, BEAM);
                self.rect(x - half + 1, 18 + j, half * 2 - 1, 1, GOLD);
            }
        }
        for dx in -24i32..=24 {
            let y = 28 - dx * dx / 92;
            let height = (25 - dx.abs()).min(8);
            let x = 31 + dx;
            self.rect(x, y, 1, height + 2, LINE);
            self.rect(x, y + 1, 1, height, BERRY[2]);
            self.rect(x, y + 1, 1, height.min(2), LIGHT);
            self.dot(x, y + height, BERRY[1]);
        }
    }
}
