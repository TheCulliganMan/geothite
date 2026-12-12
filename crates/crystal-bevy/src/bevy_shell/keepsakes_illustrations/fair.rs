//! The red balloon links the rush of the midway to the quiet last note.

use std::f64::consts::TAU;

use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, Point, RED, RUST, SNOW, TEAL,
    WAVE, grain,
};

const PINK: u32 = 0xff7594;
const ROSE: u32 = 0xac375d;
const INDIGO: u32 = 0x433471;
const VIOLET: u32 = 0x875184;

fn radial((x, y): Point, radius: i32, step: i32, divisions: i32) -> Point {
    let (sin, cos) = (f64::from(step) * TAU / f64::from(divisions)).sin_cos();
    (
        x + (f64::from(radius) * cos).round() as i32,
        y + (f64::from(radius) * sin).round() as i32,
    )
}

impl Canvas {
    fn fair_sky(&mut self, bands: &[u32]) {
        for y in 0..96 {
            for x in 0..160 {
                let row = (y + if (x + y) % 2 == 0 { 2 } else { 0 }) / 8;
                self.dot(x, y, bands[(row as usize).min(bands.len() - 1)]);
            }
        }
    }

    fn balloon(&mut self, x: i32, y: i32, r: i32, hand: Point) {
        let knot = y + r + 2;
        self.path(
            &[(x, knot), (x + 2, knot + 7), (hand.0 - 1, hand.1 - 5), hand],
            LIGHT,
        );
        self.rect(x - 1, knot + 1, 3, 2, RED);
        self.oval(x, y, r + 1, r + 2, 0x9d254b);
        self.oval(x - 1, y - 1, r, r + 1, 0xf52945);
        self.path(&[(x - r, y), (x - r + 2, y - r + 2), (x - 2, y - r)], CORAL);
        self.oval(x - r / 2, y - r / 2, 1, 2, LIGHT);
        self.dot(x - r / 2 + 3, y - r + 1, LEMON);
        self.path(&[(x + 1, y + r), (x + r - 1, y + 3)], RED);
    }

    fn wheel(&mut self, hub: Point, r: i32) {
        let (x, y) = hub;
        for i in 0..16 {
            let end = radial(hub, r, i, 16);
            self.path(&[hub, end], PLUM);
            self.path(
                &[
                    end,
                    radial(hub, r * 3 / 4, 2 * i + 1, 32),
                    radial(hub, r, i + 1, 16),
                ],
                RUST,
            );
            if i % 2 == 0 {
                self.path(&[radial(hub, r / 3, i, 16), end], LIGHT);
            }
        }
        for (radius, color) in [(r, INK), (r - 1, LEMON), (r * 3 / 4, RED), (r / 3, GOLD)] {
            for i in 0..32 {
                self.path(
                    &[radial(hub, radius, i, 32), radial(hub, radius, i + 1, 32)],
                    color,
                );
            }
        }
        let size = r / 10;
        for dx in [-r / 2, r / 2] {
            self.shape(
                &[
                    hub,
                    (x + dx - size, y + r + 11),
                    (x + dx + size, y + r + 11),
                ],
                INK,
            );
            self.path(&[hub, (x + dx - size, y + r + 11)], GOLD);
        }
        self.oval(x, y, size + 1, size + 1, RED);
        self.shine(x, y, size, LIGHT);
        for i in 0..16 {
            let (u, v) = radial(hub, r, i, 16);
            let color = [RED, ICE, GOLD, PINK][i as usize % 4];
            self.rect(u - size, v, 2 * size + 1, size + 2, INK);
            self.rect(u - size, v + 1, 2 * size, size, color);
            self.rect(u - size + 1, v + 1, size, 1, LIGHT);
            if size >= 3 {
                self.rect(u - size, v - 2, 2 * size + 1, 1, color);
                self.rect(u, v - 1, 1, 3, INK);
            }
            let (a, b) = radial(hub, r - 1, 2 * i + 1, 32);
            self.dot(a, b, LIGHT);
        }
    }

