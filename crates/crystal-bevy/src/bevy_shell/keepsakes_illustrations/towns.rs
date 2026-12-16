//! Town prints, composed for the wide upper panel of the arrival card.

use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, SNOW, TEAL, WAVE,
    grain,
};

const DAWN: [u32; 5] = [0x644684, 0xad5986, 0xf18175, 0xffb767, LEMON];
const MORNING: [u32; 5] = [0x247eaa, 0x40b3c5, ICE, 0xffe9ad, LIGHT];
const WINTER: [u32; 5] = [0x514b89, 0x8778b5, 0xbbaada, 0xffb5ac, LIGHT];
const TWILIGHT: [u32; 5] = [NIGHT, BLUE, 0x735186, 0xc46983, CORAL];

impl Canvas {
    pub(super) fn town(&mut self, map: &str) -> bool {
        match map {
            "MnWinona" => self.winona(),
            "MnRochester" => self.rochester(),
            "MnMankato" => self.mankato(),
            "MnMinneapolis" => self.minneapolis(),
            "MnStPaul" => self.st_paul(),
            "MnStCloud" => self.st_cloud(),
            "MnBrainerd" => self.brainerd(),
            "MnLeechLake" => self.leech_lake(),
            "MnBemidji" => self.bemidji(),
            "MnGrandRapids" => self.grand_rapids(),
            "MnDuluth" => self.duluth(),
            "MnGrandMarais" => self.grand_marais(),
            "MnBoundaryWaters" => self.boundary_waters(),
            "MnEly" => self.ely(),
            "MnLakeItasca" => self.lake_itasca(),
            "MnDetroitLakes" => self.detroit_lakes(),
            "MnMoorhead" => self.moorhead(),
            "MnInternationalFalls" => self.international_falls(),
            "MnMilleLacs" => self.mille_lacs(),
            "MnStaplesRailJunction" => self.staples(),
            _ => return false,
        }
        true
    }

    // Flat bands meet on a two-pixel half-tone. The disc always sits behind
    // the thin veils of cloud, so very low suns can disappear into the hills.
    fn town_sky(&mut self, bands: [u32; 5], x: i32, y: i32, radius: i32) {
        for (i, color) in bands.into_iter().enumerate() {
            let top = i as i32 * 7;
            self.rect(0, top, 160, 22, color);
            for j in (0..160).step_by(2) {
                self.dot(j, top - 1, color);
                self.dot(j + 1, top - 2, color);
            }
        }
        self.oval(x, y, radius + 2, radius + 2, bands[3]);
        self.oval(x, y, radius, radius, LIGHT);
        for i in 0..12 {
            let left = grain(i, x, 178) - 24;
            let top = 5 + grain(y, i, 20);
            let color = bands[(top / 7 + 1) as usize];
            self.rect(left, top, grain(x, i, 24) + 8, 1, color);
            self.rect(left + 8, top - 1, grain(i, y, 12) + 3, 1, color);
        }
    }

    fn town_water(&mut self, top: i32, sun: i32, [shade, ripple, light]: [u32; 3]) {
        self.rect(0, top, 160, 50 - top, shade);
        for y in top..50 {
            for i in 0..12 {
                let x = grain(y, i, 170) - 10;
                self.rect(x, y, 1 + grain(i, y, 9), 1, ripple);
            }
            let w = 3 + grain(y, sun, 12);
            let glow = if y % 3 == 0 { LIGHT } else { light };
            self.rect(sun - w + grain(sun, y, 6), y, w + 3, 1, glow);
            self.rect(sun + w, y, grain(2, y, 5), 1, glow);
        }
    }

    fn town_roofs(&mut self, base: i32, shade: u32, light: u32) {
        for x in (0..160).step_by(7) {
            let y = base - 5 - grain(x, base, 10);
            self.rect(x, y, 8, base - y, shade);
            self.rect(x + 1, y - 2, 2, 2, shade);
            for row in (y + 2..base).step_by(3) {
                self.rect(x + 2 + grain(x, row, 4), row, 2, 1, light);
            }
        }
    }

    fn town_pines(&mut self, base: i32, height: i32, color: u32) {
        for x in (0..166).step_by(4) {
            self.pine(x, base, 6 + grain(x, base, height), color);
        }
        self.rect(0, base - 3, 160, 3, color);
    }

    fn winona(&mut self) {
        self.town_sky(DAWN, 39, 18, 11);
        self.shape(
            &[(0, 16), (50, 28), (95, 19), (160, 21), (160, 38), (0, 38)],
            0xb95c6e,
        );
        // Sugar Loaf rises above a succession of wooded shelves.
        self.shape(
            &[
                (54, 34),
                (93, 21),
                (107, 18),
                (119, 13),
                (160, 29),
                (160, 35),
            ],
            PLUM,
        );
        self.shape(&[(111, 17), (114, 7), (121, 6), (123, 18)], INK);
        self.path(&[(113, 15), (115, 7), (120, 7)], GOLD);
        self.rect(115, 9, 3, 5, RUST);
        self.rect(106, 17, 16, 2, RUST);
        self.path(&[(92, 23), (109, 18), (121, 18)], CORAL);
        for x in (88..168).step_by(4) {
            self.pine(x, 35, 6 + grain(x, 15, 8), INK);
        }
        self.town_water(34, 39, [BLUE, 0xa05677, GOLD]);
        // The paddle wheel and the lighted saloons of a packet boat.
        self.shape(&[(24, 36), (81, 36), (74, 40), (29, 40)], NIGHT);
        for (x, y, w) in [(33, 31, 40), (42, 26, 24)] {
            self.rect(x, y, w, 5, LIGHT);
            self.rect(x - 2, y, w + 4, 1, RUST);
            for i in (x + 1..x + w).step_by(4) {
                self.rect(i, y + 1, 2, 3, PLUM);
            }
        }
        for x in [52, 59] {
            self.rect(x, 16, 3, 10, INK);
            self.rect(x - 1, 15, 5, 2, NIGHT);
            self.dot(x, 19, GOLD);
        }
        self.oval(35, 36, 6, 5, RED);
        self.oval(35, 36, 4, 3, PLUM);
        for (x, y) in [(4, 0), (3, 3), (0, 4), (-3, 3)] {
            self.path(&[(35 - x, 36 - y), (35 + x, 36 + y)], CORAL);
        }
        self.rect(16, 41, 43, 1, LEMON);
        self.reeds(153, 54, NIGHT);
    }

