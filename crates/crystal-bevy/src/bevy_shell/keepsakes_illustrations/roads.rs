//! Minnesota's road prints. Distant hills use flat bands of color, with the
//! sharpest silhouettes and the brightest specks of light close to the viewer.
use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, Point, RED, RUST, SNOW, TEAL,
    WAVE, grain,
};

const APRICOT: [u32; 5] = [0x865883, 0xe47679, CORAL, GOLD, 0xb85964];
const MORNING: [u32; 5] = [0x267aac, 0x54bfc2, ICE, 0xffdc94, 0x509791];
const DUSK: [u32; 5] = [0x393763, 0x85517d, 0xd46f86, CORAL, 0x78466d];
const FROST: [u32; 5] = [0x4566a2, 0x709ecd, 0x96dbdb, SNOW, 0x6897b6];
const MOSS: u32 = 0x407762;
const SPRUCE: u32 = 0x174255;

impl Canvas {
    pub(super) fn road(&mut self, number: usize) {
        match number {
            1 => self.road_driftless(),
            2 => self.road_farms(),
            3 => self.road_valley(),
            4 => self.road_park(),
            5 => self.road_bluffs(),
            6 => self.road_needle_lake(),
            7 => self.road_cove(),
            8 => self.road_mire(),
            9 => self.road_quarry(),
            10 => self.road_descent(),
            11 => self.road_north_shore(),
            12 => self.road_gunflint(),
            13 => self.road_wind_tor(),
            14 => self.road_headwaters(),
            15 => self.road_central_lakes(),
            16 => self.road_red_river(),
            17 => self.road_border_pines(),
            18 => self.road_mille_lacs(),
            19 => self.road_savanna(),
            20 => self.road_voyageurs(),
            _ => self.lake(36, 80, 0),
        }
    }

    fn road_sky(&mut self, (x, y): Point, radius: i32, sky: [u32; 5]) {
        for (i, &color) in sky.iter().take(4).enumerate() {
            let top = i as i32 * 8;
            self.rect(0, top, 160, 10, color);
            if top > 0 {
                for column in (0..160).step_by(2) {
                    self.dot(column, top - 1, color);
                }
            }
        }
        self.oval(x, y, radius + 2, radius + 2, sky[3]);
        self.oval(x, y, radius, radius, LIGHT);
        for i in 0..9 {
            let left = grain(x, i, 180) - 23;
            let top = 5 + grain(i, y, 19);
            let w = 7 + grain(i, x, 21);
            self.rect(left, top, w, 1, sky[3]);
            self.rect(left + w / 3, top - 1, w / 2, 1, sky[3]);
            self.rect(left + w - 3, top + 2, w / 2, 1, LIGHT);
        }
        for column in 0..160 {
            let fold = ((column + x) % 61 - 30).abs() / 4;
            let top = 29 - fold + grain(column / 3, x, 3);
            self.rect(column, top, 1, 51 - top, sky[4]);
        }
    }

    fn road_water(&mut self, top: i32, sun: i32, base: u32, ripple: u32, light: u32) {
        self.rect(0, top, 160, 51 - top, base);
        for y in top..51 {
            for i in 0..6 {
                let x = grain(i, y, 166) - 6;
                self.rect(x, y, 2 + grain(i, y, 9), 1, ripple);
            }
            if y % 4 != 0 {
                let w = grain(y, sun, 9) + 1;
                self.rect(sun - w + grain(sun, y, 7) - 3, y, 2 * w, 1, light);
            }
        }
    }

    fn road_wisp(&mut self, x: i32, y: i32, shade: u32, rim: u32) {
        let w = 12 + grain(x, y, 8);
        self.rect(x - 3, y, w, 1, shade);
        self.rect(x + 1, y - 1, w - 6, 1, shade);
        self.rect(x + 4, y - 2, w / 3, 1, shade);
        self.rect(x + w - 6, y - 2, 9, 1, rim);
        self.rect(x - 2, y + 1, w + 2, 1, rim);
        self.rect(x + w + 2, y + 1, 3, 1, rim);
    }

