//! The Cedar cut and its downhill switchback. All dimensions are native
//! pixels. Keep unpainted forest, sand and rock on their existing layers.

use super::{CLEAR, Pixel, Tile, facet, ink};

struct Trail {
    width: i32,
    pixels: Vec<Pixel>,
}

impl Trail {
    fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            pixels: vec![CLEAR; (width * height) as usize],
        }
    }

    fn dot(&mut self, x: i32, y: i32, color: u32) {
        if (0..self.width).contains(&x)
            && let Some(pixel) = self.pixels.get_mut((y * self.width + x) as usize)
        {
            *pixel = ink(color, 255);
        }
    }

    fn tiles(&self, west: i32, north: i32) -> Vec<Tile> {
        let stride = self.width as usize;
        let mut tiles = Vec::new();
        for y in 0..self.pixels.len() / stride / 8 {
            for x in 0..stride / 8 {
                let pixels = std::array::from_fn(|i| {
                    self.pixels[(y * 8 + i / 8) * stride + x * 8 + i % 8]
                });
                if pixels.iter().any(|p| p[3] != 0) {
                    tiles.push(Tile {
                        x: west * 2 + x as i32,
                        y: north * 2 + y as i32,
                        pixels,
                        guard: None,
                    });
                }
            }
        }
        tiles
    }

    fn ledge(&mut self, x: i32, foot: i32, radius: i32, height: i32) {
        for dx in -radius..=radius {
            let u = x + dx;
            let bevel = dx * dx / radius;
            let top = foot - height + bevel / 2 + (u / 4 + foot) % 3;
            let low = foot - bevel / 3 - (u / 5) % 2;
            for y in top..=low {
                let color = if y == low || dx.abs() == radius {
                    0x37453d
                } else if y > low - 3 {
                    0x576456
                } else if y == top {
                    0xb2c675
                } else if y - top < 3 + (u / 3) % 4 {
                    0x618153
                } else {
                    facet(u, y, false)
                };
                self.dot(u, y, color);
            }
        }
    }

    fn cedar(&mut self, x: i32, foot: i32, radius: i32) {
        let top = foot - 3 * radius;
        for y in top..foot {
            let span = ((y - top) % radius * 3 / 4 + (y - top) / 5).min(radius);
            for dx in -span..=span {
                let tip = y + dx.abs() / 2 + (dx + 2 * radius) % 3;
                let shade = if dx.abs() == span || y - top >= 3 * radius - 2 {
                    0x163e36
                } else if (y - top) % radius < 2 && dx <= 1 {
                    0x9cc978
                } else if dx > 1 || (y + dx * 3).rem_euclid(8) == 0 {
                    0x195142
                } else {
                    0x367e57
                };
                self.dot(x + dx, tip, shade);
            }
        }
    }

    // A blue blaze and a stack of flat capstones recur at both mouths.
    fn cairn(&mut self, x: i32, foot: i32) {
        for (dy, offset, radius) in [(0, 0, 8i32), (5, 1, 6), (10, -1, 4), (15, 0, 2)] {
            for dx in -radius..=radius {
                let bevel = (dx.abs() - radius + 2).max(0);
                let stone = [0x313b3e, 0x596466, 0x89928c, 0xaab1a2, 0xe3dbbb, 0x414946];
                for h in bevel..6 - bevel {
                    let shade = if dx > radius / 2 { h - 1 } else { h };
                    self.dot(x + dx + offset, foot - dy - h, stone[shade.max(0) as usize]);
                }
            }
        }
        for y in foot - 9..=foot - 6 {
            for dx in -1..=3 {
                self.dot(x + dx, y, if y == foot - 9 { 0xa6ecf5 } else { 0x1687ab });
            }
        }
    }

    // The forward edge of each tread is in shadow. Stagger the joints
    // between adjacent slabs so they follow the bends of the footpath.
    fn tread(&mut self, x: i32, y: i32, across: i32, depth: i32, rise: i32, row: i32) {
        let joint = [5, -2, 3, -6, 7][row as usize % 5] + depth / 4;
        let grain = (across * 5 + row * 3 + depth * 8).rem_euclid(17);
        let tone = match depth {
            0 if grain > 2 => 0xffedbd,
            d if d == rise - 1 => 0x63594c,
            d if d >= rise - 3 && grain <= 4 => 0x89765e,
            d if d >= rise - 3 => 0xa08a71,
            _ if grain == 0 => 0xad9b7b,
            _ if (across < joint) == (row % 2 == 0) => 0xc6b897,
            _ => 0xe1d1ad,
        };
        self.dot(x, y, if across == joint && depth > 0 { 0x877863 } else { tone });
    }

    fn falls(&mut self) {
        // A glimpse of the twin channels beyond the last bend.
        for y in 0..48 {
            for x in 37..91 {
                let color = if y < 27 {
                    facet(x, y, true)
                } else if (y + x / 5) % 6 == 0 {
                    0x80cbd6
                } else {
                    0x3387a5
                };
                self.dot(x, y, color);
            }
        }
        for start in [44, 62] {
            for u in 0..12 {
                let lip = 7 + u % 3;
                for y in 0..33 {
                    let foam = y >= 27 + u % 3 || (lip..=lip + 1).contains(&y);
                    let color = if foam {
                        0xe2fcf4
                    } else if y < lip || (u * 7 + y / 8) % 5 < 2 {
                        0x5caed6
                    } else {
                        0x9cddec
                    };
                    self.dot(start + u, y, color);
                }
                self.dot(start + u, 34 + (u * 3) % 4, 0xc7edf2);
            }
        }
    }
}