    fn rochester(&mut self) {
        self.town_sky(MORNING, 111, 17, 10);
        self.town_roofs(39, 0x497c98, ICE);
        // Tall terracotta clinic with a stepped belfry.
        for (x, y, width) in [(19, 29, 108), (37, 23, 50), (49, 15, 26), (54, 10, 16)] {
            self.rect(x, y, width, 47 - y, PLUM);
            self.rect(x + 4, y, width - 4, 46 - y, 0xcf6750);
            self.rect(x - 1, y, width + 2, 2, LEMON);
            for i in (x + 6..x + width - 1).step_by(4) {
                self.rect(i, y + 3, 2, 40 - y, INK);
                for row in (y + 3..42).step_by(5) {
                    self.rect(i, row, 2, 1, GOLD);
                }
            }
        }
        self.shape(&[(53, 10), (62, 4), (71, 10)], TEAL);
        self.oval(62, 20, 5, 5, PLUM);
        self.oval(62, 20, 4, 4, LIGHT);
        self.path(&[(62, 17), (62, 20), (64, 21)], INK);
        self.oval(75, 49, 87, 8, INK);
        // Spring branches bracket the courtyard.
        for (root, end) in [(156, 102), (0, 32)] {
            self.path(&[(root, 43), (root, 15), (end, 5)], INK);
            for i in 0..50 {
                let x = root + (end - root) * i / 50;
                let y = 15 - i / 5 + grain(x, i, 11) - 5;
                self.oval(x, y, 2, 2, [0x903f6c, RED, 0xffacc1][i as usize % 3]);
                self.dot(x, y - 2, LIGHT);
            }
        }
    }

    fn mankato(&mut self) {
        self.town_sky(MORNING, 82, 18, 13);
        self.shape(
            &[
                (0, 14),
                (40, 23),
                (81, 27),
                (135, 16),
                (160, 21),
                (160, 50),
                (0, 50),
            ],
            TEAL,
        );
        self.rect(0, 27, 160, 23, 0x447f65);
        for i in -5..=5 {
            self.shape(
                &[(61 + i * 6, 29), (36 + i * 28, 50), (49 + i * 28, 50)],
                0xb9d967,
            );
        }
        // The university glasshouse catches the low sun.
        self.rect(12, 22, 45, 10, BLUE);
        self.shape(&[(9, 22), (20, 13), (47, 13), (59, 22)], WAVE);
        for x in (15..57).step_by(5) {
            self.rect(x, 23, 3, 8, ICE);
            self.path(&[(x + 1, 21), (x + 5, 14)], LIGHT);
        }
        self.rect(9, 21, 51, 2, LEMON);
        self.oval(130, 51, 68, 13, NIGHT);
        for (x, y) in [(79, 37), (133, 16), (153, 34), (105, 24), (20, 41)] {
            self.path(&[(x - 4, 49), (x, y)], INK);
            self.shape(&[(x - 1, y + 13), (x - 16, y + 8), (x - 10, y + 15)], INK);
            for (dx, dy) in [(0, 6), (5, 4), (6, 0), (5, -4)] {
                for sign in [-1, 1] {
                    self.oval(x + sign * dx, y + sign * dy, 3, 3, GOLD);
                    self.dot(x + sign * dx, y + sign * dy - 2, LIGHT);
                }
            }
            self.oval(x, y, 5, 5, RUST);
            self.oval(x, y + 1, 4, 4, INK);
            self.rect(x - 2, y - 2, 3, 1, CORAL);
        }
    }

    fn minneapolis(&mut self) {
        self.town_sky(DAWN, 115, 22, 16);
        self.town_roofs(32, 0x914768, GOLD);
        for (x, top, w, shade) in [
            (14, 16, 17, BLUE),
            (35, 10, 12, INK),
            (50, 17, 18, PLUM),
            (70, 11, 14, BLUE),
            (88, 20, 15, PLUM),
            (137, 16, 12, INK),
        ] {
            self.rect(x, top, w, 34 - top, shade);
            self.rect(x + w - 3, top, 3, 33 - top, RUST);
            self.rect(x + w, top, 1, 33 - top, GOLD);
            for i in (x + 2..x + w - 3).step_by(3) {
                for y in (top + 2..30).step_by(3) {
                    self.dot(i, y, if grain(i, y, 3) == 1 { LEMON } else { CORAL });
                }
            }
        }
        self.shape(&[(70, 11), (77, 4), (84, 11)], INK);
        self.path(&[(77, 4), (84, 11)], LEMON);
        self.rect(38, 7, 6, 3, PLUM);
        self.rect(40, 4, 1, 4, LIGHT);
        self.town_water(31, 115, [0x574779, 0x91608e, CORAL]);
        // The arches follow the grade of the old rail bridge.
        for x in 0..160 {
            let y = 27 + x / 32;
            let offset = (x % 22 - 11_i32).unsigned_abs() as usize;
            let arch = [3, 3, 3, 4, 4, 5, 5, 6, 8, 10, 14, 14][offset];
            self.rect(x, y, 1, arch + 2, NIGHT);
            self.rect(x, y, 1, arch, PLUM);
            self.dot(x, y, GOLD);
            self.dot(x, y + arch - 1, if x % 3 == 0 { PLUM } else { CORAL });
            if offset == 11 {
                self.rect(x, y - 4, 1, 4, NIGHT);
                self.rect(x - 1, y - 5, 3, 2, LIGHT);
            }
        }
    }

