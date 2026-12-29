//! Skyline landmarks for the streets between the civic buildings.
use super::{
    BEAM, BERRY, BRASS, BRICK, COPPER, EAVE, GOLD, ICE, IVORY, Kind, LAKE, LIGHT, LINE, LIT, PINE,
    PLUM, PORCH, SLATE, SNOW, STONE, Sprite, TRIM,
};

#[path = "observatory_snow.rs"]
mod observatory_snow;

impl Sprite {
    pub(super) fn downtown(&mut self, eave: i32) -> bool {
        if self.is_site("MN_MINNEAPOLIS_MUSIC_ROOM")
            || self.is_site("MN_SPX_SUMMIT_EXHIBITION_CLUB")
        {
            self.theatre(eave);
        } else if self.is_site("MN_DULUTH_X_WEATHERSTUDY_1F")
            || self.is_site("MN_SPX_SOUTH_LANDING_SURVEY")
        {
            self.observatory(eave);
        } else if self.is_site("MN_SPX_CAPITOL_LIBRARY")
            || self.is_site("MN_MINNEAPOLIS_COMMUNITY_LIBRARY")
            || self.is_site("MN_DULUTH_X_READINGHALL_1F")
        {
            self.library(eave);
        } else if self.is_site("MN_SPX_SUMMIT_PRESS_HOUSE") {
            // The press occupies the full four-square elevation, including
            // the two courses above the old shopfront. Hang a folded paper
            // below the gable and leave the print room window exposed.
            self.slope(6, eave);
            self.chimney(self.w - 12);
            self.cross_gable(self.door, 0, eave, 21);
            self.motif(
                self.door - 8,
                eave - 18,
                &[
                    "  ooooooooooooo  ",
                    "  o++++++++++#o  ",
                    "  o+oooooooo+#o  ",
                    "ooo++++++++++#o  ",
                    "o#o+....+...+#o  ",
                    "o#o+.==.+++++#o  ",
                    "o#o+....+...+#o  ",
                    "o#o++++++++++#o  ",
                    "o#o+...+....+#o  ",
                    "o#o++++++++++#o  ",
                    " o###########o   ",
                    "  ooooooooooo    ",
                ],
                [LINE, SLATE[1], BRASS, STONE[3], LIGHT | LIT],
            );
        } else if self.is_site("MN_MINNEAPOLIS_ARTS_STUDIO")
            || self.is_site("MN_MINNEAPOLIS_PATTERN_STUDIO")
            || self.is_site("MN_MINNEAPOLIS_PRINT_SHOP")
            || self.is_site("MN_MINNEAPOLIS_COURIERS_DESK")
            || self.is_site("MN_MINNEAPOLIS_BOOKBINDER")
        {
            self.atelier(eave);
        } else if self.is_site("MN_DULUTH_X_UNIONHALL_1F")
            || self.is_site("MN_SPX_COMMUNITY_HALL")
            || self.is_site("MN_MINNEAPOLIS_FIELD_CLUB")
            || self.is_site("MN_SPX_ARCHIVE_ANNEX")
        {
            self.assembly(eave);
        } else {
            return false;
        }
        true
    }

    // Pair each narrow tower with the bays below it. The far side of each
    // facet is a continuous strip of shadow, even across the sills.
    fn spire(&mut self, c: i32, tip: i32, bottom: i32) {
        let p = self.roof;
        self.depth = EAVE;
        for dx in -11i32..=11 {
            let x = c + dx;
            let side = if dx < -6 {
                4
            } else if dx < 6 {
                3
            } else {
                2
            };
            self.rect(
                x,
                tip + 16,
                1,
                bottom - tip - 16,
                if matches!(dx.abs(), 7 | 11) {
                    LINE
                } else {
                    STONE[side]
                },
            );
            let y = tip + 2 + dx.abs() * 5 / 4;
            self.rect(x, y, 1, 18 + tip - y, LINE);
            self.rect(
                x,
                y + 1,
                1,
                16 + tip - y,
                p[if dx < -4 {
                    3
                } else if dx < 3 {
                    2
                } else {
                    1
                }],
            );
            if dx.abs() < 10 {
                self.dot(x, y + 1, if dx < 0 { p[4] } else { p[2] });
            }
        }
        self.courses(c - 12, tip + 16, 25, &[LINE, STONE[4], BRASS, BEAM]);
        self.courses(c - 1, tip, 3, &[LINE, GOLD, BRASS, LINE]);
        let n = ((bottom - tip - 20) / 22).max(1);
        for i in 0..n {
            let y = tip + 24 + i * (bottom - tip - 20) / n;
            self.window(c - 4, y, 9, (bottom - y - 4).min(14), false);
        }
        self.courses(c - 11, bottom - 3, 23, &[LINE, STONE[4], STONE[2], BEAM]);
    }