    fn road_glints(&mut self, x: i32, y: i32) {
        self.rect(x - 1, y, 3, 1, LEMON);
        self.rect(x, y - 2, 1, 5, LEMON);
        self.dot(x, y, LIGHT);
        self.dot(x + 5, y - 4, ICE);
        self.dot(x + 11, y + 1, LIGHT);
        self.dot(x + 18, y - 2, LEMON);
    }

    fn road_flowers(&mut self, x: i32, width: i32, color: u32) {
        for i in 0..width {
            let a = x + i;
            let y = 39 + grain(a, 7, 9);
            self.path(&[(a + 2, 50), (a, y)], SPRUCE);
            if i % 3 == 1 {
                self.rect(a - 1, y, 3, 2, color);
                self.dot(a, y - 1, LIGHT);
            }
        }
    }

    pub(super) fn road_cottage(&mut self, x: i32, y: i32, roof: u32, wall: u32) {
        self.rect(x + 11, y - 15, 3, 7, PLUM);
        self.rect(x, y - 8, 19, 9, wall);
        self.shape(
            &[
                (x - 2, y - 8),
                (x + 4, y - 14),
                (x + 14, y - 14),
                (x + 20, y - 8),
            ],
            roof,
        );
        self.shape(&[(x, y - 8), (x + 5, y - 13), (x + 10, y - 8)], wall);
        self.path(&[(x - 1, y - 8), (x + 5, y - 14), (x + 14, y - 14)], LEMON);
        self.rect(x + 3, y - 6, 4, 7, INK);
        self.rect(x + 11, y - 7, 7, 7, PLUM);
        for a in [x + 4, x + 12, x + 15] {
            self.rect(a, y - 5, 2, 3, LEMON);
        }
    }

    fn road_driftless(&mut self) {
        self.road_sky((83, 18), 11, MORNING);
        self.shape(
            &[(0, 6), (30, 9), (55, 22), (80, 31), (102, 39), (0, 44)],
            MOSS,
        );
        self.shape(
            &[(0, 14), (34, 15), (37, 21), (49, 23), (55, 35), (0, 40)],
            0xd8865a,
        );
        for (x, y, w) in [(0, 15, 34), (13, 18, 22), (28, 23, 21), (36, 27, 13)] {
            self.rect(x, y, w, 2, 0xffd595);
            self.rect(x + w - 3, y + 2, 3, 3, GOLD);
        }
        for (x, y) in [(6, 10), (15, 12), (26, 13), (133, 34), (142, 30), (152, 28)] {
            self.oval(x, y, 9, 5, SPRUCE);
            self.oval(x + 4, y - 3, 5, 3, MOSS);
        }
        self.shape(
            &[(0, 33), (45, 30), (82, 37), (160, 27), (160, 50), (0, 50)],
            0xb8bf55,
        );
        self.road_cottage(111, 32, RED, LIGHT);
        self.shape(
            &[(93, 35), (122, 35), (58, 42), (150, 50), (72, 50), (40, 42)],
            WAVE,
        );
        self.path(&[(104, 35), (46, 42), (99, 47)], SNOW);
        self.road_wisp(52, 12, ICE, LIGHT);
        self.road_flowers(0, 39, GOLD);
        self.road_flowers(119, 41, RED);
    }

    fn road_farms(&mut self) {
        self.road_sky((48, 21), 14, APRICOT);
        self.rect(0, 28, 160, 23, GOLD);
        for x in (-160..350).step_by(35) {
            let start = 85 + (x - 85) / 14;
            self.shape(&[(start, 28), (x, 50), (x + 19, 50)], RUST);
            self.path(&[(start, 28), (x + 23, 50)], LEMON);
        }
        self.oval(123, 17, 5, 5, INK);
        self.rect(118, 17, 10, 12, PLUM);
        self.rect(119, 16, 3, 12, CORAL);
        self.road_cottage(101, 28, INK, RED);
        // An open lattice wind pump at the end of the furrows.
        self.path(
            &[(71, 33), (76, 12), (81, 33), (73, 24), (80, 24), (71, 33)],
            INK,
        );
        self.shape(&[(76, 12), (91, 8), (91, 13)], RUST);
        for (a, b) in [
            (7, 0),
            (5, 5),
            (0, 7),
            (-5, 5),
            (-7, 0),
            (-5, -5),
            (0, -7),
            (5, -5),
        ] {
            self.shape(
                &[(76, 12), (76 + a, 12 + b), (76 + a - b / 3, 12 + b + a / 3)],
                INK,
            );
        }
        self.dot(76, 12, LIGHT);
        for x in [2, 19, 36, 53] {
            self.rect(x, 34 + x / 6, 3, 17, NIGHT);
            self.rect(x, 34 + x / 6, 3, 1, LEMON);
        }
        self.path(&[(0, 36), (68, 48)], INK);
        self.road_flowers(123, 37, LEMON);
    }