    fn st_paul(&mut self) {
        self.town_sky(TWILIGHT, 32, 18, 8);
        self.town_roofs(39, INK, CORAL);
        // Once the dome is painted, cut a shadow across the eastern ribs.
        self.oval(90, 24, 18, 15, LIGHT);
        self.oval(95, 24, 13, 15, GOLD);
        for dx in [-13, -6, 2, 8, 14] {
            self.path(&[(90 + dx / 4, 10), (90 + dx, 17), (90 + dx, 24)], RUST);
        }
        self.rect(87, 6, 7, 5, LEMON);
        self.rect(90, 4, 1, 4, LIGHT);
        self.shine(90, 6, 2, LIGHT);
        for (x, y, w, h) in [(70, 21, 41, 9), (31, 30, 119, 15), (64, 29, 53, 16)] {
            self.rect(x, y, w, h, PLUM);
            self.rect(x - 2, y, w + 4, 2, GOLD);
            for i in (x + 2..x + w - 1).step_by(5) {
                self.rect(i, y + 2, 3, h - 3, CORAL);
                self.rect(i, y + 3, 1, h - 5, LIGHT);
            }
        }
        self.shape(&[(60, 31), (90, 24), (120, 31)], LEMON);
        self.shape(&[(68, 30), (90, 26), (112, 30)], RUST);
        for x in (0..170).step_by(9) {
            self.oval(x, 49, 10, 5 + grain(x, 20, 4), NIGHT);
        }
    }

    fn st_cloud(&mut self) {
        self.lake(38, 107, 0);
        // Granite slabs, then the wide crown of the oak above the overlook.
        self.shape(
            &[(0, 32), (28, 31), (50, 35), (73, 37), (81, 50), (0, 50)],
            INK,
        );
        for (x, y) in [(0, 30), (37, 34), (51, 40), (122, 43)] {
            self.shape(
                &[(x, y), (x + 28, y), (x + 34, y + 7), (x - 3, y + 7)],
                BLUE,
            );
            self.path(&[(x, y), (x + 28, y), (x + 31, y + 3)], 0xa9a5c9);
        }
        self.shape(
            &[
                (19, 37),
                (26, 25),
                (20, 8),
                (33, 23),
                (57, 13),
                (35, 26),
                (36, 37),
            ],
            NIGHT,
        );
        self.path(&[(43, 35), (33, 32), (33, 26), (56, 15)], RUST);
        for (x, y) in [(7, 19), (62, 14), (48, 10), (22, 9), (33, 16), (3, 4)] {
            self.oval(x, y, 16, 8, RUST);
            for i in 0..20 {
                let u = x + grain(x, i, 32) - 16;
                let v = y + grain(y, i, 8) - 6;
                self.oval(u, v, 4, 3, if v < y - 3 { GOLD } else { RED });
                self.dot(u, v - 3, LIGHT);
            }
        }
        self.shine(98, 42, 2, SNOW);
    }

    fn brainerd(&mut self) {
        self.town_sky(DAWN, 106, 24, 14);
        self.town_pines(36, 12, PLUM);
        self.town_roofs(42, INK, GOLD);
        // The flared concrete water tower and its ring of narrow windows.
        self.shape(
            &[(25, 13), (65, 13), (53, 24), (55, 45), (35, 45), (37, 24)],
            RUST,
        );
        self.shape(
            &[(27, 13), (46, 13), (44, 22), (44, 43), (35, 43), (37, 24)],
            PLUM,
        );
        self.path(&[(65, 13), (53, 24), (55, 43)], LEMON);
        self.oval(45, 12, 21, 5, LIGHT);
        self.rect(24, 11, 43, 5, RUST);
        self.rect(24, 10, 43, 2, CORAL);
        self.rect(22, 15, 47, 2, PLUM);
        for x in (26..67).step_by(4) {
            self.rect(x, 12, 2, 3, INK);
        }
        for x in [40, 46, 51] {
            self.rect(x, 24, 2, 14, INK);
            self.dot(x, 25, GOLD);
        }
        self.town_pines(50, 9, NIGHT);
        self.pine(149, 50, 36, NIGHT);
    }

