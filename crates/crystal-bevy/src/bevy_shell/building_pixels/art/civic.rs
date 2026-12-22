//! Public buildings. These murals use the actual door as their foreground
//! anchor. The skyline can be off-axis, particularly on the corner lots.

use super::super::{
    BEAM, BERRY, BRASS, BRICK, COPPER, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PINE, PLUM, Ramp,
    SLATE, STONE, Sprite,
};

const GILT: Ramp = [LINE, BEAM, BRASS, GOLD, LIGHT | LIT];
const WHEAT: &[&str] = &[
    "       +       ",
    "      +#+      ",
    "      +#+      ",
    "   +  ##=  +   ",
    "   +#  =  #+   ",
    "   +## o ##=   ",
    "    ##=o##=    ",
    " +   ==#==   + ",
    " +##   #   ##+ ",
    "  +##= # =##=  ",
    "   +##=#=##=   ",
    "     ==#==     ",
    " +#    #    #+ ",
    "  +##  #  ##=  ",
    "   +##=#=##=   ",
    "     ==#==     ",
    "       #       ",
    "       #       ",
];

impl Sprite {
    pub(super) fn civic(&mut self) {
        if self.is_site("MN_SPX_CIVIC_MUSEUM") {
            self.gallery();
        } else if self.is_site("MN_MINNEAPOLIS_FOUNDRY_MUSEUM") {
            self.foundry();
        } else if self.is_site("MN_MINNEAPOLIS_GRAIN_EXCHANGE") {
            self.granary();
        } else if self.is_site("MN_SPX_LOWERTOWN_EXCHANGE") {
            self.lowertown();
        } else {
            self.capitol();
        }
    }

    fn north_star(&mut self, c: i32, y: i32, r: i32) {
        for dx in -r..=r {
            let v = (r - 2 * dx.abs()).max(0);
            self.rect(c + dx, y - v, 1, 2 * v + 1, GOLD | LIT);
        }
        self.rect(c - 1, y - 1, 3, 3, LIGHT | LIT);
    }

    // A glazed natural-history hall with a backlit sauropod fossil.
    fn gallery(&mut self) {
        let (w, h, c) = (self.w, self.h, self.w / 2);
        self.roof = PLUM;
        self.wall = IVORY;
        self.front(h - 35);
        let base = h - 34;
        for dx in -c..c {
            let top = 5 + dx * dx / 96;
            let x = c + dx;
            self.rect(x, top, 1, base - top, LINE);
            for y in top + 3..base - 2 {
                let ink = match (dx.rem_euclid(10), y % 10) {
                    (0, _) | (_, 0) => COPPER[1],
                    (1, _) | (_, 1) => COPPER[3],
                    _ if (dx + y).rem_euclid(23) < 3 => ICE,
                    _ if y < 30 => LAKE[3],
                    _ => COPPER[2],
                };
                self.dot(x, y, ink);
            }
            self.courses(x, top, 1, &[LINE, PLUM[3], PLUM[1], LINE]);
        }
        for x in [10, 26, w - 27, w - 11] {
            let y = 12 + (x - c) * (x - c) / 96;
            self.column(x, y, base);
            self.finial(x, y - 10);
        }
        self.courses(0, base - 3, w, &[LINE, GOLD, PLUM[2], PLUM[1], LINE]);
        // Dark backing makes the ribs read even at one pixel per bone.
        for dx in -29i32..=29 {
            let y = 13 + dx * dx / 58;
            self.rect(c + dx, y, 1, base - y - 3, LINE);
            self.rect(c + dx, y + 2, 1, base - y - 7, PLUM[0]);
            self.dot(c + dx, y + 1, BRASS);
        }
        // One flying fossil above the long neck.
        self.motif(
            c - 18,
            22,
            &[
                " +++=         ++##    ",
                "    ##       +=   ==  ",
                "      ##    +=        ",
                "       #+###==####    ",
                "      =##=#           ",
                "    ==   =#           ",
                "             ",
            ],
            GILT,
        );
        for (dx, y) in [(-19, 32), (0, 20), (19, 44), (-7, 35)] {
            self.north_star(c + dx, y, 2);
        }
        let bones = [
            "                                  ##++++#  ",
            "                                 #++o##+++ ",
            "                                 +#==###=# ",
            "                                 #=        ",
            "                                 +=        ",
            "                                #+         ",
            "                               =+#         ",
            "                               +#          ",
            "                              =+           ",
            "                             #+            ",
            "                 ####++++##=#+             ",
            "              =#++###=#=####=              ",
            "             #+ # # # # # ##               ",
            "           =+# =# # # # # =+               ",
            "          #+   #  # # # # =#               ",
            "        =#=    +  = # # = ##               ",
            "      ##=     ##   =#=##= #+               ",
            "   =##=       #=#        ==#               ",
            " ##=          # #        # #               ",
            "             =# =#       # #               ",
            "             #  #        # #               ",
            "             #  #        # #               ",
            "             ## ##       ###+              ",
        ];
        self.motif(
            c - 22,
            30,
            &bones,
            [LINE, BEAM, BRASS, GOLD | LIT, LIGHT | LIT],
        );
        self.courses(c - 24, 53, 49, &[LIGHT, BRASS, BEAM]);
        for x in [7, w - 8] {
            self.planter(x, h - 3);
        }
    }