    fn road_valley(&mut self) {
        self.road_sky((110, 15), 9, MORNING);
        self.shape(
            &[
                (0, 10),
                (21, 14),
                (49, 25),
                (71, 29),
                (160, 26),
                (160, 50),
                (0, 50),
            ],
            MOSS,
        );
        self.shape(
            &[
                (79, 28),
                (96, 28),
                (58, 31),
                (130, 37),
                (71, 50),
                (9, 50),
                (106, 37),
                (43, 31),
            ],
            ICE,
        );
        self.path(&[(91, 28), (50, 31), (122, 37), (47, 48)], LIGHT);
        for x in (55..130).step_by(10) {
            self.rect(x, 33, 2, 7, INK);
            self.rect(x, 33, 1, 6, GOLD);
        }
        self.rect(54, 35, 76, 2, INK);
        self.rect(54, 33, 76, 1, RUST);
        self.road_wisp(52, 14, ICE, LIGHT);
        self.road_wisp(27, 8, 0x54bfc2, ICE);
        self.reeds(7, 54, SPRUCE);
        self.reeds(150, 51, NIGHT);
        self.road_flowers(113, 47, CORAL);
    }

    fn road_park(&mut self) {
        self.road_sky((94, 15), 10, DUSK);
        for x in (0..160).step_by(6) {
            let top = 26 - grain(x, 12, 9) - (x - 87).abs() / 10;
            self.rect(x, top, 6, 34 - top, BLUE);
            self.rect(x, top, 1, 32 - top, PLUM);
            for y in (top + 2..26).step_by(3) {
                self.rect(x + 2, y, 2, 1, GOLD);
            }
        }
        self.road_water(31, 94, PLUM, 0xad5772, CORAL);
        self.rect(0, 25, 160, 3, INK);
        for x in (0..160).step_by(4) {
            self.rect(x, 22, 1, 3, GOLD);
        }
        self.rect(0, 21, 160, 1, LEMON);
        for x in [8, 56, 104] {
            self.rect(x - 3, 28, 7, 12, INK);
            self.oval(x, 40, 7, 1, CORAL);
            for (y, c) in [(28, GOLD), (29, INK), (30, INK)] {
                self.path(
                    &[
                        (x, y + 9),
                        (x + 9, y + 2),
                        (x + 17, y),
                        (x + 31, y),
                        (x + 39, y + 2),
                        (x + 48, y + 9),
                    ],
                    c,
                );
            }
        }
        for x in [32, 80, 128] {
            self.rect(x, 14, 1, 8, INK);
            self.shine(x, 14, 2, LIGHT);
        }
        for x in [5, 14, 22, 135, 142, 152] {
            let y = 28 + grain(x, 2, 12);
            self.oval(x, y + 8, 9, 10, NIGHT);
            self.oval(x, y, 4, 3, RED);
            self.oval(x - 1, y, 2, 2, RUST);
            self.rect(x - 1, y - 2, 4, 1, CORAL);
        }
    }

