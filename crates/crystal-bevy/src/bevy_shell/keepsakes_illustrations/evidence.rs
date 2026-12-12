use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, SNOW, TEAL, WAVE,
    grain,
};

impl Canvas {
    pub(super) fn pages(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let center = x + w / 2;
        self.rect(x - 4, y + 3, w + 8, h + 5, NIGHT);
        self.rect(x - 2, y + 1, w + 4, h + 5, RUST);
        for (a, b) in [(x, center), (center, x + w)] {
            let mid = (a + b) / 2;
            for j in (0..6).rev() {
                let top = y + j;
                self.shape(
                    &[
                        (a, top + 5),
                        (mid - 6, top),
                        (mid + 6, top),
                        (b, top + 5),
                        (b, top + h),
                        (mid + 6, top + h - 4),
                        (mid - 6, top + h - 4),
                        (a, top + h),
                    ],
                    [LIGHT, LEMON, 0xd8985e, LEMON, 0xb86142, GOLD][j as usize],
                );
            }
        }
        self.rect(center - 2, y + 5, 4, h - 4, 0xeab46a);
        self.rect(center, y + 5, 1, h, 0xb06255);
    }

    fn pencil(&mut self, x: i32, y: i32) {
        let at = |(u, v)| (x + u, y + v);
        self.shape(
            &[(0, 0), (3, -10), (35, -42), (42, -35), (10, -3)].map(at),
            INK,
        );
        self.shape(&[(1, -2), (4, -10), (10, -4)].map(at), GOLD);
        self.shape(&[(0, 0), (1, -5), (4, -2)].map(at), INK);
        self.shape(&[(4, -10), (35, -41), (41, -35), (10, -4)].map(at), RED);
        self.path(&[(4, -10), (35, -41)].map(at), LEMON);
        self.path(&[(6, -8), (36, -38)].map(at), CORAL);
        self.path(&[(9, -5), (38, -34)].map(at), RUST);
        self.shape(&[(30, -36), (33, -39), (39, -33), (36, -30)].map(at), TEAL);
        self.path(&[(31, -37), (34, -34)].map(at), SNOW);
    }

    pub(super) fn case(&mut self) {
        self.boards(-2);
        self.oval(79, 86, 74, 8, NIGHT);
        self.rect(16, 6, 128, 80, INK);
        self.rect(19, 3, 122, 87, 0x144256);
        self.rect(18, 6, 124, 78, TEAL);
        self.rect(20, 5, 120, 4, WAVE);
        self.rect(21, 9, 118, 2, ICE);
        self.rect(24, 12, 112, 63, NIGHT);
        self.rect(26, 14, 108, 58, BLUE);
        for x in (24..135).step_by(16) {
            self.shape(&[(x, 16), (x + 7, 25), (x + 14, 16)], INK);
            self.shape(&[(x, 70), (x + 7, 57), (x + 14, 70)], INK);
        }
        for x in [16, 129] {
            self.rect(x, 6, 14, 12, RUST);
            self.rect(x + 1, 6, 12, 8, GOLD);
            self.rect(x + 1, 6, 11, 2, LEMON);
            self.oval(x + 7, 11, 1, 1, INK);
            self.rect(x, 75, 14, 10, PLUM);
            self.rect(x + 1, 74, 12, 8, CORAL);
            self.rect(x + 1, 74, 12, 2, GOLD);
            self.oval(x + 7, 79, 1, 1, INK);
        }
        for (x, y) in [(30, 30), (113, 49), (110, 22), (51, 60)] {
            self.path(&[(x, y), (x + 6, y - 3), (x + 15, y - 2)], PLUM);
        }
        self.oval(80, 42, 41, 29, INK);
        self.oval(80, 42, 31, 29, NIGHT);
        self.egg(80, 42, 22);
        self.rect(23, 72, 113, 4, TEAL);
        self.rect(29, 74, 100, 1, ICE);
        self.rect(55, 78, 50, 14, NIGHT);
        self.rect(62, 80, 36, 6, 0x763747);
        self.rect(56, 83, 4, 7, BLUE);
        self.rect(100, 83, 4, 7, BLUE);
        self.rect(60, 87, 40, 2, TEAL);
        self.rect(62, 87, 26, 1, WAVE);
        for x in [55, 99] {
            self.rect(x, 76, 6, 7, PLUM);
            self.rect(x, 76, 5, 4, CORAL);
            self.rect(x, 76, 5, 1, LEMON);
        }
        for x in [42, 108] {
            self.rect(x, 70, 10, 12, NIGHT);
            self.rect(x + 1, 71, 8, 9, GOLD);
            self.rect(x + 1, 72, 8, 3, LEMON);
            self.rect(x + 3, 75, 4, 2, RUST);
        }
        // Two knocks on the lining.
        for x in [0, 6] {
            self.path(
                &[(110 + x, 29), (114 + x, 34), (114 + x, 39), (111 + x, 43)],
                ICE,
            );
            self.path(
                &[(50 - x, 44), (47 - x, 49), (47 - x, 54), (51 - x, 58)],
                ICE,
            );
        }
        self.shine(72, 26, 2, SNOW);
        self.shine(128, 7, 1, LIGHT);
    }

