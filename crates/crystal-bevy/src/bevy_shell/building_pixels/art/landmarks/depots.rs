//! Local railway stations share an enamel locomotive and a clock. Their
//! silhouettes come from the railway structures behind the platform.
use super::super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PINE,
    PORCH, SLATE, SNOW, STONE, Sprite,
};

// Flared stack, headlamp and three linked driving wheels.
const ENGINE: &[&str] = &[
    "  ++++     +++++++",
    "   ##       #   # ",
    "   ##  +#   #   # ",
    "  ++++++++++#   # ",
    " +###########   # ",
    "++###########===# ",
    " #==========##### ",
    " +###############+",
    "+  ++   +++   ++  ",
    "  +==+ +===+ +==+ ",
    "   ++   +++   ++  ",
];

impl Sprite {
    pub(super) fn depot(&mut self) {
        let c = self.door;
        let y = self.h - 33;
        if self.is_site("MN_MINNEAPOLIS_DISPATCH_OFFICE") {
            self.signal_box(c, y);
        } else if self.w >= 160 {
            self.union_depot(c, y);
        } else if self.is_site("MN_STAPLES_STATION") {
            self.roof = PINE;
            self.wall = BRICK;
            self.front(y);
            self.hip_roof(15, y, PINE);
            self.water_tank(self.w - 17, y);
            self.cross_gable(c, 1, y, 22);
            self.medal(c, y - 8);
            self.engine(c + 27, y - 8);
            self.baggage_cart(self.w - 27);
        } else if self.is_site("MN_GRAND_RAPIDS_SURVEY_DEPOT") {
            self.roof = BERRY;
            self.wall = CEDAR;
            self.front(y);
            self.slope(11, y);
            self.chimney(10);
            self.lodge_peak(self.w - 20, 7, 18);
            self.medal(self.w - 20, 23);
            self.shed_dormer(c, y);
            self.engine(c, y - 7);
            if self.snow {
                self.drift(c - 13, y - 23, 26);
            }
            self.survey_star(c + 26, y - 13);
            self.spruce(self.w - 8, self.h - 2);
        } else if self.is_site("MN_DETROIT_LAKES_STATION") {
            // Twin blue vaults of the lakeside passenger hall.
            self.roof = LAKE;
            self.wall = IVORY;
            self.front(y);
            self.hip_roof(18, y, LAKE);
            self.fanlight(68, y, 21);
            self.fanlight(c, y, 23);
            self.medal(c, y - 9);
            self.engine(68, y - 7);
            self.platform(41, self.w - 4, y + 3);
            self.planter(self.w - 8, self.h - 1);
        } else if self.is_site("MN_WINONA_STATION") {
            self.roof = PINE;
            self.wall = IVORY;
            self.front(y);
            self.slope(13, y);
            self.cross_gable(c, 2, y, 22);
            self.medal(c, y - 8);
            self.engine(self.w - 13, y - 7);
            self.finial(c, 0);
            // Pierced timber brackets carry the projecting porch at Winona.
            for (x, dir) in [(5, 1), (self.w - 6, -1)] {
                self.rect(x - 1, y + 3, 3, 23, BEAM);
                self.rect(x, y + 5, 1, 19, IVORY[4]);
                for j in 0..8 {
                    self.courses(x + dir * j, y + 10 - j, 1, &[LINE, IVORY[4], BEAM]);
                }
                self.courses(x - 2, y + 5, 5, &[PINE[1], GOLD, BEAM]);
            }
            self.greenery(6, self.h - 1, 2);
            self.greenery(self.w - 7, self.h - 1, 2);
        } else {
            self.granite_depot(c, y);
        }
    }

    fn engine(&mut self, x: i32, y: i32) {
        self.depth = PORCH;
        self.rect(x - 12, y - 7, 25, 15, LINE);
        self.rect(x - 11, y - 8, 23, 17, LINE);
        self.rect(x - 11, y - 7, 23, 15, self.roof[0]);
        self.rect(x - 10, y - 7, 21, 1, BRASS);
        self.rect(x - 10, y + 7, 21, 1, BRASS);
        self.motif(
            x - 9,
            y - 5,
            ENGINE,
            [LINE, BEAM, BRASS, GOLD | LIT, LIGHT | LIT],
        );
        for side in [-1, 1] {
            self.dot(x + side * 11, y, IVORY[3]);
        }
        self.depth = EAVE;
    }

