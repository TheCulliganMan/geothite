//! Roofs and storefronts along the river and working docks.
use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, Kind, LIGHT, LINE, LIT,
    PORCH, SLATE, STONE, Sprite,
};

const MUG: &[&str] = &[
    "   +   +        ",
    "  +   +         ",
    "   +   +        ",
    "oooooooooooo    ",
    "o+=........o oo ",
    "o++++++++++oo++o",
    " o+++####=o   +o",
    " o++####==o ##o ",
    "  o++##==ooo    ",
    "   oooooo       ",
    " +++++++++++    ",
];
const NOTES: &[&str] = &[
    "           ####",
    "      #########",
    "  ########## ##",
    "  ######     ##",
    "  ##         ##",
    "  ##         ##",
    "  ##      +####",
    "  ##     ++####",
    "  ##     ##### ",
    " +##      ###  ",
    "++##           ",
    "###            ",
];

impl Sprite {
    pub(super) fn harbor(&mut self, c: i32, end: i32, y: i32) {
        let p = self.roof;
        self.harbor_roof(c, end, y);
        self.courses(2, y - 1, self.w - 4, &[LINE, p[3], LIGHT, p[1], LINE]);
        if self.snow {
            self.drift(2, y - 2, self.w - 4);
        }
        // The large maritime cooperative has a projecting glazed pilot house.
        if self.h > 128 {
            let x = self.w / 2;
            for floor in 0..3 {
                let top = y + 5 + floor * 25;
                self.rect(x - 22, top, 45, 25, LINE);
                self.rect(x - 21, top + 1, 43, 23, p[1]);
                for i in [-1, 0, 1] {
                    self.window(x + i * 13 - 5, top + 5, 11, 15, false);
                }
                self.courses(x - 24, top + 21, 49, &[LINE, IVORY[4], CEDAR[3], BEAM]);
            }
            self.freighter();
            // Brass anchor over the pilot house.
            self.rect(x - 10, y - 18, 21, 22, LINE);
            self.rect(x - 9, y - 17, 19, 20, p[1]);
            self.motif(
                x - 7,
                y - 16,
                &[
                    "     #####     ",
                    "    #+   +#    ",
                    "    #+   +#    ",
                    "     #####     ",
                    "      +#+      ",
                    "   +++++++++   ",
                    "      +#+      ",
                    "      +#+      ",
                    " +    +#+    + ",
                    " +#   +#+   #+ ",
                    "+##+  +#+  +##+",
                    "  =## +#+ ##=  ",
                    "    =#####=    ",
                    "      +#+      ",
                    "       #       ",
                ],
                [LINE, BEAM, BRASS, GOLD, LIGHT | LIT],
            );
        }
        self.depth = EAVE;
    }

    pub(super) fn trades(&mut self, c: i32, end: i32, y: i32) {
        if self.kind == Kind::Shop {
            self.shop_roof(c, end, y);
            return;
        }
        self.slope(5, y);
        self.chimney(end);
        self.cross_gable(c, 1, y, 20);
        if self.is_site("MN_SPX_LOWERTOWN_CAFE")
            || self.is_site("MN_MINNEAPOLIS_COMMUNITY_KITCHEN")
            || self.is_site("MN_BRAINERD_TRAIL_CAFE")
        {
            self.rect(c - 10, y - 18, 21, 14, LINE);
            self.motif(
                c - 7,
                y - 17,
                MUG,
                [LINE, BEAM, BRASS, BERRY[3], LIGHT | LIT],
            );
        } else if self.is_site("MN_NORTH_SHORE_PIE_SHOP") {
            self.rect(c - 10, y - 17, 21, 14, LINE);
            self.pie_sign(c, y - 16);
        } else {
            self.trade_sign(c, y - 10);
        }
        // Scalloped canvas on the display windows, separated by the door arch.
        for x in 3..self.w - 3 {
            if x.abs_diff(c) < 12 {
                continue;
            }
            let s = if x / 5 % 2 == 0 { self.roof } else { IVORY };
            let lip = if x % 5 == 0 { 0 } else { 2 };
            self.courses(
                x,
                self.h - 26,
                1,
                &[LINE, s[4], s[3], s[3], s[2], s[1], LINE],
            );
            self.rect(x, self.h - 20, 1, lip, s[2]);
            self.dot(x, self.h - 20 + lip, LINE);
        }
    }

