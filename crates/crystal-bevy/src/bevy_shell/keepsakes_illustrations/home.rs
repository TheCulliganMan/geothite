use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, SNOW, TEAL, WAVE,
    grain,
};

impl Canvas {
    pub(super) fn boards(&mut self, y: i32) {
        self.rect(0, y, 160, 96 - y, INK);
        for j in 0..8 {
            let t = y + 13 * j;
            self.rect(0, t + 1, 160, 12, 0x8c4650);
            self.rect(0, t + 1, 160, 2, 0xbc5b4d);
            for i in 0..27 {
                let x = grain(i, j, 180) - 15;
                let z = t + grain(j, i, 11) + 2;
                self.rect(
                    x,
                    z,
                    grain(i, z, 25) + 1,
                    1,
                    [0x753f55, 0xbc5b4d, 0xa35153][i as usize % 3],
                );
            }
            let seam = grain(6, j, 155);
            self.rect(seam, t, 2, 13, PLUM);
            self.dot(seam - 3, t + 5, INK);
        }
    }

    pub(super) fn doorway(&mut self) {
        self.lake(48, 117, 0);
        for x in [40, 53, 70, 155] {
            self.pine(x, 48, 15 + grain(x, 16, 30), TEAL);
        }
        self.reeds(136, 64, 0x257b76);
        self.rect(0, 0, 65, 58, INK);
        for x in [1, 17, 33, 49] {
            self.rect(x, 0, 13, 60, PLUM);
            self.rect(x + 12, 0, 2, 60, RUST);
            for i in 0..5 {
                self.rect(
                    x + grain(x, i, 10),
                    grain(i, 8, 30),
                    1,
                    grain(x, i, 10) + 3,
                    0x743d51,
                );
            }
        }
        self.rect(56, 0, 13, 58, 0x743d51);
        self.rect(66, 0, 4, 58, CORAL);
        self.rect(69, 0, 2, 58, LIGHT);
        self.rect(142, 0, 18, 55, INK);
        self.rect(142, 0, 2, 55, GOLD);
        self.rect(148, 0, 2, 54, RUST);
        self.rect(45, 3, 13, 18, INK);
        self.rect(47, 3, 9, 15, RUST);
        self.oval(53, 9, 7, 7, INK);
        self.oval(54, 8, 6, 6, 0xc67644);
        self.oval(54, 7, 5, 4, GOLD);
        self.oval(56, 5, 2, 1, LIGHT);
        self.boards(54);
        self.shape(&[(70, 54), (143, 54), (69, 95), (0, 95), (0, 91)], 0xde7850);
        for y in [55, 68, 81, 94] {
            let x = 70 - (y - 55) * 2;
            self.rect(x, y, 70, 1, LEMON);
            self.rect(x, y - 1, 71, 1, RUST);
        }
        self.oval(56, 77, 56, 7, PLUM);
        self.oval(92, 71, 44, 4, PLUM);
        self.oval(49, 81, 49, 4, INK);
        self.rect(67, 55, 71, 1, LIGHT);
        self.boot(68, 68, 1);
        self.boot(31, 78, 0);
        // The back boot is already tied. Its bow casts a short shadow.
        for dy in (0..=2).rev() {
            self.path(
                &[
                    (92, 34),
                    (82, 28),
                    (80, 30),
                    (82, 34),
                    (92, 34),
                    (99, 27),
                    (104, 27),
                    (105, 30),
                    (100, 33),
                    (92, 34),
                    (95, 45),
                ]
                .map(|(x, y)| (x, y + dy)),
                [LIGHT, GOLD, NIGHT][dy as usize],
            );
        }
        self.rect(90, 33, 4, 3, LIGHT);
        // One end still loose across the porch.
        let lace = [
            (70, 59),
            (77, 66),
            (79, 79),
            (86, 85),
            (101, 86),
            (113, 81),
            (129, 82),
            (137, 86),
        ];
        self.path(&lace, NIGHT);
        for dy in 1..=2 {
            self.path(
                &lace.map(|(x, y)| (x, y - dy)),
                if dy == 1 { GOLD } else { LIGHT },
            );
        }
        self.rect(135, 84, 5, 3, NIGHT);
        self.path(
            &[
                (54, 50),
                (60, 44),
                (69, 30),
                (78, 29),
                (80, 34),
                (76, 38),
                (58, 47),
            ],
            LEMON,
        );
        for (x, y) in [(120, 52), (100, 42), (62, 13), (95, 76), (131, 59)] {
            self.dot(x, y, LIGHT);
        }
    }

