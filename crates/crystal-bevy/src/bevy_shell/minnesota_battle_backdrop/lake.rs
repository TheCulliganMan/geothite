//! The opening in the pines sits between the upper nameplate and front picture.
use crystal_core::world::encounters::TimeOfDay;

use super::{HEIGHT, Ink, Scene, WIDTH};

const INLET: i32 = 88;
const HORIZON: i32 = 40;

impl Scene {
    pub(super) fn sky(&mut self, period: TimeOfDay, snowy: bool) -> Ink {
        let (high, haze, cloud, light) = match period {
            TimeOfDay::Morning => (0x849fd3, 0xffcd91, 0xffe0b8, 0xfff7db),
            TimeOfDay::Day => (0x65b3db, 0xfff2cb, 0xf0fcfb, 0xfff5be),
            TimeOfDay::Night => (0x282968, 0xcab8df, 0xb0a8d4, 0xfff6cf),
        };
        self.band(0, HORIZON, high);
        for y in 0..HORIZON {
            self.wash(y, 0, WIDTH, haze, (y / 4 * 4).min(31));
        }
        if period == TimeOfDay::Night {
            if snowy {
                for x in 0..WIDTH {
                    let hem = 8 + Self::orbit(x / 4 + self.1 / 3, 6).1;
                    for j in 0..8 {
                        self.wash(hem - j, x, 1, 0x81eed6, 23 - j * 3);
                    }
                }
            }
            for (x, y) in [
                (9, 8),
                (32, 4),
                (54, 13),
                (65, 6),
                (83, 3),
                (107, 9),
                (141, 6),
            ] {
                self.wash(y, x, 1, light, 24);
            }
        }
        for dy in -12_i32..=12 {
            let r = (144 - dy * dy).isqrt();
            self.wash(16 + dy, INLET - r, 2 * r + 1, light, 3 + r / 3);
        }
        for (cx, y, width) in [(5, 9, 19), (47, 18, 25), (100, 21, 22), (145, 11, 14)] {
            // Keep both ends clear of the LCD when the wisps wrap around.
            let x = (cx + 40 + self.1 / if y > 15 { 8 } else { 12 }) % 240 - 40;
            self.wash(y - 2, x - 4, 7, cloud, 9);
            self.wash(y - 1, x - 9, 16, cloud, 14);
            self.wash(y, x - width / 2, width, cloud, 18);
            self.wash(y + 1, x - width, width + 8, cloud, 11);
            self.wash(y + 3, x + 3, width / 2, cloud, 15);
        }
        // Keep moonlight in the bright ink even where the cloud banks pass.
        for (dy, r) in [2, 3, 4, 5, 5, 5, 5, 5, 4, 3, 2].into_iter().enumerate() {
            self.span(INLET - r, 11 + dy as i32, 2 * r + 1, light);
        }
        light
    }

    pub(super) fn lake(&mut self, light: Ink) {
        // Leave a pale strip of haze between distant hills and treetops.
        for x in 0..WIDTH {
            let rise = (x - INLET).abs() / 7 + Self::orbit(x / 3, 3).1;
            self.post(x, 30 - rise, 1, 10 + rise, 0x9dbfca);
            let base = 35 - (x - 79).abs() / 10 + Self::orbit(x / 2, 2).0;
            self.post(x, base, 1, HORIZON - base, 0x719fac);
        }
        for x in (0..WIDTH).step_by(3) {
            self.pine(x, HORIZON, 3 + (x - INLET).abs() / 10 + x * 7 % 5, 0x5e9098);
        }
        self.band(HORIZON, HEIGHT - HORIZON, 0xa4d9d6);
        for y in HORIZON..HEIGHT {
            let depth = ((y - HORIZON) / 5 * 2).min(32);
            self.wash(y, 0, WIDTH, 0x295c88, depth);
        }
        // Two wooded points jut into the lake. Their shallow reflections
        // stay attached to the waterline instead of scrolling with the ripples.
        for (edge, direction, base) in [(0, 1, 44), (159, -1, 42)] {
            for (delta, height) in [
                (0, 32),
                (6, 17),
                (10, 22),
                (17, 13),
                (21, 19),
                (28, 11),
                (32, 14),
                (37, 10),
                (43, 17),
                (47, 10),
                (53, 8),
                (56, 11),
                (62, 6),
            ] {
                let x = if direction > 0 {
                    delta
                } else {
                    edge - delta * 2 / 3
                };
                let h = if direction > 0 {
                    height
                } else {
                    height * 2 / 3
                };
                self.pine(x + direction, base, h, 0x518c84);
                self.pine(x, base, h, 0x306375);
                self.post(x, base - 3, 1, 4, 0x306375);
                self.post(x, base + 1, 2, h / 3, 0x6aabb0);
            }
            for (dy, extent, color) in [
                (-4, 32, 0x306375),
                (-3, 49, 0x306375),
                (-2, 57, 0x306375),
                (-1, 65, 0x306375),
                (0, 68, 0x284f68),
                (1, 64, 0x559398),
                (2, 50, 0x559398),
                (3, 55, 0x6aabb0),
                (4, 34, 0x6aabb0),
            ] {
                let extent = if direction > 0 {
                    extent
                } else {
                    extent * 2 / 3
                };
                self.span(
                    edge.min(edge + direction * extent),
                    base + dy,
                    extent + 1,
                    color,
                );
            }
        }

        // Broken shafts of light only in the inlet. Strokes keep their
        // length and position while their brightness rises and falls.
        for (y, dx, width) in [
            (40, -7, 15),
            (41, -4, 9),
            (43, -8, 8),
            (44, 2, 5),
            (46, -6, 12),
            (48, -4, 7),
            (51, -10, 6),
            (52, -2, 10),
            (55, -6, 7),
            (59, 1, 4),
            (61, -8, 11),
            (65, -2, 7),
            (69, -11, 5),
            (70, 1, 6),
            (76, -5, 9),
            (83, 1, 4),
            (88, 6, 7),
        ] {
            let gleam = (20 - (y - HORIZON) / 3) + Self::orbit(self.1 + y / 2, 4).1;
            let drift = Self::orbit(self.1 + y % 3 - 1, 2).1;
            self.wash(y, INLET + dx + drift, width, light, gleam);
        }
        // Small groups of wavelets, with open water between them. Keep the
        // upper edge of each ripple darker than the face catching skylight.
        for (x, y, width) in [
            (13, 48, 18),
            (45, 48, 9),
            (64, 45, 6),
            (31, 54, 16),
            (6, 57, 8),
            (56, 58, 10),
            (67, 64, 7),
            (16, 69, 13),
            (42, 73, 16),
            (123, 71, 13),
            (146, 75, 18),
            (96, 79, 13),
            (68, 81, 6),
            (113, 90, 20),
            (151, 94, 14),
            (81, 109, 18),
            (37, 117, 32),
            (114, 123, 17),
            (15, 135, 16),
        ] {
            let swell = Self::orbit(self.1 + x / 4, 3).1;
            let x = x + Self::orbit(self.1 + y % 3 - 1, 2).1;
            self.wash(y, x, width, 0x194965, 4);
            self.wash(y + 1, x + 2, width - 2, 0xdaf5e9, 7 + swell);
            self.wash(y + 2, x - 3, width / 3, 0xdaf5e9, 6 - swell);
        }
    }
}
