//! Enamel trade signs and landmark silhouettes.

use super::{BERRY, BRASS, GOLD, IVORY, Kind, LAKE, LIGHT, LINE, LIT, SLATE, SNOW, Sprite, TRIM};

// Two blocks of type from the print shop. Narrow panes take a folded sheet.
const ICE_TYPE: [&str; 5] = [
    "###  ## ###",
    " #  #   #  ",
    " #  #   ## ",
    " #  #   #  ",
    "###  ## ###",
];
const OUT_TYPE: [&str; 5] = [
    "+++ + + +++",
    "+ + + +  + ",
    "+ + + +  + ",
    "+ + + +  + ",
    "+++ +++  + ",
];

impl Sprite {
    // Place paper over the glass before the night light mask is captured.
    // Keep the doorway, street lamps and the shop's own trade sign clear.
    pub(super) fn neighborhood_posters(&mut self) {
        let bottom = self.h - 8;
        if self.is_site("MN_MINNEAPOLIS_DISPATCH_OFFICE") {
            self.dispatch_checkpoint();
            self.ice_out(74, bottom, false, LIGHT);
        } else if self.is_site("MN_MINNEAPOLIS_GYM") {
            self.ice_out(10, bottom, false, GOLD);
            self.ice_out(55, bottom, true, SNOW);
        } else if self.is_site("MN_MINNEAPOLIS_PRINT_SHOP") {
            self.ice_out(18, bottom, false, SNOW);
        } else if self.is_site("MN_MINNEAPOLIS_COMMUNITY_KITCHEN") {
            self.ice_out(28, bottom, true, LIGHT);
        } else if self.is_site("MN_MINNEAPOLIS_MART") {
            self.ice_out(40, bottom + 1, false, SNOW);
        } else if self.is_site("MN_MINNEAPOLIS_SOUTH_MARKET") {
            self.ice_out(16, bottom, true, GOLD);
        }
    }

    // A bolted sign covers the station canopy. The protest sheet on the
    // brickwork belongs to the neighbors, not the people at the desk.
    fn dispatch_checkpoint(&mut self) {
        const TEAM: [&str; 5] = [
            "### ###  #  #   #",
            " #  #   # # ## ##",
            " #  ##  ### # # #",
            " #  #   # # #   #",
            " #  ### # # #   #",
        ];
        let c = self.door;
        let y = self.h - 30;
        self.depth = TRIM;
        // Bars across the former ticket window, with a red line to the alarm.
        self.courses(19, y + 2, c - 19, &[LINE, BERRY[2], LINE]);
        for x in (20..=34).step_by(3) {
            self.rect(x, y + 5, 2, 15, LINE);
            self.rect(x, y + 5, 1, 14, SLATE[3]);
        }
        self.courses(19, y + 11, 17, &[SLATE[4], SLATE[1]]);
        self.rect(c - 18, y, 36, 11, LINE);
        self.rect(c - 17, y + 1, 34, 8, LAKE[1]);
        self.rect(c - 18, y, 36, 1, SLATE[4]);
        self.rect(c - 17, y + 9, 34, 1, LAKE[3]);
        self.motif(c - 16, y + 2, &TEAM, [SNOW | LIT; 5]);
        self.motif(c + 5, y + 2, &ICE_TYPE, [LIGHT | LIT; 5]);
        for x in [c - 12, c + 8] {
            self.rect(x, y + 11, 4, 14, LINE);
            self.rect(x + 1, y + 12, 2, 11, SLATE[2]);
            self.courses(x, y + 11, 4, &[BERRY[1], BERRY[3] | LIT, BERRY[2]]);
            for dy in [17, 21] {
                self.rect(x + 1, y + dy, 2, 1, GOLD);
                self.dot(x + 2, y + dy - 1, GOLD);
            }
        }
        self.courses(c - 8, self.h - 5, 16, &[LINE, GOLD, SLATE[2], SLATE[1]]);
    }