    // The far platform carries a stack of leather cases on an iron cart.
    fn baggage_cart(&mut self, x: i32) {
        let y = self.h - 4;
        self.depth = PORCH;
        for (dx, dy, p) in [(1, 0, CEDAR), (12, 0, SLATE), (6, 7, BERRY)] {
            self.rect(x + dx + 3, y - dy - 10, 5, 4, LINE);
            self.rect(x + dx + 4, y - dy - 9, 3, 2, STONE[4]);
            self.rect(x + dx, y - dy - 8, 12, 8, LINE);
            self.rect(x + dx + 1, y - dy - 7, 10, 6, p[2]);
            self.rect(x + dx + 1, y - dy - 7, 10, 1, p[4]);
            for strap in [dx + 2, dx + 9] {
                self.rect(x + strap, y - dy - 7, 1, 6, p[0]);
                self.dot(x + strap, y - dy - 5, GOLD);
            }
        }
        self.courses(x, y - 1, 26, &[LINE, STONE[3], LINE]);
        for dx in [3, 19] {
            self.courses(x + dx, y + 1, 4, &[LINE, SLATE[2], LINE]);
        }
        self.depth = EAVE;
    }

    fn platform(&mut self, a: i32, b: i32, y: i32) {
        self.depth = PORCH;
        let p = self.roof;
        self.courses(a, y, b - a, &[LINE, p[4], p[2], p[1], LINE]);
        for (x, dir) in [(a + 3, 1), (b - 4, -1)] {
            self.rect(x - 1, y + 4, 3, self.h - y - 6, LINE);
            self.rect(x, y + 5, 1, self.h - y - 9, p[3]);
            for i in 0..6 {
                self.courses(x + dir * i, y + 10 - i, 1, &[LINE, p[3], LINE]);
            }
            self.courses(x - 2, self.h - 7, 5, &[LINE, BRASS, BEAM, LINE]);
        }
        self.depth = EAVE;
    }

    fn survey_star(&mut self, x: i32, y: i32) {
        self.motif(
            x - 7,
            y - 8,
            &[
                "       o       ",
                "      o+o      ",
                "      o+#o     ",
                "  oo o+#=o oo  ",
                "  o#o++#==o#o  ",
                "   o+#####=o   ",
                " oo++#ooo#==oo ",
                "o++++#o+o####=o",
                " oo==#ooo#++oo ",
                "   o=#####=o   ",
                "  o=o==#++o=o  ",
                "  oo o=#+o oo  ",
                "      o#o      ",
                "      o=o      ",
                "       o       ",
            ],
            [LINE, BEAM, BRASS, GOLD, LIGHT],
        );
    }

    // The shallow arches have an outer colored metal hood and ribs
    // converging on the clock, with warm panes below the clear upper glass.
    fn fanlight(&mut self, c: i32, y: i32, r: i32) {
        let p = self.roof;
        for dx in -r..=r {
            let x = c + dx;
            for row in y - r..=y {
                let rise = y - row;
                let d = dx * dx + rise * rise;
                if d > r * r {
                    continue;
                }
                let rim = r - d.isqrt();
                let spoke =
                    dx == 0 || rise == dx.abs() || rise * 2 == dx.abs() || rise == dx.abs() * 2;
                let ink = match rim {
                    0 | 1 | 5 => LINE,
                    2 => p[4],
                    3 => p[1],
                    4 => BRASS,
                    _ if spoke => p[0],
                    6 => p[4],
                    _ if self.night && rise < r / 2 => BRASS | LIT,
                    _ if (row + x) % 15 < 2 => ICE,
                    _ if dx < 0 => p[3],
                    _ => p[2],
                };
                self.dot(x, row, ink);
            }
        }
        self.courses(c - r, y, 2 * r + 1, &[LINE, LIGHT, p[2], p[1], LINE]);
    }