    fn leech_lake(&mut self) {
        self.lake(37, 42, 1);
        self.pine(156, 42, 48, NIGHT);
        self.pine(139, 45, 32, INK);
        for x in [96, 113, 131, 150] {
            self.rect(x, 30, 3, 18, NIGHT);
            self.rect(x, 30, 3, 1, CORAL);
            self.rect(x - 3, 44, 9, 1, INK);
        }
        self.rect(91, 35, 69, 4, NIGHT);
        self.rect(91, 35, 69, 1, GOLD);
        // Small angler perched on the last piling. The line arcs past the sun.
        self.oval(102, 20, 3, 3, NIGHT);
        self.rect(96, 18, 10, 2, NIGHT);
        self.shape(
            &[
                (100, 22),
                (104, 22),
                (108, 34),
                (90, 34),
                (90, 31),
                (99, 30),
            ],
            NIGHT,
        );
        self.rect(90, 32, 3, 10, NIGHT);
        self.path(
            &[(102, 25), (94, 27), (90, 23), (76, 13), (68, 11), (62, 12)],
            NIGHT,
        );
        self.path(&[(62, 12), (58, 17), (55, 26), (54, 40)], LEMON);
        self.rect(52, 39, 4, 3, RED);
        self.rect(49, 42, 10, 1, LIGHT);
        self.reeds(0, 61, NIGHT);
    }

    fn snow_gable(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.shape(&[(x - w, y + h), (x, y), (x + w, y + h)], INK);
        for offset in -2..=0 {
            let peak = y + offset;
            self.path(&[(x - w, peak + h), (x, peak), (x + w, peak + h)], SNOW);
        }
        self.path(&[(x - w, y + h + 1), (x, y + 1), (x + w, y + h + 1)], WAVE);
    }

    fn bemidji(&mut self) {
        self.town_sky(WINTER, 43, 18, 11);
        self.town_pines(33, 12, BLUE);
        self.town_water(33, 43, [TEAL, WAVE, ICE]);
        // Snow on the sawmill, steam drifting back over the log boom.
        self.rect(116, 7, 7, 23, PLUM);
        self.rect(116, 7, 2, 21, CORAL);
        self.rect(115, 6, 9, 2, INK);
        for (x, y, r) in [(120, 5, 3), (114, 4, 5), (104, 5, 9), (91, 4, 8)] {
            self.oval(x, y, r, 2, SNOW);
        }
        self.rect(76, 21, 66, 13, RUST);
        self.shape(&[(90, 14), (137, 14), (146, 22), (101, 22)], 0xafc8ee);
        self.rect(93, 13, 46, 2, SNOW);
        self.snow_gable(88, 15, 16, 8);
        for x in (79..140).step_by(8) {
            self.rect(x, 25, 6, 7, PLUM);
            self.rect(x + 1, 26, 3, 4, GOLD);
            self.dot(x + 1, 26, LIGHT);
        }
        self.pine(151, 44, 40, NIGHT);
        for row in 0..3 {
            for i in 0..(5 - row) {
                let x = i * 11 + row * 6;
                let y = 47 - row * 9;
                self.oval(x, y, 6, 6, NIGHT);
                self.oval(x, y, 4, 4, CORAL);
                self.oval(x, y, 3, 3, RUST);
                self.oval(x - 1, y, 1, 1, GOLD);
                self.rect(x - 3, y - 5, 7, 1, SNOW);
            }
        }
        self.rect(100, 43, 60, 2, INK);
        self.rect(90, 46, 70, 2, NIGHT);
    }

    fn grand_rapids(&mut self) {
        self.town_sky(TWILIGHT, 130, 15, 8);
        self.town_pines(37, 16, BLUE);
        self.rect(0, 37, 160, 13, 0x829ec9);
        self.rect(8, 23, 95, 15, PLUM);
        self.shape(&[(0, 24), (16, 14), (97, 14), (109, 24)], BLUE);
        self.rect(15, 14, 83, 2, SNOW);
        self.rect(0, 23, 110, 2, ICE);
        self.rect(0, 25, 110, 2, NIGHT);
        for x in (12..104).step_by(12) {
            self.rect(x, 28, 7, 7, GOLD);
            self.rect(x, 28, 7, 2, LIGHT);
            self.rect(x + 3, 28, 1, 7, RUST);
            self.rect(x - 3, 26, 2, 13, NIGHT);
        }
        self.rect(38, 17, 26, 23, INK);
        self.snow_gable(51, 7, 17, 12);
        self.oval(51, 18, 5, 5, RUST);
        self.oval(51, 18, 4, 4, LEMON);
        self.path(&[(48, 17), (51, 18), (51, 15)], INK);
        self.rect(45, 25, 13, 14, RUST);
        self.rect(46, 26, 11, 8, CORAL);
        self.rect(51, 26, 1, 12, PLUM);
        self.shape(&[(46, 39), (56, 39), (77, 50), (37, 50)], LIGHT);
        for x in [113, 148] {
            self.rect(x, 19, 2, 25, NIGHT);
            self.rect(x - 5, 22, 12, 1, NIGHT);
            self.shine(x, 19, 3, LEMON);
        }
        self.path(&[(0, 44), (160, 40)], INK);
        self.path(&[(0, 48), (160, 43)], NIGHT);
    }