    fn ice_out(&mut self, x: i32, bottom: i32, wide: bool, paper: super::Ink) {
        let (w, h) = if wide { (29, 9) } else { (15, 15) };
        let y = bottom - h;
        if x < 4 || x + w > self.w - 4 || (x < self.door + 12 && x + w > self.door - 12) {
            return;
        }
        self.depth = TRIM;
        self.rect(x - 1, y - 1, w + 2, h + 2, LINE);
        self.rect(x, y, w, h, paper);
        let ink = [LINE, LINE, LINE, LINE, BERRY[1]];
        self.motif(x + 2, y + 2, &ICE_TYPE, ink);
        let (dx, dy) = if wide { (14, 0) } else { (0, 6) };
        self.motif(x + 2 + dx, y + 2 + dy, &OUT_TYPE, ink);
        // A strip of tape at each corner and one loose, folded edge.
        for edge in [x + 1, x + w - 5] {
            self.courses(edge, y - 1, 4, &[IVORY[2], IVORY[3]]);
        }
        self.dot(x + w - 1, bottom - 1, LINE);
        self.rect(x + w - 2, bottom - 2, 2, 1, IVORY[2]);
    }
}

// Nine-pixel pictograms stay legible on a single 160×144 LCD.
const HEART: [&str; 9] = [
    ".........",
    ".##...##.",
    "#########",
    "#o#######",
    "#########",
    ".#######.",
    "..#####..",
    "...###...",
    "....#....",
];
const GEAR: [&str; 9] = [
    "...###...",
    ".#.###.#.",
    ".#######.",
    "###...###",
    "###.o.###",
    "###...###",
    ".#######.",
    ".#.###.#.",
    "...###...",
];
const BAG: [&str; 9] = [
    "...###...",
    "..#...#..",
    "..#...#..",
    ".#######.",
    ".#o#####.",
    ".##ooo##.",
    ".#######.",
    ".#######.",
    "#########",
];
const CUP: [&str; 9] = [
    ".#######.",
    "#.#####.#",
    "#.#o###.#",
    ".#######.",
    "...###...",
    "....#....",
    "....#....",
    "..#####..",
    ".#######.",
];
const PINE: [&str; 9] = [
    "....#....",
    "...###...",
    "..#####..",
    "...###...",
    ".#######.",
    "..#####..",
    ".#######.",
    "#########",
    "....#....",
];
const SAIL: [&str; 9] = [
    "....#....",
    "...##....",
    "..###.#..",
    "..###.##.",
    ".####.###",
    "#####.###",
    "....#....",
    "#########",
    ".#######.",
];
const MOON: [&str; 9] = [
    "...###...",
    "..##.....",
    ".###...o.",
    "###...ooo",
    "###....o.",
    "####.....",
    ".#####..#",
    "..######.",
    "...####..",
];
const BOOK: [&str; 9] = [
    ".........",
    "###...###",
    "#oo###oo#",
    "#ooo#ooo#",
    "#ooo#ooo#",
    "#ooo#ooo#",
    "#ooo#ooo#",
    "###o#o###",
    "...###...",
];
const STAR: [&str; 9] = [
    "....#....",
    "....#....",
    "...###...",
    "..#####..",
    "####o####",
    "..#####..",
    "...###...",
    "....#....",
    "....#....",
];
const MILK: [&str; 9] = [
    "..#####..",
    "...###...",
    "...###...",
    "..#####..",
    ".#######.",
    ".#ooooo#.",
    ".#ooooo#.",
    ".#######.",
    ".#######.",
];

impl Sprite {
    pub(super) fn workshop(&self) -> bool {
        [
            "MN_MINNEAPOLIS_TOOL_WORKSHOP",
            "MN_DULUTH_HARBOR_WORKSHOP",
            "MN_DULUTH_X_TOOLEXCHANGE",
            "MN_SPX_EAST_WORKSHOP",
            "MnR02ToolShed",
        ]
        .iter()
        .any(|target| self.is_site(target))
    }

