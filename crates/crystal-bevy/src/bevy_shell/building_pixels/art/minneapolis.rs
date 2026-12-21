//! Reused mill walls and walk-ups on the existing city footprints.
use super::{
    BRICK, CLAY, COPPER, EAVE, GOLD, ICE, LAKE, LINE, PINE, PLUM, SLATE, STONE, Sprite, TRIM,
};

impl Sprite {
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