    pub(super) fn pump(&mut self) {
        self.boards(-3);
        self.pages(24, 8, 117, 75);
        for i in 0..9 {
            self.rect(92, 23 + i * 5, 36 + grain(i, 1, 8), 1, 0xe3ad77);
        }
        {
            self.oval(111, 41, 18, 15, TEAL);
            self.oval(111, 41, 16, 14, LIGHT);
            self.oval(110, 42, 10, 8, TEAL);
            self.oval(110, 42, 9, 7, LIGHT);
            self.path(&[(107, 24), (114, 29), (110, 31), (112, 34)], TEAL);
            self.path(&[(102, 39), (97, 38), (96, 42), (101, 42)], TEAL);
            self.path(&[(111, 51), (117, 51), (119, 55), (123, 55)], TEAL);
        }
        // Split bronze collar. The bore leaves the paper visible.
        self.oval(48, 48, 38, 34, PLUM);
        self.oval(48, 45, 37, 33, RUST);
        self.oval(48, 40, 37, 32, NIGHT);
        self.oval(48, 40, 36, 31, LEMON);
        self.oval(48, 41, 36, 30, 0xb85c38);
        self.oval(48, 39, 35, 30, GOLD);
        self.oval(48, 39, 30, 26, 0xc27143);
        self.oval(48, 40, 29, 26, 0xf19d46);
        self.oval(48, 40, 22, 19, LEMON);
        self.oval(48, 39, 21, 18, INK);
        self.oval(48, 42, 20, 15, 0x8d4543);
        self.oval(48, 45, 19, 12, 0xdba154);
        self.oval(48, 47, 16, 10, LIGHT);
        for (x, y) in [
            (21, 38),
            (28, 55),
            (48, 63),
            (68, 55),
            (75, 38),
            (28, 23),
            (68, 23),
        ] {
            self.oval(x, y, 3, 3, LEMON);
            self.oval(x, y - 1, 3, 3, RUST);
            self.oval(x, y, 2, 2, INK);
        }
        for (x, y) in [
            (23, 22),
            (33, 18),
            (17, 36),
            (64, 48),
            (38, 61),
            (65, 62),
            (23, 44),
            (51, 63),
            (75, 27),
        ] {
            self.rect(x, y, 3, 1, LEMON);
            self.dot(x + 2, y + 1, RUST);
        }
        for x in [23, 32, 38, 54, 66] {
            let y = 67 - (x - 45_i32).abs() / 4;
            self.rect(x, y, 2, 6, 0x9c473e);
            self.rect(x + 2, y, 1, 6, CORAL);
        }
        self.oval(48, 15, 5, 4, RUST);
        self.oval(48, 15, 3, 2, GOLD);
        self.shape(
            &[
                (45, 8),
                (50, 12),
                (47, 15),
                (51, 19),
                (48, 23),
                (51, 23),
                (55, 18),
                (51, 14),
                (54, 12),
                (49, 8),
            ],
            NIGHT,
        );
        self.path(&[(50, 8), (55, 12), (52, 14), (56, 18)], LIGHT);
        self.shine(22, 20, 2, LIGHT);
        self.pencil(103, 85);
    }

