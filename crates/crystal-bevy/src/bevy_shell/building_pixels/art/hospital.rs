//! Rochester's west ward sits a storey back from the street. A glazed
//! passage links it to the taller admissions building over the original door.
use super::{
    BERRY, BRASS, COPPER, EAVE, GOLD, ICE, IVORY, LIGHT, LINE, LIT, PORCH, SNOW, STONE, Sprite,
    TRIM, WALL,
};

const SIGN: &[&str] = &[
    "# # ### ### ##  ### ###  #  #  ",
    "# # # # #   # #  #   #  # # #  ",
    "### # # ### ##   #   #  ### #  ",
    "# # # #   # #    #   #  # # #  ",
    "# # ### ### #   ###  #  # # ###",
];

impl Sprite {
    pub(super) fn hospital(&mut self) {
        self.wall = [LINE, 0x795467, 0xc09183, 0xf9d5ac, 0xfff4d7];
        self.roof = BERRY;
        // The passage is behind both wings. The mullions continue through
        // the second floor, with a pulse trace picked out in the spandrel.
        self.depth = WALL;
        self.rect(42, 27, 55, 52, LINE);
        self.rect(43, 29, 53, 49, COPPER[1]);
        for x in (46..90).step_by(8) {
            self.window(x, 35, 7, 13, false);
            self.window(x, 59, 7, 14, false);
        }
        self.depth = TRIM;
        self.courses(
            44,
            26,
            51,
            &[LINE, SNOW, COPPER[3], COPPER[2], COPPER[1], GOLD, LINE],
        );
        self.courses(45, 49, 50, &[LINE, GOLD, LINE]);
        self.motif(
            53,
            51,
            &[
                "          #           ",
                "          #     #     ",
                "     #   # #   # #    ",
                "##### #  # #  #   ####",
                "       ##   # #       ",
                "            ##        ",
            ],
            [SNOW | LIT; 5],
        );
        self.courses(45, 57, 47, &[GOLD, LINE]);
        self.courses(45, 74, 50, &[LINE, IVORY[4], STONE[2], STONE[1], LINE]);
        // Two banks of recovery rooms above a flower-lined terrace.
        self.hospital_wing(2, 54, 28, 80);
        for y in [33, 53] {
            for x in [9, 23, 37] {
                self.window(x, y, 12, 12, y == 53);
            }
        }
        self.hospital_belt(2, 54, 47);
        self.ward_roof(0, 58, 12, 29);
        for x in [11, 38] {
            self.courses(
                x,
                18,
                10,
                &[LINE, STONE[4], COPPER[0], COPPER[3], COPPER[1], LINE],
            );
            self.rect(x + 4, 20, 1, 3, LINE);
        }
        for x in [7, 49] {
            self.planter(x, 79);
        }
        self.courses(12, 74, 32, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        for x in (15..44).step_by(5) {
            self.greenery(x, 75, 1);
        }
        self.greenery(69, 94, 5);
        self.planter(69, 95);
        // Taller eastern pavilion. The entrance and the cross share the
        // warp axis even though it is east of the building's centre.
        self.hospital_wing(76, 82, 22, 95);
        self.ward_roof(74, 86, 10, 23);
        for y in [28, 47, 69] {
            for x in [83, 95, 134, 146] {
                self.window(x, y, 9, if y == 69 { 16 } else { 11 }, y == 69);
            }
        }
        for y in [41, 61] {
            self.hospital_belt(76, 82, y);
        }
        let c = self.door;
        self.hospital_wing(c - 18, 36, 11, 95);
        self.ward_roof(c - 21, 42, 1, 13);
        for x in [c - 12, c - 4, c + 4] {
            self.window(x, 38, 8, 17, false);
        }
        self.depth = EAVE;
        for x in [c - 17, c + 13] {
            self.rect(x, 14, 4, 44, STONE[1]);
            self.rect(x + 1, 14, 2, 44, IVORY[4]);
            self.courses(x, 40, 4, &[BRASS, GOLD, LINE]);
        }
        self.hospital_badge(c, 25);
        self.glazed_portal(false);
        self.depth = PORCH;
        // Scalloped ambulance canopy with a light box above the drip edge.
        for dx in -23i32..=23 {
            let bevel = (dx.abs() - 18).max(0);
            let x = c + dx;
            let top = 57 + bevel;
            self.rect(x, top, 1, 19 - bevel, LINE);
            self.rect(x, top + 1, 1, 16 - bevel, BERRY[2]);
            self.dot(x, top + 1, if self.snow { SNOW } else { BERRY[4] });
            self.courses(
                x,
                69,
                1,
                &[BERRY[1], BERRY[3], BERRY[2], BERRY[1], GOLD, LINE],
            );
            if dx % 6 == 0 {
                self.rect(x, 70, 1, 3, BERRY[4]);
            }
        }
        self.rect(c - 18, 59, 37, 10, LINE);
        self.rect(c - 17, 60, 35, 8, COPPER[0]);
        self.motif(c - 15, 61, SIGN, [LIGHT | LIT; 5]);
        for dx in [-15, 15] {
            self.lantern(c + dx, 76);
            self.courses(
                c + dx - 2,
                89,
                5,
                &[LINE, GOLD, STONE[2], STONE[3], STONE[1], LINE],
            );
        }
        for x in [83, 93, 146, 155] {
            self.planter(x, 95);
        }
    }

    fn hospital_wing(&mut self, x: i32, w: i32, y: i32, bottom: i32) {
        self.depth = WALL;
        self.rect(x, y, w, bottom - y, LINE);
        self.rect(x + 1, y, w - 2, bottom - y - 1, self.wall[3]);
        for row in (y..bottom - 5).step_by(5) {
            self.rect(x + 1, row, w - 2, 1, self.wall[2]);
        }
        self.depth = TRIM;
        for pillar in [x + 1, x + w - 6] {
            for (i, tone) in [1, 4, 3, 2, 1].into_iter().enumerate() {
                self.rect(pillar + i as i32, y, 1, bottom - y - 1, self.wall[tone]);
            }
        }
        self.courses(
            x,
            bottom - 6,
            w,
            &[LINE, STONE[4], STONE[2], STONE[2], STONE[1], LINE],
        );
    }

    fn hospital_belt(&mut self, x: i32, w: i32, y: i32) {
        self.depth = EAVE;
        self.courses(x, y, w, &[LINE, self.wall[4], self.wall[2], BERRY[1], LINE]);
    }

    fn ward_roof(&mut self, x: i32, w: i32, top: i32, bottom: i32) {
        self.depth = EAVE;
        for j in top..bottom {
            let bevel = (bottom - j) / 2;
            let a = x + bevel;
            let length = w - 2 * bevel;
            self.rect(a, j, length, 1, LINE);
            if j > top {
                let tone = if j == top + 1 {
                    4
                } else if j == bottom - 1 {
                    1
                } else {
                    2
                };
                self.rect(a + 1, j, length - 2, 1, BERRY[tone]);
                for i in (a + 4..a + length - 3).step_by(8) {
                    self.dot(i, j, BERRY[3]);
                    self.dot(i + 1, j, BERRY[1]);
                }
                self.rect(a + 1, j, 2, 1, BERRY[4]);
                self.rect(a + length - 3, j, 2, 1, BERRY[1]);
                if self.snow && j < top + 5 {
                    self.rect(
                        a + 1,
                        j,
                        length - 2,
                        1,
                        if j == top + 4 { ICE } else { SNOW },
                    );
                }
            }
        }
        self.courses(
            x,
            bottom,
            w,
            &[LINE, if self.snow { SNOW } else { GOLD }, BERRY[1], LINE],
        );
    }

    fn hospital_badge(&mut self, c: i32, y: i32) {
        self.depth = PORCH;
        for dy in -15i32..=15 {
            for dx in -15i32..=15 {
                let d = dx * dx + dy * dy;
                let ink = match d {
                    0..=140 if dx.abs().min(dy.abs()) <= 3 && dx.abs().max(dy.abs()) <= 10 => {
                        SNOW | LIT
                    }
                    0..=144 => {
                        BERRY[if dy < -6 {
                            3
                        } else if dy > 6 {
                            1
                        } else {
                            2
                        }]
                    }
                    145..=164 | 201..=237 => LINE,
                    165..=200 => {
                        if dy < 0 {
                            LIGHT
                        } else {
                            BRASS
                        }
                    }
                    _ => continue,
                };
                self.dot(c + dx, y + dy, ink);
            }
        }
        if self.night {
            self.fixtures.signs.push([c, y]);
        }
    }
}
