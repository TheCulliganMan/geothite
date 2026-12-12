//! Public buildings. These murals use the actual door as their foreground
//! anchor. The skyline can be off-axis, particularly on the corner lots.

use super::super::{
    BEAM, BERRY, BRASS, BRICK, COPPER, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PINE, PLUM, Ramp,
    SLATE, SNOW, STONE, Sprite,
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

    // A tall marble drum, a fluted cupola and a lantern with a gilded cap.
    fn capitol(&mut self) {
        let (w, h, c) = (self.w, self.h, self.w / 2);
        self.roof = LAKE;
        self.front(78);
        self.hip_roof(44, 76, COPPER);
        for x in [12, w - 13] {
            self.finial(x, 24);
            for dx in 0..15 {
                let y = 30 + dx / 5;
                let u = if x < c { x + dx } else { x - dx };
                self.rect(u, y, 1, 10, LINE);
                self.rect(u, y + 1, 1, 8, if dx < 8 { LAKE[2] } else { LAKE[1] });
            }
            self.north_star(if x < c { x + 6 } else { x - 6 }, 35, 3);
            self.rect(x - 1, 39, 3, 5, LINE);
            self.rect(x, 39, 1, 5, GOLD);
            self.rect(x - 9, 46, 19, 31, LINE);
            self.rect(x - 8, 47, 17, 29, STONE[3]);
            self.courses(x - 11, 44, 23, &[LINE, LIGHT, STONE[2], BEAM]);
            self.window(x - 5, 53, 11, 17, false);
            self.courses(x - 8, 72, 17, &[STONE[1], STONE[4], STONE[2]]);
        }
        self.finial(c, 0);
        self.rect(c - 6, 9, 13, 11, LINE);
        for dx in [-5, 0, 5] {
            self.rect(c + dx - 1, 9, 2, 10, STONE[3]);
            self.rect(c + dx, 9, 1, 10, SNOW);
        }
        self.courses(c - 8, 8, 17, &[LINE, GOLD, BRASS, BEAM]);
        for y in 0..31 {
            let r = (34u32.pow(2) - (33 - y as u32).pow(2)).isqrt() as i32;
            for dx in -r..=r {
                let u = dx * 30 / r;
                let ink = match u {
                    -30 | 30 => LINE,
                    _ if y == 0 => LINE,
                    _ if y == 1 => GOLD,
                    -29..=-24 | 12..=22 => STONE[2],
                    -23..=-16 | 2..=11 => STONE[3],
                    -15..=-7 => SNOW,
                    -6..=1 => STONE[4],
                    _ => STONE[1],
                };
                self.dot(c + dx, 19 + y, ink);
                if (y == 14 || y == 24) && u.abs() < 29 {
                    self.dot(c + dx, 19 + y, if u > 12 { STONE[1] } else { STONE[3] });
                }
            }
            for rib in [-27, -20, -11, 0, 11, 20, 27] {
                let x = c + rib * r / 30;
                self.dot(x, 19 + y, STONE[1]);
                self.dot(x - 1, 19 + y, if rib > 18 { STONE[3] } else { SNOW });
            }
        }
        self.rect(c - 35, 49, 71, 29, LINE);
        for dx in (-30..=30).step_by(10) {
            self.window(c + dx - 3, 57, 7, 15, false);
        }
        for dx in (-35..=35).step_by(10) {
            self.rect(c + dx - 1, 53, 4, 22, STONE[2]);
            self.rect(c + dx - 1, 54, 2, 20, STONE[4]);
            self.courses(c + dx - 2, 53, 6, &[LIGHT, STONE[2], BEAM]);
        }
        self.courses(c - 38, 49, 77, &[LINE, STONE[4], BRASS, BEAM]);
        self.courses(c - 39, 74, 79, &[LINE, STONE[4], STONE[2], STONE[1]]);
        self.courses(1, 78, w - 2, &[LINE, STONE[4], STONE[2], BEAM]);
        for x in (4..w - 4).step_by(5) {
            self.rect(x, 82, 3, 3, STONE[4]);
            self.rect(x, 85, 3, 1, BEAM);
        }
        // Projecting portico, front steps and bronze urns.
        let x = self.door;
        self.rect(x - 33, h - 37, 67, 36, SLATE[1]);
        for dx in [-30, -18, 18, 30] {
            self.column(x + dx, h - 35, h - 7);
        }
        for dx in -38i32..=38 {
            let top = h - 55 + dx.abs() / 2;
            self.rect(x + dx, top, 1, h - 34 - top, LINE);
            self.rect(x + dx, top + 1, 1, h - 36 - top, LAKE[1]);
            self.courses(x + dx, top, 1, &[LINE, SNOW, STONE[3], BEAM]);
        }
        self.courses(x - 38, h - 36, 77, &[LINE, STONE[4], BRASS, BEAM]);
        self.north_star(x, h - 42, 6);
        for side in [-1, 1] {
            for i in 0..10 {
                let dx = x + side * (9 + i);
                self.rect(dx, h - 42 + i / 3, 1, 2, BRASS);
                self.dot(dx, h - 43 + i / 3, LIGHT);
                if i % 3 == 0 {
                    self.rect(dx, h - 44 + i / 3, 1, 2, GOLD);
                    self.dot(dx + side, h - 44 + i / 3, LIGHT);
                }
            }
        }
        for i in 0..3 {
            self.courses(x - 33 - i, h - 7 + i * 2, 67 + i * 2, &[STONE[4], STONE[1]]);
        }
        for x in [5, w - 7, w - 31] {
            self.planter(x, h - 3);
        }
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