    pub(super) fn ledger(&mut self) {
        // The North Star over Ely. Broken vertical folds give the aurora depth
        // while the row of spruce silhouettes grounds the open book.
        self.rect(0, 0, 160, 36, NIGHT);
        for x in 0..160 {
            let wave = (x as f64 / 15.0).sin() * 5.0 + (x as f64 / 6.0).cos() * 2.0;
            let low = 15 + wave as i32;
            self.rect(x, low - 7, 1, 35, BLUE);
            self.rect(x, low + 2, 1, 16, TEAL);
            let high = low - 4 - grain(x, 3, 9);
            self.rect(
                x,
                high,
                1,
                low - high,
                if x % 4 == 0 { 0x297589 } else { 0x246082 },
            );
            self.rect(x, low - 4 - grain(x, 9, 4), 1, 7, 0x27a394);
            self.rect(x, low + 1, 1, 2, ICE);
        }
        for i in 0..39 {
            self.dot(grain(i, 7, 160), grain(9, i, 21), SNOW);
        }
        for x in (0..163).step_by(5) {
            self.pine(x, 39, 12 + grain(x, 3, 14), NIGHT);
        }
        self.shine(79, 10, 6, GOLD);
        self.shine(79, 10, 3, LIGHT);
        self.boards(36);
        self.pages(19, 20, 122, 63);
        self.shape(&[(80, 24), (85, 23), (88, 92), (84, 88), (80, 93)], RUST);
        self.rect(81, 24, 2, 63, RED);
        self.rect(81, 81, 4, 1, LEMON);
        self.rect(81, 83, 4, 1, LEMON);
        for x in [21, 75, 89, 137] {
            self.rect(x, 29, 1, 48, GOLD);
        }
        for (x, y) in [(48, 35), (112, 35)] {
            self.oval(x, y, 7, 7, 0xcc7341);
            self.oval(x, y, 6, 6, GOLD);
            self.shine(x, y, 4, LIGHT);
            for line in 0..3 {
                let t = y + 12 + line * 10;
                self.oval(x - 17, t, 3, 3, RED);
                self.oval(x - 17, t, 1, 1, LEMON);
                self.rect(x - 12, t + 3, 32, 1, 0xe6b271);
                for j in 0..grain(x, line, 9) + 16 {
                    self.rect(x - 12 + j, t - grain(j + x, t, 4), 1, 2, BLUE);
                }
            }
        }
        // A white quill with a blue edge, poised above the last line.
        self.oval(146, 77, 12, 7, NIGHT);
        self.rect(138, 62, 17, 15, INK);
        self.rect(141, 63, 5, 14, TEAL);
        self.rect(138, 72, 17, 1, GOLD);
        self.rect(138, 74, 17, 1, RUST);
        self.oval(146, 61, 9, 3, ICE);
        self.oval(146, 61, 7, 2, NIGHT);
        self.shape(
            &[
                (106, 68),
                (118, 47),
                (123, 29),
                (135, 14),
                (153, 4),
                (149, 24),
                (137, 41),
                (122, 47),
            ],
            TEAL,
        );
        self.shape(
            &[
                (111, 60),
                (118, 47),
                (124, 29),
                (136, 14),
                (153, 4),
                (145, 25),
                (134, 39),
                (122, 44),
            ],
            SNOW,
        );
        for i in 0..4 {
            self.path(&[(124 + i * 5, 42 - 6 * i), (133 + i * 5, 39 - 6 * i)], ICE);
        }
        self.path(&[(107, 66), (135, 27), (151, 7)], WAVE);
        self.path(&[(105, 69), (111, 59)], INK);
        self.shine(26, 14, 2, LIGHT);
        self.shine(139, 12, 1, LIGHT);
    }