    pub(super) fn midway(&mut self) {
        self.fair_sky(&[BLUE, VIOLET, 0xc36285, 0xee7778, CORAL, GOLD, LEMON, GOLD]);
        self.oval(68, 49, 15, 15, GOLD);
        self.oval(68, 49, 12, 12, LEMON);
        self.oval(68, 49, 10, 10, LIGHT);
        for i in 0..28 {
            let x = grain(i, 3, 162) - 7;
            let y = grain(i, 15, 34) + 12;
            let color = if y < 29 { PINK } else { LEMON };
            self.rect(x, y, 5 + grain(i, 2, 22), 1, color);
            self.rect(x + 3, y - 1, 2 + grain(i, 1, 7), 1, color);
        }
        self.wheel((113, 37), 30);
        for x in (0..160).step_by(4) {
            self.pine(x, 70, 10 + grain(x, 54, 12), PLUM);
        }
        // Two cables rising away from the wheel, with glass-sided gondolas.
        for dy in [0, 2] {
            self.path(&[(0, dy), (53, 22 + dy), (79, 30 + dy)], INK);
        }
        self.rect(78, 30, 2, 27, PLUM);
        self.rect(76, 29, 6, 2, INK);
        self.rect(80, 32, 1, 21, CORAL);
        for (x, y, color) in [(14, 7, RED), (43, 19, WAVE), (68, 28, GOLD)] {
            self.rect(x, y, 2, 6, NIGHT);
            self.rect(x - 6, y + 4, 14, 10, INK);
            self.rect(x - 5, y + 3, 12, 2, color);
            self.rect(x - 5, y + 10, 12, 3, color);
            for k in [-4, 0, 4] {
                self.rect(x + k, y + 6, 3, 3, TEAL);
                self.dot(x + k, y + 6, SNOW);
            }
            self.rect(x - 3, y + 10, 9, 1, LEMON);
        }
        self.concessions();
        self.midway_crowd();
        for (x, y) in [(13, 30), (83, 25), (135, 15), (104, 50), (32, 53), (79, 91)] {
            self.shine(x, y, 2, LIGHT);
        }
    }

    fn concessions(&mut self) {
        self.rect(0, 67, 160, 29, RUST);
        self.shape(&[(70, 67), (88, 67), (128, 96), (31, 96)], 0xe07157);
        for y in 68..96 {
            let x = 69 + grain(4, y, 18) - (y - 68) / 2;
            self.rect(
                x,
                y,
                grain(y, 5, 11) + 5,
                1,
                [GOLD, CORAL, LEMON][y as usize % 3],
            );
        }
        for (x, y, color) in [(61, 54, RED), (99, 53, TEAL), (119, 46, RED)] {
            self.shape(&[(x - 14, y + 9), (x, y), (x + 14, y + 9)], color);
            self.shape(&[(x - 7, y + 9), (x, y), (x + 1, y + 9)], LIGHT);
            self.rect(x - 13, y + 9, 26, 10, PLUM);
            self.rect(x - 10, y + 10, 20, 5, GOLD);
            self.rect(x, y - 6, 1, 7, PLUM);
            self.shape(&[(x, y - 7), (x + 6, y - 5), (x, y - 4)], color);
        }
        self.food_stand(15, 38, RED, RUST);
        self.food_stand(151, 46, TEAL, BLUE);
        // Corn dog, with a line of mustard, and a mug of root beer.
        self.rect(19, 33, 12, 2, GOLD);
        self.oval(13, 33, 12, 5, RUST);
        self.oval(13, 32, 11, 4, RED);
        self.path(
            &[(5, 33), (9, 30), (12, 34), (15, 30), (19, 34), (21, 32)],
            LEMON,
        );
        self.rect(155, 36, 5, 7, LIGHT);
        self.rect(155, 37, 4, 5, TEAL);
        self.rect(144, 34, 12, 12, INK);
        self.rect(145, 35, 10, 10, RUST);
        self.rect(146, 38, 2, 5, GOLD);
        self.rect(152, 38, 1, 5, CORAL);
        for (x, y) in [(146, 34), (150, 32), (154, 34)] {
            self.oval(x, y, 3, 3, LIGHT);
        }
        for i in 0..21 {
            let x = 34 + 5 * i;
            let y = 54 - (i - 10) * (i - 10) / 11;
            self.rect(x, y, 5, 1, PLUM);
            self.rect(x, y + 1, 2, 2, LIGHT);
        }
    }

