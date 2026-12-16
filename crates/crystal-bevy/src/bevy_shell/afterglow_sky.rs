//! A single 384 by 160 midway scene viewed through the wheel camera.
//! All drawing is anchored to the grounds so each exposure lines up.

use super::{BLUE, CORAL, Canvas, Ink, MINT, NAVY, OCHRE, PAPER, RUST};

const PLUM: Ink = [73, 45, 86];
const BERRY: Ink = [154, 56, 91];
const DUSK: Ink = [129, 80, 125];
const PEACH: Ink = [255, 155, 104];
const LEMON: Ink = [255, 230, 140];
const TEAL: Ink = [26, 125, 138];
const PINK: Ink = [255, 81, 152];
const WHITE: Ink = [255, 255, 238];

struct View<'a> {
    lcd: &'a mut Canvas,
    dx: i32,
    dy: i32,
    print: Option<(i32, i32)>,
}

impl Canvas {
    pub(super) fn panorama(&mut self, x: i16, y: i16) {
        View {
            lcd: self,
            dx: 80 - i32::from(x),
            dy: 64 - i32::from(y),
            print: None,
        }
        .paint();
    }

    // Each filled film frame is a centered 32 by 30 crop of the same scene.
    pub(super) fn subject_print(&mut self, x: i16, y: i16, left: i32, top: i32) {
        View {
            lcd: self,
            dx: 16 - i32::from(x),
            dy: 15 - i32::from(y),
            print: Some((left, top)),
        }
        .paint();
    }
}

#[test]
fn film_frames_sample_the_six_centered_landmarks() {
    use crate::bevy_shell::afterglow::SIGHTS;

    for (name, tx, ty) in SIGHTS {
        let mut camera = Canvas(vec![0; 160 * 144 * 4]);
        let mut film = Canvas(vec![0; 160 * 144 * 4]);
        camera.panorama(tx, ty);
        film.subject_print(tx, ty, 6, 109);
        for y in 0..15 {
            for x in 0..16 {
                let source = ((49 + 2 * y) * 160 + 64 + 2 * x) * 4;
                let printed = ((109 + y) * 160 + 6 + x) * 4;
                assert_eq!(
                    &film.0[printed..printed + 4],
                    &camera.0[source..source + 4],
                    "{name} at ({x}, {y})"
                );
            }
        }
        assert_eq!(
            film.0
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] != 0)
                .count(),
            16 * 15
        );
    }
}

