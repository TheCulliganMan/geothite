use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, SNOW, TEAL, grain,
};

impl Canvas {
    pub(super) fn nest(&mut self) {
        self.lake(44, 65, 0);
        for x in (115..175).step_by(8) {
            self.pine(x, 47, 20 + grain(x, 8, 36), BLUE);
        }
        self.shape(
            &[
                (0, 54),
                (60, 61),
                (92, 73),
                (145, 81),
                (160, 72),
                (160, 96),
                (0, 96),
            ],
            0xc17755,
        );
        for i in 0..140 {
            let x = grain(i, 1, 160);
            let y = grain(i, 2, 42) + 54;
            if y >= 61 + x / 7 {
                self.rect(
                    x,
                    y,
                    grain(i, 8, 12) + 1,
                    1,
                    if i % 3 == 0 { RUST } else { GOLD },
                );
            }
        }
        // Two high-water marks, well above the new shore.
        self.rect(27, 22, 13, 45, PLUM);
        self.rect(35, 22, 4, 43, RUST);
        self.rect(38, 22, 2, 42, CORAL);
        self.oval(33, 22, 6, 2, GOLD);
        self.oval(33, 22, 4, 1, RUST);
        for y in [32, 37] {
            self.rect(27, y, 13, 2, LIGHT);
        }
        self.oval(82, 81, 40, 8, PLUM);
        self.oval(85, 72, 34, 13, RUST);
        self.oval(85, 68, 30, 9, PLUM);
        for (x, y) in [(70, 65), (96, 64), (83, 68)] {
            self.egg(x, y, 9);
        }
        for i in 0..45 {
            let x = grain(i, 11, 55) + 51;
            let y = grain(i, 12, 10) + 74 - (x - 79).abs() / 7;
            self.path(
                &[(x - 4, y - 2), (x + 5, y), (x + 12, y - 3)],
                [GOLD, 0xe67f44, 0xbe5947, LEMON, PLUM][i as usize % 5],
            );
        }
        self.reeds(13, 99, INK);
        self.reeds(147, 93, BLUE);
        self.reeds(136, 109, NIGHT);
        for (x, y) in [(88, 14), (101, 11), (108, 17)] {
            self.path(
                &[
                    (x - 4, y - 1),
                    (x - 1, y),
                    (x, y + 2),
                    (x + 2, y),
                    (x + 4, y - 1),
                ],
                BLUE,
            );
        }
    }

    pub(super) fn egg(&mut self, x: i32, y: i32, r: i32) {
        let t = r * 5 / 4;
        self.oval(x, y, r + 1, t + 1, INK);
        self.oval(x, y, r, t, 0x70acb1);
        self.oval(x - r / 6, y - t / 6, r * 5 / 6, t * 5 / 6, 0xf6db99);
        self.oval(x - r / 4, y - t / 4, r * 2 / 3, t * 2 / 3, LIGHT);
        self.oval(x - r / 3, y - t / 2, r / 4, r / 4, SNOW);
        for (a, b) in [(5, 2), (1, 7), (-6, 3), (2, -6), (-3, 5)] {
            self.oval(x + r * a / 10, y + t * b / 10, 1 + r / 14, 1 + r / 14, TEAL);
        }
    }