    fn library(&mut self, y: i32) {
        let c = self.w / 2;
        let base = self.h - 31;
        let cathedral = self.is_site("MN_SPX_CAPITOL_LIBRARY");
        self.roof = if cathedral { LAKE } else { PINE };
        self.slope(if cathedral { 14 } else { 9 }, y);
        for x in (18..self.w - 12).step_by(24) {
            if (x - c).abs() > 31 {
                self.dormer(x, y - 3);
            }
        }
        let stone = if cathedral { STONE } else { IVORY };
        for dx in -32i32..=32 {
            let x = c + dx;
            let top = if cathedral {
                1 + dx.abs() * 3 / 4
            } else {
                3 + dx * dx / 53
            };
            self.rect(x, top, 1, base - top, LINE);
            self.rect(
                x,
                top + 2,
                1,
                base - top - 3,
                if dx.abs() > 27 {
                    stone[2]
                } else {
                    self.roof[0]
                },
            );
            self.courses(x, top + 1, 1, &[stone[4], stone[3], stone[2], BEAM]);
            if (26..=27).contains(&dx.abs()) {
                self.rect(x, top + 5, 1, base - top - 6, stone[4]);
            }
        }
        let r = if base < 80 { 18 } else { 22 };
        let cy = y + r - 6;
        if self.is_site("MN_DULUTH_X_READINGHALL_1F") {
            self.lake_glass(c, cy, r);
        } else {
            self.rose(c, cy, r);
        }
        if base > cy + r + 8 {
            // The stacks show through the long windows below the rose.
            for dx in [-16, 0, 16] {
                let top = cy + r + 5;
                self.window(c + dx - 6, top, 13, base - top - 3, false);
                for floor in (top + 8..base - 4).step_by(12) {
                    self.display(c + dx - 5, floor, 11);
                    self.rect(c + dx - 5, floor, 11, 1, BRASS);
                }
            }
        }
        self.courses(
            c - 34,
            base - 2,
            69,
            &[LINE, stone[4], stone[2], BEAM, LINE],
        );
        if cathedral {
            for x in [14, self.w - 15] {
                self.spire(x, 3, base);
            }
        } else if self.w >= 144 {
            for x in [18, self.w - 19] {
                self.spire(x, 11, y + 27);
            }
        }
        self.depth = PORCH;
        self.trade_sign(c, 14);
    }

    // A small sunset in the reading hall's lake-facing lunette.
    fn lake_glass(&mut self, c: i32, y: i32, r: i32) {
        for dx in -r..=r {
            for dy in -r..=r {
                let rr = dx * dx + dy * dy;
                let pane = if rr > r * r {
                    continue;
                } else if rr > (r - 2).pow(2) {
                    if dx + dy < 0 { IVORY[4] } else { BRASS }
                } else if dy == 4 {
                    LINE
                } else if dy > 4 {
                    if dy % 3 == 0 && dx.abs() < 11 - dy / 2 {
                        GOLD | LIT
                    } else if (dx + dy / 3).rem_euclid(11) < 6 {
                        LAKE[2]
                    } else {
                        COPPER[3]
                    }
                } else if dx * dx + (dy - 3).pow(2) <= 90 {
                    LIGHT | LIT
                } else if dy > 0 {
                    BERRY[3]
                } else if dy > -6 {
                    BRASS
                } else {
                    PLUM[2]
                };
                self.dot(c + dx, y + dy, pane);
            }
        }
        for (x, j) in [(-8, -5), (3, -9)] {
            self.motif(c + x, y + j, &["oo   oo", "  o o  ", "   o   "], [LINE; 5]);
        }
    }

