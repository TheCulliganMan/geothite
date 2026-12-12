//! Small hand-pixelled motifs. These are drawn at native resolution, including
//! the merchandise behind the lower panes and the overhanging leaves.

use super::{BEAM, BRASS, CEDAR, GOLD, ICE, Ink, Kind, LIGHT, LINE, LIT, PINE, SNOW, Sprite};

const SPRIG: &[&str] = &[
    "  ooo   ", " o+##ooo", "o##+=+oo", "o=++#=.o", " o==..o ", "  ooo   ",
];
const LIFE_RING: &[&str] = &[
    "  ooooo  ",
    " o#+++#o ",
    "o.##=##.o",
    "o+=ooo=+o",
    "o+=o o=+o",
    "o+=ooo=+o",
    "o.#===#.o",
    " o.+++.o ",
    "  ooooo  ",
];
const LOAF: &[&str] = &[
    "   oooooooo  ",
    " oo+#++#++#o ",
    "o+++=++=++=+o",
    "o###########o",
    "o=#########=o",
    " o=========o ",
    "  ooooooooo  ",
];

impl Sprite {
    pub(super) fn motif(&mut self, x: i32, y: i32, rows: &[&str], palette: [Ink; 5]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, mark) in row.bytes().enumerate() {
                let index = match mark {
                    b'o' => 0,
                    b'.' => 1,
                    b'=' => 2,
                    b'#' => 3,
                    b'+' => 4,
                    _ => continue,
                };
                self.dot(x + i as i32, y + j as i32, palette[index]);
            }
        }
    }

    pub(super) fn lantern(&mut self, x: i32, y: i32) {
        self.rect(x - 1, y, 3, 10, LINE);
        self.rect(x - 2, y + 2, 5, 7, LINE);
        self.courses(
            x - 1,
            y + 2,
            3,
            &[
                BRASS,
                LINE,
                0xe96a33 | LIT,
                GOLD | LIT,
                GOLD | LIT,
                BRASS | LIT,
            ],
        );
        self.rect(x, y + 4, 1, 3, LIGHT | LIT);
        self.dot(x, y + 9, GOLD);
    }

    pub(super) fn greenery(&mut self, x: i32, bottom: i32, layers: i32) {
        let foliage = if self.snow {
            [0x20324e, 0x255267, 0x439897, ICE, SNOW]
        } else {
            [0x193343, 0x1e5752, 0x328153, 0x76bb4d, 0xc6e94e]
        };
        for row in 0..layers {
            let y = bottom - 6 - row * 4;
            let dx = if row % 2 == 0 { 1 } else { -1 };
            self.motif(x - 4 + dx, y, SPRIG, foliage);
            if !self.snow && row % 3 == 0 {
                self.rect(x - 1 + dx, y + 3, 2, 2, 0xe03557);
                self.dot(x - 1 + dx, y + 3, 0xffaf8d);
                self.dot(x + 2 + dx, y + 2, GOLD);
            }
        }
    }

    pub(super) fn planter(&mut self, x: i32, bottom: i32) {
        self.rect(x - 4, bottom - 6, 8, 6, LINE);
        self.courses(
            x - 3,
            bottom - 6,
            6,
            &[0xffae66, 0xbb543c, BEAM, 0xde6544, 0xb54640],
        );
        self.rect(x - 2, bottom - 5, 1, 3, 0xffb36d);
        self.greenery(x, bottom - 5, 2);
    }

    pub(super) fn display(&mut self, x: i32, y: i32, w: i32) {
        match self.kind {
            Kind::Books => {
                self.rect(x, y - 6, w, 6, LINE);
                for i in (1..w - 1).step_by(3) {
                    let n = (x + i * 3 + y) as usize;
                    let h = 3 + (n % 4) as i32;
                    let book = [0x9a3854, 0x3faf98, 0xde6540, 0x7a548e, BRASS][n % 5];
                    self.rect(x + i, y - h, 2, h, book);
                    self.rect(
                        x + i,
                        y - h + 1,
                        2,
                        1,
                        if self.night { GOLD | LIT } else { LIGHT },
                    );
                }
            }
            Kind::Harbor if w >= 9 && (x + w / 2).abs_diff(self.door) < 31 && x > self.door => {
                self.motif(
                    x + (w - 9) / 2,
                    y - 7,
                    LIFE_RING,
                    [LINE, 0xb61f3a, 0xa9988e, 0xfa432f, SNOW],
                );
            }
            Kind::Bakery if w >= 13 && (x + w / 2).abs_diff(self.door) < 30 => {
                self.motif(
                    x + (w - 13) / 2,
                    y - 6,
                    LOAF,
                    [LINE, BEAM, 0xb24a2e, 0xffa23c, LIGHT | LIT],
                );
            }
            Kind::Shop | Kind::Fair | Kind::Bakery if (x / 10) % 3 != 2 => {
                for dx in (2..w - 2).step_by(5) {
                    let jar = [super::BERRY, super::CLAY, super::PINE, super::PLUM]
                        [((x + dx) / 5) as usize % 4];
                    self.rect(x + dx - 2, y - 4, 5, 5, LINE);
                    self.rect(x + dx - 1, y - 6, 3, 4, LINE);
                    self.rect(x + dx - 1, y - 3, 3, 3, jar[2]);
                    self.dot(x + dx - 1, y - 3, jar[4]);
                    self.dot(x + dx, y - 4, jar[2]);
                    self.dot(x + dx, y - 5, GOLD);
                }
            }
            _ => {}
        }
    }

    // The casing follows the opening. Keep the shoulders narrow so a
    // cottage lantern can sit between the door and the nearest window.
    pub(super) fn oak_door(&mut self) {
        let x = self.door;
        let h = self.h;
        let compact = h <= 32;
        let y = h - if compact { 16 } else { 23 };
        let paint = match self.kind {
            Kind::Lodge | Kind::Shop => CEDAR,
            Kind::Barn => super::BERRY,
            Kind::House => [self.roof, PINE, super::BERRY, CEDAR][self.seed / 7 % 4],
            _ => self.roof,
        };
        let casing = match self.kind {
            Kind::Lodge | Kind::Barn | Kind::Shop => CEDAR,
            Kind::Bakery | Kind::House | Kind::Inn => super::IVORY,
            _ => super::STONE,
        };
        let arch = match self.kind {
            _ if compact => [0, 0, 0, 0, 0, 0, 1, 1, 2, 2],
            Kind::Lodge | Kind::Barn | Kind::Shop => [0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            Kind::House if self.seed % 4 == 1 => [0, 1, 1, 2, 2, 3, 3, 4, 5, 6],
            Kind::Inn | Kind::Books => [0, 0, 0, 0, 0, 0, 1, 2, 3, 5],
            _ => [0, 0, 0, 0, 1, 1, 2, 3, 4, 6],
        };
        for dx in -10i32..10 {
            let r = dx.max(-dx - 1) as usize;
            let top = y + arch[r];
            self.rect(x + dx, top, 1, h - top - 1, LINE);
            if r < 9 {
                self.rect(
                    x + dx,
                    top + 1,
                    1,
                    h - top - 3,
                    casing[if dx < 0 { 4 } else { 2 }],
                );
                self.rect(x + dx, top + 3, 1, h - top - 6, LINE);
            }
            if r < 7 {
                let shade = match (dx + 7) % 4 {
                    0 => paint[1],
                    1 => paint[3],
                    _ => paint[2],
                };
                self.rect(x + dx, top + 4, 1, h - top - 7, paint[0]);
                self.rect(x + dx, top + 5, 1, h - top - 9, shade);
            }
        }
        if compact {
            self.rect(x - 5, y + 4, 10, 6, LINE);
            self.rect(
                x - 4,
                y + 5,
                8,
                4,
                if self.night {
                    GOLD | LIT
                } else {
                    super::COPPER[3]
                },
            );
            self.rect(x - 1, y + 5, 2, 4, paint[0]);
            self.rect(
                x - 4,
                y + 5,
                3,
                1,
                if self.night { LIGHT | LIT } else { ICE },
            );
        } else {
            if matches!(self.kind, Kind::Lodge | Kind::Barn | Kind::Shop) {
                self.courses(
                    x - 11,
                    y - 2,
                    22,
                    &[
                        LINE,
                        if self.snow { SNOW } else { CEDAR[4] },
                        CEDAR[2],
                        BEAM,
                        LINE,
                    ],
                );
                for dx in [-8, 7] {
                    self.dot(x + dx, y, GOLD);
                }
            } else {
                self.courses(x - 2, y, 4, &[LINE, casing[4], casing[3], BRASS]);
            }
            if self.kind == Kind::Barn {
                self.rect(x - 6, y + 5, 12, 13, paint[1]);
                for i in 0..12 {
                    for dx in [i, 11 - i] {
                        self.courses(x - 6 + dx, y + 5 + i, 1, &[casing[4], casing[2]]);
                    }
                }
                self.rect(x - 1, y + 5, 2, 13, paint[0]);
            } else {
                self.door_light(x - 5, y + 4);
                for dx in [-6, 1] {
                    self.courses(x + dx, h - 9, 5, &[paint[0], paint[3], paint[2], paint[1]]);
                }
            }
            self.courses(x - 6, h - 6, 12, &[paint[0], BRASS]);
            self.rect(x - 5, h - 5, 5, 1, GOLD);
            if self.kind == Kind::Shop {
                for v in [y + 10, h - 8] {
                    self.courses(x - 8, v, 6, &[LINE, BEAM, LINE]);
                    self.dot(x - 5, v + 1, GOLD);
                }
            }
            self.lantern(x - 10, y + 5);
            self.lantern(x + 9, y + 5);
        }
        let knob = h - if compact { 8 } else { 10 };
        self.rect(x + 3, knob, 3, 4, LINE);
        self.rect(x + 3, knob + 1, 2, 2, BRASS);
        self.dot(x + 3, knob + 1, LIGHT | LIT);
        self.stoop(8);
    }

    // Hand-cut lights over the lower timber panels. The clear glass,
    // painted tracery and edge bevel share one warm palette after sunset.
    fn door_light(&mut self, x: i32, y: i32) {
        let panel: &[&str] = match self.kind {
            Kind::Books | Kind::Inn => &[
                "  oooooo  ",
                " oo++++oo ",
                "oo+=oo=#oo",
                "o+#=oo=##o",
                "o==.oo.==o",
                "oooooooooo",
                "o##=oo=##o",
                "o==.oo.=#o",
                "o=..oo..=o",
                "oooooooooo",
            ],
            Kind::Harbor if self.seed.is_multiple_of(3) => &[
                "   oooo   ",
                " oo#o=+oo ",
                " o+oo=++o ",
                "o=ooo#==#o",
                "o++o#oo.=o",
                "o==o#ooo.o",
                "o..o#...=o",
                " oooooooo ",
                " oo++==oo ",
                "   oooo   ",
            ],
            Kind::Harbor | Kind::Beacon => &[
                "   oooo   ",
                " oo++++oo ",
                " o+#====o ",
                "o+#==..==o",
                "o#==...==o",
                "o.=...==#o",
                "o...===##o",
                " o..===#o ",
                " oo..==oo ",
                "   oooo   ",
            ],
            Kind::Lodge if self.seed.is_multiple_of(3) => &[
                "oooooooooo",
                "o##oo+==#o",
                "o+#oo==##o",
                "o+ooo###=o",
                "oooooooooo",
                "o.=oo#==.o",
                "o=#oo==..o",
                "oooooooooo",
            ],
            Kind::Lodge | Kind::Glasshouse => &[
                "  oooooo  ",
                " oo##++oo ",
                "oo##oo+#oo",
                "o==oooo=#o",
                "o==.oo.==o",
                "o=.oooo.=o",
                "o.oooooo.o",
                "o=..oo..=o",
                "oo==oo==oo",
                " oooooooo ",
            ],
            Kind::Bakery | Kind::Mothlight => &[
                "  oooooo  ",
                " oo=++=oo ",
                "oo+o##o+oo",
                "o#+.oo.+#o",
                "oo==##==oo",
                "o.=#++#=.o",
                "o==.oo.==o",
                "oo.o==o.oo",
                " o==..==o ",
                " oooooooo ",
            ],
            Kind::Shop => &[
                "oooooooooo",
                "o+#o+#o+#o",
                "o##o##o##o",
                "o+=o+=o+=o",
                "o=.o=.o=.o",
                "oooooooooo",
            ],
            _ if self.seed % 3 == 1 => &[
                "    oo    ",
                "   o++o   ",
                "  o+##=o  ",
                " o+##===o ",
                "o##====..o",
                "o#====..=o",
                " o===..=o ",
                "  o=..=o  ",
                "   o==o   ",
                "    oo    ",
            ],
            _ if self.seed % 3 == 2 => &[
                " oooooooo ",
                " o++##=#o ",
                " o##===#o ",
                " o#===.=o ",
                " o===..=o ",
                " oooooooo ",
            ],
            _ => &[
                "   oooo   ",
                " oo+##+oo ",
                " o+#oo=#o ",
                "o+#=oo==#o",
                "o#==oo.==o",
                "oooooooooo",
                "o#==oo=##o",
                "o==.oo.=#o",
                "o=..oo..=o",
                "oooooooooo",
            ],
        };
        let colors = if self.night {
            [LINE, BRASS | LIT, GOLD | LIT, LIGHT | LIT, SNOW | LIT]
        } else if matches!(self.kind, Kind::Bakery | Kind::Inn | Kind::Mothlight) {
            [LINE, BEAM, BRASS, GOLD, LIGHT]
        } else {
            [
                LINE,
                super::COPPER[1],
                super::COPPER[2],
                super::COPPER[3],
                ICE,
            ]
        };
        self.motif(x, y, panel, colors);
    }
}
