//! Reused mill walls and walk-ups on the existing city footprints.
use super::{
    BRICK, CLAY, COPPER, EAVE, GOLD, ICE, LAKE, LINE, PINE, PLUM, SLATE, STONE, Sprite, TRIM,
};

impl Sprite {
    // The loading court has no public entrances. Use uninterrupted sills,
    // railings and planters across the sidewalk edge, never a door or mat.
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

    pub(super) fn city_block(&mut self) -> bool {
        // Pair a street-level use with its upstairs silhouette. The entrance,
        // illuminated windows and shadows still belong to the street painter.
        let addresses = [
            ("MN_MINNEAPOLIS_MILL_WORKERS_HOUSE", BRICK, SLATE, 0),
            ("MN_MINNEAPOLIS_MILL_FOREMAN_HOME", BRICK, COPPER, 0),
            ("MN_MINNEAPOLIS_TOOL_FLAT", BRICK, CLAY, 0),
            ("MN_MINNEAPOLIS_NORTHEAST_HOME", BRICK, PLUM, 1),
            ("MN_MINNEAPOLIS_CEDAR_HOME", STONE, PINE, 1),
            ("MN_MINNEAPOLIS_BRIDGE_HOME", STONE, SLATE, 0),
            ("MN_MINNEAPOLIS_DISPATCHER_HOUSE", BRICK, LAKE, 2),
            ("MN_MINNEAPOLIS_COOPERATIVE_FLAT", BRICK, PINE, 1),
            ("MN_MINNEAPOLIS_GARDEN_FLAT", STONE, PINE, 3),
            ("MN_MINNEAPOLIS_GARDENERS_HOME", BRICK, COPPER, 3),
            ("MN_MINNEAPOLIS_LAKE_CABIN", STONE, LAKE, 3),
            ("MN_MINNEAPOLIS_RIVER_FAMILY_HOME", BRICK, LAKE, 1),
            ("MN_MINNEAPOLIS_ANGLER_HOME", STONE, COPPER, 1),
            ("MN_MINNEAPOLIS_RIVER_NATURALIST", BRICK, PINE, 3),
            ("MN_MINNEAPOLIS_COURIERS_DESK", STONE, CLAY, 2),
            ("MN_MINNEAPOLIS_ARRIVAL_INFO", STONE, LAKE, 2),
            ("MN_MINNEAPOLIS_PATTERN_STUDIO", BRICK, PLUM, 3),
            ("MN_MINNEAPOLIS_PRINT_SHOP", BRICK, SLATE, 2),
            ("MN_MINNEAPOLIS_BOOKBINDER", BRICK, PINE, 0),
            ("MN_MINNEAPOLIS_TOOL_WORKSHOP", BRICK, CLAY, 2),
            ("MN_MINNEAPOLIS_ARTS_STUDIO", STONE, PLUM, 1),
        ];
        let Some((_, wall, trim, style)) =
            addresses.into_iter().find(|(key, ..)| self.is_site(key))
        else {
            return false;
        };
        let w = self.w;
        let h = self.h;
        if w < 40 || h < 48 || self.door < 0 {
            return false;
        }
        self.wall = wall;
        self.roof = trim;
        self.front(10);
        self.depth = TRIM;
        // Stone piers carry a stepped parapet rather than a pitched roof.
        for x in [2, w - 7] {
            self.rect(x, 7, 5, h - 11, LINE);
            self.rect(x + 1, 8, 3, h - 14, wall[2]);
            for y in (12..h - 7).step_by(8) {
                self.rect(x + 1, y, 3, 1, wall[4]);
            }
        }
        self.depth = EAVE;
        self.courses(
            1,
            5,
            w - 2,
            &[LINE, STONE[4], STONE[2], wall[1], trim[1], LINE],
        );
        let center = w / 2;
        match style {
            0 => {
                self.rect(center - 12, 0, 24, 8, LINE);
                self.rect(center - 11, 1, 22, 6, wall[2]);
                for i in -2..=2 {
                    self.rect(center + i * 4 - 1, 2, 2, 4, wall[0]);
                }
                for y in (14..h - 29).step_by(20) {
                    self.courses(7, y + 10, w - 14, &[LINE, SLATE[3], SLATE[1]]);
                    for x in (8..w - 8).step_by(4) {
                        self.rect(x, y + 6, 1, 5, SLATE[0]);
                    }
                    self.rect(7, y + 5, w - 14, 1, SLATE[1]);
                }
            }
            1 => {
                for x in [9, w - 21] {
                    self.rect(x, 1, 12, 5, LINE);
                    self.rect(x + 1, 2, 10, 3, trim[2]);
                    self.rect(x + 2, 2, 8, 1, trim[4]);
                }
                for x in (7..w - 8).step_by(6) {
                    self.rect(x, 8, 3, 3, trim[3]);
                }
            }
            2 => {
                // Antenna, insulated crossbars and a brass signal light.
                self.rect(w - 18, 0, 2, 8, SLATE[1]);
                for top in [1, 4] {
                    self.rect(w - 23, top, 12, 1, SLATE[0]);
                }
                self.dot(w - 17, 0, GOLD);
                self.rect(9, 3, 13, 4, LINE);
                self.rect(10, 4, 11, 2, ICE);
            }
            _ => {
                for x in (7..w - 10).step_by(9) {
                    let y = 1 + (x / 9) % 3;
                    self.rect(x, y, 7, 5, PINE[1]);
                    self.rect(x + 1, y - 1, 4, 4, PINE[3]);
                    self.dot(x + 3, y, GOLD);
                    self.courses(x, 5, 8, &[CLAY[4], CLAY[2], CLAY[1]]);
                }
            }
        }
        self.entry(self.double);
        let c = self.door;
        self.courses(
            c - 13,
            h - 27,
            26,
            &[LINE, trim[4], trim[3], trim[2], trim[1], LINE],
        );
        for x in (c - 12..c + 12).step_by(4) {
            self.rect(x, h - 25, 2, 3, trim[if style == 2 { 4 } else { 2 }]);
        }
        true
    }
}