    fn midway_crowd(&mut self) {
        for i in 0..32 {
            let x = 5 * i;
            let y = 69 + grain(i, 11, 6);
            self.oval(x, y, 2, 3, PLUM);
            self.oval(x, y + 6, 4, 4, INK);
        }
        for (x, y, coat) in [
            (46, 76, RED),
            (63, 76, TEAL),
            (95, 72, RUST),
            (110, 66, TEAL),
            (135, 73, ROSE),
            (27, 68, BLUE),
            (5, 72, RUST),
            (149, 71, INK),
        ] {
            self.oval(x, y, 5, 6, GOLD);
            self.oval(x, y + 1, 5, 6, NIGHT);
            self.oval(x, y + 15, 9, 10, INK);
            self.oval(x, y + 14, 7, 8, coat);
            self.path(&[(x - 5, y + 8), (x, y + 10), (x + 4, y + 8)], CORAL);
            self.rect(x - 6, y + 19, 12, 9, INK);
        }
        for (x, y, cap) in [(5, 72, BLUE), (63, 76, CORAL), (135, 73, WAVE)] {
            self.oval(x, y - 2, 5, 4, cap);
            self.rect(x - 5, y - 1, 13, 2, cap);
            self.rect(x - 2, y - 1, 4, 2, INK);
            self.rect(x - 1, y - 7, 2, 1, GOLD);
        }
        self.oval(110, 66, 10, 3, PLUM);
        self.rect(104, 59, 13, 6, PLUM);
        self.oval(110, 66, 9, 2, GOLD);
        self.rect(105, 60, 11, 6, GOLD);
        self.rect(105, 60, 11, 1, LEMON);
        self.rect(105, 63, 11, 2, RUST);
        self.rect(102, 66, 17, 1, LIGHT);
        self.oval(29, 64, 4, 5, NIGHT);
        self.oval(33, 61, 3, 4, INK);
        self.rect(29, 63, 4, 1, ROSE);
        self.oval(95, 78, 3, 7, NIGHT);
        self.rect(92, 75, 7, 2, GOLD);
        self.balloon(50, 43, 6, (56, 78));
        for x in [39, 53] {
            self.oval(x, 79, 2, 3, NIGHT);
            self.rect(x + (46 - x) / 3, 76, 1, 2, LEMON);
        }
        self.path(&[(52, 84), (56, 82), (56, 77)], CORAL);
        self.oval(56, 77, 1, 2, GOLD);
        self.rect(39, 88, 14, 1, CORAL);
    }

    fn food_stand(&mut self, x: i32, y: i32, stripe: u32, shadow: u32) {
        self.rect(x - 20, y + 9, 40, 29, INK);
        self.rect(x - 18, y + 14, 36, 13, GOLD);
        self.rect(x - 17, y + 16, 34, 11, RUST);
        self.rect(x - 21, y + 28, 42, 2, LIGHT);
        for i in -3..4 {
            let u = x + i * 7;
            let color = if i % 2 == 0 { stripe } else { LIGHT };
            self.shape(
                &[
                    (u - 4, y + 11),
                    (x + 5 * i - 3, y),
                    (x + 5 * i + 2, y),
                    (u + 3, y + 11),
                ],
                color,
            );
            self.oval(u, y + 11, 3, 3, if i % 2 == 0 { shadow } else { GOLD });
            self.rect(u - 3, y + 11, 7, 1, color);
            self.dot(u, y + 13, LIGHT);
            self.rect(u - 2, y + 22, 4, 5, color);
            self.rect(u - 1, y + 20, 2, 2, INK);
        }
    }