    pub(super) fn train(&mut self) {
        self.lake(65, 106, 1);
        for x in (1..145).step_by(6) {
            self.pine(x, 65, 10 + grain(x, 9, 15), BLUE);
        }
        // Telegraph wires and crossarms recede into the pass.
        for d in [0, 4] {
            self.path(
                &[
                    (8, 2 + d),
                    (25, 10 + d),
                    (41, 13 + d),
                    (61, 10 + d),
                    (77, 4 + d),
                    (96, 9 + d),
                    (128, 12 + d),
                    (160, 9 + d),
                ],
                PLUM,
            );
        }
        for x in [7, 77] {
            self.rect(x, 3, 3, 41, INK);
            self.rect(x - 6, 4, 15, 2, INK);
            self.rect(x - 4, 8, 12, 2, INK);
            self.rect(x + 2, 6, 1, 31, 0x984654);
        }
        // The trestle crosses the sky on the diagonal.
        for x in (0..190).step_by(21) {
            let y = 66 - x / 9;
            self.shape(&[(x, y), (x + 6, y), (x + 8, 98), (x - 2, 98)], NIGHT);
            for t in 0..3 {
                self.path(
                    &[(x, y + t), (x + 22, y + t + 19), (x + 42, y + t - 5)],
                    INK,
                );
            }
        }
        for x in 0..160 {
            self.rect(x, 59 - x / 9, 1, 8, NIGHT);
            self.dot(x, 59 - x / 9, GOLD);
        }
        for (car, x) in [-20, 17, 54, 91].into_iter().enumerate() {
            let y = 57 - x / 9;
            for wheel in [6, 12, 24, 30] {
                self.oval(x + wheel, y - wheel / 9, 3, 3, NIGHT);
                self.oval(x + wheel, y - wheel / 9, 1, 1, PLUM);
            }
            for i in 0..36 {
                let t = y - i / 9;
                self.rect(x + i, t - 17, 1, 17, INK);
                if (2..34).contains(&i) {
                    self.rect(
                        x + i,
                        t - 15,
                        1,
                        12,
                        if car % 2 == 0 { 0x8b3954 } else { 0x3d4168 },
                    );
                    if i % 6 == 0 {
                        self.rect(x + i, t - 14, 1, 10, PLUM);
                    }
                }
                self.dot(x + i, t - 17, CORAL);
            }
            if car == 3 {
                self.rect(x + 3, y - 24, 16, 13, NIGHT);
                self.rect(x + 2, y - 24, 18, 1, CORAL);
                self.rect(x + 1, y - 13, 35, 9, RUST);
                self.rect(x + 23, y - 18, 7, 8, INK);
                self.rect(x + 9, y - 8, 23, 2, PLUM);
                for i in [6, 11] {
                    self.rect(x + i, y - 20, 4, 5, LEMON);
                }
                self.rect(x + 2, y - 11, 33, 2, CORAL);
                self.rect(x + 20, y - 21, 8, 4, NIGHT);
                self.rect(x + 20, y - 21, 8, 1, RED);
                self.rect(x + 31, y - 18, 3, 10, NIGHT);
                self.rect(x + 4, y - 9, 3, 5, INK);
                self.rect(x + 12, y - 9, 3, 5, INK);
                self.shape(&[(x + 35, y - 14), (160, y - 20), (160, y - 9)], LEMON);
                self.shine(x + 35, y - 14, 3, LIGHT);
                self.rect(x + 36, y - 11, 1, 2, LEMON);
            } else {
                self.rect(x + 13, y - 13, 9, 9, INK);
                self.rect(x + 14, y - 12, 7, 7, RUST);
            }
        }
        for x in [1, 11, 25, 153, 161] {
            self.pine(x, 100, 35 + grain(x, 4, 43), NIGHT);
        }
        self.reeds(55, 110, INK);
        for (x, y) in [(39, 20), (57, 24), (45, 18)] {
            self.path(&[(x - 3, y - 1), (x, y + 1), (x + 3, y - 1)], INK);
        }
        for i in 0..27 {
            self.dot(grain(1, i, 159), grain(8, i, 57) + 38, LIGHT);
        }
    }

    pub(super) fn ashore(&mut self) {
        self.lake(45, 37, 1);
        for x in [0, 11, 19, 143, 151, 158] {
            self.pine(x, 46, 13 + grain(x, 5, 23), PLUM);
        }
        for (x, y) in [(85, 12), (95, 8), (103, 10)] {
            self.path(&[(x - 3, y - 1), (x, y + 1), (x + 3, y - 1)], INK);
        }
        self.shape(
            &[
                (0, 77),
                (38, 63),
                (84, 70),
                (128, 56),
                (160, 59),
                (160, 96),
                (0, 96),
            ],
            PLUM,
        );
        for i in 0..94 {
            self.rect(
                grain(i, 6, 160),
                grain(i, 7, 22) + 74,
                3 + grain(i, 2, 11),
                1,
                [0x85506b, INK, RUST][i as usize % 3],
            );
        }
        self.oval(83, 78, 66, 7, INK);
        self.shape(
            &[
                (16, 40),
                (54, 37),
                (108, 43),
                (149, 34),
                (137, 65),
                (113, 77),
                (50, 82),
                (28, 70),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (17, 41),
                (40, 46),
                (104, 50),
                (146, 37),
                (135, 63),
                (112, 75),
                (53, 79),
                (29, 68),
            ],
            RUST,
        );
        self.shape(
            &[
                (27, 47),
                (40, 51),
                (107, 55),
                (141, 43),
                (135, 57),
                (109, 69),
                (43, 75),
            ],
            RED,
        );
        self.shape(
            &[
                (17, 41),
                (36, 41),
                (108, 46),
                (148, 34),
                (109, 54),
                (37, 49),
            ],
            INK,
        );
        for x in [48, 78, 103] {
            self.path(&[(x, 43), (x - 9, 49)], CORAL);
        }
        self.path(
            &[
                (17, 40),
                (54, 37),
                (108, 43),
                (149, 34),
                (109, 54),
                (37, 49),
                (17, 40),
            ],
            GOLD,
        );
        self.path(&[(17, 41), (37, 50), (109, 55), (148, 35)], LEMON);
        for y in [61, 68] {
            self.path(&[(36, y - 5), (109, y), (136, y - 12)], RUST);
        }
        self.shape(&[(109, 55), (148, 35), (136, 62), (112, 75)], 0x7a3449);
        self.oval(121, 56, 3, 2, NIGHT);

        // Splinters and mud mark the impact point at the bow.
        self.oval(130, 75, 16, 4, INK);
        self.path(&[(115, 75), (128, 71), (134, 72), (139, 68)], 0x8a4962);
        for i in 0..27 {
            let x = grain(i, 5, 37) + 105;
            let y = grain(6, i, 7) + 69;
            self.rect(
                x,
                y,
                grain(i, 7, 4) + 1,
                1,
                [PLUM, INK, 0xa05a67][i as usize % 3],
            );
        }
        for x in [46, 70, 93] {
            self.rect(x, 57, 4, 1, CORAL);
            self.dot(x - 1, 55, LIGHT);
            self.dot(x - 2, 54, INK);
        }
        self.path(&[(42, 69), (52, 73), (70, 72)], CORAL);
        self.path(&[(98, 68), (106, 67), (108, 65)], CORAL);

        // The cut line still hangs from its brass eyelet.
        self.oval(123, 56, 4, 4, GOLD);
        self.oval(123, 56, 3, 3, PLUM);
        self.oval(123, 56, 2, 2, NIGHT);
        let rope = [
            (123, 56),
            (117, 52),
            (114, 52),
            (111, 56),
            (110, 68),
            (104, 77),
            (86, 82),
            (80, 88),
            (57, 85),
            (44, 89),
        ];
        for (dy, c) in [(3, NIGHT), (2, RUST), (1, GOLD), (0, LIGHT)] {
            self.path(&rope.map(|(x, y)| (x, y + dy)), c);
        }
        for (x, y) in [
            (110, 63),
            (107, 72),
            (100, 78),
            (92, 80),
            (82, 85),
            (73, 87),
            (63, 86),
            (51, 87),
        ] {
            self.path(&[(x - 1, y), (x + 1, y + 2)], CORAL);
        }
        for y in [86, 89, 92] {
            self.path(&[(45, 89), (39, y)], GOLD);
        }
        self.reeds(5, 96, NIGHT);
        self.reeds(154, 100, NIGHT);
        self.pine(154, 45, 52, INK);
        self.pine(145, 44, 35, INK);
    }