    fn rose(&mut self, c: i32, y: i32, r: i32) {
        let blue = if self.night {
            [LAKE[2] | LIT, ICE | LIT]
        } else {
            [LAKE[2], ICE]
        };
        let warm = if self.night {
            [BRASS | LIT, LIGHT | LIT]
        } else {
            [BERRY[2], GOLD]
        };
        let green = if self.night {
            [COPPER[3] | LIT, PINE[4] | LIT]
        } else {
            [PINE[2], COPPER[4]]
        };
        for a in -r..=r {
            for b in -r..=r {
                let d = a * a + b * b;
                if d > r * r {
                    continue;
                }
                let (u, v) = (a.abs().max(b.abs()), a.abs().min(b.abs()));
                let axis = (u - r * 2 / 3).pow(2) + v * v;
                let diagonal = (u - r / 2).pow(2) + (v - r / 2).pow(2);
                let petal = axis.min(diagonal);
                let glass = if axis < diagonal {
                    blue
                } else if self.roof == LAKE {
                    warm
                } else {
                    green
                };
                let ink = if d > (r - 1).pow(2) {
                    LINE
                } else if d > (r - 3).pow(2) {
                    if a + b < 0 { LIGHT } else { BRASS }
                } else if d <= 5 {
                    LIGHT | LIT
                } else if d <= 18 {
                    GOLD | LIT
                } else if d <= 31 || petal >= (r / 4 + 1).pow(2) {
                    self.roof[0]
                } else if petal >= (r / 4).pow(2) {
                    BRASS
                } else if v == 0 || u == v {
                    self.roof[0]
                } else if petal < 9 {
                    glass[1]
                } else {
                    glass[0]
                };
                self.dot(c + a, y + b, ink);
            }
        }
    }

    fn observatory(&mut self, y: i32) {
        let weather = self.is_site("MN_DULUTH_X_WEATHERSTUDY_1F");
        self.roof = if weather { SLATE } else { COPPER };
        let c = if weather { self.w / 2 } else { self.w - 36 };
        self.slope(16, y);
        let p = self.roof;
        for dx in -26i32..=26 {
            let x = c + dx;
            let dome = (26 * 26 - dx * dx).isqrt();
            let top = y - 2 - dome * 9 / 10;
            self.rect(x, top, 1, y - top, LINE);
            let tone = match dx {
                -26..=-21 => 2,
                -20..=-13 => 3,
                -12..=-4 => 4,
                -3..=7 => 3,
                8..=17 => 2,
                _ => 1,
            };
            self.rect(x, top + 1, 1, y - top - 1, p[tone]);
            if dx % 9 == 0 {
                self.rect(x, top + 1, 1, y - top - 1, p[1]);
            }
            self.dot(x, top + 1, if dx < 0 { ICE } else { p[3] });
            // This metal dome is laid over the previously snowy rear slope.
            // Catch powder on its actual upper curves, leaving the lower
            // copper/slate panels and the optical mechanism unchanged.
            if self.snow {
                let cap = observatory_snow::depth(dx, dome, y - top - 1);
                for row in 0..cap {
                    let ink = if row == cap-1 || (dx > 0 && dx % 9 == 0) { ICE } else { SNOW };
                    self.dot(x, top+1+row, ink);
                }
            }
        }
        // Open observation slit, with the objective projecting towards the sky.
        self.rect(c - 3, y - 25, 10, 24, LINE);
        for x in [c - 4, c + 7] {
            self.rect(x, y - 25, 2, 24, STONE[3]);
        }
        for i in 0..21 {
            let x = c + 2 + i;
            let top = 13 - i / 2;
            self.rect(x, top, 1, 9, LINE);
            self.courses(x, top + 1, 1, &[LIGHT, GOLD, BRASS, BRASS, BEAM]);
            if i == 6 || i == 16 {
                self.rect(x, top, 2, 8, LINE);
            }
        }
        self.motif(
            c + 17,
            0,
            &[
                "  oooo  ", " o+###o ", "o+#oo=#o", "o+o++o#o", "o#o+#o=o", "o=#oo=#o", " o====o ",
                "  oooo  ",
            ],
            [LINE, BEAM, BRASS, GOLD, LIGHT | LIT],
        );
        self.courses(
            c - 28,
            y - 3,
            57,
            &[LINE, STONE[4], STONE[2], LINE, p[1], BEAM],
        );
        for x in (c - 22..c + 23).step_by(11) {
            self.window(x - 4, y + 5, 9, 19, false);
        }
        self.courses(c - 27, y + 25, 55, &[LINE, STONE[4], BRASS, BEAM, LINE]);
        if !weather {
            self.cross_gable(self.door, 4, y, 25);
            self.rose(self.door, y - 9, 8);
        }
    }