    fn water_tank(&mut self, c: i32, y: i32) {
        for side in [-1, 1] {
            self.rect(c + side * 10 - 2, 20, 5, y - 15, LINE);
            self.rect(c + side * 10 - 1, 20, 2, y - 16, CEDAR[3]);
            for k in 0..19 {
                self.courses(c + side * (k - 9), 22 + k / 2, 1, &[LINE, CEDAR[3], BEAM]);
            }
        }
        // Silver hoops follow the curve of the barrel.
        for dx in -15i32..=15 {
            let x = c + dx;
            let bow = (196 - dx * dx) / 75;
            if dx.abs() <= 13 {
                let shade = if dx % 3 == 0 || dx > 9 {
                    1
                } else if dx < 0 {
                    3
                } else {
                    2
                };
                self.rect(x, 7, 1, 12 + bow, CEDAR[shade]);
                for row in [9, 15, 19] {
                    self.courses(x, row + bow, 1, &[LINE, STONE[3], SLATE[1]]);
                }
            }
            let top = 1 + dx.abs() / 3;
            self.rect(x, top, 1, 9 - top, if dx < 0 { BERRY[3] } else { BERRY[2] });
            self.courses(x, top, 1, &[LINE, BERRY[4]]);
            if self.snow {
                // The actual Staples tank is exposed beside the main roof.
                // Powder follows its shallow metal slope; the oxide lower
                // skirt, brass band, silver hoops and wooden barrel stay
                // visible. The original silhouette and summer ink remain.
                self.dot(x, top + 1, SNOW);
                let depth = (3 + (dx.div_euclid(4) + 2).rem_euclid(3)).min(6 - top);
                for j in 2..=depth { self.dot(x, top+j, if j==depth {ICE}else{SNOW}); }
            }
        }
        self.courses(c - 15, 8, 31, &[LINE, BRASS, BEAM]);
        self.rect(c + 12, 11, 2, 13, LINE);
        self.rect(c + 14, 21, 2, 6, BEAM);
    }

    // St Cloud's projecting granite clock bay sits at the far end of
    // the platform. A lower copper porch marks the actual doorway.
    fn granite_depot(&mut self, c: i32, y: i32) {
        self.roof = COPPER;
        self.wall = STONE;
        self.front(y);
        self.hip_roof(15, y, COPPER);
        self.fanlight(c, y, 18);
        self.engine(c, y - 7);
        let a = self.w - 24;
        self.rect(a - 16, 8, 33, y - 3, LINE);
        self.rect(a - 15, 9, 31, y - 5, STONE[3]);
        for row in (9..y).step_by(5) {
            self.rect(a - 10, row, 21, 1, STONE[2]);
            self.rect(a - 10, row + 1, 21, 1, STONE[4]);
        }
        for x in [a - 15, a + 10] {
            self.rect(x, 2, 6, y + 2, LINE);
            for row in (4..y + 1).step_by(5) {
                self.courses(x + 1, row, 4, &[STONE[4], STONE[3], STONE[2], STONE[2]]);
            }
            self.courses(x - 1, 1, 8, &[LINE, STONE[4], STONE[2], BEAM]);
        }
        for dx in -11i32..=11 {
            let top = 2 + dx.abs() / 4;
            self.rect(a + dx, top, 1, 10 - top, STONE[3]);
            self.courses(a + dx, top, 1, &[LINE, LIGHT, STONE[2], BEAM]);
        }
        self.courses(a - 17, y + 1, 35, &[LINE, LIGHT, STONE[2], STONE[1], LINE]);
        self.medal(a, 20);
        self.column(a - 16, y + 5, self.h - 2);
        self.column(a + 16, y + 5, self.h - 2);
    }

    fn semaphore(&mut self, a: i32, bottom: i32) {
        self.rect(a - 7, 6, 2, bottom - 6, LINE);
        self.rect(a - 2, 1, 5, bottom, LINE);
        self.rect(a - 1, 2, 2, bottom - 2, STONE[3]);
        for y in (4..bottom).step_by(5) {
            self.rect(a - 6, y, 7, 1, SLATE[1]);
        }
        for (y, dir) in [(4, -1), (14, 1)] {
            for dx in 0..14 {
                let color = if (10..=11).contains(&dx) {
                    LIGHT
                } else {
                    BERRY[2]
                };
                self.courses(a + dx * dir, y, 1, &[LINE, color, color, LINE]);
            }
            self.rect(a - 3, y - 2, 7, 7, LINE);
            self.rect(
                a - 1,
                y,
                3,
                3,
                if dir > 0 {
                    PINE[3] | LIT
                } else {
                    BERRY[3] | LIT
                },
            );
            self.dot(a - 1, y, LIGHT | LIT);
        }
    }

