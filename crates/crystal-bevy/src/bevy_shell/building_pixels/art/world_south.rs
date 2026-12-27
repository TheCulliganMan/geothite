//! Southern civic elevations: four purpose-built silhouettes in the exact
//! collision-authenticated 96x64 plots. Every sill/threshold meets its native door.
use super::{
    BEAM, BRASS, BRICK, CLAY, COPPER, EAVE, GOLD, ICE, IVORY, LIGHT, LINE, LIT, PINE, PORCH, SLATE,
    SNOW, STONE, Sprite, TRIM, WALL,
};
impl Sprite {
    pub(super) fn south_district(&mut self) -> bool {
        let mobility = self.is_site("MN_ROCHESTER_MOBILITY_LAB");
        let seed = self.is_site("MN_MANKATO_SEED_HOUSE");
        let granite = self.is_site("MN_ST_CLOUD_GRANITE_WORKS");
        let archive = self.is_site("MN_ST_PAUL_RIVER_ARCHIVE");
        if !(mobility || seed || granite || archive) {
            return false;
        }
        let (w, h, c) = (self.w, self.h, self.door);
        if (w, h) != (96, 64) {
            return false;
        }
        let (roof, wall) = if mobility {
            (COPPER, IVORY)
        } else if seed {
            (PINE, CEDAR_FACADE)
        } else if granite {
            (SLATE, STONE)
        } else {
            (CLAY, BRICK)
        };
        self.roof = roof;
        self.wall = wall;
        self.depth = WALL;
        self.rect(1, 21, w - 2, h - 22, LINE);
        self.rect(3, 23, w - 6, h - 25, wall[2]);
        // Masonry and window reveals belong to the street-facing wall, not
        // the sky or roof parapet. Each facade has its own scale and function.
        for y in (25..h - 5).step_by(if granite { 8 } else { 6 }) {
            self.rect(3, y, w - 6, 1, wall[1]);
            self.rect(4, y + 1, w - 8, 1, wall[3]);
            if granite || archive {
                for x in ((4 + (y / 6 % 2) * 8)..w - 3).step_by(if granite { 16 } else { 12 }) {
                    self.rect(x, y, 1, 6, wall[1]);
                }
            }
        }
        self.depth = EAVE;
        if seed {
            // Glasshouse pitched roof with roof ribs and vented greenhouse panes.
            for y in 0..23 {
                let inset = (22 - y) / 2;
                self.rect(
                    inset + 1,
                    y,
                    w - 2 * inset - 2,
                    1,
                    if y == 0 { LINE } else { roof[2] },
                );
            }
            for x in (12..w - 10).step_by(12) {
                self.rect(x, 8, 8, 12, roof[0]);
                self.rect(x + 1, 9, 6, 9, roof[3]);
                self.rect(x + 1, 9, 6, 1, ICE);
            }
            self.courses(2, 20, w - 4, &[LINE, roof[1], roof[4], roof[0], LINE]);
            if self.snow {
                self.rect(12, 2, w - 24, 3, SNOW);
                self.rect(3, 20, w - 6, 1, ICE);
            }
        } else if granite {
            // Saw-tooth factory roof with two extraction vents.
            for x in [2, 32, 62] {
                let span = 32.min(w - 2 - x);
                for y in 3..22 {
                    let rise = (22 - y) / 2;
                    self.rect(x + rise, y, span - rise, 1, roof[2]);
                }
                self.rect(x + 10, 8, span - 12, 9, LINE);
                self.rect(x + 11, 9, span - 14, 5, roof[3]);
                self.rect(x + 11, 9, span - 14, 1, ICE);
            }
            self.courses(1, 20, w - 2, &[LINE, roof[4], roof[1], LINE]);
            if self.snow {
                for x in [12, 42, 72] {
                    self.rect(x, 4, 12, 2, SNOW);
                }
            }
        } else if archive {
            // Low civic pediment above layered brick arches.
            for y in 2..22 {
                let inset = (21 - y) * 2;
                self.rect(
                    inset + 1,
                    y,
                    w - 2 * inset - 2,
                    1,
                    if y == 2 { LINE } else { roof[2] },
                );
            }
            for y in 9..20 {
                let inset = (20 - y) / 2;
                self.rect(c - 15 + inset, y, 31 - 2 * inset, 1, wall[0]);
            }
            self.rect(c - 8, 13, 17, 5, GOLD);
            self.rect(c - 5, 14, 11, 3, roof[1]);
            self.courses(1, 21, w - 2, &[LINE, IVORY[4], wall[3], BEAM]);
            if self.snow {
                self.rect(40, 3, 16, 2, SNOW);
                self.rect(2, 21, w - 4, 1, ICE);
            }
        } else {
            // Low modern medical lab, recessed rooftop monitor housings.
            self.rect(1, 5, w - 2, 19, LINE);
            self.rect(3, 6, w - 6, 13, roof[3]);
            self.rect(7, 8, w - 14, 10, roof[1]);
            for x in [9, 35, 61] {
                self.rect(x, 9, 19, 7, LINE);
                self.rect(x + 1, 10, 17, 5, roof[2]);
                for i in (x + 3..x + 17).step_by(4) {
                    self.rect(i, 11, 2, 3, ICE);
                }
            }
            self.courses(1, 19, w - 2, &[roof[0], ICE, roof[3], roof[1], LINE]);
            if self.snow {
                self.rect(4, 6, w - 8, 2, SNOW);
                self.rect(6, 18, w - 12, 1, ICE);
            }
        }
        self.depth = TRIM;
        let (glass, reflect) = if mobility || seed {
            (COPPER[1], COPPER[4])
        } else {
            (SLATE[0], SLATE[4])
        };
        for (a, b) in [(6, c - 14), (c + 14, w - 6)] {
            if b - a < 10 {
                continue;
            }
            if archive {
                // Two broad arched reading windows with old sandstone piers.
                for x in (a..b - 10).step_by(13) {
                    self.rect(x, 35, 11, 19, LINE);
                    self.rect(x + 1, 37, 9, 15, glass);
                    self.rect(x + 3, 34, 5, 3, LINE);
                    self.rect(x + 3, 36, 5, 1, IVORY[3]);
                    self.rect(x + 5, 37, 1, 15, reflect);
                    if self.night {
                        self.rect(x + 2, 40, 3, 10, GOLD | LIT);
                        self.fixtures.pane(x + 2, 40, 7, 10);
                    }
                }
            } else if granite {
                self.rect(a, 35, b - a, 20, LINE);
                self.rect(a + 2, 37, b - a - 4, 16, roof[1]);
                for y in (39..52).step_by(4) {
                    self.rect(a + 3, y, b - a - 6, 1, roof[3]);
                }
                self.rect(a + 3, 39, b - a - 6, 5, roof[0]);
            } else {
                self.rect(a, 32, b - a, 23, LINE);
                self.rect(a + 2, 34, b - a - 4, 18, glass);
                for x in (a + 3..b - 3).step_by(10) {
                    self.rect(x, 34, 1, 18, roof[3]);
                    self.rect(x + 2, 36, 5, 1, reflect);
                    self.rect(x + 3, 38, 3, 1, reflect);
                    if self.night {
                        self.rect(x + 2, 42, 5, 7, GOLD | LIT);
                        self.fixtures.pane(x + 2, 42, 5, 7);
                    }
                }
                if seed {
                    for x in (a + 3..b - 5).step_by(9) {
                        self.rect(x, 47, 5, 4, PINE[2]);
                        self.rect(x + 2, 43, 1, 5, PINE[4]);
                        self.rect(x + 1, 44, 4, 1, PINE[3]);
                    }
                }
            }
        }
        // Distinct emblem, never a real-world corporate or organization name.
        self.rect(c - 13, 24, 27, 10, LINE);
        self.rect(c - 12, 25, 25, 8, roof[1]);
        let motif = if mobility {
            ["..##..", "..##..", "######", "######", "..##..", "..##.."]
        } else if seed {
            ["...##.", ".###..", "..##.#", "...###", "...#..", "...#.."]
        } else if granite {
            ["..##..", ".####.", "######", "######", ".####.", "..##.."]
        } else {
            ["#....#", "#....#", "#....#", "######", "#....#", "......"]
        };
        for (j, line) in motif.iter().enumerate() {
            for (i, k) in line.bytes().enumerate() {
                if k == b'#' {
                    self.rect(
                        c - 3 + i as i32,
                        26 + j as i32,
                        1,
                        1,
                        if self.night { GOLD | LIT } else { LIGHT },
                    );
                }
            }
        }
        self.depth = WALL;
        self.rect(c - 11, 35, 23, h - 36, LINE);
        self.rect(c - 9, 37, 19, h - 40, wall[1]);
        self.rect(c - 7, 39, 15, h - 44, glass);
        self.rect(c, 39, 1, h - 44, reflect);
        self.rect(c - 3, 48, 2, 1, BRASS);
        self.rect(c + 2, 48, 2, 1, BRASS);
        if self.night {
            self.rect(c - 6, 42, 5, 7, GOLD | LIT);
            self.fixtures.pane(c - 6, 42, 13, 7);
        }
        self.depth = PORCH;
        self.courses(c - 15, 33, 31, &[LINE, roof[4], roof[2], LINE]);
        self.courses(
            c - 12,
            h - 5,
            25,
            &[LINE, if self.snow { SNOW } else { wall[4] }, wall[2], LINE],
        );
        true
    }
}
const CEDAR_FACADE: [u32; 5] = [0x48273a, 0x864236, 0xb9673d, 0xdf9651, 0xffca76];
