//! Reused mill walls and walk-ups on the existing city footprints.
use super::{
    BERRY, BRASS, BRICK, CLAY, COPPER, EAVE, GOLD, LAKE, LIGHT, LINE, LIT, PINE, PLUM, Ramp, SLATE,
    STONE, Sprite, TRIM,
};

impl Sprite {
    // Only the sealed walls in the loading court use uninterrupted sills
    // and railings. The clinic entrance goes through the service painter.
    pub(super) fn mill_row(&mut self, west: i32) {
        let w = self.w;
        self.depth = EAVE;
        match west {
            42 => {
                self.wall = BRICK;
                self.roof = PINE;
                self.front(10);
                // Stepped limestone cap, recessed attic vents and paired
                // shop shades along the ground-floor window bays.
                for (x, y) in [(2, 7), (10, 4), (21, 1)] {
                    self.rect(x, y, w - 2 * x, 12 - y, LINE);
                    self.rect(x + 1, y + 1, w - 2 * x - 2, 11 - y, BRICK[2]);
                    self.courses(x, y, w - 2 * x, &[LINE, STONE[4], STONE[2]]);
                }
                for x in (24..42).step_by(5) {
                    self.rect(x, 5, 3, 5, BRICK[0]);
                    self.rect(x, 5, 2, 1, BRICK[4]);
                }
                for left in [7, 32] {
                    self.courses(
                        left,
                        36,
                        25,
                        &[LINE, PINE[4], PINE[2], PINE[2], PINE[1], LINE],
                    );
                    for x in (left + 1..left + 24).step_by(6) {
                        self.courses(x, 37, 3, &[STONE[4], STONE[3], STONE[2], STONE[1], LINE]);
                    }
                }
                for x in [6, 57] {
                    self.planter(x, 63);
                }
            }
            48 => {
                self.wall = STONE;
                self.roof = LAKE;
                self.front(25);
                self.chimney(32);
                self.slope(9, 25);
                for center in [17, 46] {
                    self.cross_gable(center, 1, 25, 14);
                }
                // A continuous raised porch with two bays and no gap for steps.
                for x in [4, 30, 56] {
                    self.rect(x, 34, 4, 26, LINE);
                    self.rect(x + 1, 34, 2, 24, STONE[3]);
                    self.rect(x, 35, 4, 3, LAKE[1]);
                }
                self.courses(2, 31, 60, &[LINE, LAKE[4], LAKE[2], LAKE[1], LINE]);
                for x in (7..57).step_by(4) {
                    self.rect(x, 54, 2, 6, LAKE[0]);
                    self.rect(x, 54, 1, 5, LAKE[3]);
                }
                self.courses(4, 53, 56, &[STONE[4], LINE]);
                self.courses(3, 59, 58, &[LINE, STONE[3], STONE[1], LINE]);
            }
            _ => {
                self.wall = BRICK;
                self.roof = COPPER;
                self.front(21);
                // North-facing sawtooth lights repeat the foundry's glazing.
                for x in 1..w - 1 {
                    let pane = (x - 1) % 21;
                    let y = 1 + pane / 2;
                    self.rect(x, y, 1, 19 - y, LINE);
                    self.courses(x, y, 1, &[LINE, COPPER[4], COPPER[2], LINE]);
                    if pane % 7 > 1 {
                        self.rect(x, y + 4, 1, 14 - y, COPPER[1]);
                        self.rect(x, y + 4, 1, 1, COPPER[3]);
                        if self.night {
                            self.rect(x, 15, 1, 2, GOLD | super::LIT);
                        }
                    }
                }
                self.courses(1, 18, 62, &[LINE, COPPER[3], COPPER[1], LINE]);
                for x in [3, 29, 56] {
                    self.rect(x, 22, 5, 37, LINE);
                    self.rect(x + 1, 22, 3, 36, BRICK[2]);
                    self.rect(x + 1, 22, 1, 36, BRICK[4]);
                    self.courses(x, 54, 5, &[STONE[4], STONE[2], STONE[1], LINE]);
                }
                for x in [10, 36] {
                    self.window(x, 25, 17, 9, false);
                    self.courses(x - 1, 35, 19, &[LINE, STONE[3], STONE[1]]);
                }
            }
        }
    }

