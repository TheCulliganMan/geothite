//! A spring in the winter headwaters. Draw only the shore, trees, and
//! discoveries. Leave the open water, path and moving actors to the map.
mod trail;

use std::collections::BTreeMap;

use super::Tile;

const BARK: u32 = 0x203653;
const SHADE: u32 = 0x567790;
const ICE: u32 = 0xa4d6db;
const SNOW: u32 = 0xeaffff;
const MINT: u32 = 0x80ffde;

#[derive(Default)]
struct Art(BTreeMap<(i32, i32), Tile>);

impl Art {
    fn pixel(&mut self, x: i32, y: i32) -> &mut [u8; 4] {
        let (x8, y8) = (x / 8, y / 8);
        let tile = self.0.entry((y8, x8)).or_insert_with(|| Tile {
            x: x8,
            y: y8,
            pixels: [[0; 4]; 64],
            guard: None,
        });
        &mut tile.pixels[((y % 8) * 8 + x % 8) as usize]
    }

    fn dot(&mut self, x: i32, y: i32, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        *self.pixel(x, y) = [r, g, b, 255];
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for v in y..y + h {
            for u in x..x + w {
                self.dot(u, v, color);
            }
        }
    }

    fn line(&mut self, x: i32, y: i32, u: i32, v: i32, color: u32) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.dot(x + (u - x) * i / n, y + (v - y) * i / n, color);
        }
    }

    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, color: u32) {
        for v in -ry..=ry {
            for u in -rx..=rx {
                if (u * ry).pow(2) + (v * rx).pow(2) <= (rx * ry).pow(2) {
                    self.dot(x + u, y + v, color);
                }
            }
        }
    }

    // The ice shelf hugs the actual Surf boundary. Broken turquoise ribbons
    // highlight the shallow parts without freezing the animated lake.
    fn spring(&mut self, blocks: &[u16]) {
        let wet = |x: i32, y: i32| blocks.get((y / 32 * 16 + x / 32) as usize) == Some(&0x35);
        for y in 128..288 {
            for x in 128..384 {
                if !wet(x, y) {
                    continue;
                }
                // Round a corner only where both adjacent blocks are dry.
                // The native shoreline stays within half a step of the ice.
                let (u, v) = (x % 32, y % 32);
                let edge = |n: i32, before, after| match (before, after) {
                    (false, false) => n.min(31 - n),
                    (true, false) => 31 - n,
                    (false, true) => n,
                    (true, true) => 32,
                };
                let dx = edge(u, wet(x - 32, y), wet(x + 32, y));
                let dy = edge(v, wet(x, y - 32), wet(x, y + 32));
                let corner = dx + dy - 10;
                let ripple = (x / 4 + y * 3 + x / 13 + x * y / 153) % 7;
                let drift = (x / 6 + y / 9 + x / 17 + y / 15) % 4;
                let d = dx.min(dy).min(corner) - drift;
                let color = match d {
                    ..=-2 => 0xe9f5ff,
                    -1 => ICE,
                    0 => 0x315566,
                    1 => SNOW,
                    2..=3 if ripple > 1 => 0xbaf5ee,
                    2..=5 => 0x5ec5c9,
                    6..=10 if ripple < 2 => 0x319caa,
                    _ => continue,
                };
                self.dot(x, y, color);
            }
        }
        // Broken reflections from the white trunks on the far bank.
        for (x, length) in [(210, 22), (236, 47), (246, 27), (275, 36), (301, 18)] {
            for j in 0..length {
                let wave = (j / 3 + j / 8 + x) % 5 - 2;
                if (j + wave) % 4 != 0 {
                    let left = x + wave * 2;
                    self.rect(left, 135 + j, 6, 1, 0x27547d);
                    self.rect(
                        left + 1,
                        135 + j,
                        3,
                        1,
                        if j % 6 < 2 { 0xabedef } else { 0x61b1c7 },
                    );
                }
            }
        }
        for (x, y) in [
            (179, 181),
            (201, 155),
            (280, 165),
            (315, 182),
            (337, 201),
            (166, 238),
            (356, 252),
        ] {
            for (u, v, w) in [
                (-8, -3, 6),
                (4, -3, 4),
                (-12, -1, 2),
                (9, 0, 3),
                (-6, 2, 10),
                (-2, 4, 3),
            ] {
                self.rect(x + u, y + v, w, 1, 0x8ed9e3);
            }
            self.dot(x, y - 1, SNOW);
        }
    }

    // Layered, scalloped clumps of frost. Small offsets keep adjacent crowns
    // asymmetric even when two birches grow from the same bank.
    fn crown(&mut self, x: i32, y: i32, scale: i32) {
        for (dx, dy, r) in [(-9, 1, 7), (8, 2, 8), (-3, 4, 9), (3, -2, 8), (-5, -3, 6)] {
            let u = x + dx * scale / 8;
            let v = y + dy * scale / 8 + (x + dx * dy + y) % 4;
            let w = r * scale / 8;
            self.oval(u, v, w + 1, w * 2 / 3 + 1, BARK);
            self.oval(u, v - 1, w, w * 2 / 3, 0x375b76);
            self.oval(u - 1, v - 2, w - 1, w / 2, 0x548ca5);
            self.oval(u - 2, v - 4, w - 2, w / 3, ICE);
            self.rect(u - w + 2, v - 5, w, 2, SNOW);
            self.rect(u - 2, v - 6, w / 2, 1, SNOW);
            self.rect(u - w + 3, v - 3, 2, 2, ICE);
            self.dot(u - w + 2, v - 3, SNOW);
            for i in 0..3 {
                let col = u - w + 3 + (x + y + i * 7).rem_euclid(w * 2 - 5);
                self.rect(col, v + 3, 1, (col + y) % 4 + 1, 0x385f78);
                self.dot(col + 1, v + 3, SHADE);
            }
            self.rect(u + 2, v - 2, 2, 2, 0x90c3d5);
            self.rect(u - 3, v, 3, 1, 0x91bdcb);
            self.rect(u, v + 3, 3, 1, SHADE);
            for i in [-3, 2, 4] {
                self.dot(u + i, v + 3 + (u + i).rem_euclid(3), BARK);
            }
        }
    }

    fn birch(&mut self, x: i32, y: i32, lean: i32, h: i32) {
        let at = |j: i32| {
            x + lean * (j / 4).min(3) - lean * ((j - 18).max(0) / 5).min(4)
                + lean * ((j - h / 2).max(0) / 3)
        };
        let tip = at(h);
        for (offset, height) in [(-15, h - 10), (16, h - 18), (8, h - 4)] {
            let side = offset * lean;
            let start = height - 18;
            for (v, ink) in [(2, BARK), (1, SHADE), (0, SNOW), (-1, BARK)] {
                self.line(at(start), y - start + v, tip + side, y - height + v, ink);
            }
        }
        for j in 0..h {
            let u = at(j);
            let w = if j < 6 {
                7 - j / 2
            } else if j < h - 18 {
                4
            } else {
                3
            };
            self.rect(u - w, y - j, w * 2 + 1, 1, BARK);
            self.rect(u - w + 1, y - j, w * 2 - 2, 1, SHADE);
            self.rect(u - w + 1, y - j, w * 2 - 3, 1, ICE);
            self.rect(u - w + 1, y - j, w, 1, SNOW);
            match (j + x) % 13 {
                2 | 3 => self.rect(u - w, y - j, 3, 1, BARK),
                7 => self.rect(u, y - j, w, 1, BARK),
                11 => self.rect(u - 2, y - j, 2, 1, SHADE),
                _ => {}
            }
        }
        for (dx, dy, len) in [(-18, 14, 14), (-13, 10, 22), (12, 14, 18), (19, 16, 10)] {
            let u = tip + lean * dx;
            let v = y - h + dy;
            for i in 0..len {
                let k = (i / 3) % 2;
                self.rect(u + k, v + i, 2, 1, 0x264158);
                self.dot(u + k, v + i, if i % 4 == 0 { 0x82dad2 } else { 0x3c9996 });
            }
            self.oval(u + 1, v + len, 1, 2, MINT);
        }
        self.crown(tip - lean * 14, y - h + 9, 7 + x % 3);
        self.crown(tip + lean * 13, y - h + 14, 7 + y % 4);
        self.crown(tip + lean * 3, y - h, 9 + h % 4);
        for i in [-1, 1] {
            self.line(x + i * 2, y - 3, x + i * 12, y + 2, BARK);
            self.line(x + i * 3, y - 4, x + i * 9, y, SNOW);
        }
        self.oval(x + 1, y + 2, 7, 2, 0x396770);
        for dx in [-7, -3, 5, 8] {
            self.line(x + dx, y + 2, x + dx + dx.signum() * 2, y - 3, 0x1f5960);
            self.dot(x + dx + dx.signum() * 2, y - 3, MINT);
        }
    }

    fn tracks(&mut self, x: i32, y: i32, side: i32) {
        self.oval(x, y, 3, 4, 0xb7d5e7);
        self.oval(x, y - 1, 2, 3, 0x81abc6);
        self.rect(x - 1, y + 3, 3, 1, SNOW);
        for i in -2_i32..=2 {
            self.dot(x + i * 2 + side, y - 6 + i.abs(), 0x70a2bd);
        }
    }

    // Dither the edges of the lights. Retain the snow, bark and ripples
    // behind the halo in both the Guide and the player camera.
    fn wisp(&mut self, x: i32, y: i32) {
        for v in -9_i32..=9 {
            for u in -9_i32..=9 {
                let r = v * v + u * u;
                let opacity = match r {
                    0..=3 => 255,
                    4..=9 => 180,
                    10..=20 => 115,
                    21..=48 => 65,
                    49..=81 if (u + v) % 2 == 0 => 30,
                    _ => continue,
                };
                let ink = self.pixel(x + u, y + v);
                if r < 4 {
                    *ink = [235, 255, 255, 255];
                } else if ink[3] == 0 {
                    *ink = [54, 255, 223, opacity];
                }
            }
        }
    }

    fn bells(&mut self, x: i32, y: i32) {
        for (dx, dy) in [(-4, 3), (3, 1), (0, -2)] {
            self.oval(x + dx, y + dy, 4, 2, 0x406375);
            self.line(x + dx, y + dy, x + dx + 2, y + dy - 6, 0x214854);
            self.oval(x + dx + 2, y + dy - 5, 2, 3, 0x27888b);
            self.rect(x + dx + 1, y + dy - 6, 3, 2, MINT);
            self.dot(x + dx + 2, y + dy - 7, SNOW);
            self.rect(x + dx - 2, y + dy - 1, 2, 1, 0x83d3b6);
        }
    }
}