    fn road_bluffs(&mut self) {
        self.lake(36, 44, 1);
        self.shape(
            &[
                (54, 48),
                (80, 39),
                (80, 29),
                (101, 27),
                (103, 18),
                (121, 13),
                (160, 12),
                (160, 50),
            ],
            RUST,
        );
        for (x, y, w) in [(103, 18, 58), (80, 29, 57), (68, 41, 89)] {
            self.rect(x, y, w, 3, PLUM);
            self.rect(x, y, w, 1, CORAL);
            for j in (x..x + w).step_by(5) {
                self.rect(j, y + 3, 3, 1 + grain(j, y, 6), 0xc96141);
            }
        }
        self.path(
            &[
                (160, 16),
                (112, 18),
                (139, 27),
                (92, 29),
                (133, 39),
                (65, 44),
            ],
            LEMON,
        );
        for (x, h) in [(122, 10), (130, 6), (138, 8), (146, 14), (154, 11)] {
            self.pine(x, 15, h, INK);
        }
        self.road_wisp(51, 12, CORAL, LEMON);
        self.pine(6, 50, 43, NIGHT);
        self.road_flowers(87, 73, GOLD);
    }

    fn road_needle_lake(&mut self) {
        self.lake(37, 96, 1);
        self.oval(21, 37, 44, 4, INK);
        for (x, h) in [
            (5, 42),
            (14, 25),
            (24, 33),
            (33, 23),
            (56, 24),
            (63, 14),
            (70, 11),
        ] {
            self.pine(x, 36, h, BLUE);
        }
        self.road_cottage(32, 36, RED, RUST);
        self.path(&[(44, 21), (42, 18), (46, 14), (43, 12), (50, 8)], LIGHT);
        for i in 0..5 {
            self.rect(35 + grain(i, 2, 7), 41 + i * 2, 2 + grain(i, 9, 9), 1, GOLD);
        }
        for (x, h) in [
            (123, 21),
            (136, 43),
            (149, 34),
            (158, 56),
            (3, 48),
            (15, 32),
        ] {
            self.pine(x, 51, h, NIGHT);
        }
        self.reeds(148, 59, INK);
    }

    fn road_cove(&mut self) {
        self.lake(31, 116, 0);
        self.oval(22, 32, 51, 3, SPRUCE);
        for x in (0..65).step_by(6) {
            self.pine(x, 31, 8 + grain(x, 14, 21), SPRUCE);
        }
        self.shape(&[(0, 39), (64, 36), (84, 38), (0, 46)], RUST);
        self.path(&[(0, 46), (84, 38), (65, 36), (0, 39)], INK);
        for x in [6, 29, 52, 77] {
            let y = 34 - x / 12;
            self.rect(x, y, 4, 16, INK);
            self.rect(x + 3, y, 1, 14, GOLD);
            self.oval(x + 1, y, 2, 1, LEMON);
        }
        self.path(&[(7, 35), (79, 29)], PLUM);
        self.path(&[(77, 35), (89, 20), (97, 17), (103, 18), (105, 38)], INK);
        self.rect(104, 37, 3, 3, RED);
        self.shine(118, 35, 2, SNOW);
        self.road_wisp(79, 10, ICE, SNOW);
        self.reeds(151, 54, SPRUCE);
    }

    fn road_mire(&mut self) {
        self.lake(41, 92, 2);
        self.road_water(34, 91, NIGHT, BLUE, ICE);
        for (x, y, w) in [(13, 37, 36), (122, 42, 16), (82, 47, 27), (57, 38, 11)] {
            self.oval(x, y, w, 2, SPRUCE);
            self.rect(x - w / 2, y - 2, w, 1, WAVE);
        }
        // Old roots arch over pools of reflected moonlight.
        self.shape(
            &[
                (8, 0),
                (32, 0),
                (29, 16),
                (39, 25),
                (55, 28),
                (66, 42),
                (55, 33),
                (45, 33),
                (40, 43),
                (39, 32),
                (26, 28),
                (12, 44),
                (16, 21),
            ],
            NIGHT,
        );
        self.path(&[(30, 2), (25, 16), (38, 26), (54, 29), (59, 34)], TEAL);
        self.path(&[(21, 5), (19, 20), (24, 26), (19, 33)], BLUE);
        for x in [126, 139, 156] {
            self.path(&[(x, 0), (x - 4, 20), (x + 1, 42)], ICE);
            self.path(&[(x + 2, 0), (x - 2, 20), (x + 3, 42)], NIGHT);
            for y in (4..36).step_by(7) {
                self.rect(x - 4, y, 6, 2, INK);
            }
        }
        self.reeds(149, 50, NIGHT);
        self.reeds(7, 55, INK);
        for (x, y) in [(47, 40), (74, 38), (113, 37), (29, 42), (99, 40), (121, 46)] {
            self.rect(x - 4, y, 9, 1, WAVE);
            self.rect(x + 1, y + 2, 5, 1, TEAL);
            self.rect(x - 1, y, 3, 1, SNOW);
            self.rect(x, y - 1, 1, 3, ICE);
        }
    }