    pub(super) fn fiddler(&mut self) {
        self.fair_sky(&[NIGHT, INK, BLUE, INDIGO, INDIGO, VIOLET, PLUM, INK]);
        for (x, y, color, rim) in [
            (3, 57, CORAL, RUST),
            (101, 17, PINK, ROSE),
            (143, 8, ICE, TEAL),
        ] {
            self.shape(&[(x - 2, y), (x + 2, y), (x - 13, 96), (x - 58, 96)], rim);
            self.oval(x, y, 11, 11, rim);
            self.oval(x, y, 7, 7, color);
            self.oval(x, y, 4, 4, LIGHT);
            self.shine(x, y, 9, LIGHT);
        }
        for i in 0..92 {
            let x = grain(i, 81, 160);
            let y = grain(i, 4, 96);
            self.dot(x, y, [LEMON, PINK, SNOW][i as usize % 3]);
        }
        self.shape(&[(21, 64), (37, 47), (50, 50), (61, 66), (51, 87)], RUST);
        self.shape(&[(23, 64), (30, 55), (38, 68), (51, 76), (44, 81)], CORAL);
        self.shape(
            &[
                (0, 96),
                (0, 74),
                (7, 66),
                (24, 58),
                (49, 78),
                (69, 67),
                (104, 96),
            ],
            INK,
        );
        self.shape(
            &[(0, 96), (0, 77), (8, 68), (23, 61), (48, 80), (53, 96)],
            TEAL,
        );
        self.path(&[(0, 80), (6, 72), (20, 65), (27, 67)], WAVE);
        self.path(&[(7, 96), (9, 86), (21, 74), (27, 70)], INK);
        self.path(&[(18, 96), (19, 83), (23, 79)], WAVE);
        self.shape(&[(20, 62), (24, 58), (51, 79), (45, 81), (41, 90)], ICE);
        self.path(&[(21, 62), (39, 81), (41, 88)], LIGHT);
        self.fiddle_player();
        self.fiddle();
        self.fiddle_bow();
        for (x, y) in [(10, 41), (73, 10), (113, 39), (153, 70), (40, 42), (83, 58)] {
            self.shine(x, y, 2, LIGHT);
        }
    }