    // The backs of the two mills are solid even between the chimneys.
    // A clerestory joins the stacks. Shorter rooflines have a low garden
    // wall behind them, still wholly inside the checked building plot.
    pub(super) fn service_yard(&mut self) {
        if self.door < 0 {
            return;
        }
        let mill = self.is_site("MN_MINNEAPOLIS_FOUNDRY_MUSEUM")
            || self.is_site("MN_MINNEAPOLIS_GRAIN_EXCHANGE");
        let height = if mill { 52 } else { 24 };
        self.depth = super::WALL;
        self.rect(1, 4, self.w - 2, height - 4, LINE);
        self.rect(
            2,
            5,
            self.w - 4,
            height - 5,
            if mill { BRICK[1] } else { PINE[1] },
        );
        if mill {
            self.courses(
                1,
                3,
                self.w - 2,
                &[LINE, STONE[4], STONE[2], SLATE[1], LINE],
            );
            for x in (4..self.w - 8).step_by(12) {
                self.rect(x, 8, 10, 24, SLATE[0]);
                self.rect(x + 1, 9, 8, 21, SLATE[1]);
                for y in [10, 16, 22] {
                    self.rect(x + 1, y, 8, 2, SLATE[2]);
                    self.rect(x + 1, y, 2, 5, SLATE[3]);
                }
                self.rect(x + 4, 9, 1, 21, SLATE[0]);
            }
            self.courses(2, 30, self.w - 4, &[LINE, STONE[3], STONE[1]]);
        } else {
            for x in (6..self.w).step_by(11) {
                self.greenery(x, 10 + (x / 11 % 2), 2);
            }
            self.courses(
                1,
                12,
                self.w - 2,
                &[LINE, STONE[3], STONE[2], STONE[1], LINE],
            );
        }
        self.depth = EAVE;
    }

    pub(super) fn city_block(&mut self) -> bool {
        if self.h != 64 || self.door < 0 {
            return false;
        }
        // Leave the studios, press, bookbinder, mail counter and workshop
        // to their trade-specific painters. The apartment above each store
        // no longer masks the business at street level.
        if self.is_site("MN_MINNEAPOLIS_CORNER_HOME") && self.w == 96 && self.door == 72 {
            self.game_corner();
        } else if self.is_site("MN_MINNEAPOLIS_CEDAR_HOME") {
            self.walk_up(BRICK, PINE, Bays::Paired);
        } else if self.is_site("MN_MINNEAPOLIS_NORTHEAST_HOME") {
            self.walk_up(STONE, PLUM, Bays::Bow);
        } else if self.is_site("MN_MINNEAPOLIS_RIVER_FAMILY_HOME") {
            self.walk_up(BRICK, LAKE, Bays::Balcony);
        } else if self.is_site("MN_MINNEAPOLIS_BRIDGE_HOME") {
            self.walk_up(STONE, COPPER, Bays::Paired);
        } else if self.is_site("MN_MINNEAPOLIS_DISPATCHER_HOUSE") {
            self.walk_up(BRICK, SLATE, Bays::Bow);
        } else if self.is_site("MN_MINNEAPOLIS_TOOL_FLAT") {
            self.walk_up(BRICK, CLAY, Bays::Balcony);
        } else {
            return false;
        }
        self.entry(self.double);
        true
    }

    // Shallow, three-storey brick flats. Paired bays share a single recessed
    // stair. The balcony returns are entirely within the solid lot.
    fn walk_up(&mut self, wall: Ramp, trim: Ramp, bays: Bays) {
        let w = self.w;
        self.wall = wall;
        self.roof = trim;
        self.front(35);
        self.fixtures.eave = Some(8);
        self.depth = TRIM;
        self.rect(3, 5, w - 6, 34, wall[2]);
        for y in (6..39).step_by(3) {
            self.rect(4, y, w - 8, 1, wall[3]);
            for x in (4 + y % 2 * 4..w - 6).step_by(8) {
                self.rect(x, y, 1, 3, wall[1]);
            }
        }
        let count = w / 32;
        for i in 0..count {
            let c = 16 + i * 32;
            self.depth = EAVE;
            let cap = match bays {
                Bays::Paired => 1 + i % 2 * 3,
                Bays::Bow => 5,
                Bays::Balcony => 3,
            };
            self.rect(c - 16, cap, 32, 8 - cap, LINE);
            self.courses(c - 15, cap + 1, 30, &[STONE[4], wall[3], wall[1], trim[1]]);
            match bays {
                Bays::Paired => {
                    for x in [c - 14, c + 11] {
                        self.rect(x, cap, 3, 38 - cap, wall[1]);
                        self.rect(x, cap, 1, 37 - cap, wall[4]);
                        self.courses(x - 1, cap, 5, &[LINE, STONE[4], STONE[2]]);
                    }
                }
                Bays::Bow => {
                    for t in -13i32..=13 {
                        let top = 1 + t.abs() / 2;
                        self.rect(c + t, top, 1, 38 - top, trim[if t > 7 { 1 } else { 2 }]);
                        self.courses(c + t, top, 1, &[LINE, trim[4], trim[2], trim[1], LINE]);
                    }
                }
                Bays::Balcony => {
                    self.rect(c - 9, 0, 18, 5, LINE);
                    self.rect(c - 8, 1, 16, 4, wall[3]);
                    for x in (c - 7..c + 8).step_by(4) {
                        self.rect(x, 2, 2, 3, wall[0]);
                    }
                }
            }
            for y in [10, 24] {
                for x in [c - 9, c + 1] {
                    self.window(x, y, 8, 10, false);
                }
                if matches!(bays, Bays::Balcony) {
                    for x in (c - 12..=c + 12).step_by(4) {
                        self.rect(x, y + 6, 1, 5, LINE);
                    }
                    self.courses(c - 13, y + 5, 27, &[trim[4], LINE]);
                }
                self.courses(c - 12, y + 10, 25, &[STONE[4], trim[1], LINE]);
            }
        }
        self.courses(1, 37, w - 2, &[LINE, trim[4], trim[2], trim[1], LINE]);
        let c = self.door;
        for dx in -13i32..=13 {
            self.courses(
                c + dx,
                34 + dx.abs() / 3,
                1,
                &[LINE, STONE[4], trim[2], LINE],
            );
        }
    }