impl View<'_> {
    fn paint(&mut self) {
        self.sunset();
        self.skyline();
        self.wheel();
        self.coaster();
        self.chairlift();
        self.clock();
        self.balloon();
        self.kite();
        self.avenue();
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let u = x + self.dx;
        let v = y + self.dy;
        if let Some((left, top)) = self.print {
            // Sample every other pixel without allocating a second LCD.
            let x0 = (u.max(0) + 1) / 2;
            let x1 = ((u + w).min(32) + 1) / 2;
            let y0 = (v.max(0) + 1) / 2;
            let y1 = ((v + h).min(30) + 1) / 2;
            if x0 < x1 && y0 < y1 {
                self.lcd.rect(left + x0, top + y0, x1 - x0, y1 - y0, ink);
            }
            return;
        }
        let top = v.max(24);
        let bottom = (v + h).min(104);
        if u + w > 0 && u < 160 && top < bottom {
            self.lcd.rect(u, top, w, bottom - top, ink);
        }
    }

    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        self.fill(x, y, 1, 1, ink);
    }

    fn line(&mut self, a: (i32, i32), b: (i32, i32), ink: Ink) {
        let steps = (a.0 - b.0).abs().max((a.1 - b.1).abs()).max(1);
        for i in 0..=steps {
            let coord = |s, t| (s * (steps - i) + t * i + steps / 2) / steps;
            self.dot(coord(a.0, b.0), coord(a.1, b.1), ink);
        }
    }

    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, ink: Ink) {
        for v in -ry..=ry {
            let r = (f64::from(rx * rx * (ry * ry - v * v)) / f64::from(ry * ry))
                .sqrt()
                .round() as i32;
            self.fill(x - r, y + v, 2 * r + 1, 1, ink);
        }
    }

    fn sunset(&mut self) {
        let bands = [
            NAVY,
            [62, 49, 101],
            DUSK,
            [149, 68, 146],
            [190, 71, 135],
            [242, 88, 115],
            [255, 137, 83],
            [255, 204, 98],
            PAPER,
        ];
        for y in 0..86 {
            let i = y as usize / 11;
            let t = y % 11;
            let color = std::array::from_fn(|j| {
                let a = i32::from(bands[i][j]);
                let b = i32::from(bands[i + 1][j]);
                ((a * (11 - t) + b * t) / 11) as u8
            });
            self.fill(0, y, 384, 1, color);
        }
        for (x, y) in [(24, 65), (76, 53), (101, 69), (149, 55), (201, 63), (338, 58)] {
            for (dx, dy, r) in [(-7, 1, 6), (0, 0, 8), (8, 1, 5)] {
                self.oval(x + dx, y + dy, r, r / 2, [246, 117, 131]);
                self.oval(x + dx, y + dy + 1, r, r / 2, [255, 157, 123]);
            }
            self.fill(x - 17, y + 3, 35, 1, PEACH);
            self.fill(x - 11, y + 4, 27, 1, OCHRE);
            self.fill(x + 6, y + 5, 16, 1, LEMON);
        }
        self.oval(242, 48, 22, 22, PEACH);
        self.oval(242, 48, 19, 19, OCHRE);
        self.oval(242, 48, 17, 17, LEMON);
        self.oval(242, 48, 15, 15, WHITE);
        for (x, y, w) in [
            (6, 22, 25),
            (38, 12, 54),
            (73, 28, 40),
            (80, 51, 18),
            (107, 17, 24),
            (136, 42, 40),
            (156, 31, 41),
            (194, 13, 25),
            (212, 24, 34),
            (238, 50, 31),
            (253, 19, 21),
            (268, 55, 31),
            (301, 24, 46),
            (317, 40, 37),
            (354, 12, 47),
        ] {
            let hue = if y < 19 {
                DUSK
            } else if y < 38 {
                [255, 149, 153]
            } else {
                LEMON
            };
            self.fill(x, y, w, 1, hue);
            self.fill(x + w / 4, y - 2, w / 2, 2, hue);
            self.fill(x + w / 3, y - 3, w / 5, 1, hue);
            self.fill(x + w - 8, y + 2, 14, 1, hue);
        }
        // Sunset picks out a few high ribbons of cloud above the rides.
        for (x, y, width) in [(119, 24, 18), (259, 29, 12)] {
            self.fill(x, y, width, 1, PEACH);
            self.fill(x + 4, y - 1, width - 7, 1, PEACH);
            self.fill(x + width - 2, y - 2, 7, 1, PINK);
            self.fill(x + 2, y + 1, width - 3, 1, LEMON);
        }
        for (x, y) in [(131, 12), (274, 17), (331, 15)] {
            self.fill(x - 1, y, 3, 1, PAPER);
            self.fill(x, y - 2, 1, 5, PAPER);
            self.dot(x, y, WHITE);
            self.dot(x + 6, y + 2, MINT);
        }
        for i in 0..68 {
            self.dot(
                (i * 67 + 7) % 384,
                (i * i * 11 + 3 * i + 1) % 17,
                if i % 4 == 0 { PAPER } else { MINT },
            );
        }
        for (x, y, r) in [(130, 55, 10), (68, 44, 8), (217, 28, 9), (316, 43, 11)] {
            for j in 0..14 {
                let (s, c) = (f64::from(j) * std::f64::consts::TAU / 14.).sin_cos();
                let ray = |d| {
                    (x + (f64::from(d) * c).round() as i32, y + (f64::from(d) * s).round() as i32)
                };
                let hue = if j % 2 == 0 { LEMON } else { [255, 178, 192] };
                self.line(ray(r / 3), ray(r - 3), hue);
                let (u, v) = ray(r - j % 3);
                self.dot(u, v, WHITE);
            }
            self.bulb(x, y, LEMON);
        }
    }

    fn bulb(&mut self, x: i32, y: i32, tint: Ink) {
        self.fill(x - 1, y, 3, 1, tint);
        self.fill(x, y - 1, 1, 3, tint);
        self.dot(x, y, WHITE);
    }

    fn skyline(&mut self) {
        for i in 0..77 {
            let x = i * 5;
            let h = 6 + (i * 19 + i * i) % 12;
            self.fill(x, 87 - h, 6, h, [196, 104, 116]);
        }
        for (x, h, w) in [
            (18, 24, 13),
            (31, 17, 10),
            (54, 30, 9),
            (64, 15, 10),
            (78, 19, 8),
            (90, 27, 8),
            (97, 19, 7),
            (123, 14, 9),
            (131, 19, 5),
            (160, 15, 7),
            (169, 32, 7),
            (178, 22, 9),
            (211, 15, 7),
            (221, 12, 12),
            (259, 22, 7),
            (266, 16, 11),
            (303, 22, 7),
            (312, 18, 9),
            (328, 27, 10),
            (364, 20, 13),
        ] {
            self.fill(x, 89 - h, w, h, DUSK);
            self.fill(x + w - 2, 89 - h, 2, h, PLUM);
            self.fill(x + 1, 87 - h, w - 3, 2, DUSK);
            self.fill(x, 89 - h, w - 1, 1, PEACH);
            self.fill(x, 90 - h, 1, h - 1, [214, 93, 114]);
            for y in (91 - h..85).step_by(3) {
                for u in (x + 1..x + w - 2).step_by(2) {
                    let hue = [PEACH, PLUM, LEMON, BERRY, OCHRE][((u * 3 + y) % 5) as usize];
                    self.fill(u, y, 1, 2, hue);
                }
            }
        }
        self.line((94, 54), (94, 63), PLUM);
        self.line((171, 51), (171, 58), PLUM);
        self.oval(294, 73, 7, 8, DUSK);
        self.fill(294, 61, 1, 6, PLUM);
        self.fill(281, 73, 24, 12, DUSK);
        self.fill(281, 73, 24, 2, PLUM);
        for i in 0..6 {
            self.fill(283 + 4 * i, 76, 1, 5, PEACH);
        }
        self.fill(0, 86, 384, 74, BLUE);
        for i in 0..96 {
            let x = 4 * i;
            let y = 86 - (31 * i) % 7;
            self.oval(x, y, 6, 4, BERRY);
            self.oval(x - 1, y, 4, 3, [218, 92, 113]);
            self.oval(x, y + 2, 6, 4, PLUM);
            self.oval(x - 2, y + 3, 4, 3, BLUE);
            self.oval(x + 1, y + 6, 6, 5, NAVY);
            self.fill(x - 2, y - 2, 2, 1, PEACH);
            self.fill(x - 3, y + 2, 2, 1, DUSK);
        }
    }

    fn wheel(&mut self) {
        let point = |j: i32, r: i32| {
            let (s, c) = (f64::from(j) * std::f64::consts::TAU / 48.).sin_cos();
            (
                43 + (f64::from(r) * c).round() as i32,
                58 + (f64::from(r) * s).round() as i32,
            )
        };
        for i in 0..48 {
            if i % 4 == 0 {
                self.line((43, 58), point(i, 34), PLUM);
                self.line(point(i, 34), point(i + 2, 23), BERRY);
                self.line(point(i + 2, 23), point(i + 4, 34), BERRY);
            }
            for r in [17, 29, 34] {
                self.line(point(i, r), point(i + 1, r), NAVY);
            }
        }
        for i in 0..48 {
            let (u, v) = point(i, 17);
            self.dot(u, v, if i % 2 == 0 { PAPER } else { PINK });
            let (u, v) = point(i, 29);
            self.dot(u, v, MINT);
            let (u, v) = point(i, 34);
            self.dot(u, v, OCHRE);
            let (x, y) = point(i, 32);
            self.bulb(x, y, if i % 2 == 0 { OCHRE } else { PINK });
            if i % 4 == 0 {
                let hue = if i % 8 == 0 { CORAL } else { MINT };
                self.fill(x - 3, y + 2, 7, 6, NAVY);
                self.fill(x - 2, y + 3, 5, 2, LEMON);
                self.fill(x, y + 3, 1, 2, PLUM);
                self.fill(x - 2, y + 6, 5, 1, hue);
                self.fill(x - 2, y + 2, 5, 1, hue);
                self.dot(x - 2, y + 3, WHITE);
            }
        }
        for side in [-1, 1] {
            for k in -2..=2 {
                self.line(
                    (43 + k, 58),
                    (43 + k + side * 16, 99),
                    if k == 0 { RUST } else { NAVY },
                );
            }
        }
        self.oval(43, 58, 6, 6, NAVY);
        self.oval(43, 58, 5, 5, CORAL);
        self.oval(43, 58, 4, 4, OCHRE);
        self.oval(43, 58, 3, 3, BERRY);
        self.bulb(43, 58, LEMON);
        for i in (0..48).step_by(6) {
            let (x, y) = point(i, 5);
            self.dot(x, y, WHITE);
        }
    }

    fn coaster(&mut self) {
        // The train has just crested the second hill.
        for x in 313..384 {
            let dx = (x - 353_i32).abs();
            let y = 42 + (dx * dx / 32).min(36);
            if x % 7 == 0 {
                self.fill(x, y, 2, 97 - y, PLUM);
                self.line((x, y + 5), (x + 7, 86), DUSK);
            }
            self.fill(x, y, 1, 3, NAVY);
            self.dot(x, y + 1, CORAL);
            if x % 4 == 0 {
                self.dot(x, y, PAPER);
            }
        }
        for (x, y) in [(344, 41), (351, 39), (358, 39), (365, 43)] {
            self.fill(x - 3, y - 2, 7, 4, RUST);
            self.fill(x - 3, y - 3, 6, 2, CORAL);
            self.fill(x - 1, y - 6, 2, 3, NAVY);
            self.fill(x - 2, y + 2, 5, 2, NAVY);
            self.line((x, y - 4), (x + 2, y - 7), NAVY);
        }
    }

    fn chairlift(&mut self) {
        self.fill(81, 56, 3, 44, NAVY);
        self.fill(78, 55, 9, 3, NAVY);
        self.fill(179, 49, 3, 44, NAVY);
        self.fill(176, 48, 9, 3, NAVY);
        for (x, y) in [(81, 56), (179, 49)] {
            self.fill(x, y + 2, 1, 40, DUSK);
            self.fill(x - 3, y - 1, 8, 1, PEACH);
            self.line((x - 3, y + 1), (x, y + 6), PLUM);
            self.line((x + 5, y + 1), (x + 2, y + 6), PLUM);
            self.bulb(x + 1, y - 3, PINK);
        }
        for x in 0..=180 {
            let y = if x < 82 {
                72 - x / 5
            } else {
                56 - (x - 82) / 14 + (180 - x) * (x - 82) / 340
            };
            self.dot(x, y, PLUM);
            self.dot(x, y + 2, NAVY);
        }
        // One enclosed blue skyride car.
        self.fill(150, 57, 5, 3, NAVY);
        self.fill(151, 60, 3, 7, NAVY);
        self.fill(151, 60, 1, 5, DUSK);
        self.dot(152, 58, LEMON);
        self.fill(141, 65, 23, 14, NAVY);
        self.fill(143, 64, 19, 16, NAVY);
        self.fill(143, 64, 19, 2, [68, 176, 255]);
        self.fill(145, 64, 13, 1, WHITE);
        self.fill(142, 74, 21, 4, [42, 111, 236]);
        self.fill(144, 74, 17, 1, [94, 190, 255]);
        self.fill(144, 78, 17, 1, [33, 60, 174]);
        for x in [143, 150, 157] {
            self.fill(x, 67, 5, 6, TEAL);
            self.fill(x, 67, 5, 3, MINT);
            self.line((x, 70), (x + 3, 67), WHITE);
        }
        self.fill(149, 76, 7, 1, MINT);
        self.bulb(144, 76, OCHRE);
        self.bulb(160, 76, OCHRE);
    }

    fn clock(&mut self) {
        // The dial, exactly on the sight line, reads five past seven.
        self.fill(190, 53, 21, 61, NAVY);
        self.fill(192, 54, 17, 60, BERRY);
        self.fill(194, 56, 11, 52, RUST);
        for k in 0..13 {
            self.fill(200 - k, 30 + 2 * k, k * 2 + 1, 2, NAVY);
            self.fill(200 - k, 30 + 2 * k, k + 1, 2, TEAL);
            self.dot(200 - k, 30 + 2 * k, MINT);
        }
        self.fill(200, 24, 1, 11, NAVY);
        self.oval(200, 24, 1, 1, OCHRE);
        self.fill(187, 53, 27, 3, NAVY);
        self.fill(188, 53, 25, 1, OCHRE);
        self.fill(188, 73, 25, 3, NAVY);
        self.fill(189, 73, 23, 1, PEACH);
        for x in [193, 199, 205] {
            self.fill(x, 78, 3, 13, NAVY);
            self.fill(x, 79, 2, 8, OCHRE);
            self.fill(x, 79, 2, 4, PAPER);
        }
        self.oval(200, 64, 9, 9, NAVY);
        self.oval(200, 64, 8, 8, OCHRE);
        self.oval(200, 64, 7, 7, WHITE);
        for d in [-6, 6] {
            self.dot(200 + d, 64, RUST);
            self.dot(200, 64 + d, RUST);
        }
        self.line((200, 64), (198, 67), NAVY);
        self.line((200, 64), (203, 60), NAVY);
        self.fill(199, 63, 3, 3, NAVY);
    }

    fn balloon(&mut self) {
        self.line((112, 60), (114, 69), PAPER);
        self.line((114, 69), (111, 81), PAPER);
        self.line((111, 81), (117, 97), PAPER);
        self.fill(110, 59, 5, 2, RUST);
        self.oval(112, 48, 9, 11, BERRY);
        self.oval(111, 47, 8, 10, [239, 30, 58]);
        self.oval(110, 45, 7, 8, [255, 66, 66]);
        self.line((104, 44), (107, 40), PEACH);
        self.oval(108, 42, 1, 2, WHITE);
        self.dot(111, 40, WHITE);
        self.line((115, 56), (119, 51), CORAL);
    }

    fn kite(&mut self) {
        self.line((288, 53), (285, 60), PLUM);
        self.line((285, 60), (279, 62), PLUM);
        self.line((279, 62), (275, 68), PLUM);
        for (x, y) in [(287, 56), (281, 61), (278, 65)] {
            self.fill(x - 2, y - 1, 2, 2, BERRY);
            self.fill(x + 1, y + 1, 2, 2, PINK);
        }
        for row in -10..=13 {
            let w = if row < 0 {
                10 + row
            } else {
                10 - row * 10 / 13
            };
            self.fill(288 - w, 40 + row, 2 * w + 1, 1, PLUM);
            if w > 0 {
                self.fill(
                    289 - w,
                    40 + row,
                    w - 1,
                    1,
                    if row < 0 { [255, 172, 209] } else { PINK },
                );
                self.fill(289, 40 + row, w - 1, 1, if row < 0 { PINK } else { BERRY });
            }
        }
        self.fill(288, 31, 1, 22, PAPER);
        self.fill(279, 40, 19, 1, PAPER);
        self.line((298, 40), (348, 75), PAPER);
    }

    fn avenue(&mut self) {
        // Sagging festoons pass in front of the trees, behind the shop roofs.
        for x in 0..384 {
            let v = (x + 27) % 54;
            let y = 80 + v * (54 - v) / 86;
            self.dot(x, y, NAVY);
            if v % 6 == 0 {
                self.fill(x, y + 1, 1, 2, PLUM);
                let hue = [PINK, OCHRE, MINT][(v / 6 % 3) as usize];
                self.bulb(x, y + 3, hue);
            }
        }
        self.fill(0, 96, 384, 64, PLUM);
        self.fill(0, 120, 384, 40, [137, 73, 98]);
        for i in 0..185 {
            self.fill(
                17 * i % 384,
                120 + (7 * i + 3 * i * i) % 40,
                2 + i % 6,
                1,
                BERRY,
            );
        }
        for x in (0..384).step_by(8) {
            self.fill(x, 94, 7, 6, if x % 16 == 0 { TEAL } else { BERRY });
            self.fill(x + 1, 94, 5, 1, if x % 16 == 0 { MINT } else { PINK });
            self.fill(x + 2, 96, 3, 3, OCHRE);
            self.fill(x + 2, 96, 2, 2, PAPER);
            self.fill(x, 100, 7, 1, NAVY);
        }
        for (x, y, w, hue) in [
            (1, 103, 54, CORAL),
            (58, 116, 74, TEAL),
            (140, 100, 25, RUST),
            (173, 106, 52, BERRY),
            (229, 104, 20, TEAL),
            (301, 110, 37, CORAL),
            (340, 101, 41, TEAL),
        ] {
            self.stall(x, y, w, hue);
        }
        self.awning(58, 101, 74, TEAL);
        self.fill(59, 106, 73, 10, NAVY);
        self.fill(61, 107, 69, 8, PLUM);
        for x in (62..130).step_by(4) {
            self.fill(x, 107, 2, 8, BERRY);
        }
        self.attractions();
        self.gold_star();
        self.tent();
        for (x, y, n) in [
            (0, 137, 9),
            (58, 147, 11),
            (127, 132, 8),
            (177, 139, 9),
            (230, 145, 15),
            (309, 135, 14),
            (2, 157, 63),
        ] {
            for i in 0..n {
                let u = x + i * 6;
                let v = y + ((u * i + 7 * i) % 11) - 4;
                let shirt = [NAVY, BLUE, TEAL, BERRY, PLUM][((i + x) % 5) as usize];
                self.oval(u, v, 2, 3, NAVY);
                self.fill(u - 1, v - 2, 3, 1, if u % 4 == 0 { PEACH } else { RUST });
                self.oval(u, v + 6, 4, 4, shirt);
                self.fill(u - 2, v + 3, 3, 1, if i % 3 == 0 { CORAL } else { MINT });
                self.fill(u - 2, v + 9, 2, 3, NAVY);
                self.fill(u + 1, v + 9, 2, 3, NAVY);
            }
        }
        for x in 0..384 {
            let v = (x + 8) % 80;
            let y = 137 + v * (80 - v) / 133;
            self.fill(x, y, 1, 2, NAVY);
            if x % 8 == 0 {
                self.fill(x, y, 1, 4, NAVY);
                self.oval(x, y + 4, 2, 2, if x % 16 == 0 { MINT } else { OCHRE });
                self.dot(x - 1, y + 3, WHITE);
            }
        }
    }

    fn awning(&mut self, x: i32, y: i32, w: i32, hue: Ink) {
        let trim = if hue == TEAL { MINT } else { PEACH };
        self.fill(x, y - 4, w, 9, NAVY);
        self.fill(x + 2, y - 4, w - 4, 1, OCHRE);
        // A pitched striped roof with a scalloped fringe.
        for i in 0..w {
            let stripe = i % 10 < 5;
            let cloth = if stripe { hue } else { LEMON };
            let edge = if stripe { trim } else { PAPER };
            let shade = if stripe { PLUM } else { RUST };
            let top = (4 - i.min(w - 1 - i)).max(0);
            self.fill(x + i, y - 3 + top, 1, 5 - top, cloth);
            self.dot(x + i, y - 3 + top, edge);
            if i % 5 == 1 {
                self.fill(x + i, y - 2 + top, 1, 4 - top, edge);
            }
            self.dot(x + i, y + 2, shade);
            let scallop = (i % 5 - 2).abs();
            self.fill(x + i, y + 3, 1, 3 - scallop, shade);
            self.fill(x + i, y + 2, 1, 3 - scallop, cloth);
            if scallop == 0 {
                self.dot(x + i, y + 4, WHITE);
            }
        }
    }

    fn stall(&mut self, x: i32, y: i32, w: i32, hue: Ink) {
        self.fill(x, y, w, 24, NAVY);
        self.fill(x + 2, y + 4, w - 4, 11, RUST);
        self.fill(x + 3, y + 6, w - 6, 8, PEACH);
        self.fill(x + 4, y + 7, w - 8, 5, OCHRE);
        self.fill(x + 4, y + 7, w - 8, 2, LEMON);
        for a in (x + 5..x + w - 3).step_by(5) {
            let dy = (a % 3) + 10;
            self.fill(a - 1, y + dy, 3, 15 - dy, BERRY);
            self.fill(a - 1, y + dy, 2, 14 - dy, CORAL);
            self.fill(a - 1, y + dy, 2, 1, PAPER);
        }
        for a in (x + 2..x + w - 3).step_by(12) {
            self.fill(a, y + 4, 2, 11, NAVY);
            self.fill(a, y + 5, 1, 9, RUST);
            self.bulb(a + 3, y + 7, LEMON);
        }
        self.fill(x + 1, y + 16, w - 2, 6, hue);
        for a in (x + 3..x + w - 4).step_by(6) {
            self.fill(a, y + 18, 4, 4, PLUM);
            self.fill(a, y + 18, 4, 1, PEACH);
        }
        self.fill(x, y + 15, w, 1, LEMON);
        self.fill(x, y + 16, w, 1, RUST);
        self.awning(x, y, w, hue);
    }

    fn attractions(&mut self) {
        // An ear of corn with its husk folded back over the left eave.
        for i in 0..24 {
            self.oval(13 + i, 96 - i / 4, 4, 4, NAVY);
        }
        for i in 0..8 {
            let x = 14 + 3 * i;
            for j in -1..=1 {
                self.oval(x, 96 - i + 2 * j, 2, 1, if j == 1 { PEACH } else { OCHRE });
                self.dot(x, 95 - i + 2 * j, LEMON);
            }
        }
        self.line((6, 98), (17, 98), MINT);
        self.line((8, 93), (17, 98), MINT);
        self.line((7, 101), (17, 98), TEAL);

        // Ball charms hanging from the prize counter's gold star.
        for (x, enamel) in [(65, CORAL), (74, TEAL), (117, TEAL), (125, CORAL)] {
            self.fill(x, 105, 1, 4, NAVY);
            self.oval(x, 111, 4, 4, NAVY);
            self.oval(x, 111, 3, 3, PAPER);
            self.fill(x - 2, 109, 5, 2, enamel);
            self.fill(x - 3, 110, 7, 1, enamel);
            self.fill(x - 1, 108, 3, 1, enamel);
            self.dot(x - 1, 109, WHITE);
            self.fill(x - 3, 111, 7, 1, NAVY);
            self.fill(x - 1, 110, 3, 3, NAVY);
            self.dot(x, 111, WHITE);
        }
        self.fill(61, 104, 69, 2, NAVY);
        self.fill(61, 104, 69, 1, CORAL);
        for x in [61, 129] {
            self.fill(x, 104, 1, 11, NAVY);
        }

        // An open band shell. The lamps catch five silhouettes.
        self.oval(199, 105, 25, 12, NAVY);
        self.oval(199, 105, 22, 10, BERRY);
        self.oval(199, 105, 19, 8, RUST);
        self.stage_lights();
        self.fill(175, 111, 48, 11, PEACH);
        for x in [179, 189, 199, 209, 219] {
            self.fill(x - 2, 111, 5, 10, OCHRE);
            self.fill(x - 1, 111, 3, 9, LEMON);
            self.oval(x, 115, 1, 2, PLUM);
            self.fill(x - 2, 117, 5, 5, NAVY);
            self.line((x - 2, 118), (x - 4, 115), PLUM);
        }
        self.fill(175, 122, 48, 1, BERRY);
        self.fill(185, 125, 28, 2, BLUE);
        self.fill(185, 128, 28, 2, BLUE);

        // A swirl of ice cream over the dairy counter.
        for i in 0..9 {
            let w = 4 - i / 2;
            self.fill(
                319 - w,
                100 + i,
                2 * w + 1,
                1,
                if i % 3 == 0 { PEACH } else { OCHRE },
            );
        }
        for i in 0..4 {
            let w = 7 - 2 * i;
            self.oval(
                318 + i % 2,
                99 - 3 * i,
                w,
                2,
                if i % 2 == 0 { PAPER } else { MINT },
            );
        }
        self.oval(318, 87, 2, 2, CORAL);
        self.line((318, 86), (321, 83), NAVY);

        // An illuminated horseshoe over the stable.
        self.oval(360, 94, 8, 6, NAVY);
        self.oval(360, 94, 6, 5, OCHRE);
        self.oval(360, 93, 3, 4, PLUM);
        self.fill(357, 88, 7, 5, PLUM);
        for x in [355, 365] {
            self.fill(x - 1, 88, 3, 2, OCHRE);
            self.dot(x, 93, PAPER);
            self.dot(x, 95, PAPER);
        }
    }

    fn stage_lights(&mut self) {
        for i in -6..=6 {
            let x = 199 + 3 * i;
            let y = 95 + i * i / 5;
            self.fill(x, y, 2, 2, if i % 2 == 0 { PAPER } else { OCHRE });
        }
    }

    fn gold_star(&mut self) {
        self.oval(96, 112, 16, 16, NAVY);
        self.oval(96, 112, 15, 15, TEAL);
        self.oval(96, 112, 14, 14, NAVY);
        self.oval(96, 112, 13, 13, PLUM);
        self.oval(96, 112, 11, 11, BERRY);
        for i in 0..24 {
            let (s, c) = (f64::from(i) * std::f64::consts::TAU / 24.).sin_cos();
            let x = 96 + (14. * c).round() as i32;
            let y = 112 + (14. * s).round() as i32;
            if i % 3 == 0 {
                self.bulb(x, y, OCHRE);
            } else {
                self.dot(x, y, MINT);
            }
        }
        for y in -12..=10 {
            let half = match y {
                ..=-5 => (y + 12) / 2,
                -4..=2 => 9 - y,
                _ => 6 + (y - 3) / 3,
            };
            let center = (y - 4).max(0);
            for side in [-1, 1] {
                for x in center..=half {
                    let hue = if x == half || (x == center && center > 0) || y == -4 || y == 10 {
                        OCHRE
                    } else if side == -1 || y < 0 {
                        [255, 240, 100]
                    } else {
                        OCHRE
                    };
                    self.dot(96 + side * x, 112 + y, hue);
                }
            }
        }
        self.line((86, 109), (93, 109), WHITE);
        self.line((93, 109), (96, 101), WHITE);
        self.line((96, 112), (108, 108), LEMON);
        self.line((96, 112), (96, 104), PAPER);
        self.line((96, 112), (89, 121), PAPER);
        self.line((96, 112), (103, 121), PEACH);
        self.bulb(93, 109, WHITE);
    }

    fn tent(&mut self) {
        self.fill(250, 111, 45, 20, NAVY);
        self.fill(252, 113, 41, 16, PAPER);
        for x in [252, 260, 280, 288] {
            self.fill(x, 114, 5, 15, CORAL);
        }
        self.fill(266, 114, 13, 17, NAVY);
        self.fill(272, 83, 1, 14, NAVY);
        for y in 0..6 {
            self.fill(273, 84 + y, 10 - y, 1, CORAL);
        }
        for row in 0..=19 {
            let w = row * 4 / 3;
            self.fill(272 - w, 94 + row, 2 * w + 1, 1, RUST);
            for s in [-1, 1] {
                for u in 0..w {
                    self.dot(
                        272 + s * u,
                        94 + row,
                        match 7 * u / w {
                            1 | 2 | 5 => PAPER,
                            _ if s == 1 => [197, 58, 56],
                            _ => [249, 81, 66],
                        },
                    );
                }
            }
        }
        self.fill(247, 114, 51, 3, NAVY);
        for x in (248..298).step_by(4) {
            self.fill(x, 114, 2, 2, OCHRE);
            self.dot(x, 114, WHITE);
        }
    }
}