    fn boot(&mut self, x: i32, y: i32, far: i32) {
        let side = if far == 0 { RED } else { 0xd54b3b };
        let at = |(u, v)| (x + u, y + v);
        self.oval(x + 28, y, 35, 4, INK);
        self.shape(
            &[
                (1, 1),
                (-1, -5),
                (0, -16),
                (-3, -44),
                (4, -49),
                (23, -48),
                (28, -44),
                (29, -30),
                (39, -19),
                (53, -17),
                (59, -12),
                (60, -1),
                (55, 2),
                (32, 3),
                (23, 0),
                (16, 3),
                (2, 3),
            ]
            .map(at),
            NIGHT,
        );
        self.shape(
            &[
                (2, -6),
                (2, -26),
                (26, -31),
                (38, -18),
                (53, -15),
                (57, -11),
                (57, -5),
                (30, -4),
                (18, -7),
            ]
            .map(at),
            RUST,
        );
        self.shape(
            &[
                (9, -12),
                (4, -36),
                (24, -38),
                (29, -24),
                (39, -17),
                (53, -15),
                (57, -9),
                (37, -8),
                (24, -11),
            ]
            .map(at),
            side,
        );
        self.oval(x + 13, y - 43, 15, 6, PLUM);
        self.rect(x - 2, y - 43, 30, 6, PLUM);
        self.oval(x + 13, y - 44, 15, 5, GOLD);
        self.oval(x + 13, y - 44, 12, 4, NIGHT);
        self.path(&[(-2, -42), (5, -39), (18, -39), (27, -42)].map(at), CORAL);
        self.shape(&[(4, -32), (11, -34), (15, -14), (4, -18)].map(at), RUST);
        self.shape(&[(2, -16), (12, -13), (19, -6), (2, -6)].map(at), INK);
        self.path(&[(6, -35), (10, -35), (13, -18), (22, -8)].map(at), CORAL);
        self.shape(
            &[
                (31, -6),
                (33, -11),
                (40, -16),
                (53, -15),
                (57, -10),
                (57, -5),
                (33, -5),
            ]
            .map(at),
            PLUM,
        );
        self.path(&[(32, -9), (41, -15), (51, -15), (56, -12)].map(at), GOLD);
        self.rect(x + 41, y - 13, 10, 2, CORAL);
        self.rect(x, y - 5, 59, 2, INK);
        self.rect(x + 1, y - 4, 54, 1, 0xdd8062);
        for i in 0..6 {
            self.rect(x + 6 + i * 3, y - 10 + (i / 2), 2, 1, CORAL);
        }
        self.path(&[(4, -31), (6, -19), (12, -17)].map(at), 0x7e3144);
        self.rect(x + 31, y - 4, 24, 1, LEMON);
        for i in 0..8 {
            self.rect(x + 2 + i * 7, y, 5, 4, NIGHT);
        }
        for (u, v) in [(15, -34), (17, -29), (20, -24), (24, -19)] {
            self.oval(x + u, y + v, 2, 2, INK);
            for delta in 0..2 {
                self.path(
                    &[
                        (u, v + delta),
                        (u + 8, v + delta - 2),
                        (u + 13, v + delta - 2),
                    ]
                    .map(at),
                    if delta == 0 { LEMON } else { GOLD },
                );
            }
        }
        // Cross-lacing, a leather pull tab, welt stitches and a rubber sole.
        for (u, v) in [(15, -34), (17, -29), (20, -24)] {
            self.path(&[(u, v + 1), (u + 11, v + 4)].map(at), RUST);
            self.path(&[(u, v), (u + 11, v + 3)].map(at), LIGHT);
            self.dot(x + u - 1, y + v, GOLD);
        }
        self.rect(x - 3, y - 48, 3, 9, NIGHT);
        self.rect(x - 2, y - 47, 1, 6, CORAL);
        for i in 0..5 {
            self.rect(x + 35 + 4 * i, y - 6, 2, 1, 0xac6a5d);
        }
        for i in 0..8 {
            self.rect(x + 2 + 7 * i, y + 1, 4, 1, PLUM);
        }
        self.path(
            &[(23, -45), (27, -43), (27, -36), (31, -27), (41, -18)].map(at),
            LEMON,
        );
    }