    // The readable plaque spans walk tiles (54,51) and (55,51). The reels
    // occupy that exact bay, left of the real door at (56,51).
    fn game_corner(&mut self) {
        self.roof = PLUM;
        self.wall = BRICK;
        self.front(35);
        self.fixtures.eave = Some(14);
        self.depth = EAVE;
        for x in 0..96 {
            let d = (x - 47i32).abs();
            let top = 1 + (d / 12) * 3;
            self.rect(x, top, 1, 16 - top, PLUM[1]);
            self.courses(x, top, 1, &[LINE, PLUM[4], PLUM[2], LINE]);
            if x % 5 == 2 {
                self.dot(x, top + 5, GOLD | LIT);
            }
        }
        for y in [19, 23, 27] {
            self.courses(3, y, 90, &[PLUM[1], BERRY[3], PLUM[0]]);
        }
        for c in [30, 47, 64] {
            self.rect(c - 8, 9, 17, 23, LINE);
            self.rect(c - 7, 10, 15, 21, BRASS);
            self.rect(c - 6, 11, 13, 19, PLUM[0]);
            self.motif(
                c - 5,
                14,
                SEVEN,
                [LINE, BERRY[1], BERRY[2] | LIT, GOLD | LIT, LIGHT | LIT],
            );
        }
        self.courses(0, 32, 96, &[LINE, GOLD, PLUM[3], PLUM[1], PLUM[0], LINE]);
        for x in (3..94).step_by(5) {
            self.rect(x, 34, 2, 2, LIGHT | LIT);
        }
        self.rect(29, 40, 37, 21, LINE);
        self.rect(30, 41, 35, 18, BRASS);
        for (i, symbol) in [CHERRY, STAR, CHERRY].into_iter().enumerate() {
            let left = 32 + i as i32 * 11;
            self.rect(left - 1, 42, 11, 16, LINE);
            self.rect(left, 43, 9, 14, LIGHT | LIT);
            self.motif(left, 45, symbol, [LINE, BERRY[1], BERRY[2], PINE[2], GOLD]);
        }
        if self.night {
            self.fixtures.signs.push([47, 20]);
        }
    }
}

enum Bays {
    Paired,
    Bow,
    Balcony,
}

const SEVEN: &[&str] = &[
    "###########",
    "#+++++++++#",
    "#========#.",
    "#==....=#. ",
    " #.   =#.  ",
    "     =#.   ",
    "    =##.   ",
    "   =##.    ",
    "   =##.    ",
    "  =##.     ",
    "  =##.     ",
    "  ###.     ",
];
const CHERRY: &[&str] = &[
    "     ### ",
    "   o#### ",
    "  o  o   ",
    "  o   o  ",
    " ooo ooo ",
    "o+==o+==o",
    "o===o===o",
    "o...o...o",
    " ooo ooo ",
];
const STAR: &[&str] = &[
    "    o    ",
    "   o+o   ",
    "   o+o   ",
    "ooo+++ooo",
    " o+++++o ",
    "  o+++o  ",
    "  o+o+o  ",
    " o+o o+o ",
    " oo   oo ",
];
