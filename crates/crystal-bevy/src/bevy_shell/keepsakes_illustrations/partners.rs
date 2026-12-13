use super::{CORAL, Canvas, GOLD, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, TEAL, grain};

impl Canvas {
    pub(super) fn station(&mut self) {
        self.lake(48, 35, 0);
        for x in [6, 19, 39, 50, 106, 126, 145, 159] {
            self.pine(x, 48, 12 + grain(x, 19, 17), TEAL);
        }
        // An arched station window behind the workbench.
        for x in 0..160 {
            let d = (x - 80_i32).abs();
            let h = d * d / 196;
            self.rect(x, 0, 1, h, PLUM);
            self.rect(x, h, 1, 4, RUST);
            self.dot(x, h + 4, GOLD);
        }
        for x in [0, 49, 104, 156] {
            self.rect(x, 0, 5, 67, PLUM);
            self.rect(x + 4, 0, 2, 67, CORAL);
        }
        for x in [49, 104] {
            self.oval(x + 2, 16, 2, 2, INK);
            self.dot(x + 2, 15, CORAL);
        }
        self.rect(0, 53, 160, 16, RUST);
        self.rect(0, 53, 160, 2, GOLD);
        self.boards(65);
        for x in 0..160 {
            for y in 66..96 {
                if (x + 2 * y) % 89 < 41 {
                    self.dot(
                        x,
                        y,
                        if y % 13 == 0 {
                            RUST
                        } else if y % 13 == 1 {
                            GOLD
                        } else {
                            0xd87751
                        },
                    );
                }
            }
        }
    }

    pub(super) fn partners(&mut self) {
        self.station();
        for x in [29, 80, 131] {
            self.oval(x, 78, 26, 6, PLUM);
        }
        self.pouchid();
        self.birchit();
        self.kindlit();
        // The same warm rim and cool reflected light connect the trio.
        self.path(&[(11, 37), (18, 32), (26, 29), (32, 29)], LIGHT);
        self.path(&[(12, 57), (15, 62), (20, 65)], 0x69c985);
        self.path(&[(43, 43), (44, 51), (42, 56)], 0x98de68);
        self.path(&[(63, 31), (63, 24), (65, 25)], GOLD);
        self.path(&[(89, 57), (95, 54), (101, 56), (104, 60)], LEMON);
        self.path(&[(139, 34), (143, 39), (144, 44)], LEMON);
        // Bright pupils and cheek markings survive at one LCD pixel.
        for (x, y) in [(20, 57), (36, 57), (63, 51), (90, 51), (113, 49), (136, 49)] {
            self.rect(x - 1, y, 3, 1, CORAL);
        }
        for (x, y) in [(117, 65), (132, 65), (67, 75), (86, 75)] {
            for dx in [-2, 1] {
                self.rect(x + dx, y, 1, 2, 0xc98058);
            }
        }
        self.rect(122, 55, 5, 3, NIGHT);
        self.rect(123, 55, 3, 2, LIGHT);
        self.dot(124, 56, GOLD);
        for (x, y) in [(21, 24), (61, 9), (138, 18), (39, 18), (110, 36), (45, 86)] {
            self.shine(x, y, 1, LIGHT);
        }
    }

    fn eye(&mut self, x: i32, y: i32) {
        self.oval(x, y, 2, 4, NIGHT);
        self.dot(x - 1, y - 2, LIGHT);
        self.dot(x, y - 2, LIGHT);
        self.dot(x, y + 2, 0x924853);
    }