    fn fiddle_player(&mut self) {
        // Flyaway strands and the rim light on a loosely pinned bun.
        self.oval(20, 17, 16, 15, CORAL);
        self.oval(21, 18, 16, 15, INK);
        self.oval(18, 17, 11, 12, PLUM);
        self.oval(22, 21, 12, 9, NIGHT);
        self.path(&[(9, 23), (8, 16), (11, 10), (18, 7), (24, 9)], RUST);
        self.path(&[(11, 20), (13, 14), (18, 11), (22, 12)], INK);
        self.path(&[(17, 29), (5, 30), (1, 25), (2, 20)], GOLD);
        self.oval(46, 26, 26, 27, CORAL);
        self.oval(46, 27, 26, 26, NIGHT);
        self.oval(45, 24, 24, 23, PLUM);
        self.oval(48, 27, 24, 23, INK);
        self.path(&[(20, 34), (17, 43), (20, 51), (30, 56), (34, 54)], NIGHT);
        self.path(&[(20, 20), (22, 32), (29, 39)], RED);
        self.shape(
            &[
                (35, 36),
                (47, 23),
                (56, 11),
                (66, 17),
                (69, 28),
                (68, 33),
                (74, 40),
                (69, 43),
                (69, 50),
                (63, 60),
                (57, 60),
                (42, 52),
                (38, 46),
            ],
            0xed875d,
        );
        self.shape(
            &[
                (43, 32),
                (58, 15),
                (65, 19),
                (68, 28),
                (67, 33),
                (73, 40),
                (68, 42),
                (68, 50),
                (63, 58),
                (57, 58),
                (47, 50),
            ],
            0xffb779,
        );
        self.path(&[(64, 17), (68, 25), (68, 32), (74, 40), (70, 41)], LEMON);
        self.path(&[(68, 43), (69, 49), (64, 57), (60, 59)], GOLD);
        self.oval(40, 37, 5, 6, CORAL);
        self.path(&[(38, 38), (38, 35), (40, 34), (43, 38), (41, 39)], RUST);
        self.oval(40, 45, 2, 3, LIGHT);
        self.dot(40, 47, ICE);
        self.oval(54, 40, 5, 3, CORAL);
        self.path(&[(54, 25), (60, 24), (65, 27)], RUST);
        self.path(&[(54, 32), (58, 35), (63, 35), (66, 33)], NIGHT);
        self.path(&[(55, 31), (60, 34), (64, 34)], PLUM);
        self.path(&[(58, 35), (54, 35)], NIGHT);
        self.path(&[(65, 41), (67, 42), (69, 42)], RUST);
        self.path(&[(60, 46), (63, 48), (68, 48)], 0x8d3443);
        self.rect(64, 49, 4, 1, RED);
        self.rect(64, 51, 3, 1, LEMON);
        self.shape(
            &[
                (24, 30),
                (32, 15),
                (56, 3),
                (64, 7),
                (55, 19),
                (44, 29),
                (41, 22),
                (36, 35),
                (36, 48),
                (29, 39),
            ],
            INK,
        );
        self.path(&[(28, 22), (34, 12), (45, 6), (53, 5)], RUST);
        self.path(&[(33, 27), (40, 17), (52, 10)], PLUM);
        self.path(&[(61, 10), (58, 19), (49, 31), (47, 40), (50, 47)], INK);
        self.path(&[(58, 17), (49, 28), (46, 36)], RUST);
        self.path(&[(55, 7), (66, 12), (72, 21), (71, 29)], NIGHT);
        self.path(&[(54, 2), (66, 8), (72, 15)], LEMON);
        for i in 0..4 {
            let (x, y) = radial((24, 22), 4, i, 4);
            self.oval(x, y, 3, 3, RED);
            self.rect(x - 1, y - 2, 3, 1, PINK);
        }
        self.oval(24, 22, 2, 2, LEMON);
    }