    pub(super) fn kitchen(&mut self, phase: usize) {
        self.lake(45, if phase == 0 { 88 } else { 120 }, phase);
        for x in [74, 88, 145] {
            self.pine(
                x,
                45,
                if phase == 0 {
                    8 + grain(x, 7, 13)
                } else {
                    15 + grain(x, 7, 20)
                },
                INK,
            );
        }
        self.rect(0, 0, 72, 68, 0x934554);
        for x in (0..72).step_by(9) {
            self.rect(x, 0, 2, 67, 0xa64b4d);
            for y in (1..67).step_by(8) {
                self.rect(x + 5, y, 1, 4, 0x733952);
                self.rect(x + 3, y + 1, 5, 1, 0x733952);
            }
        }
        for x in [68, 102, 147] {
            self.rect(x, 0, 7, 59, INK);
            self.rect(x + 6, 0, 2, 59, CORAL);
        }
        self.rect(72, 21, 77, 3, INK);
        self.rect(72, 24, 77, 1, GOLD);
        self.rect(65, 49, 92, 13, PLUM);
        self.rect(63, 49, 95, 5, INK);
        self.rect(63, 49, 92, 2, CORAL);
        self.rect(64, 49, 85, 1, LEMON);
        self.shape(&[(131, 0), (160, 0), (160, 58), (141, 55), (151, 28)], RUST);
        self.shape(
            &[
                (131, 0),
                (137, 0),
                (152, 28),
                (143, 55),
                (140, 56),
                (149, 28),
            ],
            RED,
        );
        self.path(&[(131, 0), (149, 28), (140, 55)], GOLD);
        self.path(&[(142, 0), (152, 28), (147, 55)], PLUM);
        self.rect(149, 26, 11, 4, GOLD);
        self.boards(60);
    }

    pub(super) fn phone(&mut self) {
        self.kitchen(0);
        // A potted vine on the sill.
        self.shape(&[(112, 36), (131, 36), (128, 49), (116, 49)], RUST);
        self.rect(111, 34, 22, 4, PLUM);
        self.rect(112, 34, 19, 2, CORAL);
        self.rect(115, 38, 3, 9, RED);
        for (x, y) in [(114, 24), (125, 18), (132, 27), (129, 30), (119, 29)] {
            self.path(&[(122, 35), (x, y)], INK);
            self.oval(x, y, 4, 3, 0x23615d);
            self.oval(x - 1, y - 2, 3, 2, 0x81b957);
            self.rect(x - 2, y - 3, 3, 1, LEMON);
        }
        self.pages(95, 55, 78, 43);
        for i in 0..7 {
            self.oval(105, 65 + 4 * i, 1, 1, RED);
            self.rect(110, 65 + 4 * i, 12 + grain(i, 8, 8), 1, 0xb48067);
            self.rect(140, 65 + 4 * i, 14 + grain(i, 3, 8), 1, 0xb48067);
        }
        self.rect(112, 58, 6, 12, RED);
        self.rect(113, 58, 1, 11, CORAL);
        // Bakelite case and rotary dial.
        self.oval(43, 68, 39, 7, INK);
        self.rect(16, 12, 59, 54, INK);
        self.rect(20, 10, 52, 58, INK);
        self.rect(20, 11, 51, 53, 0x124750);
        self.rect(24, 12, 46, 48, 0x128770);
        self.rect(27, 11, 40, 3, 0x92e3a0);
        self.rect(67, 16, 3, 39, 0x5ac783);
        for y in [16, 57] {
            self.oval(65, y, 1, 1, 0x027071);
            self.dot(65, y - 1, ICE);
        }
        self.oval(51, 39, 18, 18, 0x174350);
        self.oval(51, 37, 17, 17, 0x67c494);
        self.oval(51, 37, 16, 16, 0xe0e5ae);
        self.oval(51, 37, 10, 10, 0x267664);
        self.oval(51, 37, 8, 8, LIGHT);
        self.oval(51, 37, 5, 5, 0xe6b85c);
        for (x, y) in [
            (62, 31),
            (57, 26),
            (50, 24),
            (43, 27),
            (39, 32),
            (38, 39),
            (41, 45),
            (47, 49),
            (54, 50),
            (60, 46),
        ] {
            self.oval(x, y, 2, 2, 0x174350);
        }
        self.rect(58, 40, 10, 3, INK);
        self.rect(58, 40, 9, 1, LIGHT);
        // The receiver flares at both ends. The curled cord returns under the box.
        self.shape(
            &[
                (18, 7),
                (32, 6),
                (37, 10),
                (38, 20),
                (35, 24),
                (24, 24),
                (23, 48),
                (35, 48),
                (38, 60),
                (35, 65),
                (17, 66),
                (10, 60),
                (6, 45),
                (6, 28),
                (10, 13),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (17, 9),
                (32, 8),
                (35, 10),
                (36, 21),
                (22, 22),
                (20, 48),
                (35, 50),
                (35, 62),
                (17, 63),
                (12, 57),
                (8, 41),
                (9, 23),
                (13, 13),
            ],
            0x155e58,
        );
        self.shape(
            &[
                (17, 9),
                (28, 8),
                (30, 18),
                (19, 19),
                (16, 40),
                (18, 50),
                (31, 51),
                (30, 59),
                (17, 60),
                (11, 53),
                (9, 31),
                (12, 17),
            ],
            0x219a6c,
        );
        self.path(
            &[
                (29, 8),
                (17, 9),
                (12, 16),
                (9, 26),
                (10, 45),
                (13, 54),
                (18, 60),
            ],
            ICE,
        );
        self.rect(13, 21, 3, 18, 0x8ede9b);
        self.rect(17, 11, 9, 2, LIGHT);
        self.rect(17, 52, 10, 2, 0x88d892);
        self.rect(30, 9, 2, 11, 0x0f4241);
        self.rect(30, 50, 2, 12, 0x0f4241);
        for i in 0..17 {
            let x = 19 + i * 3;
            let y = 66 + i * (16 - i) / 4;
            self.oval(x, y, 4, 4, NIGHT);
            self.oval(x, y, 3, 3, 0x267461);
            self.oval(x, y, 2, 2, NIGHT);
            self.rect(x - 2, y - 3, 4, 1, ICE);
        }
        self.shine(57, 22, 2, LIGHT);
    }