    fn theatre(&mut self, y: i32) {
        let c = self.w / 2;
        let music = self.is_site("MN_MINNEAPOLIS_MUSIC_ROOM");
        let p = if music { PLUM } else { BERRY };
        self.roof = p;
        self.slope(14, y);
        let bottom = self.h - 30;
        for dx in -43i32..=43 {
            let x = c + dx;
            let tier = (dx.abs() + 4) / 10;
            let top = 1 + tier * 5;
            self.rect(x, top, 1, bottom - top, LINE);
            if dx.abs() != 43 {
                self.rect(
                    x,
                    top + 1,
                    1,
                    bottom - top - 3,
                    if tier % 2 == 0 { p[1] } else { p[0] },
                );
                self.courses(x, top + 1, 1, &[IVORY[4], GOLD, BRASS, BEAM]);
                if self.snow {
                    self.dot(x,top+1,if matches!((dx.abs()+4)%10,0|1|8|9){ICE}else{SNOW});
                }
                if (dx.abs() + 5) % 10 < 2 {
                    self.rect(x, top + 4, 1, bottom - top - 6, BRASS);
                }
                if (dx.abs() + 1) % 10 == 0 && tier > 1 {
                    self.rect(
                        x,
                        top + 8,
                        1,
                        bottom - top - 13,
                        if self.night { GOLD | LIT } else { p[3] },
                    );
                }
            }
        }
        for dx in -24i32..=24 {
            let top = 25 + dx * dx / 32;
            let x = c + dx;
            self.rect(x, top, 1, bottom - top, LINE);
            self.courses(x, top, 1, &[LINE, LIGHT, BRASS, BEAM]);
            for row in top + 5..bottom - 5 {
                let rib = (dx.abs() * 8 + (bottom - row)) / (2 * (bottom - row));
                let line = (1..=4).any(|i| dx.abs() == (bottom - row) * i / 4);
                let ink = if line {
                    BRASS
                } else if dx == 0 {
                    GOLD
                } else {
                    p[1 + rib as usize % 2]
                };
                self.dot(x, row, ink);
            }
        }
        if music {
            self.studio_sign(c, y);
        } else {
            self.rose(c, 18, 11);
        }
        self.depth = PORCH;
        // Piano keys on the canopy. The black keys fall in groups of two and three.
        let end = c + 47;
        for x in c - 47..end {
            let col = x - (c - 47);
            let top = bottom - 6 + ((x - c).abs() - 39).max(0) / 2;
            self.rect(x, top, 1, 12, LINE);
            self.courses(
                x,
                top + 1,
                1,
                &[BRASS, p[1], p[1], p[2], p[2], p[1], p[1], BRASS],
            );
            // The piano-key or engraved face is vertical and remains legible.
            // Only its exposed horizontal upper copper/brass ledge holds snow.
            if self.snow {
                self.dot(x,top+1,if (x-c).abs()>39||col%7==0{ICE}else{SNOW});
            }
            if music {
                self.rect(
                    x,
                    top + 2,
                    1,
                    7,
                    if col % 4 == 0 {
                        BEAM
                    } else if self.night {
                        IVORY[3] | LIT
                    } else {
                        IVORY[4]
                    },
                );
                if matches!((col / 4) % 7, 1 | 2 | 4 | 5 | 6) && col % 4 < 2 {
                    self.rect(x, top + 2, 1, 4, LINE);
                }
            }
            if col % 4 == 1 {
                self.dot(x, top + 9, LIGHT | LIT);
                if !music {
                    self.dot(x, top + 4, GOLD | LIT);
                }
            }
        }
        self.depth = EAVE;
    }