    fn fiddle(&mut self) {
        // Distances along and across the fingerboard. The varnished top
        // sits a few pixels above the dark ribs.
        let at = |(x, y)| (54 + x, 73 + y - x / 3);
        let edge = [
            (0, 0),
            (1, -7),
            (6, -13),
            (13, -16),
            (20, -15),
            (25, -11),
            (29, -12),
            (27, -8),
            (30, -5),
            (34, -5),
            (38, -7),
            (36, -11),
            (40, -10),
            (46, -13),
            (52, -12),
            (57, -7),
            (58, 0),
            (57, 7),
            (53, 12),
            (46, 13),
            (39, 10),
            (36, 11),
            (38, 7),
            (33, 5),
            (28, 6),
            (27, 9),
            (29, 12),
            (25, 11),
            (19, 15),
            (11, 16),
            (5, 13),
            (1, 8),
        ];
        self.shape(
            &[
                (87, 96),
                (119, 79),
                (127, 61),
                (137, 61),
                (131, 89),
                (123, 96),
            ],
            INK,
        );
        self.shape(
            &[
                (112, 96),
                (124, 79),
                (129, 61),
                (135, 61),
                (129, 87),
                (120, 96),
            ],
            TEAL,
        );
        self.shape(
            &[
                (120, 62),
                (122, 53),
                (131, 48),
                (139, 45),
                (141, 54),
                (133, 67),
                (126, 71),
            ],
            RUST,
        );
        for (dy, color) in [(6, NIGHT), (4, RUST), (2, PLUM), (0, CORAL)] {
            self.shape(&edge.map(|(x, y)| at((x, y + dy))), color);
        }
        self.shape(&edge.map(|(x, y)| at((1 + x * 27 / 28, y * 7 / 8))), RUST);
        self.shape(
            &edge.map(|(x, y)| at((2 + x * 14 / 15, y * 4 / 5))),
            0xe26c30,
        );
        self.path(&[(3, -6), (8, -12), (15, -14), (21, -12)].map(at), LEMON);
        self.path(&[(9, 12), (16, 13), (22, 10)].map(at), GOLD);
        self.path(&[(42, -10), (49, -11), (54, -9)].map(at), LEMON);
        for side in [-1, 1] {
            self.path(
                &[
                    (17, 8),
                    (18, 10),
                    (21, 10),
                    (24, 6),
                    (27, 4),
                    (29, 4),
                    (29, 5),
                ]
                .map(|(x, y)| at((x, y * side))),
                INK,
            );
        }
        self.oval(60, 64, 8, 5, INK);
        self.oval(59, 63, 7, 4, NIGHT);
        self.shape(&[(0, 0), (16, -4), (15, 4)].map(at), NIGHT);
        self.shape(
            &[(34, -4), (91, -3), (95, -7), (100, -5), (100, 2), (34, 4)].map(at),
            RUST,
        );
        self.shape(&[(34, -4), (91, -3), (91, 1), (34, 4)].map(at), NIGHT);
        self.path(&[(34, 4), (91, 2)].map(at), PLUM);
        for i in 0..4 {
            let side = if i % 2 == 0 { -1 } else { 1 };
            let (x, y) = at((86 + i * 3, side * 5));
            self.rect(x, y.min(y - side * 5), 1, 6, INK);
            self.oval(x, y, 2, 2, NIGHT);
            self.dot(x, y - 1, GOLD);
        }
        let (x, y) = at((99, -3));
        self.oval(x, y, 5, 5, RUST);
        self.oval(x, y - 1, 4, 4, CORAL);
        self.oval(x + 1, y, 2, 2, RUST);
        self.dot(x, y, GOLD);
        self.shape(&[(22, -5), (24, -4), (24, 4), (22, 5)].map(at), LEMON);
        for (dy, color) in [(-2, LIGHT), (0, GOLD), (2, CORAL)] {
            self.path(&[(11, dy), (24, dy), (84, dy - 1)].map(at), color);
        }
        // Thumb beneath the neck, fingertips curling over the strings.
        self.shape(
            &[
                (121, 55),
                (129, 57),
                (137, 51),
                (141, 53),
                (134, 64),
                (127, 67),
            ],
            CORAL,
        );
        for i in 0..4 {
            let x = 121 + 5 * i;
            let y = 46 - i - i % 2 * 2;
            self.shape(
                &[
                    (x, y),
                    (x + 3, y),
                    (x + 5, y + 5),
                    (x + 4, 57 - i),
                    (x, 59 - i),
                    (x + 1, y + 6),
                ],
                RUST,
            );
            self.path(&[(x + 2, 56 - i), (x + 3, y + 5), (x + 1, y + 1)], CORAL);
            self.oval(x + 1, y + 1, 1, 2, 0xffb779);
            self.dot(x + 1, y, LIGHT);
        }
    }