    // Brick flues, a sawtooth clerestory and a cast-brass flywheel.
    fn foundry(&mut self) {
        let (w, c) = (self.w, self.door);
        self.roof = SLATE;
        self.wall = BRICK;
        self.front(57);
        for (x, y) in [(14, 5), (35, 14), (w - 26, 4)] {
            for j in y..50 {
                let r = 6 + (j - y) / 16;
                self.rect(x - r, j, 2 * r + 1, 1, LINE);
                self.rect(x - r + 1, j, 2 * r - 1, 1, BRICK[1]);
                self.rect(
                    x - r + 2,
                    j,
                    r,
                    1,
                    if j % 4 == 0 { BRICK[2] } else { BRICK[3] },
                );
                self.dot(x - r + 3, j, BRICK[4]);
                if (j - y) % 12 == 8 {
                    self.rect(x - r, j, 2 * r + 1, 1, SLATE[0]);
                }
            }
            self.courses(x - 8, y, 17, &[LINE, SLATE[4], SLATE[2], SLATE[1], LINE]);
        }
        for x in 0..w {
            let d = x % 32;
            let y = 23 + d / 2;
            self.rect(x, y, 1, 57 - y, SLATE[0]);
            self.courses(x, y, 1, &[LINE, SLATE[3], SLATE[1], LINE]);
            if d % 8 > 1 {
                self.rect(x, y + 5, 1, 45 - y, COPPER[2]);
                self.rect(x, y + 7, 1, 43 - y, 0xed7839 | LIT);
                self.rect(x, 46, 1, 4, GOLD | LIT);
            }
        }
        self.courses(0, 53, w, &[LINE, BRICK[4], BRICK[2], BRICK[1], LINE]);
        for x in (2..w).step_by(8) {
            self.rect(x, 55, 2, 1, GOLD);
        }
        for dy in -23i32..=23 {
            for dx in -23i32..=23 {
                let r = dx * dx + dy * dy;
                if r > 529 {
                    continue;
                }
                let (a, b) = (dx.abs(), dy.abs());
                let spoke = a.min(b) < 2 || (a - b).abs() < 3;
                let tooth = a.min(b) < 4 || (a - b).abs() < 5;
                let ink = match r {
                    0..=5 => LINE,
                    6..=36 | 180..=271 => {
                        if dx + dy < 0 {
                            LIGHT
                        } else {
                            BRASS
                        }
                    }
                    37..=179 if spoke => GOLD,
                    272..=390 if tooth => BRASS,
                    440..=471 => BRICK[3],
                    _ => LINE,
                };
                self.dot(c + dx, 40 + dy, ink);
            }
        }
        for x in [7, w - 9] {
            self.rect(x, 58, 4, 34, LINE);
            self.rect(x + 1, 58, 2, 33, BRASS);
            self.rect(x + 1, 59, 1, 32, LIGHT);
            for y in [61, 83] {
                self.courses(x - 1, y, 6, &[LINE, SLATE[3], LINE]);
            }
        }
    }