    fn pouchid(&mut self) {
        // Strong yellow pouch folded between two leaves.
        for x in [17, 40] {
            self.oval(x, 75, 6, 4, NIGHT);
            self.oval(x, 74, 5, 3, GOLD);
            self.rect(x - 3, 73, 5, 2, LEMON);
        }
        self.shape(
            &[
                (4, 63),
                (9, 51),
                (24, 40),
                (37, 28),
                (47, 40),
                (52, 54),
                (50, 65),
                (43, 73),
                (16, 74),
                (7, 69),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (6, 63),
                (10, 51),
                (26, 41),
                (39, 31),
                (47, 45),
                (49, 59),
                (43, 69),
                (29, 72),
                (14, 71),
            ],
            0x186454,
        );
        self.shape(&[(7, 61), (11, 51), (29, 40), (17, 59), (18, 68)], 0x58ab55);
        self.path(&[(9, 62), (11, 54), (22, 45)], 0xb4d954);
        self.oval(29, 56, 16, 17, INK);
        self.oval(29, 57, 14, 15, 0xf09036);
        self.oval(31, 57, 12, 14, 0xffd353);
        self.oval(30, 65, 7, 5, LEMON);
        self.eye(25, 53);
        self.eye(36, 52);
        self.rect(28, 58, 6, 2, NIGHT);
        self.rect(29, 60, 4, 2, RED);
        self.shape(
            &[
                (27, 73),
                (31, 63),
                (43, 53),
                (44, 39),
                (51, 49),
                (53, 63),
                (46, 72),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (30, 71),
                (33, 63),
                (45, 53),
                (46, 44),
                (50, 52),
                (51, 62),
                (45, 70),
            ],
            0x2b9154,
        );
        self.shape(
            &[(31, 70), (36, 64), (46, 56), (50, 55), (46, 65)],
            0x136254,
        );
        self.path(&[(32, 65), (45, 54), (46, 47)], 0xa6dc5e);
        // The hood bends forward above the face.
        self.shape(
            &[
                (8, 44),
                (15, 34),
                (25, 28),
                (33, 27),
                (40, 30),
                (45, 38),
                (46, 51),
                (38, 46),
                (26, 41),
                (15, 42),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (11, 42),
                (18, 34),
                (27, 29),
                (34, 29),
                (39, 32),
                (43, 41),
                (44, 48),
                (34, 42),
                (25, 39),
            ],
            LIGHT,
        );
        self.shape(
            &[
                (16, 40),
                (25, 34),
                (32, 33),
                (38, 37),
                (43, 45),
                (32, 38),
                (25, 37),
            ],
            GOLD,
        );
    }

    fn kindlit(&mut self) {
        // Ember-tipped ear tufts, a little soot bobtail and broad snowshoe paws.
        self.oval(104, 58, 8, 8, NIGHT);
        self.oval(104, 57, 6, 6, PLUM);
        self.oval(103, 60, 4, 4, GOLD);
        self.oval(85, 62, 23, 16, NIGHT);
        self.oval(85, 62, 21, 14, RED);
        self.oval(88, 60, 17, 12, 0xf69a47);
        self.shape(&[(96, 60), (101, 64), (102, 73), (97, 68)], INK);
        self.oval(78, 62, 13, 13, RUST);
        self.shape(&[(66, 55), (93, 55), (90, 64), (81, 74), (72, 67)], LIGHT);
        for x in [69, 87] {
            self.oval(x, 71, 7, 10, 0xe46735);
            self.oval(x, 76, 8, 5, NIGHT);
            self.oval(x, 75, 7, 4, 0x554157);
            self.rect(x, 73, 5, 1, 0x916371);
            for u in [-2, 2] {
                self.rect(x + u, 77, 1, 3, NIGHT);
            }
        }
        for x in [63, 90] {
            self.shape(
                &[
                    (x - 3, 29),
                    (x - 4, 24),
                    (x + 2, 17),
                    (x + 1, 12),
                    (x + 6, 14),
                    (x + 5, 20),
                    (x + 8, 19),
                    (x + 5, 26),
                    (x + 1, 30),
                ],
                RED,
            );
            self.shape(
                &[
                    (x - 2, 28),
                    (x + 3, 17),
                    (x + 3, 22),
                    (x + 6, 21),
                    (x + 2, 28),
                ],
                GOLD,
            );
            self.rect(x + 1, 24, 2, 4, LEMON);
        }
        self.shape(
            &[
                (58, 42),
                (60, 23),
                (72, 32),
                (82, 31),
                (94, 22),
                (98, 43),
                (94, 55),
                (84, 62),
                (71, 63),
                (59, 55),
            ],
            NIGHT,
        );
        self.shape(&[(61, 38), (62, 29), (68, 35)], LIGHT);
        self.shape(&[(87, 34), (93, 28), (95, 39)], LIGHT);
        self.shape(
            &[
                (58, 42),
                (65, 35),
                (73, 32),
                (83, 33),
                (92, 37),
                (99, 45),
                (98, 50),
                (101, 52),
                (94, 57),
                (83, 61),
                (70, 61),
                (58, 56),
                (54, 51),
                (57, 50),
                (55, 46),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (60, 42),
                (67, 35),
                (75, 33),
                (85, 35),
                (92, 39),
                (97, 46),
                (95, 50),
                (98, 52),
                (88, 58),
                (76, 60),
                (63, 56),
                (57, 52),
                (60, 50),
                (57, 46),
            ],
            0xf09745,
        );
        self.shape(
            &[
                (58, 47),
                (65, 45),
                (73, 53),
                (79, 53),
                (87, 46),
                (97, 46),
                (92, 49),
                (97, 52),
                (85, 58),
                (73, 60),
                (64, 56),
                (58, 52),
                (63, 50),
            ],
            LIGHT,
        );
        self.shape(&[(68, 35), (74, 33), (73, 42)], PLUM);
        self.shape(&[(77, 33), (83, 34), (79, 40)], PLUM);
        for x in [68, 85] {
            self.oval(x, 47, 5, 5, LIGHT);
            self.eye(x, 47);
        }
        self.shape(&[(73, 51), (79, 51), (76, 54)], NIGHT);
        self.path(&[(70, 55), (73, 56), (76, 54), (79, 56), (82, 55)], RUST);
        self.path(&[(62, 39), (66, 36), (69, 35)], LEMON);
    }