    // Brick equipment rooms with a broad glazed signal cabin cantilevered
    // beyond the corner. A ladder climbs to the semaphore beside the cabin.
    fn signal_box(&mut self, c: i32, y: i32) {
        self.roof = SLATE;
        self.wall = BRICK;
        self.front(38);
        self.hip_roof(22, 38, SLATE);
        self.semaphore(17, y);
        for x in [37, 46, 55, 64, 73, 82] {
            self.rect(x, 11, 10, 26, LINE);
            self.window(x + 1, 14, 8, 20, false);
            self.rect(x, 32, 1, 5, BRASS);
        }
        for dx in -32i32..32 {
            let top = 3 + (dx.abs() - 20).max(0) * 2 / 3;
            let x = 64 + dx;
            self.rect(x, top, 1, 12 - top, LINE);
            self.rect(
                x,
                top + 1,
                1,
                11 - top,
                SLATE[if dx % 6 == 0 { 1 } else { 2 }],
            );
            self.dot(x, top + 1, SLATE[4]);
        }
        self.courses(32, 11, 64, &[LINE, COPPER[3], COPPER[1], LINE]);
        self.courses(33, 34, 62, &[LINE, LIGHT, CEDAR[2], BEAM, LINE]);
        for x in (36..94).step_by(8) {
            self.courses(x, 38, 3, &[BEAM, BRASS, LINE]);
        }
        self.courses(0, y, self.w, &[LINE, SLATE[3], SLATE[1], LINE]);
        // Freight dispatch receives written orders. Reserve the locomotive
        // for passenger stations and hang the clipboard above the bars.
        self.rect(5, y - 16, 25, 16, LINE);
        self.rect(6, y - 15, 23, 14, COPPER[1]);
        self.motif(
            10,
            y - 17,
            &[
                "    ooooooo    ",
                "ooooo#+++#ooooo",
                "o==o#######o==o",
                "o=++ooooooo++=o",
                "o=+++++++++++=o",
                "o=+.......+++=o",
                "o=+++++++++++=o",
                "o=+.....++##+=o",
                "o=+++++++####=o",
                "o=+....++####=o",
                "o=++++++++##+=o",
                "o=+++++++++++=o",
                "o=============o",
                "ooooooooooooooo",
            ],
            [LINE, SLATE[1], BRASS, BERRY[3], LIGHT | LIT],
        );
        self.medal(c, y - 11);
        self.lantern(8, self.h - 16);
    }