    pub(super) fn lantern(&mut self) {
        self.lake(59, 119, 2);
        for x in (70..160).step_by(8) {
            self.pine(x, 62, 15 + grain(x, 8, 28), INK);
        }
        self.rect(0, 0, 19, 96, NIGHT);
        self.rect(15, 0, 5, 96, PLUM);
        self.rect(0, 0, 160, 6, NIGHT);
        self.rect(4, 0, 5, 90, 0x462e4c);
        for x in [79, 104, 114, 147] {
            self.oval(x, 3, 2, 2, PLUM);
            self.dot(x, 2, CORAL);
        }
        self.shape(&[(112, 6), (160, 6), (160, 12), (137, 12), (89, 52)], INK);
        self.boards(77);
        self.rect(0, 59, 160, 6, INK);
        self.rect(0, 59, 75, 1, GOLD);
        for x in [12, 27, 103, 118, 145] {
            self.rect(x, 64, 5, 13, NIGHT);
        }
        self.oval(62, 82, 45, 7, INK);
        self.oval(62, 78, 34, 7, CORAL);
        self.oval(62, 78, 26, 5, GOLD);
        self.path(
            &[
                (39, 41),
                (34, 31),
                (37, 15),
                (45, 8),
                (61, 3),
                (77, 8),
                (86, 19),
                (87, 32),
                (82, 41),
            ],
            CORAL,
        );
        self.path(
            &[
                (40, 41),
                (35, 31),
                (38, 15),
                (46, 8),
                (62, 3),
                (78, 8),
                (87, 19),
                (88, 32),
                (83, 41),
            ],
            PLUM,
        );
        // The glow is clustered into hot glass, a bright wick and outer brass.
        self.oval(61, 51, 23, 28, PLUM);
        self.oval(61, 51, 21, 27, RED);
        self.oval(61, 51, 18, 26, CORAL);
        self.oval(61, 51, 15, 24, GOLD);
        self.oval(61, 52, 12, 21, LEMON);
        self.shape(
            &[
                (61, 63),
                (54, 57),
                (55, 51),
                (61, 43),
                (62, 37),
                (68, 50),
                (67, 58),
            ],
            LIGHT,
        );
        for x in [34, 82] {
            self.rect(x, 33, 6, 37, PLUM);
            self.rect(x + 2, 34, 3, 36, CORAL);
            self.rect(x + 3, 35, 2, 34, LEMON);
        }

        self.path(&[(51, 37), (48, 45), (48, 56)], LIGHT);
        self.path(&[(76, 45), (76, 55), (74, 61)], LIGHT);
        self.path(&[(40, 33), (80, 68)], RUST);
        self.path(&[(82, 32), (42, 69)], RUST);
        self.rect(48, 18, 27, 12, INK);
        self.rect(50, 18, 22, 11, RUST);
        for x in [53, 59, 65] {
            self.rect(x, 21, 3, 6, NIGHT);
        }
        self.oval(61, 32, 23, 5, RUST);
        self.oval(61, 30, 22, 4, GOLD);
        self.oval(61, 29, 16, 2, LEMON);
        self.rect(49, 17, 24, 2, GOLD);
        self.oval(61, 76, 28, 6, PLUM);
        self.oval(61, 74, 27, 6, RUST);
        self.rect(37, 67, 48, 10, RUST);
        self.oval(61, 67, 24, 4, CORAL);
        self.rect(40, 68, 32, 10, CORAL);
        self.rect(43, 68, 15, 10, GOLD);
        self.rect(38, 67, 45, 2, LEMON);
        self.path(&[(57, 76), (58, 70), (64, 70)], PLUM);
        self.rect(58, 73, 4, 1, PLUM);
        self.shine(45, 35, 2, LIGHT);
        self.shine(73, 63, 2, LEMON);
        for (x, y) in [(17, 33), (101, 55), (30, 70), (91, 22), (42, 55)] {
            self.dot(x, y, LIGHT);
        }
    }

    pub(super) fn cave(&mut self, h: i32) {
        self.rect(0, 0, 160, 96, NIGHT);
        for (i, c) in [TEAL, BLUE, INK, NIGHT].into_iter().enumerate() {
            let side = 55 - i as i32 * 15;
            for x in 0..160 {
                let t = ((x - 81_i32).abs() - side).max(0);
                let width = h - 4 * t + grain(x / 5, i as i32, 20);
                self.rect(x, 0, 1, h - width, c);
                if i == 0 {
                    self.rect(x, (h - width).max(0), 1, width, c);
                }
            }
        }
        for i in 0..18 {
            let x = grain(i, 1, 160);
            let y = grain(2, i, h);
            self.path(&[(x, y), (x - 6, y - 5), (x - 11, y - 5)], BLUE);
        }
        self.rect(0, h, 160, 96 - h, 0x1a2c54);
        for i in 0..210 {
            let x = grain(3, i, 160);
            let y = grain(i, 6, 96 - h) + h;
            self.rect(
                x,
                y,
                grain(i, 5, 15) + 2,
                1,
                if (x - 80).abs() < 18 && i % 3 == 0 {
                    ICE
                } else if i % 2 == 0 {
                    TEAL
                } else {
                    BLUE
                },
            );
        }
    }

