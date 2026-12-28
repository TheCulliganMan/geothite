//! Cedar shakes, residential upper stories, and covered porches.
use super::super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT, PORCH, SNOW,
    STONE, Sprite,
};

impl Sprite {
    // Winona's home pairs a painted scallop bargeboard with an oriel
    // and a six-point quilt in the gable over the front door.
    pub(super) fn river_cottage(&mut self, c: i32, end: i32, y: i32) {
        self.shakes(y);
        self.chimney(end - 3);
        self.oriel(end, y);
        self.depth = PORCH;
        for d in -20i32..=20 {
            let x = c + d;
            let top = 1 + d.abs() * 6 / 5;
            self.rect(x, top, 1, y - top + 3, IVORY[3]);
            self.courses(x,top,1,if self.snow{&[LINE,SNOW,0xc9e3eb,BERRY[1],LINE,LIGHT]}else{&[LINE,BERRY[4],BERRY[2],BERRY[1],LINE,LIGHT]});
            if d % 4 == 0 {
                self.courses(x, top + 6, 1, &[BRASS, BEAM]);
            }
        }
        self.motif(
            c - 6,
            y - 19,
            &[
                "     ooo     ", " ooo o+o ooo ", " o##o+++o##o ", " o#+++++++#o ",
                "  o++===++o  ", "oo++=###=++oo", "o+++=#+#=+++o", "oo++=###=++oo",
                "  o++===++o  ", " o#+++++++#o ", " o##o+++o##o ", " ooo o+o ooo ", "     ooo     ",
            ],
            [BEAM, BRASS, BERRY[2], COPPER[3], LIGHT | LIT],
        );
        self.courses(c - 18, y - 3, 37, &[BEAM, IVORY[4], IVORY[2], BEAM, LINE]);
        self.depth = EAVE;
    }

    // Paired party walls, a recessed attic and cast stone corbels along
    // the parapet. The ground floor keeps the live, often asymmetric entry.
    pub(super) fn row_house(&mut self, y: i32) {
        let w = self.w;
        let p = self.roof;
        for x in 1..w - 1 {
            let edge = x.min(w - 1 - x);
            let top = match edge {
                1..=8 => 3,
                9..=15 => 6,
                _ if (x - w / 2).abs() < 10 => 1,
                _ => 9,
            };
            self.rect(x, top, 1, y - top, self.wall[2]);
            self.courses(x, top, 1, &[LINE, STONE[4], STONE[2], BEAM]);
            if x % 8 == 1 {
                self.rect(x, top + 4, 1, y - top - 4, self.wall[1]);
            }
        }
        for x in (7..w - 9).step_by(14) {
            self.window(x, y - 16, 9, 11, false);
        }
        self.courses(0, y - 5, w, &[LINE, p[4], p[3], p[1], LINE, BEAM]);
        for x in (2..w - 3).step_by(6) {
            self.courses(x, y - 3, 3, &[LIGHT, STONE[2], STONE[1], LINE]);
        }
        self.motif(w / 2 - 4, 5, &["   ooo   ", " oo+++oo ", "o++###++o", " oo+++oo ", "   ooo   "], p);
    }

    // A gambrel's lower slope is steeper and darker than its crown. Wooden
    // shakes laid in alternating courses hang over the rafters below it.
    pub(in super::super) fn shakes(&mut self, y: i32) {
        let p = self.roof;
        let w = self.w;
        let knee = y / 3 + 2;
        for j in 3..=y {
            let left = if j <= knee {
                7 + (knee - j) * 3 / 2
            } else {
                1 + (y - j) * 6 / (y - knee)
            };
            for x in left..w - left {
                let edge = x.min(w - 1 - x) - left;
                let u = (x + 4 * (j / 6 % 2)) % 8;
                let shade = match (j % 6, u) {
                    (5, _) | (_, 0) => 1,
                    (0, 1..=5) | (1..=3, 1) => 3,
                    _ if j < knee => 3,
                    _ => 2,
                };
                let ink = if edge == 0 {
                    LINE
                } else if edge < 3 {
                    p[if x < w / 2 { 4 } else { 1 }]
                } else if j == knee {
                    p[4]
                } else if j == knee + 1 {
                    p[1]
                } else {
                    p[shade]
                };
                let ink=if self.snow && edge>1 && ink!=LINE && j<y*3/4+(x/6%4)-1 {
                    if j%6==5 {0xc9e3eb}else if x%11==3 {0xe1f1f3}else{SNOW}
                }else{ink};
                self.dot(x,j,ink);
            }
        }
        let cap = 5 + (knee - 3) * 3 / 2;
        self.courses(cap, 2, w - cap * 2, &[LINE, p[4], p[2], p[1]]);
        for x in 0..w {
            let lift = (5 - x.min(w - 1 - x)).max(0) / 2;
            self.courses(x, y - 2 - lift, 1, &[LINE, p[3], CEDAR[4], BEAM, LINE]);
            if x % 8 == 3 {
                self.courses(x - 1, y + 1, 3, &[BEAM, CEDAR[3], LINE]);
            }
        }
        if self.snow {
            self.drift(cap, 2, w - cap * 2);
            self.drift(3, y - 3, w - 6);
        }
    }