    fn road_quarry(&mut self) {
        self.road_sky((109, 17), 12, APRICOT);
        self.rect(0, 25, 160, 26, RUST);
        for (y, w, c) in [
            (27, 64, RED),
            (30, 56, CORAL),
            (34, 49, RUST),
            (38, 42, PLUM),
            (41, 33, TEAL),
            (43, 22, ICE),
        ] {
            self.oval(91, y, w, 4, c);
            self.rect(91 - w, y, w * 2, 2, c);
            self.rect(93 - w, y - 1, w / 2, 1, GOLD);
        }
        self.shine(101, 42, 2, SNOW);
        // Twin winding wheels and an inclined ore conveyor.
        for (x, side) in [(31, -1), (47, 1)] {
            self.oval(x, 12, 6, 6, INK);
            self.oval(x, 12, 4, 4, CORAL);
            self.rect(x - 5, 12, 11, 1, PLUM);
            self.rect(x, 7, 1, 11, INK);
            for i in 0..3 {
                self.path(&[(x + i, 18), (x + i + side * 6, 34)], NIGHT);
            }
            self.path(&[(x, 18), (39 - side * 11, 32)], INK);
        }
        self.rect(28, 17, 24, 3, NIGHT);
        self.path(&[(0, 28), (28, 17), (50, 17), (75, 26)], INK);
        self.shape(&[(0, 26), (36, 34), (64, 50), (0, 50)], INK);
        self.shape(&[(110, 50), (138, 33), (160, 25), (160, 50)], PLUM);
        for x in [6, 13, 144, 157] {
            self.pine(x, 42, 15 + grain(x, 4, 14), NIGHT);
        }
    }

    fn road_descent(&mut self) {
        self.road_sky((55, 15), 10, MORNING);
        self.road_water(22, 55, WAVE, ICE, LIGHT);
        self.shape(&[(66, 24), (103, 24), (99, 27), (70, 27)], PLUM);
        self.rect(93, 20, 6, 4, LIGHT);
        self.rect(94, 18, 3, 3, RED);
        self.shape(
            &[
                (0, 7),
                (17, 14),
                (29, 26),
                (72, 33),
                (127, 23),
                (160, 7),
                (160, 50),
                (0, 50),
            ],
            0xbb5242,
        );
        self.shape(
            &[
                (121, 27),
                (75, 35),
                (111, 41),
                (75, 50),
                (34, 50),
                (94, 41),
                (65, 35),
            ],
            0xf9cf8f,
        );
        for (x, y, w) in [
            (0, 22, 18),
            (0, 27, 26),
            (3, 32, 39),
            (129, 31, 35),
            (119, 37, 27),
        ] {
            self.shape(
                &[(x, y), (x + w, y), (x + w + 3, y + 8), (x - 3, y + 8)],
                PLUM,
            );
            self.rect(x, y, w, 1, CORAL);
        }
        for (x, h) in [(0, 26), (14, 19), (30, 14), (131, 24), (144, 34), (157, 44)] {
            self.pine(x, 51, h, NIGHT);
        }
        self.road_wisp(85, 12, ICE, SNOW);
    }