    fn union_depot(&mut self, c: i32, y: i32) {
        let w = self.w;
        self.roof = COPPER;
        self.wall = STONE;
        self.front(y);
        // Long, low head house. The wings end in square limestone pylons,
        // with a recessed band of glass above the baggage platforms.
        // The train shed reaches the rail bed along the full rear wall.
        // Each rib turns over the crown of the vaulted skylight.
        for x in 0..w {
            let rib = x % 14;
            self.rect(x, 0, 1, 28, LINE);
            for j in 1..25 {
                let pane = match (rib, j) {
                    (0 | 13, _) | (_, 5 | 16 | 22) => SLATE[0],
                    (1, _) | (_, 1 | 6) => COPPER[4],
                    (_, 2..=4) => SLATE[2],
                    (_, 7..=9) => COPPER[3],
                    _ if (x + j) % 12 < 2 => ICE,
                    _ => COPPER[1],
                };
                self.dot(x, j, pane);
            }
        }
        self.hip_roof(15, 29, COPPER);
        for (left, right) in [(6, c - 51), (c + 51, w - 6)] {
            self.rect(left, 30, right - left, 35, LINE);
            let bays = (right - left) / 15;
            for i in 0..bays {
                let a = left + (right - left) * i / bays;
                let b = left + (right - left) * (i + 1) / bays;
                self.window(a + 2, 34, b - a - 4, 23, false);
                self.column(a, 31, y + 1);
            }
            self.column(right, 31, y + 1);
            self.courses(left - 5, 26, right - left + 11, &[LINE, LIGHT, STONE[2], BEAM, LINE]);
            self.courses(left - 5, 59, right - left + 11, &[LINE, STONE[4], BEAM, LINE]);
        }
        for x in [17, w - 18] {
            self.rect(x - 14, 13, 29, 49, LINE);
            self.rect(x - 13, 14, 27, 46, STONE[3]);
            self.courses(x - 16, 12, 33, &[LINE, LIGHT, STONE[2], BEAM, LINE]);
            self.window(x - 8, 20, 17, 22, false);
            self.column(x - 11, 17, y + 1);
            self.column(x + 11, 17, y + 1);
            self.engine(x, y - 12);
        }
        // The clock sits in the pediment rather than over a second arch.
        // Keep the colonnade down to the pavement on either side of the
        // single live door. The shorter wings end above the ticket windows.
        self.depth = EAVE;
        self.rect(c - 53, 24, 107, 67, LINE);
        for dx in [-45, -27, -9, 9, 27, 45] {
            self.window(c + dx - 7, 35, 15, 24, false);
            if dx.abs() > 9 {
                self.window(c + dx - 6, 69, 13, 17, false);
            }
        }
        self.depth = PORCH;
        for dx in [-52, -35, -18, 18, 35, 52] {
            self.column(c + dx, 31, self.h - 3);
        }
        for dx in -61i32..=61 {
            let top = 1 + dx.abs() * 21 / 61;
            self.rect(c + dx, top, 1, 27 - top, STONE[3]);
            self.courses(c + dx, top, 1, &[LINE, COPPER[3], COPPER[1], LIGHT, BEAM]);
        }
        self.courses(c - 61, 26, 123, &[LINE, STONE[4], STONE[2], BEAM, STONE[3], LINE]);
        for x in (c - 57..c + 57).step_by(5) {
            self.courses(x, 30, 2, &[IVORY[4], BRASS, LINE]);
        }
        for side in [-1, 1] {
            for i in 0..18 {
                let x = c + side * (10 + i);
                self.courses(x, 14 + i / 4, 1, &[LINE, GOLD, BRASS, BEAM]);
                if i < 10 {
                    self.courses(x, 18 + i / 4, 1, &[LINE, BRASS, BEAM]);
                }
            }
        }
        self.medal(c, 16);
        self.courses(c - 55, 90, 111, &[LINE, LIGHT, STONE[2], STONE[4], STONE[1], LINE]);
        // Raised bronze lettering across the Union Depot cornice.
        self.rect(c - 26, y - 4, 53, 10, LINE);
        self.rect(c - 25, y - 3, 51, 8, COPPER[0]);
        self.motif(
            c - 22,
            y - 2,
            &[
                "# # #  # ###  ##  #  #   ##  ### ###  ##  ###",
                "# # ## #  #  #  # ## #   # # #   # # #  #  # ",
                "# # # ##  #  #  # # ##   # # ##  ### #  #  # ",
                "# # #  #  #  #  # #  #   # # #   #   #  #  # ",
                "### #  # ###  ##  #  #   ##  ### #    ##   # ",
            ],
            [LINE, BEAM, BRASS, GOLD | LIT, LIGHT],
        );
        self.rect(c - 25, y + 4, 51, 1, BRASS);
        self.platform(4, c - 55, y + 3);
        self.platform(c + 55, w - 4, y + 3);
        self.baggage_cart(w - 38);
        self.planter(14, self.h - 1);
        self.depth = EAVE;
    }
}

#[cfg(test)]
#[test]
fn staples_water_tank_roof_collects_powder_without_repainting_barrel_or_hoops() {
    use super::super::{CLEAR,Fixtures,Kind,facade_seed};
    let c=79;
    for night in [false,true] {
        let make=|snow| {
            let mut art=Sprite{depth:0,w:96,h:64,door:24,kind:Kind::Station,double:false,
                seed:facade_seed("MN_STAPLES_STATION"),night,snow,roof:PINE,wall:BRICK,
                pixels:vec![CLEAR;96*64],fixtures:Fixtures::default()};
            art.water_tank(c,31);art.pixels
        };
        let clear=make(false);let snow=make(true);
        let mut powder=0;
        for y in 0..64 {for x in 0..96 {
            let i=y*96+x;
            if clear[i]!=snow[i] {
                assert!((c-15..=c+15).contains(&(x as i32)) && y<=7);
                assert!(matches!(snow[i]&0xffffff,SNOW|ICE));powder+=1;
            }
        }}
        assert!(powder>=60,"{powder} tank roof pixels");
        assert_eq!(&clear[8*96..],&snow[8*96..]);
    }
}