    fn enamel(&self) -> ([&'static str; 9], super::Ink, super::Ink) {
        use Kind::*;
        match self.kind {
            Clinic => (HEART, SNOW | LIT, 0xe82448 | LIT),
            Shop if self.workshop() => (GEAR, self.roof[0], GOLD | LIT),
            Market | Shop => (BAG, LIGHT | LIT, self.roof[1]),
            Arena => (CUP, self.roof[0], GOLD | LIT),
            Lodge => (PINE, IVORY[4], super::PINE[1]),
            Books => (BOOK, self.roof[1], GOLD | LIT),
            Harbor => (SAIL, self.roof[1], SNOW | LIT),
            Inn => (MOON, self.roof[0], GOLD | LIT),
            Barn => (MILK, super::BERRY[1], SNOW),
            Station => (STAR, LIGHT | LIT, LINE),

            _ => (STAR, self.roof[1], GOLD | LIT),
        }
    }

    pub(super) fn trade_sign(&mut self, x: i32, y: i32) {
        if self.night {
            self.fixtures.signs.push([x, y]);
        }
        let (icon, face, ink) = self.enamel();
        let w = if self.kind == Kind::Bakery { 21 } else { 17 };
        let left = x - w / 2;
        self.rect(left - 1, y - 8, w + 2, 18, LINE);
        self.rect(left - 2, y - 6, w + 4, 14, LINE);
        self.rect(left, y - 7, w, 15, BRASS);
        self.rect(left - 1, y - 5, w + 2, 11, GOLD);
        self.rect(left, y - 5, w, 11, face);
        self.rect(left + 1, y - 6, w - 2, 13, face);
        self.rect(left, y - 7, w, 1, LIGHT);
        if self.kind == Kind::Bakery {
            self.display(x - 7, y + 3, 15);
        } else {
            self.pictogram(x, y, icon, ink);
        }
        for dx in [-6, 6] {
            self.courses(x + dx - 1, y - 11, 3, &[LINE, BRASS, LINE, GOLD]);
        }
    }

    pub(super) fn medal(&mut self, x: i32, y: i32) {
        if self.night && self.kind != Kind::Lodge {
            self.fixtures.signs.push([x, y]);
        }
        let (icon, face, ink) = self.enamel();
        for dy in -9i32..=9 {
            let r = [9, 9, 9, 8, 8, 7, 6, 5, 4, 2][dy.unsigned_abs() as usize];
            self.rect(x - r, y + dy + 1, 2 * r + 1, 1, LINE);
            self.rect(x - r, y + dy, 2 * r + 1, 1, LINE);
            if dy.abs() <= 8 {
                self.rect(
                    x - r + 1,
                    y + dy,
                    2 * r - 1,
                    1,
                    if dy < 0 { GOLD } else { BRASS },
                );
            }
            if dy.abs() <= 7 {
                self.rect(x - r + 2, y + dy, 2 * r - 3, 1, face);
            }
        }
        if self.kind == Kind::Station {
            for (dx, dy) in [
                (6, 0),
                (-6, 0),
                (0, -6),
                (0, 6),
                (4, 4),
                (-4, 4),
                (-4, -4),
                (4, -4),
            ] {
                self.dot(x + dx, y + dy, LINE);
            }
            self.rect(x, y - 5, 1, 6, LINE);
            self.rect(x, y, 4, 1, LINE);
            self.dot(x, y, BRASS);
        } else {
            self.pictogram(x, y, icon, ink);
        }
    }

    fn pictogram(&mut self, x: i32, y: i32, icon: [&str; 9], ink: super::Ink) {
        for (j, line) in icon.iter().enumerate() {
            for (i, mark) in line.bytes().enumerate() {
                if mark != b'.' {
                    self.dot(
                        x + i as i32 - 4,
                        y + j as i32 - 4,
                        if mark == b'o' { LIGHT | LIT } else { ink },
                    );
                }
            }
        }
    }
}