    fn road_north_shore(&mut self) {
        self.road_sky((125, 20), 8, DUSK);
        self.road_water(32, 125, BLUE, 0x78639a, GOLD);
        self.shape(&[(45, 10), (160, 4), (160, 12), (45, 11)], LEMON);
        self.shape(
            &[(0, 18), (30, 21), (56, 19), (59, 29), (78, 39), (0, 50)],
            INK,
        );
        for (x, y) in [(13, 23), (20, 24), (29, 25), (38, 22), (49, 21), (56, 28)] {
            self.shape(&[(x, y), (x + 5, y), (x + 9, y + 14)], PLUM);
            self.path(&[(x, y), (x + 5, y), (x + 7, y + 7)], RUST);
        }
        self.shape(&[(38, 21), (40, 11), (46, 11), (48, 21)], LIGHT);
        self.rect(39, 12, 3, 10, CORAL);
        self.rect(38, 11, 11, 2, NIGHT);
        self.rect(40, 8, 7, 3, LIGHT);
        self.shape(&[(38, 7), (43, 4), (48, 7)], NIGHT);
        self.shine(46, 9, 2, LIGHT);
        self.road_glints(83, 10);
        self.path(&[(51, 42), (59, 40), (65, 41), (74, 38), (89, 41)], SNOW);
        for x in [4, 12, 21, 30, 154] {
            self.pine(x, 51, 14 + grain(x, 2, 33), NIGHT);
        }
    }

    fn road_gunflint(&mut self) {
        self.road_sky((56, 17), 11, FROST);
        for x in (0..160).step_by(4) {
            self.pine(x, 37, 8 + grain(x, 5, 15), TEAL);
        }
        self.road_water(33, 56, 0x76becd, ICE, SNOW);
        self.oval(145, 40, 71, 7, SNOW);
        self.oval(27, 48, 84, 6, SNOW);
        self.road_cottage(102, 36, SNOW, RUST);
        self.path(
            &[(114, 21), (111, 18), (108, 19), (102, 14), (95, 13)],
            SNOW,
        );
        for x in [8, 24, 37, 131, 145, 158] {
            let h = 22 + grain(x, 3, 24);
            self.pine(x, 46, h, INK);
            self.pine(x + 1, 40, h - 6, 0x608ebc);
            self.pine(x + 1, 36, h - 10, SNOW);
        }
        for i in 0..9 {
            self.rect(81 + i * 3, 46 - i + (i % 2), 2, 1, TEAL);
        }
        for i in 0..75 {
            self.dot(grain(i, 2, 160), grain(i, 1, 42), SNOW);
        }
    }

    fn road_wind_tor(&mut self) {
        self.road_sky((90, 20), 14, DUSK);
        self.shape(
            &[
                (0, 37),
                (41, 27),
                (55, 18),
                (74, 18),
                (82, 25),
                (102, 30),
                (117, 42),
                (160, 28),
                (160, 50),
                (0, 50),
            ],
            BLUE,
        );
        for (x, y, w) in [
            (61, 18, 13),
            (73, 23, 6),
            (76, 28, 20),
            (94, 33, 10),
            (98, 38, 14),
        ] {
            self.shape(
                &[(x, y), (x + w, y), (x + w + 3, y + 8), (x + w / 2, y + 4)],
                0xdd7573,
            );
            self.rect(x, y, w, 1, GOLD);
        }
        for (x, y) in [(62, 18), (84, 29), (105, 38)] {
            self.rect(x, y - 13, 1, 14, INK);
            self.shape(&[(x + 1, y - 13), (x + 15, y - 11), (x + 1, y - 8)], RED);
            self.dot(x, y - 14, LIGHT);
        }
        self.road_glints(115, 13);
        for x in (0..160).step_by(6) {
            self.pine(x, 53, (x - 84).abs() / 3 + grain(x, 7, 15), NIGHT);
        }
    }

    fn road_headwaters(&mut self) {
        self.lake(33, 74, 0);
        self.oval(10, 37, 57, 4, MOSS);
        self.oval(149, 36, 53, 3, MOSS);
        for (x, h) in [
            (13, 40),
            (27, 34),
            (45, 17),
            (123, 28),
            (137, 26),
            (147, 43),
        ] {
            self.pine(x, 35, h, SPRUCE);
        }
        // The catwalk turns twice as it crosses the young river.
        self.shape(
            &[
                (99, 31),
                (110, 31),
                (78, 36),
                (107, 40),
                (82, 50),
                (39, 50),
                (83, 40),
                (65, 36),
            ],
            RUST,
        );
        for (x, y, w) in [
            (87, 33, 10),
            (72, 35, 11),
            (78, 38, 13),
            (82, 40, 23),
            (75, 42, 24),
            (62, 45, 30),
            (48, 48, 36),
        ] {
            self.rect(x, y, w, 1, 0xffd08a);
        }
        for (x, y) in [(67, 36), (106, 40), (51, 47), (87, 47)] {
            self.rect(x, y - 6, 2, 9, INK);
            self.rect(x, y - 6, 2, 1, LEMON);
        }
        self.reeds(18, 54, INK);
        self.reeds(142, 57, SPRUCE);
        self.road_flowers(95, 44, LEMON);
    }