    fn duluth(&mut self) {
        self.town_sky(DAWN, 101, 23, 11);
        self.shape(&[(0, 12), (48, 24), (90, 37), (0, 37)], PLUM);
        self.town_roofs(37, BLUE, CORAL);
        self.town_water(37, 101, [BLUE, TEAL, CORAL]);
        // Open lattice of the lift bridge, with the deck raised for a laker.
        for x in [41, 118] {
            for y in (7..36).step_by(6) {
                self.path(&[(x, y), (x + 9, y + 6), (x, y + 6), (x + 9, y)], INK);
            }
            for side in [x, x + 9] {
                self.rect(side, 6, 2, 32, NIGHT);
                self.rect(side + 2, 7, 1, 28, RUST);
            }
            self.rect(x - 2, 5, 15, 3, INK);
            self.rect(x - 4, 35, 20, 4, NIGHT);
            self.dot(x + 5, 4, LIGHT);
        }
        self.rect(51, 7, 67, 1, NIGHT);
        self.rect(51, 12, 67, 2, INK);
        self.rect(51, 19, 67, 3, NIGHT);
        for x in (51..117).step_by(11) {
            self.path(&[(x, 8), (x + 5, 12), (x + 11, 8)], INK);
            self.rect(x + 5, 13, 1, 6, PLUM);
            self.dot(x, 20, LEMON);
        }
        self.shape(&[(58, 34), (118, 34), (112, 40), (62, 40)], NIGHT);
        self.rect(61, 35, 53, 3, RED);
        self.rect(66, 29, 13, 5, LIGHT);
        self.rect(69, 25, 4, 5, PLUM);
        self.rect(69, 26, 4, 1, CORAL);
        self.rect(104, 30, 9, 4, LIGHT);
        self.rect(107, 31, 6, 1, TEAL);
        self.rect(60, 41, 55, 1, CORAL);
        self.shine(116, 41, 2, LIGHT);
    }

    pub(super) fn town_sail(&mut self, x: i32, y: i32, size: i32, sail: u32) {
        self.rect(x, y - size, 1, size, INK);
        self.shape(
            &[(x - size / 2, y - 2), (x - 1, y - size), (x - 1, y - 2)],
            sail,
        );
        self.shape(
            &[(x + 2, y - 2), (x + 1, y - size + 3), (x + size / 2, y - 2)],
            LIGHT,
        );
        self.rect(x - size / 2, y, size + 2, 2, INK);
        self.rect(x - size / 2 - 4, y + 2, size + 3, 1, SNOW);
    }

    fn grand_marais(&mut self) {
        self.town_sky(MORNING, 104, 21, 12);
        self.shape(&[(0, 17), (38, 21), (64, 30), (97, 32), (0, 36)], TEAL);
        self.town_water(31, 104, [0x107f98, 0x35c4bc, LEMON]);
        self.shape(&[(0, 32), (62, 33), (76, 39), (0, 44)], INK);
        self.path(&[(0, 31), (62, 32), (75, 38)], CORAL);
        self.shape(&[(30, 33), (35, 14), (48, 14), (53, 33)], LIGHT);
        self.shape(&[(30, 33), (35, 14), (40, 14), (39, 33)], 0x9abcd0);
        self.rect(40, 24, 4, 9, TEAL);
        self.rect(31, 14, 21, 2, INK);
        self.rect(35, 9, 13, 5, RUST);
        self.shape(&[(32, 9), (41, 4), (50, 9)], RED);
        self.shine(42, 11, 3, LEMON);
        self.town_sail(86, 38, 12, GOLD);
        self.town_sail(133, 41, 23, RED);
        self.rect(20, 45, 41, 1, ICE);
    }

    fn boundary_waters(&mut self) {
        self.lake(34, 95, 2);
        self.aurora();
        for (x, y, h) in [(7, 43, 44), (20, 42, 31), (135, 39, 26), (152, 40, 41)] {
            self.pine(x, y, h, NIGHT);
            self.oval(x, y - 1, 20, 4, NIGHT);
            self.rect(x - 15, y + 3, 36, 1, WAVE);
        }
        self.oval(72, 42, 18, 2, TEAL);
        self.rect(54, 43, 40, 1, ICE);
        self.canoe(73, 40);
        self.shine(105, 38, 2, SNOW);
        self.reeds(155, 64, NIGHT);
    }

    fn ely(&mut self) {
        self.town_sky(WINTER, 35, 15, 9);
        self.town_pines(32, 14, 0x515988);
        self.shape(
            &[(0, 32), (92, 34), (160, 26), (160, 50), (0, 50)],
            0xc3e0f3,
        );
        self.shape(
            &[(0, 41), (48, 42), (126, 32), (160, 34), (160, 50), (0, 50)],
            SNOW,
        );
        self.rect(67, 24, 60, 13, RUST);
        self.rect(68, 12, 6, 16, PLUM);
        self.snow_gable(96, 8, 34, 19);
        self.snow_gable(96, 17, 17, 20);
        for x in [71, 76, 92, 97, 112, 117] {
            self.rect(x, 29, 4, 6, GOLD);
            self.rect(x, 29, 4, 2, LIGHT);
        }
        self.shine(96, 23, 2, LEMON);
        self.path(
            &[(95, 37), (85, 39), (59, 40), (41, 45), (53, 49)],
            0x8193c5,
        );
        for x in [1, 13, 47, 134, 148, 157] {
            let h = 21 + grain(x, 10, 22);
            self.pine(x, 46, h, BLUE);
            self.pine(x, 43, h, SNOW);
            self.pine(x, 46, h - 4, INK);
        }
    }