    pub(super) fn factory(&mut self, y: i32) {
        if self.industrial_elevation(y) {
            return;
        }
        let n = (self.w / 34).max(2);
        for i in 0..n {
            let left = i * self.w / n;
            let right = (i + 1) * self.w / n;
            for x in left..right {
                let top = 3 + (x - left) * 13 / (right - left);
                self.rect(x, top, 1, y - top + 1, LINE);
                self.rect(
                    x,
                    top + 2,
                    1,
                    y - top - 3,
                    BRICK[if (x - left) % 7 == 0 { 1 } else { 2 }],
                );
                self.courses(x, top, 1, &[LINE, SLATE[4], SLATE[2], LINE]);
                if x > left + 3 && x < right - 2 {
                    let glass = if self.night {
                        GOLD | LIT
                    } else if (x + i) % 9 < 3 {
                        ICE
                    } else {
                        COPPER[2]
                    };
                    self.rect(
                        x,
                        top + 5,
                        1,
                        y - top - 9,
                        if x % 6 == 0 { SLATE[1] } else { glass },
                    );
                }
            }
        }
        self.courses(
            0,
            y - 4,
            self.w,
            &[LINE, STONE[4], SLATE[2], SLATE[1], LINE, BEAM],
        );
        self.chimney(self.w - 12);
    }

    pub(super) fn reading_room(&mut self, c: i32, y: i32) {
        let p = self.roof;
        if self.h >= 96 {
            // Faceted glazed bay between paired sandstone piers.
            let bottom = self.h - 32;
            self.depth = EAVE;
            for d in -17i32..=17 {
                let top = y + d.abs() * d.abs() / 38;
                let x = c + d;
                self.rect(x, top, 1, bottom - top, LINE);
                let glass = if self.night {
                    [BRASS | LIT, GOLD | LIT, LIGHT | LIT]
                } else {
                    [SLATE[1], COPPER[2], COPPER[3]]
                };
                for j in top + 2..bottom - 1 {
                    let color = if d % 7 == 0 || (j - y) % 12 == 0 {
                        LINE
                    } else if (j - y + 2) % 12 == 0 {
                        p[0]
                    } else if (d + j).rem_euclid(12) < 2 {
                        glass[2]
                    } else {
                        glass[usize::from(d < 0)]
                    };
                    self.dot(x, j, color);
                }
                self.courses(x, top, 1, &[LINE, STONE[4], BRASS, LINE]);
            }
            for dx in [-21, 17] {
                for (offset, ink) in STONE.into_iter().enumerate() {
                    self.rect(c + dx + offset as i32, y + 6, 1, bottom - y - 5, ink);
                }
            }
            self.courses(c - 24, bottom - 1, 49, &[LINE, LIGHT, STONE[2], BEAM, LINE]);
            self.depth = PORCH;
        }
        // Two curved leaves and a ribbon bookmark on the lintel.
        for dx in -15i32..=15 {
            let d = dx.abs();
            let y0 = y - 19 + (d - 7) * (d - 7) / 13;
            let x = c + dx;
            self.rect(x, y0, 1, 16, LINE);
            self.rect(x, y0 + 1, 1, 12, p[1]);
            if d < 14 && d > 0 {
                self.rect(x, y0 + 2, 1, 10, if dx < 0 { IVORY[4] } else { IVORY[3] });
                if (3..12).contains(&d) {
                    for dy in [5, 7, 9] {
                        self.dot(x, y0 + dy, IVORY[2]);
                    }
                }
            }
            self.dot(x, y0 + 14, BRASS);
        }
        self.rect(c + 3, y - 12, 3, 10, BERRY[2]);
        self.dot(c + 4, y - 3, BERRY[1]);
        self.depth = EAVE;
    }

    pub(super) fn studio_sign(&mut self, c: i32, y: i32) -> bool {
        let music = self.is_site("MN_MINNEAPOLIS_MUSIC_ROOM");
        let lab = self.is_site("MN_ROCHESTER_FOSSIL_LAB");
        if !music && !lab {
            return false;
        }
        self.rect(c - 11, y - 20, 23, 16, LINE);
        if music {
            self.motif(
                c - 7,
                y - 18,
                NOTES,
                [LINE, BEAM, BRASS, GOLD | LIT, LIGHT | LIT],
            );
        } else {
            self.motif(
                c - 8,
                y - 18,
                &[
                    "     +######   ",
                    "   +##=====##  ",
                    "  +#=  +##  =# ",
                    "  +=  +#==#  == ",
                    "  += +#  #=  == ",
                    "  += +##==   == ",
                    "  +#  ===   == ",
                    "   +##    ===  ",
                    "     +####     ",
                    "       +###### ",
                    "          ==== ",
                ],
                [LINE, BEAM, BRASS, IVORY[3], LIGHT],
            );
        }
        true
    }
}