    fn road_central_lakes(&mut self) {
        self.lake(37, 43, 1);
        for x in (0..160).step_by(20) {
            self.rect(x, 29, 3, 13, NIGHT);
            self.path(&[(x, 29), (x + 20, 41), (x + 20, 29), (x, 41)], INK);
        }
        self.rect(0, 27, 160, 3, INK);
        self.rect(0, 27, 160, 1, GOLD);
        for x in [0, 24, 48, 72, 96] {
            self.rect(x, 18, 23, 9, INK);
            self.rect(x + 1, 19, 21, 6, RED);
            self.rect(x + 1, 24, 21, 1, CORAL);
            for i in 0..5 {
                self.rect(x + 2 + i * 4, 20, 3, 3, LEMON);
            }
        }
        self.shape(&[(112, 18), (121, 18), (129, 26), (112, 26)], RUST);
        self.rect(114, 19, 7, 3, BLUE);
        self.shine(125, 23, 2, LIGHT);
        for x in [3, 11, 144, 153] {
            self.pine(x, 51, 23 + grain(x, 2, 25), NIGHT);
        }
    }

    fn road_oak(&mut self, x: i32, y: i32, leaves: u32, edge: u32) {
        self.shape(
            &[
                (x - 5, y),
                (x, y - 12),
                (x - 8, y - 21),
                (x + 1, y - 15),
                (x + 12, y - 23),
                (x + 4, y - 11),
                (x + 4, y),
            ],
            INK,
        );
        for (a, b, r) in [(-13, 22, 9), (13, 23, 11), (-6, 26, 11), (5, 29, 9)] {
            self.oval(x + a, y - b - 1, r, 7, edge);
            self.oval(x + a - 1, y - b + 1, r, 6, leaves);
        }
    }

    fn road_red_river(&mut self) {
        self.road_sky((57, 21), 16, APRICOT);
        self.rect(0, 27, 160, 24, GOLD);
        self.road_water(30, 57, RUST, RED, LEMON);
        self.shape(
            &[(0, 29), (46, 36), (160, 31), (160, 50), (0, 50)],
            0xda8738,
        );
        for (x, y) in [(79, 39), (98, 36), (112, 38), (19, 35)] {
            self.oval(x, y, 6, 4, RUST);
            self.oval(x - 2, y - 1, 4, 4, GOLD);
            self.oval(x - 2, y - 1, 2, 2, 0xdd7938);
        }
        self.road_oak(132, 39, PLUM, RUST);
        self.road_wisp(81, 12, CORAL, LEMON);
        self.road_flowers(0, 56, LEMON);
        self.road_flowers(110, 50, GOLD);
    }

    fn road_border_pines(&mut self) {
        self.lake(40, 102, 2);
        for x in (0..160).step_by(6) {
            self.pine(x, 40, 7 + grain(x, 6, 14), SPRUCE);
        }
        for (x, end) in [(50, 72), (72, 50)] {
            self.path(&[(x, 38), (end, 20), (x, 20), (x, 39)], INK);
        }
        self.rect(46, 19, 31, 3, NIGHT);
        self.rect(50, 11, 23, 8, RUST);
        for x in [51, 56, 61, 66] {
            self.rect(x, 12, 4, 5, GOLD);
            self.rect(x, 12, 2, 5, LEMON);
        }
        self.shape(&[(44, 11), (61, 4), (78, 11)], NIGHT);
        self.path(&[(44, 10), (61, 4), (78, 10)], SNOW);
        self.oval(37, 43, 63, 5, ICE);
        self.oval(141, 46, 51, 5, SNOW);
        for x in [0, 11, 21, 32, 141, 157] {
            self.pine(x, 48, 23 + grain(x, 8, 24), NIGHT);
        }
        for (x, y, w) in [(119, 42, 11), (117, 38, 8), (120, 34, 6), (119, 30, 4)] {
            self.oval(x, y, w, 2, INK);
            self.rect(x - w / 2, y - 2, w, 1, SNOW);
        }
    }