    pub(super) fn beacon(&mut self) {
        self.lake(65, 40, 2);
        self.shape(&[(104, 15), (0, 9), (0, 26), (104, 19)], 0x73adb3);
        self.shape(&[(104, 16), (0, 14), (0, 23), (104, 17)], LIGHT);
        self.shape(
            &[(12, 96), (40, 78), (65, 74), (82, 62), (160, 54), (160, 96)],
            INK,
        );
        for x in (127..170).step_by(7) {
            self.pine(x, 66, 25 + grain(x, 7, 32), NIGHT);
        }
        self.shape(&[(92, 66), (98, 22), (114, 22), (121, 65)], NIGHT);
        self.shape(&[(94, 64), (99, 22), (113, 22), (117, 65)], 0x7594a7);
        self.shape(&[(94, 64), (99, 22), (104, 22), (102, 65)], LIGHT);
        for y in [28, 44] {
            self.rect(97 - (y - 28) / 8, y, 18 + (y - 28) / 4, 8, RUST);
            self.rect(97 - (y - 28) / 8, y, 7, 8, RED);
        }
        self.rect(91, 21, 30, 3, NIGHT);
        self.rect(96, 11, 20, 10, PLUM);
        self.rect(97, 12, 11, 9, GOLD);
        self.rect(110, 12, 4, 9, RED);
        self.shape(&[(92, 11), (106, 4), (119, 11)], NIGHT);
        self.path(&[(92, 11), (105, 4), (105, 1)], GOLD);
        self.shine(100, 16, 4, LIGHT);
        for x in [90, 94, 117, 121] {
            self.rect(x, 18, 1, 5, NIGHT);
        }
        self.rect(90, 18, 7, 1, PLUM);
        self.rect(116, 18, 6, 1, PLUM);
        self.rect(100, 39, 3, 4, INK);
        self.rect(99, 56, 6, 9, PLUM);
        self.rect(100, 57, 3, 5, GOLD);
        self.rect(65, 56, 25, 13, BLUE);
        self.shape(&[(61, 56), (70, 48), (84, 48), (94, 56)], RUST);
        self.path(&[(61, 56), (70, 48), (84, 48)], CORAL);
        for x in [69, 74, 83] {
            self.rect(x, 59, 3, 4, GOLD);
        }
        for i in 0..16 {
            let x = 40 + i * 7;
            let y = 87 - i + grain(6, i, 8);
            self.oval(x, y, 12, 8, 0x3b4164);
            self.oval(x + 4, y + 4, 12, 8, NIGHT);
            self.path(&[(x - 15, y), (x - 8, y - 7), (x - 4, y - 7)], TEAL);
        }
        self.path(
            &[
                (102, 66),
                (95, 67),
                (95, 69),
                (89, 69),
                (89, 71),
                (82, 71),
                (82, 73),
                (75, 73),
            ],
            0xb67355,
        );
        for (x, y) in [(52, 75), (43, 79), (64, 74), (119, 72), (89, 75)] {
            self.rect(x, y, 5, 2, TEAL);
            self.rect(x, y, 3, 1, ICE);
        }
        self.reeds(159, 94, NIGHT);
        self.reeds(12, 112, NIGHT);
    }
}