    fn granary(&mut self) {
        let (c, h) = (self.door, self.h);
        self.roof = PINE;
        self.wall = IVORY;
        self.front(83);
        // A bank of round grain silos with shadows between them.
        for (x, top) in [(16, 40), (42, 30), (109, 30), (139, 40)] {
            for dx in -15i32..=15 {
                let y = top + dx.abs() / 2;
                let ink = match dx {
                    -15 | 15 => LINE,
                    -14..=-11 | 6..=8 => STONE[2],
                    -10..=-6 => STONE[4],
                    -5..=5 => STONE[3],
                    _ => STONE[1],
                };
                self.rect(x + dx, y, 1, 85 - y, ink);
                self.courses(x + dx, y, 1, &[LINE, PINE[3], PINE[2], PINE[1], LINE]);
                for i in (53..82).step_by(10) {
                    self.courses(x + dx, i - dx * dx / 64, 1, &[SLATE[2], STONE[4]]);
                }
            }
        }
        self.courses(1, 82, self.w - 2, &[LINE, GOLD, PINE[2], PINE[1], LINE]);
        // A terraced trading floor with paired vertical wheat ears.
        for (r, y) in [(35, 43), (28, 28), (20, 17), (12, 7)] {
            self.rect(c - r, y, 2 * r + 1, 96 - y, LINE);
            self.rect(c - r + 2, y + 3, 2 * r - 3, 92 - y, PINE[1]);
            self.courses(c - r, y, 2 * r + 1, &[LINE, GOLD, BRASS, BEAM]);
            for x in [c - r + 2, c + r - 4] {
                self.rect(x, y + 4, 3, 91 - y, IVORY[3]);
                self.rect(x, y + 4, 1, 91 - y, LIGHT);
            }
        }
        self.motif(c - 7, 13, WHEAT, GILT);
        for dx in [-21, 21] {
            self.motif(c + dx - 7, 49, WHEAT, GILT);
        }
        for dx in -2i32..=2 {
            let y = 36 + dx.abs() * 4;
            self.window(c + dx * 6 - 2, y, 5, 84 - y, false);
        }
        for dx in -33i32..=33 {
            let y = h - 38 + dx.abs() / 3;
            self.courses(
                c + dx,
                y,
                1,
                &[LINE, GOLD, BRASS, BEAM, PINE[3], PINE[1], LINE],
            );
        }
    }

    fn lowertown(&mut self) {
        let (w, h, c) = (self.w, self.h, self.door);
        self.wall = BRICK;
        self.roof = SLATE;
        self.front(72);
        self.hip_roof(36, 70, SLATE);
        // Rhythmic pointed gables and long recessed brick arcades.
        for x in (75..w - 8).step_by(22) {
            self.rect(x - 9, 54, 19, h - 85, BRICK[1]);
            for j in 0..17 {
                let r = 1 + j * 2 / 3;
                self.rect(x - r, 37 + j, 2 * r + 1, 1, LINE);
                self.rect(x - r + 1, 37 + j, r, 1, SLATE[3]);
                self.rect(x + 1, 37 + j, r - 1, 1, SLATE[1]);
            }
            self.courses(x - 11, 54, 23, &[LINE, GOLD, BEAM]);
            for y in [61, 86, 111, 136] {
                self.window(x - 6, y, 13, 17, false);
                self.courses(x - 8, y - 3, 17, &[STONE[4], BRICK[2], BEAM]);
            }
            self.courses(x - 10, h - 34, 21, &[LINE, BRICK[4], BRICK[2], BEAM]);
        }
        self.rect(c - 23, 43, 47, h - 45, LINE);
        self.rect(c - 21, 44, 43, h - 48, BRICK[2]);
        for dx in [-18, 18] {
            self.rect(c + dx - 2, 47, 5, h - 54, BRICK[1]);
            self.rect(c + dx - 2, 47, 2, h - 54, BRICK[4]);
        }
        self.finial(c, 1);
        for j in 0..37 {
            let r = 3 + j * j / 58;
            self.rect(c - r, 10 + j, r * 2 + 1, 1, LINE);
            self.rect(c - r + 1, 10 + j, r, 1, COPPER[3]);
            self.rect(c + 1, 10 + j, r - 1, 1, COPPER[1]);
            self.dot(c - r / 2, 10 + j, COPPER[4]);
        }
        for y in [46, 84, 120, 156] {
            self.courses(c - 26, y, 53, &[LINE, STONE[4], BRASS, BEAM, LINE]);
        }
        // A rose window of eight coloured panes over the entrance bay.
        for dy in -15i32..=15 {
            for dx in -15i32..=15 {
                let r = dx * dx + dy * dy;
                if r > 225 {
                    continue;
                }
                let ink = if r > 185 {
                    GOLD
                } else if dx * dy == 0 || dx.abs() == dy.abs() || (65..=80).contains(&r) {
                    LINE
                } else if r < 65 {
                    BERRY[3] | LIT
                } else if dx.abs() > dy.abs() {
                    COPPER[3] | LIT
                } else {
                    LAKE[3] | LIT
                };
                self.dot(c + dx, 67 + dy, ink);
            }
        }
        self.north_star(c, 67, 5);
        for y in [95, 131] {
            for dx in [-10, 0, 10] {
                self.window(c + dx - 3, y, 7, 19, false);
            }
        }
        for x in [8, w - 9] {
            self.greenery(x, h - 3, 6);
        }
    }
}