    fn fiddle_bow(&mut self) {
        self.path(&[(75, 1), (81, 43), (94, 96)], NIGHT);
        self.path(&[(76, 1), (82, 43), (95, 96)], RUST);
        self.path(&[(77, 1), (83, 43), (96, 96)], GOLD);
        self.path(&[(79, 5), (99, 96)], LEMON);
        self.path(&[(80, 5), (100, 96)], LIGHT);
        self.shape(&[(75, 1), (80, 3), (80, 6), (76, 7)], INK);
        self.rect(92, 84, 7, 9, INK);
        self.rect(92, 85, 6, 2, ICE);
        self.shape(&[(70, 96), (78, 90), (87, 87), (97, 90), (103, 96)], RUST);
        self.path(&[(73, 95), (83, 89), (88, 89)], CORAL);
        for i in 0..3 {
            self.oval(87 + 5 * i, 90 + 2 * i, 2, 4, CORAL);
            self.rect(86 + 5 * i, 87 + 2 * i, 3, 2, LEMON);
        }
    }

    fn fireworks(&mut self, center: Point, r: i32, color: u32, trail: u32) {
        // The longest sparks are already falling back towards the stage.
        let rays = r + 7;
        for i in 0..rays {
            let len = r - grain(i, r, r / 2);
            let point = |distance| {
                let (x, y) = radial(center, distance, i, rays);
                (x, y + distance * distance / (r * 4))
            };
            self.path(&[point(len / 3), point(len * 2 / 3), point(len)], trail);
            self.path(&[point(len / 2), point(len * 2 / 3)], color);
            let (x, y) = point(len + 2);
            self.dot(x, y, color);
            if i % 5 == 1 {
                self.dot(x, y + 1, LIGHT);
                self.dot(x + 1, y + 4, color);
            }
        }
        for i in 0..r * 2 {
            let (x, y) = radial(center, grain(i, 11, r), i, r * 2);
            self.dot(x, y, if i % 3 == 0 { LIGHT } else { color });
        }
        self.shine(center.0, center.1, 2, LIGHT);
    }

    pub(super) fn encore(&mut self) {
        self.fair_sky(&[
            NIGHT, INK, 0x28285b, INDIGO, 0x624487, VIOLET, 0xbf6083, CORAL, GOLD,
        ]);
        self.stars();
        self.fireworks((17, 32), 15, ICE, WAVE);
        self.fireworks((55, 20), 26, LEMON, CORAL);
        self.fireworks((86, 37), 15, PINK, RED);
        self.fireworks((143, 19), 19, PINK, ROSE);
        self.wheel((146, 55), 12);
        self.grandstand();

        for i in 0..112 {
            let x = grain(i, 23, 165) - 2;
            let y = 72 + grain(i, 27, 11);
            self.oval(x, y, 2, 3, PLUM);
            self.oval(x, y + 6, 4, 4, PLUM);
        }
        self.rect(0, 80, 160, 16, PLUM);
        for i in 0..20 {
            let x = i * 9;
            let y = 77 + grain(i, 17, 9);
            self.oval(x, y, 4, 5, INK);
            self.oval(x, y + 12, 9, 9, INK);
            if i % 3 == 0 {
                self.path(&[(x - 3, y - 3), (x - 1, y - 5), (x + 2, y - 5)], CORAL);
            }
        }
        for x in [7, 28, 69, 147] {
            let y = 86 + grain(x, 2, 6);
            self.oval(x, y, 8, 9, NIGHT);
            self.oval(x, y + 15, 16, 11, NIGHT);
        }
        self.shoulder_ride();
    }

    fn grandstand(&mut self) {
        self.rect(7, 56, 88, 20, RUST);
        self.rect(16, 55, 70, 17, RED);
        self.rect(20, 55, 62, 15, GOLD);
        for x in [21, 38, 63, 80] {
            self.shape(&[(x, 53), (x + 8, 70), (x - 8, 70)], LEMON);
            self.shine(x, 56, 3, LIGHT);
        }
        self.shape(&[(4, 54), (20, 48), (49, 45), (80, 48), (98, 54)], INK);
        self.rect(4, 54, 95, 2, PLUM);
        self.path(&[(6, 52), (20, 47), (49, 44), (80, 47), (96, 52)], GOLD);
        for x in (7..99).step_by(4) {
            self.rect(x, 52, 2, 1, LIGHT);
        }
        for x in [7, 86] {
            self.rect(x, 55, 9, 16, INK);
            self.rect(x + 3, 55, 2, 15, TEAL);
            for y in [56, 61, 66] {
                self.rect(x + 6, y, 2, 2, ICE);
            }
        }
        self.rect(15, 70, 71, 2, PLUM);
        for x in [26, 31, 42, 50, 59, 69, 73, 77] {
            let y = 61 + grain(x, 1, 3);
            self.oval(x, y, 1, 1, INK);
            self.rect(x - 1, y + 2, 3, 70 - y, INK);
        }
        self.path(&[(46, 66), (50, 63), (55, 64)], PLUM);
        self.path(&[(49, 58), (53, 68)], INK);
    }

