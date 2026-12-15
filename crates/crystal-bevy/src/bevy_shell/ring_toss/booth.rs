//! The midway at sundown, behind the moving ring and its shadow.

type Color = u32;
const NIGHT: Color = 0x272040;
const PLUM: Color = 0x4c3054;
const CREAM: Color = 0xfff2bb;
const HONEY: Color = 0xffb948;
const ROSE: Color = 0xf4505c;
const MINT: Color = 0x6ae1cf;

struct Booth<'a>(&'a mut [u8]);

pub(super) fn paint(rgba: &mut [u8]) {
    let mut booth = Booth(rgba);
    booth.sky();
    booth.wheel();
    booth.tent(19, 36, ROSE, 0xbc3654);
    booth.tent(155, 40, MINT, 0x238398);
    booth.bunting();
    booth.board();
}

impl Booth<'_> {
    fn dot(&mut self, x: i32, y: i32, color: Color) {
        if (0..160).contains(&x) && (0..144).contains(&y) {
            let offset = (y * 160 + x) as usize * 4;
            let [_, r, g, b] = color.to_be_bytes();
            self.0[offset..offset + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for row in y..y + h {
            for col in x..x + w {
                self.dot(col, row, color);
            }
        }
    }

    fn line(&mut self, (x, y): (i32, i32), (u, v): (i32, i32), color: Color) {
        let length = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=length {
            let at = |a, b| (a * (length - i) + b * i + length / 2) / length;
            self.dot(at(x, u), at(y, v), color);
        }
    }

    fn sky(&mut self) {
        let mut top = 0;
        for (bottom, color) in [
            (18, 0x544997),
            (21, 0x6d58ad),
            (24, 0x885fb0),
            (27, 0xa969ae),
            (30, 0xce749f),
            (33, 0xec8493),
            (37, 0xff9782),
            (41, 0xffb477),
            (45, 0xffcc80),
            (55, 0xffdf90),
        ] {
            self.rect(0, top, 160, bottom - top, color);
            top = bottom;
        }
        for (x, y) in [(8, 23), (32, 19), (57, 21), (83, 25), (97, 19), (151, 28)] {
            self.dot(x, y, CREAM);
        }
        for (x, y) in [(105, 23), (24, 28)] {
            self.rect(x - 1, y, 3, 1, 0xffb9af);
            self.rect(x, y - 1, 1, 3, 0xffb9af);
            self.dot(x, y, 0xffffed);
        }
        for (row, width) in [5, 7, 8, 9, 10, 10, 10, 10, 10, 10, 10, 9, 8, 7, 5]
            .into_iter()
            .enumerate()
        {
            let y = 34 + row as i32;
            self.rect(50 - width, y, width * 2 + 1, 1, 0xffc66e);
            if (35..=47).contains(&y) {
                let radius = [2, 4, 5, 6, 6, 6, 6, 6, 6, 6, 5, 4, 2][(y - 35) as usize];
                self.rect(50 - radius, y, radius * 2 + 1, 1, 0xfffac3);
            }
        }
        // Scalloped cloud banks catch the sun along their lower edges.
        for (x, y) in [(-5, 32), (28, 36), (62, 32), (93, 37), (141, 32)] {
            self.rect(x, y, 24, 1, 0xffca9a);
            self.rect(x + 3, y - 1, 17, 1, 0xffa19a);
            self.rect(x + 7, y - 2, 8, 1, 0xfb969d);
            self.rect(x + 11, y - 3, 3, 1, 0xfb969d);
            self.rect(x + 26, y, 4, 1, 0xffca9a);
        }
        self.rect(41, 42, 14, 1, 0xffd47a);
        self.rect(53, 39, 16, 1, 0xffde98);
        for (x, y, w) in [
            (58, 44, 8),
            (66, 40, 5),
            (72, 43, 9),
            (82, 38, 6),
            (89, 42, 7),
            (97, 40, 4),
        ] {
            self.rect(x, y, w, 54 - y, 0xa05e83);
            self.rect(x, y, 1, 54 - y, 0xd67b83);
            self.rect(x + 2, y + 2, 1, 2, 0xffb878);
        }
        self.rect(84, 35, 2, 3, 0xa05e83);
        self.dot(84, 34, CREAM);
        for x in (0..166).step_by(4) {
            let y = 45 + (x * 13 / 7) % 4;
            self.rect(x - 3, y, 9, 55 - y, 0x785076);
            self.rect(x, y - 1, 4, 1, 0x785076);
        }
        for (x, y) in [
            (1, 31),
            (7, 36),
            (31, 34),
            (38, 41),
            (43, 46),
            (60, 44),
            (65, 40),
            (92, 44),
            (98, 39),
            (105, 32),
            (112, 41),
            (146, 34),
            (153, 29),
        ] {
            for i in 0..54 - y {
                let half = (i / 6 + i % 4 / 2).min(5);
                self.rect(x - half, y + i, 2 * half + 1, 1, PLUM);
            }
        }
        self.rect(0, 50, 160, 5, NIGHT);
        for x in (0..160).step_by(3) {
            let y = 49 + (x * 7 / 5) % 3;
            self.rect(x - 1, y, 5, 3, NIGHT);
            self.dot(x, y + 1, if x % 2 == 0 { HONEY } else { 0xe0807a });
        }
    }

    fn wheel(&mut self) {
        let hub = (128, 36);
        let rim = [
            (128, 20),
            (136, 22),
            (142, 28),
            (144, 36),
            (142, 44),
            (136, 50),
            (128, 52),
            (120, 50),
            (114, 44),
            (112, 36),
            (114, 28),
            (120, 22),
        ];
        for (i, &(x, y)) in rim.iter().enumerate() {
            let next = rim[(i + 1) % rim.len()];
            self.line(hub, (x, y), 0x73436a);
            self.line((x, y), next, NIGHT);
            self.dot((x + next.0) / 2, (y + next.1) / 2, CREAM);
            for step in [1, 2, 3] {
                self.dot(128 + (x - 128) * step / 4, 36 + (y - 36) * step / 4, CREAM);
            }
        }
        for foot in [119, 137] {
            for dx in -1..=1 {
                self.line(
                    (128 + dx, 36),
                    (foot + dx, 54),
                    if dx == 0 { 0xd46b64 } else { NIGHT },
                );
            }
        }
        for (i, (x, y)) in rim.into_iter().enumerate() {
            self.rect(x - 1, y - 1, 3, 3, NIGHT);
            self.rect(x - 2, y + 1, 5, 2, NIGHT);
            self.rect(x - 1, y + 3, 3, 1, NIGHT);
            self.dot(x, y, CREAM);
            self.rect(x - 1, y + 1, 3, 2, [ROSE, HONEY, MINT][i % 3]);
            self.dot(x - 1, y + 1, CREAM);
        }
        self.rect(126, 33, 5, 7, NIGHT);
        self.rect(125, 34, 7, 5, NIGHT);
        self.rect(126, 34, 5, 5, ROSE);
        self.rect(126, 36, 5, 1, CREAM);
        self.rect(128, 34, 1, 5, CREAM);
    }

    fn tent(&mut self, x: i32, y: i32, canvas: Color, fold: Color) {
        self.rect(x, y - 7, 1, 8, NIGHT);
        self.rect(x + 1, y - 6, 7, 2, canvas);
        self.rect(x + 1, y - 4, 4, 1, fold);
        self.dot(x, y - 7, CREAM);
        self.rect(x - 17, y + 10, 35, 10, NIGHT);
        for dy in 0..=10 {
            let half = 1 + dy * 17 / 10;
            for dx in -half..=half {
                let stripe = (dx + half) * 7 / (2 * half + 1);
                let color = match (stripe % 2, dx > 0) {
                    (0, false) => canvas,
                    (0, true) => fold,
                    (_, false) => CREAM,
                    _ => 0xffc78b,
                };
                self.dot(x + dx, y + dy, color);
            }
        }
        for dx in -3..=3 {
            let col = x + dx * 5;
            self.rect(col - 2, y + 11, 5, 1, PLUM);
            self.rect(
                col - 1,
                y + 12,
                3,
                1,
                if dx % 2 == 0 { HONEY } else { fold },
            );
            self.rect(col - 1, y + 15, 3, 2, HONEY);
            self.dot(col, y + 15, CREAM);
        }
    }

    fn bunting(&mut self) {
        for (left, span, sag) in [(-6, 99, 9), (93, 73, 3)] {
            let height = |i| 13 + 4 * sag * i * (span - i) / (span * span);
            for i in 0..=span {
                self.dot(left + i, height(i), NIGHT);
            }
            for i in (6..span).step_by(12) {
                let x = left + i;
                let y = height(i);
                if left < 0 {
                    let (light, shade) = [(ROSE, 0xb22c55), (MINT, 0x19899c), (HONEY, 0xe26b38)]
                        [(i / 12 % 3) as usize];
                    for dy in 0..6 {
                        let r = (6 - dy) / 2;
                        self.rect(x - r, y + dy + 1, 2 * r + 1, 1, light);
                        self.dot(x + r, y + dy + 1, shade);
                    }
                }
                let u = x + 6;
                let v = height(i + 6);
                self.rect(u, v, 1, 2, NIGHT);
                self.rect(u - 1, v + 2, 3, 2, HONEY);
                self.rect(u, v + 1, 1, 4, 0xffdc72);
                self.rect(u, v + 2, 1, 2, 0xffffef);
            }
        }
    }

    fn board(&mut self) {
        self.rect(0, 54, 160, 90, NIGHT);
        self.rect(0, 55, 160, 53, 0x642f48);
        self.rect(0, 56, 160, 2, 0xa8464d);
        for x in (0..160).step_by(8) {
            self.rect(x, 58, 1, 50, PLUM);
            self.rect(x + 1, 58, 1, 50, 0x82394a);
        }
        for y in 55..=104 {
            let edge = (104 - y) / 2;
            for x in edge..160 - edge {
                let inset = (x - edge).min(159 - edge - x);
                let color = match inset {
                    0 | 1 => NIGHT,
                    2 => 0xf39850,
                    3..=7 => 0x1b626f,
                    8 => 0xffdc83,
                    9 => 0x99443d,
                    _ => Self::maple(x, y),
                };
                self.dot(x, y, color);
            }
            if (y - 59) % 10 == 0 {
                for x in [edge + 5, 154 - edge] {
                    self.rect(x - 1, y, 3, 1, HONEY);
                    self.rect(x, y - 1, 1, 3, CREAM);
                }
            }
        }
        self.rect(25, 55, 110, 1, 0xffdf88);
        self.rect(24, 56, 112, 1, 0x953e3d);
        self.rect(1, 104, 158, 1, CREAM);
        self.rect(1, 105, 158, 1, 0xf08a48);
        self.rect(1, 106, 158, 3, 0x913746);
        for x in (6..159).step_by(12) {
            self.rect(x, 106, 2, 2, HONEY);
            self.dot(x, 106, CREAM);
        }
    }

    fn maple(x: i32, y: i32) -> Color {
        // At this viewing angle one unit of depth takes half a horizontal unit.
        let radius = (x - 80).pow(2) + 4 * (y - 76).pow(2);
        match radius {
            100..=143 | 441..=528 | 1024..=1155 => return 0xb34d38,
            144..=195 | 529..=624 | 1156..=1296 => return 0xffe6a1,
            _ => {}
        }
        let board = [64, 73, 85, 99].partition_point(|&edge| y >= edge);
        let grain = (x + y * 31 + (y * y % 11) * 5) % 53;
        match y {
            64 | 73 | 85 | 99 => 0xdb8546,
            65 | 74 | 86 | 100 => 0xffc478,
            _ if grain < 7 => 0xffbf73,
            _ if (28..=31).contains(&grain) => 0xe9944d,
            _ => [0xee9b50, 0xf5a453, 0xf9ad60, 0xf4a157, 0xe89853][board],
        }
    }
}