    pub(super) fn ladder(&mut self) {
        self.cave(65);
        // A small miner's light is visible in the far tunnel.
        self.oval(80, 52, 26, 29, BLUE);
        self.oval(80, 52, 24, 27, 0x504268);
        self.oval(80, 52, 19, 22, 0x8c4a65);
        self.oval(80, 52, 14, 17, 0xb9514e);
        self.oval(80, 52, 10, 12, CORAL);
        self.oval(80, 52, 7, 7, GOLD);
        self.shine(80, 52, 5, LIGHT);
        self.rect(57, 64, 42, 6, INK);
        self.shape(
            &[
                (50, 66),
                (50, 32),
                (56, 24),
                (66, 17),
                (94, 17),
                (107, 27),
                (110, 67),
                (102, 67),
                (102, 30),
                (93, 23),
                (68, 23),
                (57, 33),
                (58, 67),
            ],
            NIGHT,
        );
        self.path(
            &[(56, 64), (56, 35), (69, 22), (91, 22), (103, 31), (104, 63)],
            RUST,
        );
        self.path(&[(55, 62), (55, 41), (61, 31)], CORAL);
        self.path(&[(102, 44), (102, 63)], GOLD);
        for x in [64, 72, 88, 95] {
            self.rect(x, 21, 2, 8, PLUM);
            self.dot(x, 28, WAVE);
        }
        self.rect(61, 64, 26, 1, GOLD);
        self.rect(69, 63, 15, 1, LIGHT);
        for i in 0..17 {
            let spread = 3 + grain(i, 5, 17);
            self.rect(
                80 - spread,
                69 + i * 2,
                2 * spread,
                1,
                if i % 2 == 0 { CORAL } else { GOLD },
            );
        }
        self.shape(&[(0, 1), (160, 1), (160, 11), (0, 23)], NIGHT);
        self.path(&[(0, 22), (160, 10)], TEAL);
        self.shape(&[(22, 0), (45, 0), (35, 85), (17, 88)], NIGHT);
        self.path(&[(43, 12), (34, 81)], 0x4b6486);
        self.shape(&[(36, 45), (57, 12), (65, 12), (36, 66)], INK);
        self.path(&[(35, 66), (65, 12)], RUST);
        for x in [48, 96] {
            self.rect(x, 0, 3, 54, INK);
            self.rect(x, 16, 1, 35, TEAL);
            self.rect(x - 2, 53, 7, 3, BLUE);
        }
        for (x, y) in [(47, 73), (97, 82)] {
            self.oval(x, y, 13, 3, WAVE);
            self.oval(x, y, 12, 2, BLUE);
            self.oval(x, y, 6, 1, ICE);
            self.dot(x, y - 5, ICE);
        }
        for i in 0..7 {
            let y = 4 + 13 * i;
            let x = 138 - y / 3;
            self.shape(
                &[(x, y), (x + 31, y - 6), (x + 31, y - 1), (x, y + 6)],
                NIGHT,
            );
            self.path(&[(x + 1, y), (x + 31, y - 6)], WAVE);
            self.path(&[(x + 1, y + 1), (x + 18, y - 2)], ICE);
            self.path(&[(x + 1, y + 2), (x + 31, y - 4)], BLUE);
            self.path(&[(x + 1, y + 4), (x + 31, y - 2)], TEAL);
        }
        for x in [135, 168] {
            self.shape(&[(x, 0), (x + 11, 0), (x - 17, 89), (x - 27, 89)], NIGHT);
            self.shape(&[(x + 2, 0), (x + 7, 0), (x - 21, 87), (x - 26, 87)], TEAL);
            self.path(&[(x + 2, 0), (x - 26, 87)], ICE);
            for i in 0..6 {
                self.rect(x + 1 - 4 * i, 8 + i * 13, 4, 3, BLUE);
            }
            for i in 0..5 {
                self.rect(x - 3 - 4 * i, 19 + i * 13, 3, 2, WAVE);
            }
            self.rect(x - 32, 89, 27, 1, ICE);
            self.rect(x - 26, 91, 11, 1, WAVE);
        }
    }
}