    fn road_mille_lacs(&mut self) {
        self.road_sky((40, 19), 13, MORNING);
        self.road_water(26, 40, TEAL, WAVE, LEMON);
        for (x, y, h, sail) in [(59, 31, 13, LIGHT), (124, 33, 17, ICE), (93, 41, 33, RED)] {
            let w = h / 2;
            self.shape(&[(x, y - h), (x, y - 4), (x - w, y - 4)], sail);
            self.shape(&[(x + 2, y - h + 5), (x + 2, y - 4), (x + w, y - 4)], SNOW);
            self.rect(x, y - h, 1, h, INK);
            self.shape(
                &[
                    (x - w, y - 3),
                    (x + w, y - 3),
                    (x + w - 4, y),
                    (x - w + 4, y),
                ],
                INK,
            );
            self.rect(x - w, y - 3, w * 2, 1, GOLD);
            self.rect(x - w / 2, y + 1, w, 1, ICE);
        }
        self.road_wisp(119, 11, ICE, LIGHT);
        self.rect(0, 38, 47, 4, INK);
        for x in [9, 24, 40] {
            self.rect(x, 30, 3, 17, NIGHT);
            self.rect(x, 30, 3, 2, CORAL);
        }
        self.shine(71, 39, 2, SNOW);
        self.reeds(157, 60, NIGHT);
    }

    fn road_savanna(&mut self) {
        self.road_sky((95, 15), 9, MORNING);
        self.shape(
            &[(0, 34), (41, 26), (88, 34), (160, 24), (160, 50), (0, 50)],
            0xb3bf52,
        );
        self.shape(&[(0, 38), (47, 42), (160, 30), (160, 50), (0, 50)], MOSS);
        for x in (113..170).step_by(6) {
            self.pine(x, 35, (x - 103) / 2 + grain(x, 9, 16), SPRUCE);
        }
        self.road_oak(35, 41, SPRUCE, MOSS);
        self.road_wisp(57, 13, ICE, LIGHT);
        for i in 0..78 {
            let x = grain(i, 1, 160);
            let y = 33 + grain(i, 4, 17);
            self.dot(x, y, [CORAL, LEMON, LIGHT][i as usize % 3]);
        }
        for x in [5, 14, 24, 48, 56, 112, 119, 136, 143, 149] {
            let top = 27 + grain(x, 8, 12);
            self.rect(x, top, 1, 23, INK);
            for y in top..top + 8 {
                self.rect(x - (y % 2) * 2, y, 3, 1, 0xc674ae);
                self.dot(x - (y % 2) * 2, y, 0xffcfb9);
            }
        }
    }

    fn road_voyageurs(&mut self) {
        self.lake(40, 44, 2);
        // A chain of lit navigation beacons follows the border islands.
        for (x, y) in [(52, 29), (79, 26), (106, 25), (134, 21)] {
            self.rect(x - 1, y, 3, 34 - y, INK);
            self.rect(x - 1, y + 2, 2, 2, RED);
            self.shine(x, y, 2, GOLD);
            self.dot(x, y, LIGHT);
        }
        self.path(&[(62, 6), (83, 12), (94, 16)], ICE);
        self.shine(94, 16, 2, SNOW);
        self.road_water(32, 44, BLUE, TEAL, ICE);
        for (x, w) in [(12, 26), (131, 33)] {
            self.oval(x, 32, w, 4, INK);
            for a in (x - w + 4..x + w - 4).step_by(5) {
                self.pine(a, 32, 7 + grain(a, 7, 17), NIGHT);
                self.rect(a, 36, 2, grain(a, 7, 6), NIGHT);
            }
        }
        self.canoe(43, 41);
        self.shine(40, 38, 2, SNOW);
        for x in [1, 12, 148, 158] {
            self.pine(x, 51, 24 + grain(x, 1, 25), NIGHT);
        }
    }
}
