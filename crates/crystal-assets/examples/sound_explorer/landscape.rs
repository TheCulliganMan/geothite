//! A fixed pixel-art lakeshore, shared by every entry. Keep the clearing
//! centered so the same composition also works on small portrait displays.
use anyhow::Result;

use super::png;

const WIDTH: i32 = 256;
const HEIGHT: i32 = 134;

struct Scene {
    pixels: Vec<u8>,
    seed: u32,
}

pub(super) fn image() -> Result<String> {
    let mut scene = Scene {
        pixels: vec![0; (WIDTH * HEIGHT * 4) as usize],
        seed: 6707,
    };
    scene.dusk();
    scene.lakeshore();
    scene.clearing();
    png::data_url(WIDTH as u32, HEIGHT as u32, &scene.pixels)
}

impl Scene {
    fn random(&mut self, limit: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 10) as i32 % limit
    }

    fn line(&mut self, x: i32, y: i32, length: i32, color: u32) {
        if !(0..HEIGHT).contains(&y) {
            return;
        }
        let [_, r, g, b] = color.to_be_bytes();
        for column in x.max(0)..(x + length).min(WIDTH) {
            let index = ((y * WIDTH + column) * 4) as usize;
            self.pixels[index..index + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }

    fn dusk(&mut self) {
        let bands = [
            (0, 0x232559),
            (12, 0x343575),
            (21, 0x52458a),
            (28, 0x6b539b),
            (34, 0x945da5),
            (40, 0xb36aa4),
            (44, 0xd97c9a),
            (49, 0xfa968e),
            (54, 0xffb585),
            (60, 0xffd48e),
            (71, 0xffe6a1),
        ];
        for (i, &(top, color)) in bands.iter().enumerate() {
            let end = bands.get(i + 1).map_or(83, |b| b.0);
            for y in top..end {
                self.line(0, y, WIDTH, color);
            }
            for _ in 0..27 {
                let x = self.random(WIDTH);
                let width = self.random(26);
                let y = top - self.random(3);
                self.line(x, y, width, color);
            }
        }
        for _ in 0..87 {
            let x = self.random(WIDTH);
            let y = self.random(39);
            let c = [0x897ac2, 0xc0ade5, 0xffded4][self.random(3) as usize];
            self.line(x, y, 1, c);
        }
        for (x, y) in [
            (32, 15),
            (74, 28),
            (101, 10),
            (150, 24),
            (196, 11),
            (228, 31),
        ] {
            self.line(x - 1, y, 3, 0xffcfbf);
            for j in -2..=2 {
                self.line(x, y + j, 1, 0xffe5b7);
            }
            self.line(x, y, 1, 0xfffbe2);
        }
        for y in -13..=13 {
            let half = ((13 * 13 + 3 - y * y) as f32).sqrt() as i32;
            self.line(188 - half, 61 + y, half * 2 + 1, 0xfff5b3);
        }
        for (x, y, w, c) in [
            (44, 36, 29, 0xaa6ba5),
            (82, 40, 19, 0xec8a9c),
            (223, 37, 33, 0xc279a8),
            (164, 47, 20, 0xffae8f),
            (235, 50, 40, 0xffc28c),
            (36, 49, 37, 0xffac8b),
            (66, 57, 31, 0xffcf90),
            (205, 59, 17, 0xffd68c),
        ] {
            for _ in 0..12 {
                let center = x + self.random(2 * w) - w;
                let width = self.random(w / 2) + 2;
                let row = y - self.random(3);
                self.line(center - width / 2, row, width, c);
            }
            self.line(x - w, y, w * 2, c);
        }
    }

    fn pine(&mut self, x: i32, base: i32, height: i32, shade: u32, light: u32) {
        for d in 0..height {
            let y = base - height + d;
            let tier = d * 6 % height;
            let spread = (d * 5 + tier * 3) / 36;
            let left = spread + self.random(1 + spread / 3);
            let right = spread + self.random(1 + spread / 3);
            self.line(x - left, y, left + right + 1, shade);
            if self.random(4) != 0 {
                let edge = if x < 128 { x + right } else { x - left };
                self.line(edge, y, 1, light);
            }
        }
    }

    fn lakeshore(&mut self) {
        for (baseline, color, scale, phase) in [
            (62, 0xc67994, 11, 0.0),
            (67, 0x85578b, 8, 4.0),
            (73, 0x52437e, 7, 8.0),
        ] {
            for x in 0..WIDTH {
                let k = x as f32 / 20.0 + phase;
                let hill = (k.sin() * 0.63 + (k * 2.6).sin() * 0.24 + (k * 5.2).sin() * 0.13)
                    * scale as f32;
                let top = baseline + hill.round() as i32 + self.random(2);
                for y in top..82 {
                    self.line(x, y, 1, color);
                }
            }
        }
        for x in 0..WIDTH {
            let bank = ((x - 153).abs() / 14) + self.random(3);
            self.pine(x, 81, bank + 2, 0x393669, 0x50417a);
            if !(84..=198).contains(&x) {
                let height = 3 + self.random(6) + (x - 144).abs() / 9;
                self.pine(x, 83, height, 0x252953, 0x342f60);
            }
        }
        for y in 81..120 {
            let water = match y {
                81..=84 => 0xe48d9e,
                85..=87 => 0xb07ba3,
                88..=92 => 0x8665a0,
                93..=96 => 0x695994,
                97..=101 => 0x504d8b,
                _ => 0x383f78,
            };
            self.line(0, y, WIDTH, water);
            for _ in 0..16 {
                let x = self.random(WIDTH);
                let width = self.random(12) + 2;
                let reflection = if (x - 188).abs() < 40 {
                    0xf9a897
                } else {
                    0x65568c
                };
                self.line(x, y, width, reflection);
            }
            for _ in 0..3 {
                let x = 188 + self.random(28) - 14;
                let width = self.random(14) + 2;
                self.line(
                    x - width / 2,
                    y,
                    width,
                    if y < 95 { 0xffda99 } else { 0xfd9b93 },
                );
            }
        }
        for (x, h) in [
            (6, 89),
            (24, 68),
            (42, 43),
            (54, 30),
            (65, 22),
            (210, 19),
            (224, 34),
            (238, 58),
            (253, 78),
        ] {
            self.pine(x, 101, h, 0x1d2449, 0x363066);
        }
        for (x, h) in [
            (0, 105),
            (16, 63),
            (32, 40),
            (46, 27),
            (222, 26),
            (237, 46),
            (251, 80),
        ] {
            self.pine(x, 111, h, 0x101b35, 0x252b54);
        }
    }

    fn clearing(&mut self) {
        for x in 0..WIDTH {
            let edge = (x - 128).abs();
            let top = 106 - (edge - 65).max(0) / 4 + self.random(3);
            for y in top..HEIGHT {
                let color = match y - top {
                    0..=1 => 0x709983,
                    2..=3 => 0x3c7874,
                    4..=9 => 0x225660,
                    10..=15 => 0x193d50,
                    _ => 0x12283e,
                };
                self.line(x, y, 1, color);
            }
            if self.random(3) == 0 {
                let stalk = self.random(5) + 1;
                for y in 0..stalk {
                    self.line(x + y / 3, top - y, 1, 0x52917f);
                }
            }
        }
        for _ in 0..460 {
            let x = self.random(WIDTH);
            let y = 108 + self.random(26);
            let color = [0x36706b, 0x225361, 0x0d203a, 0x173849][self.random(4) as usize];
            let length = self.random(7) + 1;
            self.line(x, y, length, color);
        }
        for _ in 0..95 {
            let x = self.random(WIDTH);
            if (70..186).contains(&x) {
                continue;
            }
            let base = 110 + self.random(27);
            let height = 3 + self.random(9);
            let stem = [0x346869, 0x1f4c51, 0x102b41][self.random(3) as usize];
            for j in 0..height {
                self.line(x, base - j, 1, stem);
                if j % 3 == 0 {
                    self.line(x - 1, base - j, 3, stem);
                }
            }
            if self.random(3) == 1 {
                let petal = [0xffc079, 0xf38aa0, 0xb8a5ee][self.random(3) as usize];
                self.line(x - 1, base - height, 3, petal);
                self.line(x, base - height - 1, 1, 0xffdf95);
            }
        }
        for (x, y) in [
            (39, 75),
            (30, 92),
            (80, 97),
            (218, 84),
            (56, 94),
            (235, 68),
            (173, 104),
        ] {
            self.line(x, y, 1, 0xffef98);
        }
    }
}