    fn lake_itasca(&mut self) {
        self.lake(32, 84, 0);
        // From the lake into the first narrow stretch of the Mississippi.
        self.shape(&[(0, 28), (49, 31), (69, 35), (34, 49), (0, 50)], 0x43845f);
        self.shape(
            &[(160, 28), (119, 31), (97, 35), (141, 50), (160, 50)],
            0x43845f,
        );
        self.path(&[(37, 49), (69, 35), (43, 30)], LEMON);
        self.path(&[(127, 30), (97, 35), (137, 49)], LEMON);
        for x in [1, 14, 28, 43, 127, 136, 152] {
            self.pine(x, 34, 15 + grain(x, 31, 24), INK);
        }
        for (x, y, w) in [
            (53, 41, 9),
            (68, 39, 6),
            (80, 40, 5),
            (94, 41, 7),
            (112, 43, 9),
        ] {
            self.oval(x, y, w, 3, BLUE);
            self.oval(x, y - 2, w - 2, 1, 0xc09572);
            self.rect(x - w, y + 3, w + 3, 1, SNOW);
        }
        // The split marker stands under a rust-colored cap of bark.
        self.rect(26, 11, 12, 33, RUST);
        self.rect(26, 11, 4, 33, PLUM);
        self.rect(36, 11, 2, 33, CORAL);
        self.oval(32, 11, 6, 2, LEMON);
        self.rect(29, 17, 7, 15, GOLD);
        self.shape(&[(32, 19), (35, 25), (32, 29), (30, 25)], TEAL);
        self.reeds(8, 56, NIGHT);
    }

    fn detroit_lakes(&mut self) {
        self.lake(34, 45, 0);
        self.town_sail(28, 39, 20, RED);
        self.town_sail(65, 36, 13, LIGHT);
        self.shape(&[(0, 47), (63, 43), (160, 36), (160, 50), (0, 50)], GOLD);
        self.path(&[(0, 46), (63, 42), (160, 35)], LIGHT);
        self.oval(119, 44, 26, 2, RUST);
        self.rect(116, 10, 2, 34, INK);
        for i in 0..7 {
            let x = 82 + i * 10;
            let color = if i % 2 == 0 { RED } else { LIGHT };
            self.shape(
                &[(117, 8), ((x + 122) / 2, 10), (x, 21), (x + 10, 21)],
                color,
            );
            self.oval(x + 5, 21, 5, 3, color);
        }
        self.path(&[(100, 32), (108, 39), (127, 39), (134, 31)], PLUM);
        self.rect(103, 35, 29, 2, RED);
        self.rect(105, 37, 25, 2, LIGHT);
        self.reeds(156, 56, INK);
    }

    fn moorhead(&mut self) {
        self.town_sky(DAWN, 111, 24, 18);
        self.rect(0, 29, 160, 21, GOLD);
        self.town_roofs(32, PLUM, CORAL);
        for i in 0..5 {
            let x = 15 + i * 10;
            self.rect(x, 17, 10, 16, RUST);
            self.rect(x, 17, 5, 16, PLUM);
            self.rect(x + 8, 17, 2, 16, CORAL);
            self.oval(x + 5, 17, 5, 2, LEMON);
        }
        self.rect(27, 10, 16, 24, INK);
        self.shape(&[(24, 10), (35, 5), (47, 10)], RUST);
        self.rect(39, 10, 4, 23, RED);
        self.rect(29, 12, 8, 2, GOLD);
        self.path(&[(42, 10), (68, 21), (81, 33)], INK);
        self.shape(&[(0, 34), (91, 32), (119, 35), (73, 42), (0, 44)], RUST);
        self.shape(
            &[(158, 33), (115, 43), (160, 44), (160, 50), (0, 50), (0, 42)],
            PLUM,
        );
        self.path(&[(83, 34), (114, 35), (63, 43), (72, 49)], LEMON);
        // The last sheaves stand above the bank.
        for x in [16, 27, 35, 128, 139, 150, 158] {
            let y = 33 - grain(x, 23, 14);
            self.path(&[(x + 6, 50), (x, y), (x - 7, y - 7)], NIGHT);
            for i in 0..5 {
                self.rect(x - i - 3, y - i, 3, 2, INK);
                self.rect(x - i, y - i - 3, 2, 3, NIGHT);
            }
        }
    }

    fn international_falls(&mut self) {
        self.rect(0, 0, 160, 50, NIGHT);
        self.stars();
        self.aurora();
        self.town_pines(34, 9, BLUE);
        self.town_water(34, 94, [0x35578d, TEAL, ICE]);
        self.shape(&[(0, 27), (25, 32), (70, 42), (66, 50), (0, 50)], 0x879fd4);
        self.path(&[(0, 27), (25, 32), (70, 42)], SNOW);
        self.shape(&[(160, 34), (111, 42), (91, 50), (160, 50)], SNOW);
        self.pine(8, 45, 43, INK);
        self.pine(151, 44, 37, NIGHT);
        // The weather station's windsock, striped in warm signal colors.
        self.rect(35, 9, 3, 33, INK);
        self.rect(38, 9, 1, 33, ICE);
        self.shine(36, 8, 2, LIGHT);
        self.path(&[(37, 14), (45, 9), (45, 20), (37, 14)], SNOW);
        for i in 0..36 {
            let y = 9 + i * i / 135;
            self.rect(
                46 + i,
                y,
                1,
                12 - i / 5,
                if i / 7 % 2 == 0 { RED } else { LIGHT },
            );
            self.dot(46 + i, y, LEMON);
        }
        self.oval(46, 15, 2, 6, RUST);
        for (x, y) in [(77, 37), (87, 43), (119, 36), (118, 46)] {
            self.oval(x, y, 7, 1, ICE);
            self.rect(x, y - 1, 6, 1, SNOW);
        }
    }