pub(super) fn trailhead() -> Vec<Tile> {
    let mut art = Art::default();
    trail::gate(&mut art);
    art.0.into_values().collect()
}

pub(super) fn grove(blocks: &[u16], night: bool) -> Vec<Tile> {
    let mut art = Art::default();
    art.spring(blocks);
    // Trunks stand on the closed treeline. Across the pool a pair leans
    // together above the reflection, framing the open northern point.
    for (x, y, lean, h) in [
        (178, 93, 1, 52),
        (337, 95, -1, 59),
        (216, 111, -1, 68),
        (301, 112, 1, 63),
        (237, 125, 1, 76),
        (274, 125, -1, 72),
        (131, 153, 1, 51),
        (366, 158, -1, 61),
        (84, 210, 1, 69),
        (210, 217, 1, 60),
        (332, 215, -1, 54),
        (430, 214, -1, 62),
        (79, 257, -1, 54),
        (454, 275, 1, 72),
        (143, 314, 1, 62),
        (387, 318, -1, 56),
        (187, 356, -1, 52),
        (357, 376, -1, 68),
        (213, 411, 1, 66),
        (336, 402, -1, 49),
        (236, 457, -1, 60),
        (307, 453, 1, 50),
    ] {
        art.birch(x, y, lean, h);
    }
    for (x, y) in [
        (223, 208),
        (240, 197),
        (293, 199),
        (315, 221),
        (201, 237),
        (166, 273),
        (304, 276),
        (347, 292),
        (220, 317),
        (318, 348),
        (231, 380),
        (309, 394),
        (249, 432),
        (293, 440),
    ] {
        art.bells(x, y);
    }
    // Follow the prints from the gate toward the large intact cast. The
    // last few steps turn toward the water and stop short of the actor.
    for (x, y, side) in [
        (272, 426, -1),
        (282, 411, 1),
        (265, 398, -1),
        (271, 382, 1),
        (257, 371, -1),
        (263, 356, 1),
        (238, 304, -1),
        (246, 288, 1),
        (239, 266, -1),
        (254, 248, 1),
        (251, 226, -1),
    ] {
        art.tracks(x, y, side);
    }
    trail::clues(&mut art);
    if night {
        for (x, y) in [
            (210, 126),
            (271, 111),
            (312, 133),
            (170, 179),
            (239, 189),
            (304, 178),
            (196, 236),
            (321, 260),
            (159, 241),
            (342, 293),
            (221, 310),
            (258, 342),
            (317, 365),
            (239, 402),
            (293, 434),
        ] {
            art.wisp(x, y);
        }
    }
    // Look back toward the blue gate from inside the grove. Leave the
    // entire width of the two return tiles clear.
    for x in [249, 289] {
        art.rect(x, 460, 6, 19, BARK);
        art.rect(x + 1, 461, 4, 16, 0x9b5a39);
        art.rect(x + 1, 461, 1, 16, 0xf9c177);
        art.rect(x, 462, 6, 6, 0x21508b);
        art.rect(x, 462, 6, 3, 0x318ed3);
        art.rect(x - 1, 459, 8, 3, SNOW);
    }
    for i in 0..4 {
        art.rect(268 + i, 471 + i, 8 - 2 * i, 1, 0x31679b);
    }
    art.0.into_values().collect()
}