    fn birchit(&mut self) {
        self.oval(147, 61, 11, 17, NIGHT);
        self.oval(147, 61, 9, 15, 0x763f43);
        self.oval(147, 60, 7, 12, LEMON);
        self.oval(147, 59, 4, 2, PLUM);
        self.oval(147, 65, 3, 2, PLUM);
        self.oval(128, 62, 19, 17, NIGHT);
        self.oval(128, 62, 17, 15, 0xca6438);
        self.oval(126, 63, 15, 14, 0xeea746);
        self.oval(126, 65, 10, 11, LEMON);
        for x in [114, 138] {
            self.oval(x, 37, 7, 8, NIGHT);
            self.oval(x, 37, 5, 6, 0x7e4240);
            self.oval(x, 38, 3, 4, INK);
            self.oval(x, 76, 8, 4, NIGHT);
            self.oval(x, 75, 7, 3, 0x773c35);
            self.rect(x - 4, 73, 5, 1, 0xad6042);
        }
        self.oval(126, 45, 20, 16, NIGHT);
        self.oval(126, 45, 18, 15, 0xd77532);
        self.oval(124, 44, 16, 14, 0xf7b950);
        self.shape(
            &[
                (115, 34),
                (124, 24),
                (124, 29),
                (131, 28),
                (129, 34),
                (119, 40),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (115, 36),
                (122, 28),
                (122, 31),
                (129, 30),
                (123, 35),
                (119, 40),
            ],
            LIGHT,
        );
        for x in [117, 132] {
            self.oval(x, 44, 5, 6, LIGHT);
            self.eye(x - 1, 44);
            self.oval(x, 53, 7, 5, LEMON);
            self.oval(x, 62, 5, 5, NIGHT);
            self.oval(x, 62, 4, 4, 0x87413a);
            self.rect(x - 2, 59, 3, 1, CORAL);
        }
        self.oval(124, 50, 4, 2, NIGHT);
        self.rect(122, 49, 3, 1, LIGHT);
        self.path(
            &[(119, 54), (122, 55), (124, 53), (127, 55), (130, 54)],
            RUST,
        );
    }
}