    fn mille_lacs(&mut self) {
        self.mille_lacs_sunrise();
        for (i, hue) in [
            0x695887, 0x876794, 0x7978a3, 0x6380a9, 0x518bb0, 0x408bb0,
            0x3185ad, 0x2b7caa, 0x2672a1, 0x256798, 0x275f91, 0x305380,
        ].into_iter().enumerate() {
            self.rect(0, 28 + 2 * i as i32, 160, 2, hue);
        }
        for y in 28..49 {
            let depth = y - 28;
            for i in 0..10 {
                let x = 17 * i + grain(i, y, 10) - 4;
                let ink = match grain(x, y, 5) {
                    0 if depth < 7 => 0xffaea0,
                    0 | 1 => WAVE,
                    2 => 0x443f79,
                    _ => 0x42639a,
                };
                self.rect(x, y, 2 + grain(x, y, 4 + depth / 3), 1, ink);
            }
            // The sun's broken column spreads toward the viewer.
            let x = 118 + grain(y, 11, 7) - 3;
            let w = 4 + depth / 4 + grain(y, 12, 6);
            self.rect(x - w, y, 2 * w, 1, if y % 3 == 0 { CORAL } else { GOLD });
            if y % 4 != 1 {
                self.rect(x - w / 2, y, w, 1, if y < 36 { LIGHT } else { LEMON });
            }
            self.rect(x + w + 2, y, grain(y, 5, 5), 1, LEMON);
            self.rect(x - w - 5, y, 3, 1, GOLD);
        }
        for (x, y, r) in [(118, 33, 2), (131, 39, 1), (109, 43, 1), (21, 32, 1)] {
            self.shine(x, y, r, LIGHT);
        }
        for (x, y) in [(2, 52), (158, 54)] {
            self.reeds(x, y - 1, CORAL);
            self.reeds(x, y, INK);
        }
        // Loobit has just surfaced. The ripples part around its throat pouch.
        self.oval(66, 39, 42, 5, ICE);
        self.oval(66, 39, 39, 4, TEAL);
        self.oval(66, 39, 33, 3, BLUE);
        self.oval(66, 39, 24, 2, NIGHT);
        for side in [-1, 1] {
            let x = |d| 66 + side * d;
            self.path(&[(x(14), 38), (x(23), 36), (x(27), 33), (x(29), 33)], SNOW);
            self.path(&[(x(21), 38), (x(26), 36), (x(33), 36)], ICE);
            self.oval(x(31), 31, 1, 1, SNOW);
            self.dot(x(27), 30, ICE);
        }
        self.loobit();
        for (x, y, w) in [(19, 39, 11), (33, 36, 15), (48, 40, 9), (81, 38, 12), (93, 43, 7)] {
            self.rect(x, y, w, 1, SNOW);
        }
        self.path(&[(43, 38), (49, 40), (59, 41), (73, 41), (84, 39), (89, 39)], ICE);
        self.rect(61, 41, 9, 1, SNOW);
        self.rect(39, 44, 13, 1, WAVE);
        self.rect(85, 45, 11, 1, ICE);
        self.rect(62, 43, 12, 1, WAVE);
        self.shine(34, 37, 2, SNOW);
        self.shine(105, 37, 2, SNOW);
    }

    fn mille_lacs_sunrise(&mut self) {
        for (i, ink) in [
            0x56509c, 0x6864af, 0x917ac2, 0xbd88bc, 0xe492a6, 0xff9c8a,
            0xffac80, 0xffbd7d, 0xffcf83, 0xffd990, 0xffe4a1,
        ].into_iter().enumerate() {
            self.rect(0, 3 * i as i32, 160, 3, ink);
        }
        for (r, hue) in [(14, 0xffad79), (12, GOLD), (10, LEMON), (9, LIGHT)] {
            self.oval(118, 20, r, r, hue);
        }
        for (x, y, w) in [(6, 10, 27), (30, 15, 21), (82, 9, 19), (100, 16, 13), (124, 13, 29)] {
            self.oval(x + w / 2, y - 1, w / 3, 2, 0xffaf9b);
            self.rect(x, y, w, 1, 0xffcf99);
            self.rect(x + w / 3, y + 1, w, 1, LEMON);
            self.rect(x - 2, y + 2, w / 3, 1, GOLD);
        }
        self.shine(40, 7, 1, LIGHT);
        self.shine(131, 5, 1, LIGHT);
        for x in 0_i32..160 {
            let d = (118 - x).abs().min(38);
            let h = 2 + d / 7 + grain(x / 4, 20, 3);
            self.rect(x, 28 - h, 1, h, 0xc07389);
            let ridge = (h - 2 + grain(x, 7, 3)).max(1);
            self.rect(x, 28 - ridge, 1, ridge, 0x775382);
        }
        // Two headlands frame a narrow sunlit passage.
        for (x, h) in [(4, 20), (10, 14), (15, 17), (20, 10), (24, 8), (28, 10),
            (34, 6), (38, 5), (97, 7), (101, 5), (132, 6), (136, 9), (141, 7),
            (145, 13), (151, 19), (156, 15)] {
            let hue = if h < 10 { BLUE } else { INK };
            self.rect(x, 28 - h, 1, h, hue);
            for j in 2..h {
                let w = (j + 1) / 4 + i32::from(j % 3 == 1);
                self.rect(x - w, 28 - h + j, 2 * w + 1, 1, hue);
                if j % 3 == 1 {
                    self.dot(x + (118 - x).signum() * w, 28 - h + j, CORAL);
                }
            }
            self.rect(x - 3, 27, 7, 1, hue);
        }
    }

