//! The booths leave the middle of the first row open for the actual vendor.
//! The four long counters share their colors with the roofs immediately north.

use super::{
    BEAM, BERRY, BRASS, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT, PINE, PLUM,
    PORCH, Ramp, SLATE, Sprite, TRIM, SNOW, ICE,
};

mod counters;

type Badge = [&'static str; 9];

const LEMON: Badge = [
    "     oo  ",
    " oooo=o  ",
    "o++##.oo ",
    "o+####=o ",
    "o+####=o ",
    "o####==o ",
    " o====o  ",
    "  oooo   ",
    "         ",
];
const BOTTLE: Badge = [
    "   ooo   ",
    "   o+o   ",
    "   o#o   ",
    "  o+##o  ",
    " o+###=o ",
    " o+..#=o ",
    " o+###=o ",
    " o+##==o ",
    "  ooooo  ",
];
const APPLE: Badge = [
    "    o == ",
    "    o==  ",
    " oo o oo ",
    "o+#o###=o",
    "o+####==o",
    "o####===o",
    " o##===o ",
    " o##===o ",
    "  oo oo  ",
];
const BREAD: Badge = [
    "         ",
    "    oooo ",
    "  oo++#=o",
    " o+##.==o",
    "o++#.#==o",
    "o+#.==oo ",
    "o##==o   ",
    " oooo    ",
    "         ",
];
const RIBBON: Badge = [
    "  ooooo  ",
    " o++##=o ",
    " o+#=#=o ",
    " o+###=o ",
    "  o===o  ",
    " o=ooo=o ",
    " o=#o#=o ",
    "o=#o o#=o",
    "oo     oo",
];
const CUP: Badge = [
    "ooooooooo",
    "o o++#o o",
    "o o+#=o o",
    " o+##==o ",
    "  o==oo  ",
    "   o#o   ",
    "   o=o   ",
    "  o###o  ",
    "  ooooo  ",
];
const BALL: Badge = [
    "  ooooo  ",
    " o++###o ",
    "o+#####=o",
    "o##ooo==o",
    "ooo.+.ooo",
    "o++ooo++o",
    "o++++++=o",
    " o++++=o ",
    "  ooooo  ",
];
const LEAF: Badge = [
    "     oooo",
    "  ooo##=o",
    " o+#=#+=o",
    "o+###+==o",
    "o+==+==o ",
    " o#+===o ",
    " o+==oo  ",
    " oooo    ",
    "o        ",
];
const BLOOM: Badge = [
    "   ooo   ",
    "  o+##o  ",
    "ooo+##ooo",
    "o+#ooo+#o",
    "o##o+o##o",
    "o==ooo==o",
    "ooo##=ooo",
    "  o===o  ",
    "   ooo   ",
];
const HEART: Badge = [
    "         ",
    " oo   oo ",
    "o++ooo##o",
    "o+#####=o",
    "o#####==o",
    " o###==o ",
    "  o##=o  ",
    "   o=o   ",
    "    o    ",
];
const KIT: Badge = [
    "  ooooo  ",
    "  o   o  ",
    " ooooooo ",
    "o+#+++##o",
    "o#+++++#o",
    "o#+++++=o",
    "o=#+++==o",
    "o=======o",
    " ooooooo ",
];
const CORN: Badge = [
    "    oo   ",
    "   o+#o  ",
    "  o+##o  ",
    "  o##=o o",
    "o o##=oo.",
    ".oo#=o.. ",
    " .oo...  ",
    "  ...o   ",
    "  oo     ",
];
const JAR: Badge = [
    " ooooooo ",
    " o++++#o ",
    "  oooo o ",
    " o+####o ",
    " o+####o ",
    " o+..#=o ",
    " o###==o ",
    " o====.o ",
    "  ooooo  ",
];
const THREAD: Badge = [
    " oooooo  ",
    " o++++o  ",
    "  o##o   ",
    " o+##=oo ",
    " o###=o o",
    " o##==o o",
    "  o==o  o",
    " o++##o o",
    " oooooo  ",
];
const QUESTION: Badge = [
    " ooooooo ",
    "o+++++++o",
    "o++ooo++o",
    " oo o+++o",
    "   o++oo ",
    "   o++o  ",
    "   oooo  ",
    "   o++o  ",
    "   oooo  ",
];
const NOTE: Badge = [
    "     ++++",
    "  +++++++",
    "  ++   ++",
    "  ++   ++",
    "  ++  +++",
    "  ++ ++++",
    " +++  ++ ",
    "++++     ",
    " ++      ",
];

const LIME: Ramp = [LINE, 0x326535, 0x53913c, 0x9acc4a, 0xe9f780];
const SUN: Ramp = [LINE, 0x814122, BRASS, GOLD, LIGHT];
const MILK: Ramp = [LINE, 0x387aa4, 0x72cbd0, 0xcaf6f0, 0xfffbea];
const PLUMS: Ramp = [LINE, 0x5c2a63, 0x732e99, 0xbe65cb, 0xffd9ee];

fn merchandise(x: i32, y: i32) -> (Ramp, Badge, Ramp) {
    match (x, y) {
        (24, 8) => (PLUM, APPLE, PLUMS),
        (34, 8) => (LAKE, BOTTLE, MILK),
        (56, 22) => (PINE, LEMON, SUN),
        (64, 22) => (LAKE, BOTTLE, MILK),
        (72, 22) => (LIME, CORN, SUN),
        (80, 22) => (CLAY, BREAD, SUN),
        (8, 24) => (BERRY, CUP, SUN),
        (16, 24) => (PLUM, BALL, LAKE),
        (24, 24) => (BERRY, BALL, BERRY),
        (32, 24) => (LAKE, RIBBON, BERRY),
        (6, 38) => (COPPER, KIT, CLAY),
        (14, 38) => (LIME, CORN, SUN),
        (54, 40) => (PINE, LEAF, LIME),
        (62, 40) => (PLUM, THREAD, BERRY),
        (70, 40) => (BERRY, APPLE, BERRY),
        (78, 40) => (PINE, BLOOM, PLUMS),
        (6, 58) => (CLAY, BREAD, SUN),
        (14, 58) => (SUN, JAR, SUN),
        (78, 58) => (BERRY, HEART, BERRY),
        (86, 58) => (COPPER, APPLE, BERRY),
        (20, 64) => (PLUM, RIBBON, SUN),
        _ => (BERRY, CUP, SUN),
    }
}

// Long tables repeat the emblem above each section of counter.
fn exhibition(w: i32, index: i32) -> (Ramp, Badge, Ramp) {
    match w {
        192 => (PINE, LEAF, LIME),
        224 => (PLUM, THREAD, BERRY),
        256 => (LAKE, RIBBON, SUN),
        _ => [
            (BERRY, BREAD, SUN),
            (CLAY, CORN, SUN),
            (PINE, BREAD, SUN),
            (PLUM, CUP, SUN),
            (LAKE, BOTTLE, MILK),
            (BERRY, CUP, MILK),
            (PINE, LEAF, LIME),
            (CLAY, JAR, SUN),
        ][index.rem_euclid(8) as usize],
    }
}

impl Sprite {
    pub(super) fn stand(&mut self, x: i32, y: i32) {
        let w = self.w;
        let goods = |i| {
            if w == 64 {
                merchandise(x, y)
            } else {
                exhibition(w, i)
            }
        };
        let (cloth, icon, color) = goods(0);
        self.depth = TRIM;
        for left in [0, w - 16] {
            self.rect(left + 1, 1, 14, 24, LINE);
            self.rect(left + 2, 2, 12, 21, cloth[1]);
            self.rect(left + 3, 2, 9, 21, cloth[2]);
            self.rect(left + 4, 2, 2, 21, cloth[3]);
            self.courses(left,0,16,&[LINE,if self.snow{SNOW}else{cloth[4]},if self.snow{ICE}else{cloth[2]},LINE]);
            self.courses(left + 1, 15, 14, &[LINE, GOLD, CEDAR[1], LINE]);
        }
        self.depth = EAVE;
        self.rect(2, 3, 12, 13, LINE);
        self.rect(
            3,
            4,
            10,
            11,
            if self.night { 0xffda90 | LIT } else { IVORY[4] },
        );
        self.motif(4, 5, &icon, color);
        self.lantern(w - 8, 4);
        self.courses(0, 20, w, &[LINE, IVORY[4], CEDAR[3], CEDAR[1], LINE]);
        // Real food sellers, games and agricultural displays have different
        // fronts. Keep the vendor-visible aperture and the authentic counter
        // footprint, changing only the artwork on the existing solid lip.
        for i in 0..w / 16 {
            let (p, symbol, _) = goods(i / 4);
            let food = [BREAD, CORN, LEMON, BOTTLE, APPLE, JAR].contains(&symbol);
            let garden = [LEAF, BLOOM, THREAD, KIT].contains(&symbol);
            for dx in 0..16i32 {
                let col = i * 16 + dx;
                let d = (dx - 7).abs();
                let (hem, accent) = if w == 64 && food {
                    (
                        31 - (dx % 8 - 3).abs() / 2,
                        if dx / 4 % 2 == 0 { IVORY } else { p },
                    )
                } else if w == 64 && garden {
                    (
                        29 + (dx % 8 == 0) as i32,
                        if dx % 8 == 0 { IVORY } else { p },
                    )
                } else {
                    (31 - d / 2, p)
                };
                self.rect(col, 24, 1, hem - 24, accent[if dx < 8 { 2 } else { 1 }]);
                self.rect(col, 24, 1, hem - 26, accent[if dx < 8 { 3 } else { 2 }]);
                self.dot(col, hem - 2, if garden { accent[4] } else { GOLD });
                self.dot(col, hem, LINE);
                if !food && !garden && d <= 1 {
                    self.dot(col, 25, LIGHT | LIT);
                }
            }
            if ![LEAF, BLOOM, THREAD, KIT].contains(&symbol) {
                self.dot(i * 16, 26, GOLD | LIT);
            }
        }
        self.depth = PORCH;
        // Rest the wares on the front lip. The vendor owns every pixel
        // between the two posts above row 16, including in a battle flash.
        for left in (16..w - 16).step_by(16) {
            let (_, symbol, ramp) = goods(left / 64);
            self.counter_display(left, symbol, ramp);
        }
        if w == 64 && y == 24 {
            self.midway_counter(x);
        }
    }

    /// Three hand-drawn attractions above the same solid counter lip. Keep
    /// the seller's upper opening unobscured and the customer approach clear.
    fn midway_counter(&mut self, x: i32) {
        self.depth = PORCH;
        match x {
            8 => {
                // Quiz desk: the illuminated question board and score cards.
                self.rect(24, 16, 16, 12, LINE);
                self.rect(25, 17, 14, 9, LAKE[1]);
                self.motif(28, 17, &QUESTION, SUN);
                self.courses(17, 22, 6, &[LINE, LIGHT, IVORY[2], LINE]);
                self.courses(41, 22, 6, &[LINE, LIGHT, IVORY[2], LINE]);
            }
            16 => {
                // Rings on the counter and three pegs which visually teach
                // where a round of ring toss is actually played.
                self.rect(16, 17, 32, 11, CEDAR[0]);
                self.rect(17, 18, 30, 9, IVORY[3]);
                for (i, center) in [22i32, 32, 42].into_iter().enumerate() {
                    let color = [BERRY[2], LAKE[2], PINE[2]][i];
                    for dx in -4i32..=4 {
                        for dy in -3i32..=3 {
                            let ellipse = 9 * dx * dx + 16 * dy * dy;
                            if (78..=164).contains(&ellipse) {
                                self.dot(center + dx, 23 + dy, color);
                            }
                        }
                    }
                    self.rect(center - 1, 17, 3, 6, LINE);
                    self.rect(center, 18, 1, 5, GOLD);
                }
            }
            32 => {
                // Prize rack: real ribbon-shaped pennants, not an anonymous
                // repeat of the Pokeball vendor.
                self.rect(16, 17, 32, 11, LAKE[0]);
                for (left, ramp) in [(18, LAKE), (27, BERRY), (36, SUN)] {
                    self.motif(left, 18, &RIBBON, ramp);
                }
            }
            _ => {}
        }
    }
    /// Alternating tent panels narrow towards a pennant at the ridge.
    fn silk_tent(&mut self, left: i32, width: i32, hem: i32, p: Ramp) {
        let half = width / 2;
        self.depth = EAVE;
        for dx in -half..half {
            let x = left + half + dx;
            let top = 6 + dx.abs() * (hem - 12) / half;
            self.rect(x, top, 1, hem - top, LINE);
            for y in top + 1..hem {
                let sector = (dx * 8 / (y + 9)).abs();
                let fabric = if sector % 2 == 0 { p } else { IVORY };
                let level = if y == top + 1 {
                    4
                } else if y > hem - 3 {
                    1
                } else if dx < 0 {
                    3
                } else {
                    2
                };
                let snow_cap=self.snow && y-top<=3+(x.div_euclid(5).rem_euclid(3))+(hem-top)/5;
                self.dot(x,y,if snow_cap {if y==top+1{SNOW}else if level==4||level==3{0xddeff4}else{ICE}}else{fabric[level]});
            }
            let fold = if ((dx + half) / 8) % 2 == 0 { p } else { IVORY };
            let depth = 3 - ((dx + half) % 8 - 3).abs() / 2;
            self.courses(x, hem, 1, &[LINE, fold[4], fold[2]]);
            self.rect(x, hem + 3, 1, depth, fold[2]);
            self.dot(x, hem + 3 + depth, LINE);
            if (dx + half) % 8 == 7 {
                self.dot(x, hem + 4, GOLD | LIT);
            }
        }
        let c = left + half;
        self.rect(c - 1, 1, 2, 7, BEAM);
        for dx in 0..10 {
            let y = 1 + (dx / 4) % 2;
            self.courses(c + dx, y, 1, &[LINE, GOLD, p[3], LINE]);
        }
        self.dot(c - 1, 0, GOLD);
        for dx in (-half + 4..half).step_by(6) {
            let trim = hem - 5 + (dx.abs() / 3) % 3;
            self.courses(c + dx, trim, 2, &[BEAM, LIGHT | LIT, BRASS | LIT]);
        }
    }

    pub(super) fn pavilion(&mut self) {
        let w = self.w;
        if w == 64 {
            self.roof = PINE;
            self.slope(2, 26);
            self.cross_gable(32, 0, 26, 17);
            self.motif(28, 14, &LEAF, LIME);
            return;
        }
        // Each genuine long counter has a distinctive roof, not a repeated
        // row of the same tent. It stays on the existing counter footprint.
        match w {
            192 => {
                self.market_roof(0, w / 2, COPPER, true);
                self.market_roof(w / 2, w / 2, PINE, true);
                self.fair_marquee(w / 2, "SPROUT GUILD", PINE, &LEAF, LIME);
            }
            224 => {
                self.market_roof(0, w, PLUM, false);
                self.fair_marquee(w / 2, "CRAFTS", PLUM, &THREAD, BERRY);
            }
            256 => {
                self.market_roof(0, w, LAKE, false);
                for left in [0, w - 48] {
                    self.silk_tent(left, 48, 25, BERRY);
                }
                self.fair_marquee(w / 2, "MIDWAY", LAKE, &RIBBON, SUN);
            }
            _ => {
                for (i, name) in [
                    "COOKIE", "CORN", "PRETZ", "CURDS", "ROOT", "CREAM", "PICKLE", "KETTLE",
                ]
                .into_iter()
                .enumerate()
                {
                    let left = i as i32 * w / 8;
                    let span = w / 8;
                    let (cloth, mark, colors) = exhibition(w, i as i32);
                    self.market_roof(left, span, cloth, i % 2 == 1);
                    self.fair_marquee(left + span / 2, name, cloth, &mark, colors);
                }
            }
        }
    }

    fn market_roof(&mut self, left: i32, span: i32, ramp: Ramp, vaulted: bool) {
        self.depth = EAVE;
        let r = span / 2;
        for u in 0..span {
            let d = u - r;
            let top = if vaulted {
                3 + d * d * 14 / (r * r)
            } else {
                5 + (d.abs() - r + 12).max(0) / 3
            };
            self.rect(left + u, top, 1, 25 - top, LINE);
            for y in top + 1..25 {
                let rib = if vaulted {
                    (d * 36 / (y - top + 36)).rem_euclid(12)
                } else {
                    (u + 2 * (y - top)).rem_euclid(16)
                };
                let shade = if rib == 0 || y > 21 {
                    1
                } else if y <= top + 2 || rib == 1 {
                    4
                } else if y < 14 {
                    3
                } else {
                    2
                };
                let dust=self.snow&&y<=top+4+(u.div_euclid(5).rem_euclid(3));
                self.dot(left+u,y,if dust{if y==top+1{SNOW}else if rib==0||y==top+5{ICE}else{0xe1f0f4}}else{ramp[shade]});
            }
        }
        self.courses(left, 25, span, &[LINE, GOLD, ramp[3], ramp[1], LINE]);
    }

    pub(super) fn dairy_sign(&mut self, c: i32) {
        self.fair_marquee(c, "DAIRY", LAKE, &BOTTLE, MILK);
    }

    pub(super) fn livestock_sign(&mut self, c: i32) {
        self.fair_marquee(c, "LIVESTOCK", BERRY, &RIBBON, SUN);
    }

    fn fair_marquee(&mut self, c: i32, name: &str, cloth: Ramp, mark: &Badge, colors: Ramp) {
        use crate::bevy_shell::northstar_journal::glyph;
        self.depth = PORCH;
        let width = name.len() as i32 * 6 + 28;
        let left = c - width / 2;
        self.rect(left, 8, width, 17, LINE);
        self.rect(left + 1, 9, width - 2, 15, GOLD);
        self.rect(left + 3, 11, width - 6, 11, cloth[0]);
        self.motif(left + 5, 12, mark, colors);
        for (i, letter) in name.bytes().enumerate() {
            for (v, bits) in glyph(letter).into_iter().enumerate() {
                for u in 0..5 {
                    if bits & (16 >> u) != 0 {
                        self.dot(left + 19 + 6 * i as i32 + u, 13 + v as i32, LIGHT | LIT);
                    }
                }
            }
        }
        self.dot(left + width - 5, 15, GOLD | LIT);
    }
    pub(super) fn fair_hall(&mut self, y: i32) {
        if self.is_site("MN_SPX_FAIR_AGRICULTURE_HALL") {
            self.harvest_hall(y);
        } else if self.is_site("MN_SPX_FAIR_EXHIBITION_HALL") {
            self.crystal_hall(y);
        } else if self.is_site("MN_FAIR_GRANDSTAND") {
            self.music_stage(y);
        } else {
            self.roof = PLUM;
            self.silk_tent(0, self.w, y, PLUM);
            self.depth = PORCH;
            let x = self.w / 2;
            for dy in -10i32..=10 {
                let r = 10 - (dy.abs() - 5).max(0);
                self.rect(x - r, 21 + dy, 2 * r + 1, 1, LINE);
                self.rect(
                    x - r + 1,
                    21 + dy,
                    2 * r - 1,
                    1,
                    if dy < 0 { GOLD } else { BRASS },
                );
                if dy.abs() < 9 {
                    self.rect(x - r + 2, 21 + dy, 2 * r - 3, 1, PLUM[1]);
                }
            }
            self.motif(
                x - 4,
                17,
                &QUESTION,
                [PLUM[0], LINE, BRASS, GOLD, LIGHT | LIT],
            );
        }
    }

    fn harvest_hall(&mut self, y: i32) {
        self.roof = PINE;
        let c = self.w / 2;
        self.slope(9, y);
        // White ventilators with folded tin caps at each end of the long barn.
        for x in [20, self.w - 21] {
            self.rect(x - 7, 5, 15, 14, LINE);
            self.rect(x - 6, 5, 13, 13, LIGHT);
            self.rect(x - 4, 8, 9, 9, PINE[0]);
            for sy in (9..17).step_by(2) {
                self.rect(x - 3, sy, 7, 1, PINE[3]);
            }
            for dx in -10i32..=10 {
                self.courses(
                    x + dx,
                    dx.abs() / 2,
                    1,
                    &[LINE, PINE[4], PINE[2], PINE[1], LINE],
                );
            }
        }
        // Raised hayloft and two crossed braces above the arcade.
        self.depth = EAVE;
        for dx in -26i32..=26 {
            let x = c + dx;
            let top = 2 + (dx.abs() - 14).max(0) + dx.abs() / 2;
            self.rect(x, top, 1, y + 31 - top, LINE);
            if dx.abs() <= 24 {
                self.rect(
                    x,
                    top + 2,
                    1,
                    y + 27 - top,
                    if dx % 5 == 0 { BERRY[1] } else { BERRY[2] },
                );
            }
            self.courses(x, top, 1, &[LINE, PINE[4], PINE[2], PINE[0], LIGHT, BRASS]);
        }
        self.depth = PORCH;
        self.motif(
            c - 4,
            13,
            &CORN,
            [LINE, LIME[2], BRASS, GOLD | LIT, LIGHT | LIT],
        );
        for side in [-1, 1] {
            self.lantern(c + side * 20, y - 13);
            for dx in 0..11 {
                self.dot(c + side * (dx + 5), 22 - dx / 2, GOLD);
                self.dot(c + side * (dx + 5), 21 - dx / 2, IVORY[4]);
            }
        }
        for x in [c - 21, c + 1] {
            self.rect(x, y - 3, 21, 30, LINE);
            self.rect(x + 1, y - 2, 19, 28, IVORY[4]);
            self.rect(x + 3, y, 15, 24, CEDAR[1]);
            for col in (x + 4..x + 18).step_by(4) {
                self.rect(col, y, 2, 24, CEDAR[2]);
            }
            for dy in 0..24 {
                let dx = dy * 13 / 23;
                for off in [dx, 13 - dx] {
                    self.rect(x + 3 + off, y + dy, 2, 1, LIGHT);
                }
            }
        }
        self.courses(c - 25, y + 27, 51, &[LINE, LIGHT, BRASS, BEAM, LINE]);
    }

    fn crystal_hall(&mut self, y: i32) {
        self.roof = COPPER;
        self.depth = EAVE;
        // Three glazed vaults, with raised ribs, pale glass and brass finials.
        for (x, r, h) in [(34, 33, 20), (self.w - 35, 33, 20), (self.w / 2, 41, 27)] {
            let glass = if self.night {
                [LINE, CLAY[1], BRASS | LIT, GOLD | LIT, LIGHT | LIT]
            } else {
                COPPER
            };
            for dx in -r..=r {
                let top = y - h + dx * dx * h / (r * r);
                self.rect(x + dx, top, 1, y - top + 3, LINE);
                for row in top + 1..=y {
                    let rib = dx * 40 / (row - y + h + 42);
                    let shade = if rib % 5 == 0 {
                        1
                    } else if row == top + 1 || row == top + 2 || (dx + row).rem_euclid(19) < 2 {
                        4
                    } else if dx < 0 {
                        3
                    } else {
                        2
                    };
                    self.dot(x + dx, row, glass[shade]);
                }
                self.dot(x + dx, top + 1, BRASS);
            }
            self.rect(x - 1, y - h - 3, 3, 6, LINE);
            self.rect(x, y - h - 3, 1, 6, GOLD);
            for col in [x - r + 1, x + r - 4] {
                self.rect(col, y, 4, 35, LINE);
                self.rect(col + 1, y, 2, 34, COPPER[3]);
            }
        }
        self.courses(1, y - 2, self.w - 2, &[LINE, LIGHT, BRASS, COPPER[1], LINE]);
        self.depth = PORCH;
        for x in [self.door, self.w / 2, self.w - self.door] {
            let p = if x == self.w / 2 { BERRY } else { LAKE };
            for dx in -10i32..=10 {
                let edge = y + 25 - dx.abs() / 2;
                self.rect(x + dx, y, 1, edge - y, LINE);
                if dx.abs() < 10 {
                    self.rect(
                        x + dx,
                        y + 1,
                        1,
                        edge - y - 2,
                        p[if dx < 0 { 3 } else { 2 }],
                    );
                }
                self.dot(x + dx, edge - 3, GOLD);
            }
            self.motif(
                x - 4,
                y + 5,
                &RIBBON,
                [LINE, BEAM, BRASS, GOLD | LIT, LIGHT | LIT],
            );
        }
    }

    fn music_stage(&mut self, y: i32) {
        self.roof = LAKE;
        let w = self.w;
        let c = w / 2;
        // The marquee is visible from either end of the grandstand.
        self.depth = EAVE;
        self.rect(2, 10, w - 4, y + 3, LINE);
        self.rect(3, 11, w - 6, y + 1, IVORY[2]);
        for x in (7..w - 5).step_by(16) {
            self.rect(x - 2, 11, 12, 20, IVORY[4]);
            self.rect(x, 13, 8, 18, SLATE[0]);
            for dy in 0..6 {
                self.rect(
                    x,
                    14 + dy * 2,
                    6,
                    1,
                    if dy % 2 == 0 { SLATE[2] } else { SLATE[3] },
                );
            }
            self.dot(x + 1, 12, GOLD | LIT);
        }
        self.courses(1, y - 3, w - 2, &[LINE, GOLD, BRASS, BERRY[1], LINE]);
        self.courses(0,8,w,&[LINE,if self.snow{SNOW}else{LAKE[4]},if self.snow{ICE}else{LAKE[2]},LAKE[1],LINE]);
        for x in [17, 47, w - 48, w - 18] {
            self.rect(x, 1, 2, 8, LINE);
            for dx in 1..11 {
                self.rect(x + dx, 1, 1, 6 - dx / 2, LINE);
                self.rect(
                    x + dx,
                    2,
                    1,
                    4 - dx / 2,
                    if dx < 5 { BERRY[3] } else { GOLD },
                );
            }
        }
        self.depth = PORCH;
        // Hand-set gold capitals on two lines on a deep blue enamel sign.
        for dx in -54i32..=54 {
            let top = 1 + ((dx.abs() - 24).max(0) / 7) * 2;
            let h = y + 3 - top;
            self.rect(c + dx, top, 1, h, LINE);
            if dx.abs() < 53 {
                self.rect(c + dx, top + 1, 1, h - 2, BRASS);
                self.rect(c + dx, top + 3, 1, h - 5, LAKE[0]);
            }
            if dx % 4 == 0 {
                self.dot(c + dx, top + 2, LIGHT | LIT);
                self.dot(c + dx, y + 1, LIGHT | LIT);
            }
        }
        let name = [
            " +++  ++++   +++  +   + ++++ ",
            "+     +   + +   + ++  + +   +",
            "+ +++ ++++  +++++ + + + +   +",
            "+   + +  +  +   + +  ++ +   +",
            " +++  +   + +   + +   + ++++ ",
        ];
        let stand = [
            " ++++ +++++  +++  +   + ++++ ",
            "+       +   +   + ++  + +   +",
            " +++    +   +++++ + + + +   +",
            "    +   +   +   + +  ++ +   +",
            "++++    +   +   + +   + ++++ ",
        ];
        for (label, base) in [(name, 6), (stand, 18)] {
            for (i, line) in label.iter().enumerate() {
                for (j, mark) in line.bytes().enumerate() {
                    if mark == b'+' {
                        self.courses(
                            c - 29 + j as i32 * 2,
                            base + i as i32 * 2,
                            2,
                            &[LIGHT | LIT, GOLD | LIT],
                        );
                    }
                }
            }
        }
        for x in [c - 41, c + 41] {
            self.motif(x - 4, 14, &NOTE, [LINE, BEAM, BRASS, GOLD, LIGHT | LIT]);
        }
    }
}