pub(super) fn cedar() -> Vec<Tile> {
    let mut trail = Trail::new(160, 160);
    trail.falls();
    for (x, y, size, height) in [
        (35, 45, 12, 30), (105, 41, 22, 52), (53, 85, 30, 45),
        (108, 91, 24, 57), (49, 120, 25, 54), (113, 127, 22, 60),
        (49, 157, 19, 45),
    ] {
        trail.ledge(x, y, size, height);
    }
    for (x, y, r) in [
        (32, 25, 12), (40, 45, 8), (109, 31, 11), (122, 57, 12),
        (23, 78, 13), (52, 73, 8), (114, 84, 10), (29, 110, 12),
        (44, 117, 8), (133, 115, 12), (37, 147, 10),
    ] {
        trail.cedar(x, y, r);
    }

    // The two walking squares run straight from the clearing to the
    // crossing. Only the distant path beyond the warp turns up the ridge.
    let landings = [
        8i32, 11, 14, 17, 21, 25, 29, 34, 39, 45, 51, 57, 64, 72, 81, 91, 101, 112,
        124, 136, 149,
    ];
    for (row, pair) in landings.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        for y in a..b {
            let center = match y {
                0..16 => 75 + (y - 8) / 2,
                16..32 => 79 + 9 * (y - 16) / 8,
                32..45 => 97 - (y - 32) / 3,
                45..64 => 80 + (64 - y) * 3 / 4,
                _ => 80,
            };
            let half = if y < 64 {
                2 + y * y / 460
            } else {
                (11 + (y - 64) / 12).min(15)
            };
            let notch = i32::from(y == a || y == b - 1);
            for dx in (-half + notch)..(half - notch) {
                let x = center + dx;
                let foot = y >= 128 && dx.abs() + (y - 128) / 5 > 14;
                if half > 4 && (dx.abs() >= half - 1 || foot) {
                    trail.dot(x, y, if y < 128 { 0x937753 } else { 0xe5c589 });
                } else {
                    trail.tread(x, y, dx, y - a, b - a, row as i32);
                }
            }
        }
    }
    trail.cedar(82, 8, 6);
    trail.cairn(54, 143);
    trail.cairn(106, 122);
    trail.tiles(8, 0)
}

pub(super) fn return_path() -> Vec<Tile> {
    let mut trail = Trail::new(128, 96);
    trail.ledge(72, 44, 22, 36);
    trail.ledge(48, 62, 24, 37);
    trail.ledge(86, 91, 17, 31);
    for (x, y, r) in [(33, 43, 11), (26, 68, 9), (56, 31, 8), (88, 84, 9)] {
        trail.cedar(x, y, r);
    }
    // Bend south below the two westward exit tiles. Keep the incoming
    // sand at (28..29,30..31) and the landing east of the bend untouched.
    for x in 61i32..123 {
        let half = (9 + (x - 61) / 8).min(14);
        for dy in -half..half {
            let d = 122 - x;
            if d > 0 || dy.abs() < 10 {
                trail.tread(x, 48 + dy, dy, d % 12, 12, d / 12);
            }
        }
    }
    for y in 38..96 {
        let center = 60 - (y - 38).min(37) / 2;
        let half = (13 - (y - 38) / 7).max(5);
        for dx in -half..=half {
            let x = center + dx;
            if x <= 60 || y >= 57 {
                trail.tread(x, y, dx, (y - 38) % 8, 8, (y - 38) / 8);
            }
        }
    }
    trail.cairn(85, 31);
    trail.tiles(22, 30)
}