    fn loobit(&mut self) {
        const SLATE: u32 = 0x315273;
        const PALE: u32 = 0x94c6de;
        // Raised wings carry the broad pale bars from the front step pose.
        for side in [-1, 1] {
            let x = |distance| 66 + side * distance;
            self.shape(
                &[
                    (x(12), 22), (x(20), 22), (x(24), 18), (x(26), 20),
                    (x(26), 26), (x(20), 32), (x(12), 33),
                ],
                NIGHT,
            );
            self.shape(
                &[(x(15), 24), (x(21), 24), (x(24), 21), (x(24), 26), (x(17), 31)],
                SLATE,
            );
            self.shape(
                &[(x(17), 26), (x(21), 26), (x(24), 23), (x(24), 26), (x(18), 30)],
                PALE,
            );
            self.path(&[(x(19), 24), (x(22), 23), (x(24), 21)], 0x749fc6);
            self.path(&[(x(18), 26), (x(21), 26), (x(24), 23)], SNOW);
            self.path(&[(x(20), 21), (x(24), 17), (x(26), 19)], LEMON);
            self.oval(x(30), 22, 1, 2, SNOW);
            self.dot(x(30), 23, WAVE);
            self.dot(x(32), 26, ICE);
        }
        self.oval(66, 27, 18, 14, NIGHT);
        self.oval(66, 27, 16, 12, 0x5c81ad);
        self.oval(67, 27, 15, 11, PALE);
        self.oval(68, 29, 12, 7, 0xbbe0e6);
        self.path(&[(77, 34), (80, 31), (81, 26)], LIGHT);
        self.path(&[(75, 30), (77, 28), (77, 26)], SNOW);
        self.rect(71, 32, 3, 1, SNOW);
        self.path(&[(54, 34), (59, 37), (69, 38), (75, 36)], ICE);

        // Small crest, low slate cap and one connected pale cheek plate.
        self.oval(66, 16, 16, 11, NIGHT);
        self.shape(&[(61, 8), (63, 4), (68, 4), (71, 8)], NIGHT);
        self.oval(66, 16, 14, 9, SLATE);
        self.rect(64, 5, 3, 4, SLATE);
        self.path(&[(66, 5), (68, 8), (73, 9), (77, 12)], 0x729dc0);
        self.path(&[(69, 5), (75, 7), (80, 11)], LEMON);
        self.rect(71, 10, 3, 1, ICE);
        self.shape(
            &[
                (52, 15), (55, 13), (61, 13), (63, 15), (69, 15), (71, 13),
                (77, 13), (80, 15), (79, 19), (73, 22), (59, 22), (53, 19),
            ],
            PALE,
        );
        for x in [57, 71] {
            self.rect(x - 2, 14, 8, 5, 0xc8eced);
            self.rect(x + 1, 15, 4, 6, NIGHT);
            self.rect(x, 16, 6, 4, NIGHT);
            self.rect(x + 1, 16, 2, 2, SNOW);
            self.rect(x + 3, 19, 2, 1, 0x4674a0);
        }
        self.rect(54, 19, 3, 1, 0xff9c90);
        self.rect(77, 19, 2, 1, 0xff9c90);
        self.path(&[(61, 25), (66, 30), (71, 25)], 0x749fc6);
        self.shape(&[(61, 20), (71, 20), (71, 23), (66, 28), (61, 23)], NIGHT);
        self.shape(&[(63, 21), (69, 21), (66, 25)], SLATE);
        self.path(&[(66, 21), (69, 21), (66, 24)], 0x5985a6);
        self.rect(66, 21, 2, 1, ICE);
    }

    fn staples(&mut self) {
        self.town_sky(TWILIGHT, 126, 23, 13);
        self.town_pines(36, 10, PLUM);
        self.rect(0, 36, 160, 14, INK);
        self.path(&[(0, 47), (159, 37)], CORAL);
        self.path(&[(0, 50), (159, 39)], BLUE);
        self.path(
            &[(0, 5), (30, 12), (61, 14), (87, 12), (116, 21), (155, 24)],
            NIGHT,
        );
        for (x, y) in [(87, 9), (116, 18), (151, 21)] {
            self.rect(x, y, 2, 27 - y / 2, NIGHT);
            self.rect(x - 6, y + 3, 14, 2, NIGHT);
        }
        // The passenger train rounds the bend into the station.
        self.shape(&[(0, 9), (73, 20), (82, 28), (82, 41), (0, 46)], NIGHT);
        for x in 0..71 {
            let y = 13 + x / 7;
            self.rect(x, y, 1, 31 - x / 5, RED);
            self.rect(x, y, 1, 15 - x / 10, PLUM);
            self.rect(x, y - 1, 1, 2, GOLD);
            self.rect(x, 37 - x / 30, 1, 2, LIGHT);
            if x % 11 < 8 && x < 64 {
                self.rect(x, y + 3, 1, 10 - x / 10, GOLD);
                self.rect(x, y + 3, 1, 3, LIGHT);
            }
        }
        self.shape(&[(68, 24), (76, 23), (84, 32), (84, 40), (68, 40)], RUST);
        self.rect(71, 26, 7, 5, BLUE);
        self.shape(&[(80, 34), (130, 31), (140, 39), (80, 36)], CORAL);
        self.shine(80, 35, 4, LIGHT);
        self.pine(158, 47, 34, NIGHT);
    }
}