    // A barrel-vaulted glass dormer. The greenhouse has a warm lower
    // tier of panes in the evening, with cool skylights above.
    pub(super) fn winter_garden(&mut self, c: i32, y: i32) {
        self.depth = PORCH;
        for dx in -21i32..=21 {
            let x = c + dx;
            let top = y - 8 - (441 - dx * dx).isqrt();
            for row in top..y {
                let ink = if row == top || dx.abs() == 21 {
                    LINE
                } else if row == top + 1 {
                    if self.snow { SNOW } else { IVORY[4] }
                } else if row == top + 2 || row == y - 10 || dx % 7 == 0 {
                    COPPER[0]
                } else if dx % 7 == 1 || row == y - 9 {
                    COPPER[3]
                } else if self.night && row > y - 10 {
                    BRASS | LIT
                } else if (row + x) % 13 < 3 {
                    COPPER[4]
                } else if dx < 0 {
                    COPPER[3]
                } else {
                    COPPER[2]
                };
                self.dot(x, row, ink);
            }
        }
        self.courses(c - 22, y - 1, 45, &[LINE, IVORY[4], COPPER[2], COPPER[0]]);
        for dx in [-17, -11, 11, 17] {
            self.greenery(c + dx, y, if dx.abs() == 17 { 3 } else { 1 });
        }
        self.depth = EAVE;
    }

    pub(super) fn brownstone(&mut self, c: i32, y: i32) {
        let (wall, w) = (self.wall, self.w);
        let step = self.is_site("MN_MINNEAPOLIS_COOPERATIVE_FLAT") || w > 64;
        for x in 1..w - 1 {
            let rise = if step {
                (3 - (x - c).abs() / 7).max(0) * 2
            } else if x.min(w - 1 - x) < 10 {
                4
            } else {
                0
            };
            let top = 7 - rise;
            self.rect(x, top, 1, y - top, wall[if x % 17 == 0 { 2 } else { 3 }]);
            self.courses(x, top, 1, &[LINE, STONE[4], STONE[2], BEAM, wall[1]]);
            if x % 4 == 2 {
                self.courses(x, top + 3, 2, &[wall[4], wall[2], wall[1]]);
            }
        }
        for x in [2, w - 6] {
            self.rect(x, 7, 4, y - 5, BEAM);
            self.rect(x + 1, 7, 2, y - 5, wall[4]);
            self.courses(x - 1, 6, 6, &[LINE, wall[4], wall[2], BEAM]);
        }
        let bays = w / 16 - 1;
        for i in 0..bays {
            let x = (w - 12) * (2 * i + 1) / (2 * bays) + 6;
            self.window(x - 5, 14, 11, 13, !step);
            for j in -6i32..=6 {
                self.courses(x + j, 10 + j.abs() / 4, 1, &[BEAM, STONE[4], STONE[2]]);
            }
            self.courses(x - 1, 10, 3, &[LINE, BRASS, GOLD, BEAM]);
        }
        self.courses(0, y + 1, w, &[LINE, self.roof[3], self.roof[1], LINE]);
        if step {
            for x in (c - 16..=c + 16).step_by(4) {
                self.rect(x, y - 4, 1, 5, LINE);
            }
            self.courses(c - 17, y - 4, 35, &[LINE, BRASS]);
        }
    }

    pub(in super::super) fn sunburst(&mut self, c: i32, y: i32, r: i32) {
        for dx in -r..=r {
            for dy in -r..=r {
                let d = dx * dx + dy * dy;
                if d > r * r {
                    continue;
                }
                let ink = if d > (r - 1) * (r - 1) {
                    LINE
                } else if dy > 0 {
                    LAKE[if (dy + dx.abs() / 2) % 4 == 0 { 4 } else { 2 }]
                } else if d < (r / 2) * (r / 2) {
                    LIGHT | LIT
                } else if dx == 0 || dy.abs() == dx.abs() || dy == 0 {
                    GOLD
                } else {
                    BRASS
                };
                self.dot(c + dx, y + dy, ink);
            }
        }
    }

