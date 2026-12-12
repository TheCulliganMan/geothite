//! Minneapolis across the Mississippi on a clear summer afternoon.
use image::{Rgba, RgbaImage};

const CREAM: u32 = 0xfff9d7;
const CLOUD: u32 = 0xe3faff;
const HAZE: u32 = 0xa3e2f6;
const STEEL: u32 = 0x5684ac;
const SLATE: u32 = 0x435685;
const NAVY: u32 = 0x253762;
const SHALE: u32 = 0x664c5b;
const RUST: u32 = 0xab6553;
const SAND: u32 = 0xe79f64;
const LIME: u32 = 0xffd697;
const WHITE: u32 = 0xfffff8;

pub(super) fn draw(out: &mut RgbaImage, age: i32, modeled: bool) {
    let mut scene = River(out);
    scene.sky(age);
    scene.city();
    scene.mills();
    scene.bank(0);
    scene.water(age, modeled);
    scene.bridge(age);
}
struct River<'a>(&'a mut RgbaImage);

impl River<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let [_, r, g, b] = c.to_be_bytes();
        for row in y.max(0)..(y + h).min(144) {
            for col in x.max(0)..(x + w).min(160) {
                self.0
                    .put_pixel(col as u32, row as u32, Rgba([r, g, b, 255]));
            }
        }
    }
    fn sky(&mut self, t: i32) {
        for (y, h, c) in [
            (0, 9, 0x3785db),
            (9, 11, 0x439fea),
            (20, 13, 0x57bcf0),
            (33, 15, 0x76d9f8),
            (48, 25, HAZE),
        ] {
            self.rect(0, y, 160, h, c);
        }
        for (x, y) in [
            (-2, 24),
            (24, 31),
            (141, 16),
            (172, 31),
            (111, 40),
            (66, 45),
        ] {
            let x = x - t / 32;
            for (dx, h, r) in [
                (-26, 2, 8),
                (-17, 5, 7),
                (-9, 9, 7),
                (0, 14, 9),
                (9, 8, 6),
                (17, 3, 6),
            ] {
                for j in 0..h {
                    let w = r - (4i32 - j).max(0).pow(2) / 4;
                    self.rect(
                        x + dx - w,
                        y - h + j,
                        2 * w + 1,
                        1,
                        if j < 3 { WHITE } else { CLOUD },
                    );
                }
            }
            for (dx, dy, w, c) in [
                (-30, -1, 60, CLOUD),
                (-14, -3, 16, HAZE),
                (-20, -2, 40, HAZE),
                (-23, 0, 37, HAZE),
                (-4, 1, 32, CLOUD),
                (28, 1, 5, WHITE),
                (-34, 2, 12, WHITE),
                (5, 4, 13, CLOUD),
            ] {
                self.rect(x + dx, y + dy, w, 1, c);
            }
        }
        for (x, y, w) in [
            (38, 13, 16),
            (51, 12, 8),
            (30, 13, 5),
            (98, 6, 14),
            (108, 5, 12),
            (122, 5, 4),
        ] {
            self.rect(x - t / 24, y, w, 1, HAZE);
        }
        // Three gulls ride the updraft above the mill.
        for (i, dx, dy) in [(0, 0, 0), (1, 10, -5), (2, 18, 1)] {
            let x = 109 + dx - t / 6;
            let y = 13 + dy + (t / 25 + i) % 3;
            let lift = [-2, -1, 0, 1, 0, -1][((t / 7 + i * 2) % 6) as usize];
            for d in -3i32..=3 {
                self.rect(x + d, y + d.abs() * lift / 3, 1, 1, WHITE);
            }
        }
    }
    fn city(&mut self) {
        // Haze separates the second row of buildings from the glass towers.
        for i in 0..23 {
            let x = 7 * i;
            let top = 38 + (i * 37 + i * i * 3) % 19;
            self.rect(x, top, 7, 66 - top, 0x8ec2da);
            self.rect(x + 4, top, 3, 66 - top, 0x77a2c6);
            self.rect(x + 1, top - 2, 3, 2, 0x8ec2da);
        }
        // Wells Fargo's gilded Art Deco setbacks.
        for (x, y, w) in [
            (37, 38, 19),
            (39, 31, 15),
            (41, 26, 11),
            (43, 22, 7),
            (45, 19, 3),
        ] {
            self.rect(x, y, w, 62 - y, 0xcc875e);
            self.rect(x, y, w - 4, 62 - y, LIME);
            self.rect(x, y, w, 1, CREAM);
        }
        for i in 0..7 {
            let x = 40 + 2 * i;
            let y = 25 + (3i32 - i).abs() * 4;
            self.rect(x, y, 1, 63 - y, if i < 5 { 0xa17673 } else { 0x815371 });
            for j in (y..63).step_by(5) {
                self.rect(x, j, 1, 1, SAND);
            }
        }
        // IDS Center. Cool mirrored fins, twin masts and changing facets.
        for x in [69, 76] {
            self.rect(x, 5, 1, 12, SLATE);
            self.rect(x, 4, 1, 2, WHITE);
            self.rect(x - 1, 10, 3, 1, STEEL);
        }
        self.rect(66, 13, 13, 6, SLATE);
        self.rect(64, 16, 17, 48, NAVY);
        self.rect(65, 17, 10, 47, STEEL);
        self.rect(78, 17, 2, 47, SLATE);
        for i in 0..10 {
            let x = 65 + i;
            self.rect(x, 17, 1, 16 - i, 0x68b9df);
            self.rect(x, 35 - i, 1, 3, 0x74d1eb);
            self.rect(x, 45 - i, 1, 15, SLATE);
        }
        for x in [64, 67, 74, 77, 80] {
            self.rect(x, 16, 1, 44, if x <= 74 { SLATE } else { NAVY });
        }
        self.rect(64, 16, 11, 1, CLOUD);
        for y in (20..57).step_by(4) {
            self.rect(65, y, 10, 1, STEEL);
        }
        self.rect(68, 18, 1, 25, 0x8cdcee);
        // Capella Tower's bronze shoulders, curved glass and floating halo.
        for (x, y, w, c) in [
            (85, 36, 24, SLATE),
            (88, 30, 18, 0xc78469),
            (91, 23, 12, 0x73c0df),
            (99, 23, 4, STEEL),
        ] {
            self.rect(x, y, w, 63 - y, c);
        }
        for y in (26..59).step_by(3) {
            self.rect(91, y, 12, 1, SLATE);
            if y >= 32 {
                self.rect(88, y, 2, 1, SHALE);
                self.rect(104, y, 2, 1, SHALE);
            }
        }
        self.rect(92, 22, 1, 30, HAZE);
        for x in [90, 96, 102] {
            self.rect(x, 18, 1, 6, SLATE);
        }
        for (y, dx, w, c) in [
            (18, 3, 10, SLATE),
            (19, 0, 16, WHITE),
            (20, 0, 16, STEEL),
            (21, 2, 12, NAVY),
            (22, 3, 10, CREAM),
        ] {
            self.rect(88 + dx, y, w, 1, c);
        }
        for (x, y, w, c) in [
            (0, 45, 14, STEEL),
            (17, 35, 13, 0x799ac0),
            (29, 47, 14, SLATE),
            (52, 42, 11, 0xb27a76),
            (59, 51, 18, STEEL),
            (79, 44, 10, STEEL),
            (91, 55, 23, SLATE),
            (110, 40, 11, STEEL),
            (147, 45, 13, STEEL),
        ] {
            self.rect(x, y, w, 65 - y, c);
            self.rect(x + w - 4, y, 4, 65 - y, SLATE);
            self.rect(x, y, w - 3, 1, HAZE);
            for j in (y + 3..61).step_by(3) {
                for i in (1..w - 4).step_by(3) {
                    self.rect(
                        x + i,
                        j,
                        2,
                        1,
                        if (i + j) % 7 < 2 { LIME } else { 0x83bfda },
                    );
                }
            }
        }
    }
    fn mills(&mut self) {
        // Red rooftop letters over the riverfront grain elevators.
        for x in (119..152).step_by(6) {
            self.rect(x, 33, 1, 18, SHALE);
        }
        self.rect(116, 34, 40, 1, SLATE);
        self.rect(116, 40, 40, 1, SLATE);
        self.rect(116, 27, 40, 13, CREAM);
        for (row, word) in [(0, "GOLD MEDAL"), (1, "FLOUR")] {
            let mut x = 117 + row * 9;
            for letter in word.chars() {
                let bits = match letter {
                    'G' => [7, 4, 5, 5, 7],
                    'O' => [7, 5, 5, 5, 7],
                    'L' => [4, 4, 4, 4, 7],
                    'D' => [6, 5, 5, 5, 6],
                    'M' => [17, 27, 21, 17, 17],
                    'E' => [7, 4, 6, 4, 7],
                    'A' => [2, 5, 7, 5, 5],
                    'F' => [7, 4, 6, 4, 4],
                    'U' => [5, 5, 5, 5, 7],
                    'R' => [14, 9, 14, 10, 9],
                    _ => {
                        x += 1;
                        continue;
                    }
                };
                let width = match letter {
                    'M' => 5,
                    'R' => 4,
                    _ => 3,
                };
                for (j, mask) in bits.iter().enumerate() {
                    for i in 0..width {
                        if mask & (1 << (width - 1 - i)) != 0 {
                            self.rect(x + i, 28 + row * 6 + j as i32, 1, 1, 0xbc3847);
                        }
                    }
                }
                x += width + 1;
            }
        }
        self.rect(120, 43, 32, 18, RUST);
        for x in (118..156).step_by(6) {
            self.rect(x, 46, 6, 22, 0xb88277);
            self.rect(x, 46, 4, 22, 0xf1c890);
            self.rect(x, 46, 2, 22, CREAM);
            self.rect(x, 46, 6, 1, WHITE);
        }
        for x in [5, 17, 109, 115] {
            self.rect(x, 53, 8, 15, RUST);
            self.rect(x, 53, 7, 1, LIME);
            for y in [55, 59, 63] {
                self.rect(x + 1, y, 4, 2, SLATE);
            }
        }
    }
    fn bank(&mut self, offset: i32) {
        self.rect(0, 66, 160, 5, 0x19536a);
        for i in 0..35 {
            let x = i * 6 - 6 - offset;
            let y = 55 + (i * 23 + i * i * 3) % 8;
            let r = 4 + i % 4;
            for j in 0..(69 - y) {
                let w = r - (3 - j).max(0);
                let c = match j {
                    0..=1 => {
                        if i % 3 == 0 {
                            0xbed95a
                        } else {
                            0x7dc465
                        }
                    }
                    2..=4 => 0x34996b,
                    _ => 0x16776a,
                };
                self.rect(x - w, y + j, w * 2, 1, c);
                if j > 1 {
                    self.rect(x + w - 3, y + j, 3, 1, 0x16776a);
                }
                if j > 5 {
                    self.rect(x - w / 2, y + j, w + 2, 1, 0x19536a);
                }
            }
            self.rect(x, 65, 2, 5, 0x19536a);
            self.rect(x - 1, 68, 6, 1, 0x16776a);
        }
        self.rect(0, 70, 160, 1, 0x629d96);
    }
    fn water(&mut self, t: i32, modeled: bool) {
        self.rect(0, 71, 160, 73, 0x2996cb);
        for y in 71..144 {
            let depth = y - 71;
            let drift = (t / 5 + y * 13) % 11;
            let wave = if drift < 6 { drift - 2 } else { 8 - drift };
            for x in 0..160 {
                let sx = (x + wave * (1 + depth / 14)).clamp(0, 159);
                let source = self.0.get_pixel(sx as u32, (69 - depth / 2) as u32).0;
                let c = if depth < 8 {
                    0x196c98
                } else if depth < 23 {
                    0x298dc2
                } else {
                    0x47afdb
                };
                let [_, r, g, b] = u32::to_be_bytes(c);
                let mut color = [r, g, b, 255];
                let weight = if modeled { 3 } else { 2 };
                for k in 0..3 {
                    color[k] = ((u16::from(color[k]) * (8 - weight)
                        + u16::from(source[k]) * weight)
                        / 8) as u8;
                }
                self.0.put_pixel(x as u32, y as u32, Rgba(color));
            }
            for j in 0..3 {
                let u = (y * 97 + j * 61 + y * y * 13 + t / 3 - t / 6 * j) % 181 - 16;
                let w = 3 + (y * 5 + j * 11) % 11;
                self.rect(u, y, w, 1, if j == 0 { 0x197eb1 } else { 0x6ccbe7 });
                if (y + j) % 7 == 0 {
                    self.rect(u + 2, y, w / 3, 1, CLOUD);
                }
            }
        }
        for j in 0..17 {
            let x = (j * 19 + j * j * 29) % 160;
            let y = 75 + (j * 13) % 29;
            let a = (t + 31 * j) % 87;
            if a < 20 {
                let r = a.min(20 - a) / 4;
                self.rect(x - r - 1, y, 3 + 2 * r, 1, WHITE);
                self.rect(x, y - r, 1, 2 * r + 1, WHITE);
            }
        }
    }
    fn bridge(&mut self, t: i32) {
        // Cast iron railing on the far side of the path.
        for y in [105, 112] {
            self.rect(0, y, 160, 1, SLATE);
        }
        self.rect(0, 104, 160, 1, 0x93bbca);
        for x in 0..160 {
            let u = x + t;
            if u % 5 == 0 {
                self.rect(x, 106, 1, 6, STEEL);
            }
            if u % 20 == 0 {
                self.rect(x - 1, 103, 3, 11, NAVY);
                self.rect(x - 1, 103, 1, 10, STEEL);
                self.rect(x - 1, 102, 3, 1, LIME);
            }
        }
        // Granite paving catches direct sun at the lip.
        for (y, h, c) in [
            (113, 2, 0xb47d70),
            (115, 7, LIME),
            (122, 1, CREAM),
            (123, 2, RUST),
        ] {
            self.rect(0, y, 160, h, c);
        }
        for x in 0..160 {
            let u = x + t;
            if u % 19 == 0 {
                self.rect(x, 115, 2, 1, SAND);
            }
            if u % 27 == 3 {
                self.rect(x, 119, 4, 1, SAND);
            }
            if u % 31 == 4 {
                self.rect(x, 117, 6, 1, CREAM);
            }
            if u % 9 == 3 {
                self.rect(x, 121, 2, 1, SAND);
            }
            if u % 12 == 0 {
                self.rect(x, 122, 1, 2, RUST);
            }
            // Each circular arch has a dark inner soffit and radial limestone blocks.
            let dx = (u + 8) % 52 - 26;
            for y in 125..144 {
                let dy = 148 - y;
                let d2 = dx * dx + dy * dy;
                let c = match d2 {
                    0..=264 => continue,
                    265..=323 => NAVY,
                    324..=360 => SHALE,
                    361..=399 => RUST,
                    400..=528 => {
                        let short = dx.abs().min(dy);
                        let long = dx.abs().max(dy);
                        if [1, 3, 6].iter().any(|k| (short * 8 - long * k).abs() < 4) {
                            RUST
                        } else if short * 8 < long || short * 8 > long * 6 {
                            LIME
                        } else {
                            SAND
                        }
                    }
                    529..=575 => RUST,
                    _ => {
                        if (y - 125) % 4 == 0 || (u + 5 * (y / 4)) % 10 == 0 {
                            RUST
                        } else {
                            SAND
                        }
                    }
                };
                self.rect(x, y, 1, 1, c);
            }
        }
    }
}