    pub(super) fn supper(&mut self) {
        self.kitchen(2);
        // The old tabletop set, tuning light still on.
        self.path(&[(50, 37), (24, 2)], NIGHT);
        self.path(&[(51, 37), (25, 2)], CORAL);
        self.oval(24, 2, 2, 2, INK);
        self.oval(41, 68, 37, 6, PLUM);
        self.rect(7, 31, 68, 37, NIGHT);
        self.rect(11, 28, 60, 42, NIGHT);
        self.rect(9, 32, 62, 32, RUST);
        self.rect(12, 30, 57, 33, RED);
        self.rect(13, 30, 55, 2, CORAL);
        self.rect(10, 34, 2, 27, CORAL);
        self.rect(14, 35, 31, 25, INK);
        for i in 0..7 {
            self.rect(15, 37 + i * 3, 29, 1, 0xb95f55);
            self.rect(16, 37 + i * 3, 17, 1, CORAL);
        }
        self.rect(48, 35, 19, 10, PLUM);
        self.rect(49, 36, 17, 7, GOLD);
        for x in (51..66).step_by(3) {
            self.rect(x, 36, 1, 3, RUST);
        }
        self.rect(60, 35, 2, 9, LIGHT);
        for x in [53, 63] {
            self.oval(x, 54, 5, 5, PLUM);
            self.oval(x, 52, 4, 4, GOLD);
            self.oval(x - 1, 51, 2, 2, LIGHT);
        }
        self.shine(60, 39, 1, LIGHT);
        // A spoon, a folded check napkin, and a hot bowl of stew.
        self.shape(&[(0, 74), (43, 67), (84, 95), (0, 95)], RED);
        for x in (0..73).step_by(9) {
            self.path(&[(x, 75), (x + 20, 95)], RUST);
        }
        self.path(&[(0, 76), (43, 69), (75, 91)], LIGHT);
        self.oval(19, 82, 10, 5, BLUE);
        self.oval(19, 80, 10, 4, SNOW);
        self.oval(20, 80, 7, 3, TEAL);
        self.shape(&[(25, 80), (55, 84), (58, 88), (51, 89), (25, 82)], ICE);
        self.path(&[(25, 80), (55, 84), (58, 87)], SNOW);
        self.oval(105, 89, 43, 6, INK);
        self.oval(105, 86, 25, 6, TEAL);
        self.oval(105, 63, 41, 26, TEAL);
        self.oval(101, 62, 37, 25, WAVE);
        self.oval(97, 62, 33, 23, ICE);
        self.path(
            &[
                (66, 72),
                (78, 80),
                (95, 85),
                (115, 85),
                (132, 79),
                (143, 72),
            ],
            0x26758b,
        );
        self.path(&[(72, 74), (84, 81), (93, 83)], SNOW);
        self.oval(105, 62, 41, 14, SNOW);
        self.oval(105, 62, 37, 11, 0x8f3545);
        self.oval(105, 64, 36, 9, 0xdf5f38);
        for i in 0..39 {
            let x = grain(i, 2, 52) + 79;
            let y = grain(i, 5, 13) + 57;
            let c = [GOLD, 0x70a745, RUST, CORAL, 0xffaf45][i as usize % 5];
            self.oval(x, y, grain(i, 3, 4) + 1, 2, c);
            self.rect(
                x - 1,
                y - 2,
                3,
                1,
                if c == 0x70a745 { 0xb9d74c } else { LEMON },
            );
        }
        for (x, t) in [(87, 30), (99, 15), (119, 24)] {
            for y in t..53 {
                let offset = ((y as f64 * 0.33).sin() * 3.0) as i32;
                if y > t + 4 || y % 2 == 0 {
                    self.rect(
                        x + offset,
                        y,
                        1 + (y - t) / 14,
                        1,
                        if y < t + 10 { ICE } else { LIGHT },
                    );
                }
            }
        }
        self.shine(72, 69, 2, LIGHT);
    }
}
