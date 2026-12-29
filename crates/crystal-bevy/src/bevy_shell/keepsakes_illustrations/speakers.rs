use super::{CORAL, Canvas, GOLD, INK, LIGHT, NIGHT, PLUM, RED, RUST, TEAL};

// Match the copper bob, green tunic and brass pin on mn_resident_mom.
impl Canvas {
    pub(super) fn counter(&mut self) {
        self.kitchen(0);
        // Hanging copper pans and a sprig of prairie smoke on the sill.
        self.rect(0, 13, 51, 4, INK);
        for (x, y, r) in [(8, 39, 10), (29, 34, 8)] {
            self.rect(x - 1, 12, 3, y - 12, NIGHT);
            self.dot(x, 14, GOLD);
            self.oval(x, y, r + 1, r + 1, NIGHT);
            self.oval(x, y, r, r, RUST);
            self.oval(x + 1, y - 1, r - 2, r - 2, CORAL);
            self.oval(x, y, r - 3, r - 3, PLUM);
        }
        for (x, y) in [(122, 29), (116, 23), (111, 32)] {
            self.path(&[(117, 43), (x, y)], TEAL);
            self.oval(x, y, 2, 3, RED);
            self.rect(x, y - 2, 2, 2, LIGHT);
        }
        self.shape(&[(110, 39), (123, 39), (121, 49), (112, 49)], TEAL);
        self.rect(113, 40, 2, 7, 0x8ce4da);
    }

    pub(super) fn mother(&mut self, [shade, skin, lit]: [u32; 3]) {
        self.counter();
        let hair = 0x82402d;
        // Keep the blush and mouth legible under the same window light.
        let blend = |base: u32, tint: u32| {
            let [_, r, g, b] = base.to_be_bytes();
            let [_, tr, tg, tb] = tint.to_be_bytes();
            u32::from_be_bytes([0, r.midpoint(tr), g.midpoint(tg), b.midpoint(tb)])
        };
        let blush = blend(skin, blend(skin, RED));
        let mouth = blend(shade, NIGHT);
        // Back of the bob, curled under at the shoulders.
        self.oval(76, 41, 32, 36, NIGHT);
        self.oval(76, 41, 30, 34, 0x542d38);
        self.oval(76, 33, 29, 26, hair);
        self.shape(&[(46, 35), (41, 62), (49, 71), (66, 73), (65, 52)], NIGHT);
        self.shape(&[(47, 36), (44, 61), (51, 68), (61, 65), (54, 47)], hair);
        self.path(&[(46, 47), (49, 59), (53, 63)], 0xc15e3b);
        // Folded collar and brass star.
        self.shape(
            &[
                (25, 96),
                (31, 79),
                (42, 71),
                (65, 64),
                (86, 64),
                (111, 73),
                (121, 84),
                (124, 96),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (28, 96),
                (34, 80),
                (44, 73),
                (68, 66),
                (84, 66),
                (110, 75),
                (119, 85),
                (121, 96),
            ],
            0x235259,
        );
        self.shape(
            &[(44, 96), (43, 74), (64, 66), (84, 66), (109, 75), (101, 96)],
            0x41856b,
        );
        self.shape(&[(67, 60), (86, 60), (88, 71), (76, 82), (65, 70)], shade);
        self.shape(&[(66, 67), (86, 69), (76, 79)], skin);
        self.shape(
            &[
                (56, 68),
                (63, 64),
                (76, 80),
                (89, 65),
                (94, 69),
                (88, 84),
                (76, 81),
                (63, 85),
            ],
            LIGHT,
        );
        self.path(&[(77, 82), (77, 95)], 0x235259);
        self.path(&[(109, 75), (117, 82), (121, 95)], GOLD);
        self.oval(96, 85, 5, 5, INK);
        self.shine(96, 85, 4, GOLD);
        self.dot(96, 85, LIGHT);
        // Face turned slightly toward the doorway.
        self.oval(54, 47, 6, 8, NIGHT);
        self.oval(54, 47, 5, 6, shade);
        self.oval(54, 54, 2, 2, LIGHT);
        self.oval(78, 41, 23, 26, INK);
        self.oval(78, 41, 22, 25, skin);
        self.oval(81, 42, 19, 22, lit);
        self.path(&[(100, 37), (99, 48), (95, 56), (89, 62)], LIGHT);
        for x in [69, 91] {
            self.path(
                &[(x - 5, 37), (x - 2, 35), (x + 3, 35), (x + 5, 36)],
                blend(hair, NIGHT),
            );
            self.oval(x, 45, 4, 5, LIGHT);
            self.oval(x + 1, 45, 3, 5, NIGHT);
            self.rect(x - 1, 47, 4, 2, hair);
            self.rect(x, 42, 2, 2, LIGHT);
            self.rect(x - 4, 40, 8, 2, NIGHT);
            self.rect(x - 5, 51, 7, 2, blush);
        }
        self.path(&[(81, 49), (82, 51), (80, 51)], shade);
        self.path(&[(74, 55), (78, 57), (83, 57), (87, 55)], mouth);
        self.rect(78, 59, 5, 1, skin);
        self.shape(
            &[
                (52, 46),
                (50, 30),
                (62, 14),
                (86, 11),
                (101, 22),
                (102, 38),
                (92, 32),
                (86, 23),
                (78, 33),
                (68, 37),
                (72, 31),
                (60, 40),
                (57, 49),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (52, 41),
                (53, 26),
                (63, 15),
                (84, 12),
                (100, 23),
                (100, 34),
                (94, 30),
                (86, 19),
                (77, 31),
                (81, 24),
                (62, 36),
                (56, 43),
            ],
            hair,
        );
        self.path(
            &[(49, 30), (55, 19), (66, 11), (79, 9), (90, 13), (98, 20)],
            CORAL,
        );
        self.path(&[(54, 29), (62, 21), (74, 17), (80, 17)], 0xc66643);
        self.path(&[(89, 12), (99, 21), (105, 33), (105, 46)], GOLD);
        self.rect(60, 24, 8, 2, GOLD);
        self.rect(65, 24, 3, 1, LIGHT);
    }
}