    pub(in super::super) fn pennants_over_porch(&mut self, a: i32, b: i32, y: i32) {
        for x in a..=b {
            let u = x - a;
            let top = y + 16 * u * (b - x) / ((b - a) * (b - a));
            self.dot(x, top, LINE);
            let len = 3 - (u % 9 - 4).abs();
            if len > 0 {
                let cloth = [BERRY, COPPER, IVORY][(u / 9 % 3) as usize];
                self.rect(x, top + 1, 1, len + 1, cloth[3]);
                self.dot(x, top + 1, cloth[4]);
            } else if u % 9 == 0 {
                self.dot(x, top + 1, GOLD | LIT);
            }
        }
    }

    pub(super) fn watchtower(&mut self, c: i32, y: i32) {
        self.depth = PORCH;
        for x in [c - 9, c + 6] {
            self.rect(x, 12, 4, y - 6, LINE);
            self.rect(x + 1, 13, 2, y - 8, CEDAR[3]);
        }
        self.rect(c - 11, 12, 23, 13, LINE);
        for dx in [-8, -4, 0, 4, 8] {
            self.courses(c + dx - 1, 14, 3, &[COPPER[0], COPPER[1], COPPER[2]]);
            self.rect(
                c + dx - 1,
                17,
                3,
                5,
                if self.night { GOLD | LIT } else { COPPER[3] },
            );
            self.dot(c + dx - 1, 18, LIGHT);
        }
        for dx in -13i32..=13 {
            let top = 6 + dx.abs() / 3;
            self.rect(
                c + dx,
                top,
                1,
                13 - top,
                self.roof[if dx < 0 { 3 } else { 2 }],
            );
            self.courses(
                c + dx,
                top,
                1,
                &[LINE, if self.snow { SNOW } else { self.roof[4] }],
            );
        }
        self.courses(c - 13, 12, 27, &[LINE, CEDAR[3], BEAM]);
        self.courses(c - 13, 24, 27, &[LINE, CEDAR[4], CEDAR[2], BEAM, LINE]);
        for x in (c - 12..=c + 12).step_by(4) {
            self.rect(x, 21, 1, 5, BEAM);
        }
        self.courses(c - 12, 21, 25, &[LINE, CEDAR[3]]);
        self.rect(c - 1, 1, 2, 7, LINE);
        self.motif(
            c,
            0,
            &[
                "oooooo   ",
                "o+###=ooo",
                "o#====..o",
                "o===..oo ",
                "oooooo   ",
            ],
            BERRY,
        );
        self.depth = EAVE;
    }

    pub(super) fn timber_frame(&mut self, c: i32, y: i32) {
        self.depth = PORCH;
        let r = c.min(self.w - c - 1).min(26);
        for dx in -r..=r {
            let top = 1 + dx.abs() * (y + 22) / r;
            let x = c + dx;
            if top < y + 5 {
                let pane = if dx % 5 == 0 {
                    BEAM
                } else if self.night {
                    BRASS | LIT
                } else if dx.rem_euclid(5) == 1 {
                    COPPER[3]
                } else {
                    COPPER[2]
                };
                self.rect(x, top, 1, y + 5 - top, pane);
            }
            let light = if self.snow {
                SNOW
            } else if dx < 0 {
                self.roof[4]
            } else {
                self.roof[2]
            };
            self.courses(
                x,
                top,
                1,
                &[
                    LINE,
                    light,
                    self.roof[2],
                    self.roof[1],
                    LINE,
                    CEDAR[4],
                    CEDAR[2],
                    BEAM,
                    LINE,
                ],
            );
        }
        for (row, span) in [(y - 9, 6), (y + 2, 11)] {
            self.courses(c - span, row, 2 * span + 1, &[LINE, CEDAR[3], BEAM]);
        }
        self.motif(
            c - 4,
            y - 7,
            &[
                "    o    ",
                "   o+o   ",
                "  o+#=o  ",
                "   o#o   ",
                "  o+#=o  ",
                " o+##==o ",
                "o##====.o",
                "oooo#oooo",
                "   o=o   ",
            ],
            [LINE, BEAM, BRASS, GOLD, LIGHT],
        );
        self.depth = EAVE;
    }
}