    fn atelier(&mut self, y: i32) {
        let print = self.kind == Kind::Books;
        let c = self.door;
        let other = if c < self.w / 2 { self.w - 16 } else { 15 };
        let mail = self.is_site("MN_MINNEAPOLIS_COURIERS_DESK");
        self.roof = if mail {
            LAKE
        } else if print {
            PINE
        } else {
            PLUM
        };
        if self.is_site("MN_MINNEAPOLIS_PRINT_SHOP") {
            self.factory(y);
            self.trade_sign(c, y - 7);
        } else {
            self.slope(9, y);
            self.cross_gable(c, 1, y, 21);
            if print {
                self.chimney(other);
                self.reading_room(c, y + 1);
            } else if mail {
                self.mail_sign(c, y - 10);
            } else {
                let palette = self.is_site("MN_MINNEAPOLIS_ARTS_STUDIO");
                self.rect(c - 11, y - 18, 23, 15, LINE);
                if palette {
                    self.motif(
                        c - 9,
                        y - 17,
                        &[
                            "     +++++++     ",
                            "   +++++++++++   ",
                            "  ++##+++==++++  ",
                            " ++####+====++++ ",
                            " ++####++==+++++ ",
                            " +++##+++++++..++",
                            "++++++++++++....+",
                            "++===+++oo+++..++",
                            "++===++oooo+++++ ",
                            " +++++++oo++     ",
                            "  ++...++++      ",
                            "    ++++++       ",
                        ],
                        [LINE, PINE[3], LAKE[3], BERRY[2], IVORY[4]],
                    );
                } else {
                    for x in -9i32..=9 {
                        for t in -6i32..=6 {
                            let d = x.abs() + t.abs();
                            self.dot(
                                c + x,
                                y - 11 + t,
                                [PLUM[2], BERRY[3], IVORY[3], COPPER[2]][(d / 2 % 4) as usize],
                            );
                        }
                    }
                }
                for i in 0..4 {
                    let ink = [COPPER, BERRY, IVORY, PLUM][i as usize];
                    let x = other - 9 + 5 * i;
                    self.rect(x, y - 14, 5, 15, LINE);
                    self.rect(x + 1, y - 13, 3, 11, ink[2]);
                    self.rect(x + 1, y - 13, 1, 11, ink[3]);
                }
            }
        }
        self.courses(2, y + 1, self.w - 4, &[LINE, IVORY[3], BEAM]);
    }

    fn assembly(&mut self, y: i32) {
        let c = self.w / 2;
        let annex = self.kind == Kind::Books;
        let west = self.is_site("MN_MINNEAPOLIS_FIELD_CLUB");
        self.roof = if annex {
            COPPER
        } else if west {
            PINE
        } else {
            SLATE
        };
        self.slope(10, y);
        if self.is_site("MN_DULUTH_X_UNIONHALL_1F") {
            self.spire(c, 1, self.h - 29);
            for x in [24, self.w - 25] {
                self.cross_gable(x, 5, y, 19);
            }
            self.rose(c, y + 5, 8);
            return;
        }
        if west || annex {
            let x = if west { 17 } else { self.w - 18 };
            self.spire(x, 1, self.h - 29);
            self.cross_gable(self.door, 4, y, 24);
            if annex {
                self.trade_sign(self.door, y - 9);
            } else {
                self.rose(self.door, y - 10, 8);
            }
        } else {
            for x in [15, self.w - 16] {
                self.spire(x, 6, y + 27);
            }
            for dx in -40i32..=40 {
                let top = 2 + dx.abs() / 2;
                let x = c + dx;
                self.rect(x, top, 1, y - top, LINE);
                self.rect(
                    x,
                    top + 2,
                    1,
                    y - top - 4,
                    if dx < 0 { BRICK[3] } else { BRICK[2] },
                );
                self.courses(x, top + 1, 1, &[STONE[4], STONE[2], BEAM, LINE]);
            }
            self.rose(c, 19, 9);
        }
        self.depth = TRIM;
        self.courses(
            2,
            y - 1,
            self.w - 4,
            &[LINE, STONE[4], STONE[2], BEAM, LINE],
        );
        self.depth = EAVE;
    }
}