    fn shoulder_ride(&mut self) {
        // Her legs drape forward over his shoulders. His collar catches the footlights.
        self.shape(
            &[
                (82, 96),
                (85, 85),
                (100, 80),
                (113, 79),
                (131, 88),
                (134, 96),
            ],
            NIGHT,
        );
        self.path(&[(83, 90), (86, 85), (97, 81)], ICE);
        self.path(&[(115, 80), (130, 87), (132, 91)], CORAL);
        self.oval(108, 59, 13, 9, TEAL);
        self.oval(108, 60, 12, 9, BLUE);
        self.balloon(118, 13, 8, (126, 42));
        // Raised fist, bent right elbow and a hand at Dad's ear.
        self.shape(
            &[
                (114, 47),
                (121, 51),
                (124, 40),
                (129, 41),
                (126, 57),
                (115, 55),
            ],
            RUST,
        );
        self.oval(126, 40, 3, 3, CORAL);
        self.path(&[(121, 51), (124, 39), (126, 37), (128, 38)], LEMON);
        self.shape(&[(100, 47), (94, 53), (91, 65), (96, 69), (101, 57)], RUST);
        self.path(&[(100, 47), (94, 53), (91, 65)], GOLD);
        self.shape(
            &[
                (102, 43),
                (113, 43),
                (120, 46),
                (119, 54),
                (117, 53),
                (118, 61),
                (97, 61),
                (99, 54),
                (94, 53),
                (97, 47),
            ],
            RED,
        );
        self.path(&[(96, 51), (98, 47), (103, 44)], LEMON);
        self.rect(99, 56, 18, 2, CORAL);
        self.path(&[(101, 59), (103, 56), (102, 53)], RUST);
        self.path(&[(116, 51), (115, 56), (117, 60)], RUST);
        self.path(&[(96, 51), (99, 52), (101, 51)], GOLD);
        self.path(&[(116, 51), (118, 52), (120, 51)], GOLD);
        self.oval(107, 44, 6, 4, RUST);
        self.oval(106, 35, 11, 10, GOLD);
        self.oval(106, 36, 10, 10, PLUM);
        self.oval(107, 38, 9, 8, INK);
        self.path(&[(97, 34), (99, 30), (104, 27), (108, 27)], RUST);
        for (x, dx) in [(97, -1), (115, 1)] {
            self.oval(x + 4 * dx, 40, 4, 5, RUST);
            self.oval(x + 4 * dx, 41, 4, 5, INK);
            self.shape(
                &[(x, 41), (x + 5 * dx, 44), (x + 8 * dx, 48), (x + dx, 46)],
                INK,
            );
            self.rect(x - 1, 35, 3, 4, LEMON);
        }
        self.oval(107, 84, 13, 5, BLUE);
        self.oval(107, 81, 10, 5, NIGHT);
        self.oval(107, 71, 12, 11, RUST);
        self.oval(107, 72, 11, 11, NIGHT);
        self.path(&[(95, 72), (96, 66), (101, 61), (108, 60)], GOLD);
        self.path(&[(115, 63), (118, 66), (119, 72)], CORAL);
        self.oval(95, 73, 1, 3, RUST);
        self.oval(119, 73, 1, 3, RUST);
    }
}
