//! The opening in the pines sits between the upper nameplate and front picture.
use crystal_core::world::encounters::TimeOfDay;

use super::{HEIGHT, Ink, Scene, WIDTH};

const INLET: i32 = 88;
const HORIZON: i32 = 40;

impl Scene {
    pub(super) fn sky(&mut self, period: TimeOfDay) -> Ink {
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

    pub(super) fn lake(&mut self, light: Ink, snowy: bool, frozen: bool) {
        // Leave a pale strip of haze between distant hills and treetops.
        for x in self.columns() {
            let rise = (x - INLET).abs().min(140) / 7 + Self::orbit(x / 3, 3).1;
            self.post(x, 30 - rise, 1, 10 + rise, 0x9dbfca);
            let base = 35 - (x - 79).abs().min(140) / 10 + Self::orbit(x / 2, 2).0;
            self.post(x, base, 1, HORIZON - base, 0x719fac);
        }
        for x in self.repeats(3) {
            let h = 3 + (x - INLET).abs().min(140) / 10 + (x * 7).rem_euclid(5);
            self.pine(x,HORIZON,h,0x5e9098);
            if snowy {self.snow_on_pine(x,HORIZON,h,0x9ebecb);}
        }
        if frozen {
            self.band(HORIZON, HEIGHT - HORIZON, 0xc6e6eb);
            for y in HORIZON..HEIGHT {
                let depth = ((y - HORIZON) / 5 * 2).min(26);
                self.wash(y, 0, WIDTH, 0x82b5cc, depth);
            }
        } else {
            self.band(HORIZON, HEIGHT - HORIZON, 0xa4d9d6);
            for y in HORIZON..HEIGHT {
                let depth = ((y - HORIZON) / 5 * 2).min(32);
                self.wash(y, 0, WIDTH, 0x295c88, depth);
            }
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
                if snowy {self.snow_on_pine(x,base,h,0xcce5ed);}
                if !frozen {
                    self.post(x, base + 1, 2, h / 3, 0x6aabb0);
                }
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
                let margin = -self.columns().start;
                self.span(
                    edge.min(edge + direction * extent) - if direction > 0 { margin } else { 0 },
                    base + dy,
                    extent + 1 + margin,
                    if snowy && dy <= 0 { 0xb5d5e0 } else if frozen && dy > 0 { 0xaccfdb } else { color },
                );
            }
        }
        if frozen {
            self.frozen_lake_surface(light);
            return;
        }

        for x in self.repeats(24).filter(|x| !(0..WIDTH).contains(x)) {
            for y in [50, 72, 103, 122] {
                let row = y + (x / 8 + y).rem_euclid(13);
                let drift = self.drift(row);
                self.wash(row, x + drift, 13, 0x194965, 4);
                self.wash(row + 1, x + drift + 2, 10, 0xdaf5e9, 7 + drift);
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
    fn frozen_lake_surface(&mut self, light: Ink) {
        // Long pressure fractures split into a few short branches in
        // physical ice, instead of animated ocean ripples or all-white
        // snowfall. Muted deep-blue seams remain readable at night.
        for path in [
            &[(7, 53), (28, 58), (46, 56), (60, 63), (79, 60), (90, 65)][..],
            &[(90, 45), (85, 57), (99, 67), (98, 78), (116, 91), (129, 96)],
            &[(7, 106), (30, 99), (42, 108), (65, 104), (83, 118), (101, 113)],
            &[(117, 67), (133, 70), (150, 67), (159, 72)],
        ] {
            for line in path.windows(2) {
                self.ray(line[0], line[1], 0x729db9);
                self.ray((line[0].0, line[0].1 + 1), (line[1].0, line[1].1 + 1), 0xd9edf3);
            }
        }
        for (a,b) in [((46,56),(38,48)),((99,67),(106,59)),((42,108),(50,117)),((133,70),(139,79))] {
            self.ray(a,b,0x85b1c7);
        }
        // Thin powder collects only near the wooded banks, with a few
        // transparent-looking pale surface plates in the open inlet.
        for (x,y,r) in [(5,50,23),(21,76,15),(146,52,18),(153,88,16),(15,122,18)] {
            self.oval(x,y+1,r,3,0x9cc2d3);
            self.oval(x,y,r,2,0xdceff3);
            self.span(x-r/2,y-1,r,0xf0f8fb);
        }
        // Broad stable highlights catch the sky; no animated liquid
        // reflection/foam is painted on the solid lake.
        for (x,y,w) in [(63,51,12),(76,71,19),(49,83,12),(108,105,15),(77,130,26)] {
            self.wash(y,x,w,light,11);
            self.wash(y+1,x+3,w-4,light,7);
        }
    }

}
