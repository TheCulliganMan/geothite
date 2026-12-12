//! At arm's length on the apron, at eye level in the barn, and above it all.

use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, SNOW, TEAL, WAVE,
    grain,
};

const ROSE: u32 = 0xac375d;
const BERRY: u32 = 0x762f50;
const EMBER: u32 = 0xdf7141;
const BROWN: u32 = 0x824139;
const AQUA: u32 = 0x42cec1;

impl Canvas {
    pub(super) fn roast_corn(&mut self) {
        // Looking into the grill from the queue.
        self.rect(0, 0, 160, 96, TEAL);
        for x in (0..160).step_by(12) {
            self.rect(x, 0, 1, 60, BLUE);
            self.rect(x + 1, 0, 1, 60, WAVE);
        }
        self.rect(0, 33, 96, 26, BLUE);
        for i in 0..33 {
            let x = grain(i, 10, 94);
            let h = grain(i, 6, 15);
            self.shape(
                &[
                    (x - 6, 52),
                    (x, 45 - h),
                    (x + 1, 43),
                    (x + 5, 36 + h),
                    (x + 9, 52),
                ],
                if i % 2 == 0 { RUST } else { RED },
            );
            self.shape(&[(x - 3, 51), (x, 48 - h / 2), (x + 2, 51)], GOLD);
        }
        for x in (0..92).step_by(8) {
            self.rect(x, 32, 3, 25, INK);
            self.rect(x, 32, 1, 25, PLUM);
        }
        self.rect(0, 31, 98, 3, INK);
        self.rect(0, 31, 98, 1, CORAL);
        self.rect(0, 51, 103, 13, NIGHT);
        self.rect(0, 52, 103, 2, PLUM);
        for i in 0..25 {
            let x = grain(i, 14, 83);
            let y = grain(11, i, 24) + 23;
            self.rect(x, y, 1, 2, if i % 3 == 0 { LEMON } else { CORAL });
        }
        // Striped canvas valance and a string of pear bulbs.
        self.rect(0, 0, 160, 14, INK);
        for i in 0..11 {
            let x = i * 16 - 2;
            let (shade, face) = if i % 2 == 0 {
                (ROSE, RED)
            } else {
                (GOLD, LIGHT)
            };
            self.oval(x, 10, 8, 6, INK);
            self.oval(x, 8, 8, 6, shade);
            self.rect(x - 8, 0, 16, 9, face);
            self.oval(x, 8, 7, 4, face);
            self.dot(x, 12, LIGHT);
        }
        for x in 0..160 {
            let h = 14 + x * (160 - x) / 1100;
            self.dot(x, h, NIGHT);
            if x % 24 == 10 {
                self.rect(x - 1, h, 3, 4, NIGHT);
                self.oval(x, h + 5, 3, 3, GOLD);
                self.oval(x, h + 5, 2, 2, LIGHT);
            }
        }
        self.rect(0, 60, 160, 36, 0xda7052);
        self.rect(0, 60, 160, 2, GOLD);
        for i in 0..90 {
            self.rect(
                grain(i, 13, 160),
                grain(15, i, 33) + 63,
                grain(9, i, 10) + 1,
                1,
                if i % 2 == 0 { RUST } else { CORAL },
            );
        }
        self.oval(64, 80, 55, 12, RUST);
        // Red gingham deli paper, turned obliquely.
        for y in 51..95 {
            for x in 8..120 {
                let u = x - (y - 50) / 2 - 12;
                let v = y - 62 + (x - 10) / 8;
                if (0..89).contains(&u) && (0..27).contains(&v) {
                    self.dot(
                        x,
                        y,
                        [LIGHT, 0xffaf8b, RED][((u / 6) % 2 + (v / 4) % 2) as usize],
                    );
                }
            }
        }
        self.nibbin();
        self.cob();
        for (x, h) in [(35, 29), (57, 33), (76, 26)] {
            let w = h / 7;
            self.path(
                &[
                    (x, h + 13),
                    (x - 2, h + 10),
                    (x + 1, h + 6),
                    (x + w, h + 3),
                    (x + w - 1, h),
                    (x + 2, h - 2),
                ],
                0xc1e4d2,
            );
            self.path(&[(x, h + 8), (x + 2, h + 6), (x + w + 1, h + 3)], LIGHT);
        }
        for (x, y) in [(18, 56), (69, 39), (101, 30), (142, 73)] {
            self.shine(x, y, 2, LIGHT);
        }
    }

    fn nibbin(&mut self) {
        // The tail is already on the counter. The paws are getting there.
        self.oval(155, 47, 17, 25, NIGHT);
        self.oval(155, 47, 15, 23, BROWN);
        self.oval(155, 44, 12, 19, EMBER);
        self.oval(153, 39, 10, 13, GOLD);
        self.oval(157, 38, 8, 10, BROWN);
        self.oval(156, 40, 6, 6, PLUM);
        self.oval(155, 42, 4, 4, EMBER);
        self.oval(132, 59, 17, 14, NIGHT);
        self.oval(132, 59, 15, 12, BROWN);
        for (x, y) in [(96, 32), (129, 25)] {
            self.oval(x, y, 9, 9, NIGHT);
            self.oval(x, y, 8, 8, EMBER);
            self.oval(x, y + 1, 5, 5, BERRY);
            self.oval(x, y + 2, 4, 3, CORAL);
            self.path(&[(x - 6, y - 4), (x - 3, y - 7), (x + 2, y - 7)], LEMON);
        }
        for (x, y, w, h) in [(113, 44, 25, 21), (96, 55, 12, 11), (128, 53, 15, 13)] {
            self.oval(x, y, w, h, NIGHT);
            self.oval(x, y, w - 2, h - 2, BROWN);
        }
        self.oval(111, 44, 23, 20, EMBER);
        self.oval(108, 48, 21, 16, GOLD);
        self.oval(97, 55, 11, 10, GOLD);
        self.oval(127, 54, 13, 11, GOLD);
        self.oval(126, 54, 11, 9, LEMON);
        self.oval(98, 55, 10, 8, LEMON);
        self.oval(109, 56, 12, 7, LIGHT);
        for x in [101, 107, 113] {
            self.shape(&[(x, 27), (x + 2, 32), (x + 5, 25)], BROWN);
        }
        for (x, y) in [(97, 46), (116, 44)] {
            self.oval(x, y, 4, 5, NIGHT);
            self.oval(x - 1, y - 2, 1, 1, SNOW);
            self.rect(x - 1, y + 3, 3, 1, RUST);
            self.path(&[(x - 4, y - 8), (x - 2, y - 9), (x + 2, y - 9)], BROWN);
        }
        self.oval(105, 52, 3, 2, INK);
        self.rect(104, 51, 2, 1, LIGHT);
        self.path(
            &[(100, 55), (102, 57), (105, 55), (108, 57), (111, 55)],
            BROWN,
        );
        self.oval(128, 54, 5, 2, CORAL);
        self.oval(90, 56, 3, 2, CORAL);
        for (x, y) in [(131, 55), (128, 53), (125, 55)] {
            self.dot(x, y, RUST);
        }
        for (x, y) in [(99, 66), (121, 68)] {
            self.oval(x + 2, y, 8, 6, NIGHT);
            self.oval(x + 2, y, 7, 5, EMBER);
            self.oval(x, y + 1, 6, 4, GOLD);
            for i in [-3, 0, 3] {
                self.rect(x + i, y + 3, 1, 2, BROWN);
            }
        }
    }

    fn cob(&mut self) {
        self.shape(&[(8, 86), (23, 75), (93, 59), (91, 66), (13, 91)], INK);
        self.shape(&[(8, 85), (37, 71), (42, 80), (13, 89)], 0x8ec160);
        self.shape(&[(8, 88), (44, 76), (33, 84), (18, 90)], 0x35876d);
        self.shape(&[(3, 70), (24, 69), (39, 76), (18, 75)], 0x85ba53);
        self.path(&[(7, 71), (23, 72), (38, 77)], LEMON);

        for i in 0..=54 {
            self.oval(31 + i, 71 - i / 4, 8, 11 - i / 23, NIGHT);
        }
        for i in 0..=54 {
            self.oval(31 + i, 71 - i / 4, 6, 9 - i / 23, RUST);
        }
        // The rows taper as the kernels wrap around the ear.
        for col in 0..16 {
            for row in -2..=2i32 {
                let x = 29 + col * 4 + row;
                let y = 70 - col + row * (if col < 9 { 4 } else { 3 });
                let color = if grain(col, row, 9) == 0 {
                    EMBER
                } else if row == 2 {
                    0xe38d31
                } else {
                    GOLD
                };
                self.oval(x, y, 2, if row.abs() < 2 { 2 } else { 1 }, color);
                self.rect(x - 1, y - 1, 2, 1, if row <= 0 { LIGHT } else { LEMON });
                self.dot(x + 1, y + 1, EMBER);
            }
        }
        self.shape(
            &[(45, 58), (62, 53), (67, 56), (67, 61), (50, 65), (45, 63)],
            0xd57424,
        );
        self.shape(
            &[(45, 58), (62, 53), (67, 56), (67, 60), (50, 64), (45, 62)],
            LEMON,
        );
        self.shape(&[(45, 58), (61, 52), (67, 55), (50, 61)], LIGHT);
        self.rect(55, 62, 3, 8, LEMON);
        self.rect(55, 68, 2, 3, LIGHT);
        self.rect(62, 59, 2, 5, LEMON);
    }

    pub(super) fn blue_ribbon(&mut self) {
        // A wedge of sunlight catches the straw in the barn door.
        self.rect(0, 0, 160, 96, BERRY);
        for x in (0..160).step_by(9) {
            self.rect(x, 0, 2, 95, PLUM);
            self.rect(x + 2, 0, 1, 95, RUST);
            self.rect(x + 5, 0, 1, 95, 0x8f3645);
        }
        self.rect(92, 0, 60, 78, ICE);
        self.rect(92, 17, 60, 58, 0xc2f2db);
        self.rect(92, 37, 60, 41, LEMON);
        for (x, y, w) in [(135, 25, 13), (96, 34, 12), (122, 31, 11)] {
            self.oval(x, y, w, 2, LIGHT);
            self.oval(x + 3, y - 3, w / 2, 3, LIGHT);
        }
        for x in 92..152 {
            let y = 49 + (x - 111) * (x - 111) / 150;
            self.rect(x, y, 1, 36, 0x8dc063);
            self.rect(x, 53 - (x - 93) / 7, 1, 22, 0x44927a);
        }
        self.shape(&[(95, 0), (140, 0), (0, 31), (0, 19)], PLUM);
        self.shape(&[(0, 24), (101, 1), (120, 1), (0, 28)], RUST);
        self.rect(0, 0, 160, 7, INK);
        self.rect(0, 6, 160, 2, EMBER);
        for x in [8, 84, 150] {
            self.rect(x, 0, 8, 82, INK);
            self.rect(x + 2, 0, 5, 82, BROWN);
            self.rect(x + 7, 0, 1, 82, GOLD);
            for y in [4, 14, 67] {
                self.rect(x + 3, y, 2, 2, INK);
                self.dot(x + 3, y, LEMON);
            }
        }
        for i in 0..19 {
            let x = i * 9;
            let y = 2 + x * (160 - x) / 730;
            self.shape(
                &[(x, y), (x + 7, y), (x + 3, y + 8)],
                [AQUA, LIGHT, RED, GOLD][i as usize % 4],
            );
            self.rect(x, y, 9, 1, INK);
        }
        for i in 0..110 {
            let x = grain(i, 17, 164) - 3;
            let y = grain(18, i, 10) + 64;
            self.path(
                &[(x, y), (x + grain(15, i, 17) - 8, y - 3 - grain(i, 16, 8))],
                [GOLD, LEMON, EMBER][i as usize % 3],
            );
        }
        self.exhibitor();
        self.oatlet();
        self.rect(0, 73, 160, 23, INK);
        self.rect(0, 75, 160, 21, BROWN);
        self.rect(0, 75, 160, 2, GOLD);
        self.rect(0, 78, 160, 11, 0xbe6046);
        for i in 0..63 {
            self.rect(
                grain(i, 92, 166) - 4,
                grain(i, 3, 12) + 78,
                3 + grain(i, 5, 19),
                1,
                if i % 3 == 1 { BROWN } else { EMBER },
            );
        }
        for x in [6, 151] {
            self.oval(x, 82, 2, 2, PLUM);
            self.rect(x - 1, 81, 2, 1, CORAL);
        }
        for x in [31, 71] {
            self.oval(x, 73, 9, 5, INK);
            self.oval(x, 73, 8, 4, EMBER);
            self.oval(x - 1, 72, 7, 4, CORAL);
            self.rect(x - 4, 69, 7, 1, LEMON);
            for i in [-4, 0, 4] {
                self.rect(x + i, 74, 1, 3, RUST);
            }
        }
        self.rosette(92, 69);
        for (x, y) in [(18, 42), (80, 28), (138, 66), (106, 47)] {
            self.shine(x, y, 1, LIGHT);
        }
    }

    fn exhibitor(&mut self) {
        // Two plaits tucked behind the collar of a green club shirt.
        for side in [-1, 1] {
            for j in 0..6 {
                let x = 51 + side * (20 + j) + (j % 2) * 2;
                let y = 46 + j * 4;
                self.oval(x, y, 6, 5, NIGHT);
                self.oval(x, y - 1, 4, 4, PLUM);
                self.path(&[(x - 3, y - 2), (x, y - 3), (x + 1, y - 3)], RUST);
            }
            self.oval(51 + side * 26, 66, 6, 3, RED);
        }
        self.oval(51, 74, 24, 16, NIGHT);
        self.oval(51, 73, 22, 14, 0x178c73);
        self.shape(
            &[
                (36, 62),
                (47, 59),
                (61, 59),
                (68, 63),
                (60, 69),
                (51, 65),
                (42, 69),
            ],
            AQUA,
        );
        self.oval(51, 62, 7, 4, BROWN);
        self.oval(51, 42, 24, 22, NIGHT);
        for x in [30, 72] {
            self.oval(x, 47, 5, 6, NIGHT);
            self.oval(x, 47, 4, 5, EMBER);
            self.oval(x, 47, 2, 3, RUST);
        }
        self.oval(51, 45, 19, 18, EMBER);
        self.oval(52, 46, 18, 16, CORAL);
        self.oval(53, 47, 17, 14, 0xffbf81);
        for x in [43, 61] {
            self.oval(x, 51, 5, 2, CORAL);
            for y in [45, 46] {
                self.path(
                    &[(x - 4, y + 2), (x - 2, y), (x + 1, y - 1), (x + 4, y + 1)],
                    NIGHT,
                );
            }
            self.rect(x - 2, 50, 1, 1, RUST);
            self.rect(x + 1, 52, 1, 1, RUST);
            self.rect(x + 3, 50, 1, 1, RUST);
        }
        self.oval(52, 50, 1, 1, EMBER);
        self.shape(
            &[(46, 53), (58, 53), (56, 57), (53, 59), (50, 59), (48, 57)],
            BERRY,
        );
        self.rect(48, 53, 9, 2, LIGHT);
        self.rect(50, 57, 5, 2, RED);
        self.shape(
            &[
                (31, 26),
                (68, 25),
                (74, 39),
                (70, 48),
                (65, 38),
                (57, 35),
                (62, 41),
                (52, 38),
                (47, 34),
                (49, 40),
                (42, 37),
                (38, 35),
                (33, 47),
                (29, 40),
            ],
            NIGHT,
        );
        self.path(&[(34, 39), (37, 32), (45, 33), (47, 36)], BROWN);
        // Four-leaf clover on a green cap.
        self.oval(50, 28, 22, 14, NIGHT);
        self.oval(50, 28, 20, 13, TEAL);
        self.oval(53, 27, 17, 12, 0x188a76);
        self.path(&[(43, 27), (46, 19), (51, 15), (58, 15)], AQUA);
        self.path(&[(67, 22), (63, 18), (59, 16)], ICE);
        self.rect(49, 13, 5, 3, AQUA);
        self.shape(
            &[(28, 32), (40, 27), (66, 27), (78, 31), (76, 34), (31, 34)],
            NIGHT,
        );
        self.shape(&[(31, 31), (43, 27), (65, 27), (76, 31)], AQUA);
        self.rect(33, 31, 42, 1, ICE);
        for (x, y) in [(54, 20), (59, 20), (54, 25), (59, 25)] {
            self.rect(x - 1, y - 1, 3, 3, LIGHT);
        }
        self.path(&[(55, 21), (58, 24)], LIGHT);
        self.path(&[(58, 21), (55, 24)], LIGHT);
        self.path(&[(57, 23), (57, 26), (58, 27)], LIGHT);
    }

    fn oatlet(&mut self) {
        // Twin pale husks swept back from a teardrop-shaped grain.
        for (x, y) in [(111, 68), (131, 68)] {
            self.shape(&[(x - 7, y + 5), (x, y - 5), (x + 5, y + 5)], INK);
            self.shape(&[(x - 4, y + 4), (x, y - 2), (x + 3, y + 4)], GOLD);
        }
        self.shape(
            &[
                (108, 48),
                (105, 34),
                (96, 21),
                (110, 24),
                (120, 32),
                (121, 21),
                (133, 10),
                (131, 27),
                (128, 33),
                (136, 28),
                (130, 45),
            ],
            INK,
        );
        self.shape(
            &[
                (110, 45),
                (106, 33),
                (100, 24),
                (111, 27),
                (121, 36),
                (123, 22),
                (131, 15),
                (129, 26),
                (125, 36),
                (133, 32),
                (128, 45),
            ],
            GOLD,
        );
        self.shape(&[(112, 36), (101, 25), (111, 27), (118, 34)], LEMON);
        self.path(&[(124, 35), (125, 24), (130, 17)], LIGHT);
        self.oval(120, 52, 20, 19, NIGHT);
        self.oval(120, 52, 18, 17, BROWN);
        self.oval(119, 50, 17, 16, EMBER);
        self.oval(118, 50, 16, 15, GOLD);
        self.oval(117, 51, 14, 11, LEMON);
        self.oval(116, 49, 12, 8, LIGHT);
        for x in [109, 122] {
            self.oval(x, 50, 2, 3, NIGHT);
        }
        self.shape(&[(104, 64), (96, 58), (94, 46), (101, 50), (109, 61)], INK);
        self.shape(&[(103, 62), (97, 57), (96, 49), (101, 53), (106, 60)], GOLD);
        self.shape(
            &[(131, 62), (136, 51), (146, 44), (143, 58), (137, 64)],
            NIGHT,
        );
        self.shape(
            &[(133, 61), (137, 52), (144, 47), (141, 57), (137, 62)],
            GOLD,
        );
        self.path(&[(135, 59), (137, 53), (143, 48)], LEMON);
    }

    fn rosette(&mut self, x: i32, y: i32) {
        const SILK: u32 = 0x3563dc;
        const FOLD: u32 = 0x373d99;
        for s in [-1, 1] {
            let tail = [
                (x, y),
                (x + s * 10, y),
                (x + s * 16, y + 25),
                (x + s * 9, y + 21),
                (x + s * 4, y + 26),
            ];
            self.shape(&tail, NIGHT);
            self.shape(
                &[
                    (x + s * 2, y + 5),
                    (x + s * 9, y + 5),
                    (x + s * 14, y + 22),
                    (x + s * 9, y + 19),
                    (x + s * 5, y + 23),
                ],
                SILK,
            );
            self.path(&[(x + s * 6, y + 7), (x + s * 10, y + 19)], 0x77baff);
        }
        for (u, v) in [
            (0, -10),
            (5, -9),
            (9, -5),
            (10, 0),
            (9, 5),
            (5, 9),
            (0, 10),
            (-5, 9),
            (-9, 5),
            (-10, 0),
            (-9, -5),
            (-5, -9),
        ] {
            self.oval(x + u, y + v, 5, 5, NIGHT);
        }
        for s in [-1, 1] {
            for (u, v) in [(0, -10), (5, -9), (9, -5), (10, 0), (9, 5), (5, 9), (0, 10)] {
                self.oval(x + u * s, y + v, 4, 4, FOLD);
                self.oval(x + u * s, y + v - 1, 3, 3, SILK);
                self.rect(x + u * s - 1, y + v - 4, 3, 1, ICE);
            }
        }
        self.oval(x, y, 9, 9, NIGHT);
        self.oval(x, y, 8, 8, GOLD);
        self.oval(x, y - 1, 7, 6, LEMON);
        self.rect(x - 1, y - 5, 3, 10, BROWN);
        self.rect(x - 3, y - 4, 3, 2, BROWN);
        self.rect(x - 3, y + 4, 7, 1, BROWN);
        self.shine(x + 6, y - 6, 2, SNOW);
    }

    pub(super) fn giant_wheel(&mut self) {
        // Looking west. The last sunbeam falls between the two skylines.
        const SKY: [u32; 10] = [
            0x393067, 0x654280, 0x895087, 0xc05b82, 0xeb727b, CORAL, 0xffa161, GOLD, 0xffd36e,
            LEMON,
        ];
        for y in 0..50 {
            for x in 0..160 {
                let row = (y + 2 * ((x + y) % 2)) / 5;
                self.dot(x, y, SKY[row.min(9) as usize]);
            }
        }
        self.oval(60, 34, 17, 17, GOLD);
        self.oval(60, 34, 15, 15, LEMON);
        self.oval(60, 34, 13, 13, LIGHT);
        for (x, y, w) in [
            (7, 7, 14),
            (39, 18, 18),
            (56, 11, 9),
            (78, 23, 13),
            (101, 12, 33),
            (131, 19, 24),
            (33, 30, 17),
            (62, 37, 36),
            (11, 22, 11),
            (112, 28, 21),
        ] {
            let color = if y < 19 { 0xff8a94 } else { GOLD };
            self.rect(x - w / 2, y, w, 1, color);
            self.rect(x - w / 3, y - 1, w / 2, 1, color);
            self.rect(x + w / 3 + 2, y + 2, w / 3, 1, color);
        }
        for (x, y) in [(18, 5), (52, 8), (70, 13), (100, 2), (120, 7), (136, 10)] {
            self.dot(x, y, SNOW);
        }
        self.shine(86, 9, 1, SNOW);
        for (x, y) in [(83, 18), (90, 15), (96, 18)] {
            self.path(&[(x - 2, y), (x, y + 1), (x + 2, y)], INK);
        }
        self.skyline();
        self.night_rides();
        // The cable dips toward the boarding platform.
        for k in [0, 2] {
            self.path(
                &[(3, 22 + k), (48, 40 + k), (83, 51 + k), (107, 56 + k)],
                NIGHT,
            );
        }
        for (x, y, r, color) in [
            (19, 29, 6, 0xdf3452),
            (48, 40, 4, AQUA),
            (70, 47, 3, GOLD),
            (91, 53, 2, RED),
        ] {
            self.rect(x - 1, y, 2, r + 1, NIGHT);
            self.rect(x - r - 1, y + r - 1, 2 * r + 3, r * 2 + 1, NIGHT);
            self.rect(x - r, y + r - 2, 2 * r + 1, 2, color);
            self.rect(x - r, y + 2 * r, 2 * r + 1, r - 1, color);
            self.rect(x - r, y + r + 1, r, r - 2, TEAL);
            self.rect(x + 1, y + r + 1, r, r - 2, TEAL);
            self.rect(x - r, y + r * 2, r, 1, LEMON);
            self.path(&[(x - r, y + r + 2), (x - r + 1, y + r + 1)], ICE);
        }
        self.rect(107, 56, 2, 10, NIGHT);
        self.rect(105, 56, 6, 2, NIGHT);
        // Steel uprights at the sides of the gondola.
        for x in [0, 154] {
            self.rect(x, 0, 6, 96, NIGHT);
            self.rect(x + 2, 0, 2, 96, PLUM);
            self.rect(x + 2, 0, 1, 74, CORAL);
        }
        self.path(
            &[
                (129, 31),
                (127, 38),
                (131, 47),
                (131, 52),
                (126, 61),
                (127, 71),
                (129, 77),
            ],
            LIGHT,
        );
        self.oval(129, 19, 10, 12, BERRY);
        self.oval(128, 18, 9, 11, 0xeb2951);
        self.oval(126, 16, 7, 8, 0xff4855);
        self.path(&[(121, 16), (122, 13), (125, 10)], CORAL);
        self.oval(124, 13, 1, 2, LIGHT);
        self.dot(127, 10, LIGHT);
        self.shape(&[(129, 30), (126, 33), (131, 33)], RED);
        self.rect(0, 76, 160, 8, NIGHT);
        self.rect(0, 76, 160, 1, CORAL);
        self.rect(0, 77, 160, 2, ROSE);
        self.rect(0, 79, 160, 2, PLUM);
        for x in [3, 23, 89, 128, 156] {
            self.rect(x - 1, 77, 3, 3, NIGHT);
            self.rect(x - 1, 77, 2, 1, LEMON);
        }
        self.path(
            &[
                (126, 73),
                (128, 81),
                (130, 76),
                (135, 81),
                (130, 80),
                (126, 75),
            ],
            LIGHT,
        );
        self.sneaker(50, 60, -1);
        self.sneaker(75, 54, 1);
    }

    fn skyline(&mut self) {
        for x in (0..160).step_by(3) {
            self.rect(x, 42 + grain(x, 5, 5), 3, 11, 0xb45673);
        }
        for (x, h, w) in [
            (1, 10, 9),
            (9, 17, 6),
            (17, 13, 4),
            (21, 22, 6),
            (26, 11, 3),
            (30, 28, 6),
            (36, 19, 5),
            (42, 11, 3),
            (46, 7, 4),
            (86, 11, 7),
            (95, 14, 4),
            (102, 8, 19),
            (126, 12, 5),
            (133, 19, 7),
            (142, 22, 6),
            (149, 16, 5),
        ] {
            self.rect(x, 50 - h, w, h, PLUM);
            self.rect(x, 50 - h, w - 2, h, 0x884973);
            for y in (52 - h..48).step_by(3) {
                if grain(x, y, 3) != 0 {
                    self.rect(x + 1, y, w - 3, 1, CORAL);
                }
            }
            self.dot(x, 50 - h, LEMON);
        }
        self.shape(&[(21, 30), (24, 22), (26, 30)], PLUM);
        self.path(&[(24, 20), (24, 24)], NIGHT);
        self.shape(&[(30, 22), (35, 16), (35, 22)], PLUM);
        self.oval(111, 41, 5, 6, PLUM);
        self.oval(109, 40, 3, 4, 0x994974);
        self.rect(102, 40, 19, 2, PLUM);
        self.rect(111, 32, 1, 4, PLUM);
        self.dot(111, 31, LEMON);
        for i in 0..64 {
            let x = grain(i, 44, 166);
            self.oval(
                x,
                52,
                5,
                2 + grain(i, 9, 6),
                if i < 42 { BLUE } else { INK },
            );
        }
    }

    fn night_rides(&mut self) {
        self.rect(0, 51, 160, 45, INK);
        for i in 0..320 {
            let x = grain(i, 24, 160);
            let y = grain(i, 36, 45) + 51;
            let c = [PLUM, TEAL, RED, AQUA, GOLD, LIGHT][i as usize % 6];
            self.rect(x, y, 1 + grain(i, 43, 3), 1, c);
            if i % 3 == 0 {
                self.rect(x, y + 2, 1, 1, c);
            }
        }
        for y in 52..96 {
            let x = 95 + (y - 52) * (y - 52) / 30;
            let r = (y - 48) / 4;
            self.rect(x - r, y, r * 2 + 1, 1, ROSE);
            self.rect(x - r, y, 2, 1, GOLD);
            self.dot(x + grain(y, 2, 2 * r) - r, y, LEMON);
            self.dot(x + r, y, LIGHT);
        }
        for (x, y, r) in [
            (14, 66, 15),
            (36, 59, 9),
            (65, 62, 14),
            (124, 66, 13),
            (149, 57, 9),
            (104, 86, 12),
            (33, 89, 18),
        ] {
            self.rect(x - r, y, r * 2, 5, GOLD);
            self.shape(&[(x - r, y), (x, y - r / 2), (x + r, y)], RED);
            self.shape(&[(x - r / 2, y), (x, y - r / 2), (x, y)], LIGHT);
            self.path(&[(x, y - r / 2), (x + r, y)], LEMON);
            for u in (x - r..x + r).step_by(4) {
                self.rect(u, y + 1, 2, 3, RUST);
                self.dot(u, y, LIGHT);
            }
            self.rect(x, y - r / 2 - 4, 1, 5, INK);
            self.rect(x + 1, y - r / 2 - 4, 4, 2, AQUA);
        }
        for (x, y) in [(11, 57), (33, 72), (88, 61), (143, 70), (100, 91), (20, 87)] {
            self.shine(x, y, 1, LIGHT);
        }
    }

    fn sneaker(&mut self, x: i32, y: i32, s: i32) {
        self.shape(
            &[
                (x - 5 * s, y + 12),
                (x + 6 * s, y + 12),
                (x, y + 44),
                (x - 14 * s, y + 44),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (x - 4 * s, y + 13),
                (x + 4 * s, y + 13),
                (x - 2 * s, y + 44),
                (x - 12 * s, y + 44),
            ],
            BLUE,
        );
        self.path(&[(x + 4 * s, y + 14), (x - 2 * s, y + 44)], WAVE);
        self.shape(
            &[
                (x - 4 * s, y + 14),
                (x + 4 * s, y + 15),
                (x + 2 * s, y + 23),
                (x - 6 * s, y + 22),
            ],
            SNOW,
        );
        self.path(&[(x - 5 * s, y + 19), (x + 3 * s, y + 20)], RED);
        self.path(&[(x - 5 * s, y + 24), (x + 4 * s, y + 25)], WAVE);
        self.oval(x + 3 * s, y + 7, 8, 9, NIGHT);
        self.oval(x, y + 12, 7, 7, NIGHT);
        self.oval(x + 3 * s, y + 7, 7, 8, LIGHT);
        self.oval(x, y + 12, 6, 6, BERRY);
        self.oval(x + 2 * s, y + 10, 6, 6, RED);
        self.path(&[(x - 3 * s, y + 3), (x + 9 * s, y + 6)], INK);
        for j in 0..3 {
            self.path(
                &[
                    (x + (j - 2) * s, y + 12 - 2 * j),
                    (x + (j + 3) * s, y + 13 - 2 * j),
                ],
                LIGHT,
            );
        }
    }

    pub(super) fn timer_photo(&mut self) {
        self.rect(0, 0, 160, 96, NIGHT);
        self.rect(0, 10, 160, 30, 0x292d60);
        self.rect(0, 29, 160, 67, 0x48417e);
        self.stars();
        for x in 0..160 {
            let t = (x + 6) % 66;
            let y = 3 + t * (66 - t) / 72;
            self.rect(x, y, 1, 2, INK);
            if x % 9 == 0 {
                self.rect(x, y + 1, 1, 3, INK);
                self.oval(x, y + 4, 2, 2, [GOLD, AQUA, RED][(x / 9 % 3) as usize]);
                self.dot(x - 1, y + 3, LIGHT);
            }
        }
        // The wheel glows over the barn crew's shoulders.
        for i in 0..32 {
            let point = |r: f64| {
                let theta = std::f64::consts::TAU * f64::from(i) / 32.0;
                (
                    10 + (r * theta.cos()).round() as i32,
                    34 + (r * theta.sin()).round() as i32,
                )
            };
            if i % 2 == 0 {
                self.path(&[point(0.0), point(22.0)], WAVE);
            }
            self.oval(point(22.0).0, point(22.0).1, 1, 1, ICE);
            let (x, y) = point(18.0);
            self.dot(x, y, GOLD);
        }
        self.oval(10, 34, 4, 4, AQUA);
        self.shine(10, 34, 2, SNOW);
        self.night_rides();
        self.shape(
            &[(0, 76), (40, 60), (115, 45), (160, 79), (160, 96), (0, 96)],
            NIGHT,
        );
        self.place_portrait(Self::exhibitor, -6, -5);
        self.host();
        // Dad sneaks a peace sign in over the brim.
        self.shape(&[(58, 29), (67, 28), (72, 52), (60, 47)], BROWN);
        self.shape(
            &[
                (59, 32),
                (52, 18),
                (55, 17),
                (61, 24),
                (63, 11),
                (67, 11),
                (67, 32),
            ],
            NIGHT,
        );
        self.shape(
            &[
                (60, 32),
                (54, 19),
                (55, 18),
                (62, 26),
                (64, 13),
                (66, 12),
                (66, 32),
            ],
            CORAL,
        );
        self.oval(65, 13, 1, 2, GOLD);
        self.oval(63, 30, 5, 4, EMBER);
        self.path(&[(61, 29), (64, 28), (66, 29)], GOLD);
        self.path(&[(61, 31), (64, 30), (66, 31)], RUST);
        self.place_portrait(Self::oatlet, -99, 23);
        self.place_portrait(Self::nibbin, 9, 21);
        self.path(
            &[(135, 33), (125, 42), (112, 46), (103, 52), (91, 56)],
            LIGHT,
        );
        self.oval(135, 18, 12, 14, BERRY);
        self.oval(134, 17, 11, 13, 0xe72554);
        self.oval(133, 15, 10, 11, 0xff4958);
        self.path(&[(124, 16), (125, 11), (130, 6), (134, 5)], CORAL);
        self.oval(128, 12, 1, 3, LIGHT);
        self.dot(131, 9, LIGHT);
        self.shape(&[(134, 34), (137, 31), (139, 35)], RED);
        self.singer();
        // The rosette has found its way onto Oatlet.
        self.rosette(39, 89);
        for (x, y) in [(7, 22), (113, 16), (149, 36), (84, 79), (52, 13), (140, 87)] {
            self.shine(x, y, 1, LIGHT);
        }
    }

    // Arrange the same portraits in front of the midway without shrinking
    // their one-pixel details. Clear pixels let the previous layer show through.
    fn place_portrait(&mut self, draw: fn(&mut Self), dx: i32, dy: i32) {
        let mut layer = Self(vec![0; self.0.len()]);
        draw(&mut layer);
        for (i, p) in layer.0.as_chunks::<4>().0.iter().enumerate() {
            if p[3] != 0 {
                self.dot(
                    i as i32 % 160 + dx,
                    i as i32 / 160 + dy,
                    u32::from_be_bytes([0, p[0], p[1], p[2]]),
                );
            }
        }
    }

    fn host(&mut self) {
        self.oval(89, 75, 35, 28, NIGHT);
        self.oval(91, 76, 34, 27, TEAL);
        self.oval(90, 81, 31, 23, BLUE);
        self.shape(&[(74, 52), (104, 49), (91, 88)], ICE);
        self.shape(&[(80, 47), (99, 44), (97, 56), (89, 62), (81, 57)], BROWN);
        self.shape(&[(78, 51), (90, 63), (80, 66), (75, 53)], SNOW);
        self.shape(&[(101, 49), (91, 63), (101, 64), (105, 52)], SNOW);
        self.shape(
            &[
                (86, 62),
                (95, 61),
                (93, 66),
                (96, 76),
                (91, 84),
                (88, 76),
                (89, 67),
            ],
            RED,
        );
        self.path(&[(89, 63), (94, 63)], GOLD);
        self.oval(89, 31, 22, 24, NIGHT);
        for x in [69, 109] {
            self.oval(x, 34, 5, 7, NIGHT);
            self.oval(x, 34, 4, 5, EMBER);
            self.oval(x, 34, 2, 3, RUST);
        }
        self.oval(89, 34, 18, 21, BROWN);
        self.oval(88, 35, 17, 19, EMBER);
        self.oval(87, 34, 16, 17, 0xf38c58);
        self.oval(86, 31, 14, 14, 0xfaa76f);
        self.shape(
            &[
                (66, 31),
                (65, 21),
                (70, 14),
                (68, 7),
                (80, 9),
                (91, 4),
                (101, 7),
                (108, 13),
                (112, 23),
                (104, 34),
                (101, 22),
                (96, 19),
                (89, 23),
                (79, 23),
                (83, 19),
                (74, 23),
                (72, 33),
            ],
            NIGHT,
        );
        self.shape(
            &[(71, 11), (80, 12), (92, 7), (100, 9), (95, 14), (80, 17)],
            PLUM,
        );
        self.path(&[(71, 11), (80, 12), (92, 7), (100, 9)], RUST);
        self.path(&[(68, 23), (72, 17), (70, 28)], BLUE);
        self.path(&[(104, 19), (107, 24), (105, 28)], BLUE);
        for x in [79, 96] {
            self.oval(x, 33, 2, 3, NIGHT);
            self.dot(x - 1, 32, LIGHT);
            self.path(&[(x - 4, 28), (x - 1, 26), (x + 3, 27)], NIGHT);
            self.rect(x - 3, 37, 6, 2, EMBER);
        }
        self.shape(&[(85, 33), (83, 38), (89, 38)], EMBER);
        self.path(&[(75, 42), (82, 48), (90, 48), (98, 41)], RUST);
        self.shape(&[(79, 43), (95, 42), (91, 46), (84, 46)], LIGHT);
        self.shape(
            &[
                (76, 43),
                (81, 39),
                (87, 40),
                (93, 39),
                (99, 42),
                (93, 43),
                (87, 42),
                (82, 43),
            ],
            INK,
        );
    }

    fn singer(&mut self) {
        self.shape(
            &[
                (43, 96),
                (48, 81),
                (76, 80),
                (88, 62),
                (94, 63),
                (87, 84),
                (80, 89),
                (84, 96),
            ],
            NIGHT,
        );
        self.shape(&[(79, 81), (89, 61), (95, 61), (89, 80), (83, 86)], RUST);
        self.shape(&[(79, 79), (89, 61), (93, 61), (87, 79), (81, 84)], CORAL);
        self.oval(91, 59, 5, 5, INK);
        self.oval(91, 59, 4, 4, CORAL);
        self.rect(88, 57, 6, 1, LEMON);
        self.oval(65, 95, 19, 14, RED);
        self.shape(&[(74, 85), (80, 76), (89, 82), (79, 91)], RED);
        self.path(&[(77, 79), (83, 84), (87, 85)], GOLD);
        self.oval(65, 83, 7, 6, GOLD);
        self.oval(65, 82, 6, 6, RUST);
        for (x, s) in [(50, -1), (79, 1)] {
            self.oval(x + s * 3, 70, 7, 8, NIGHT);
            self.oval(x + s * 4, 71, 5, 5, PLUM);
            self.shape(
                &[(x, 70), (x + s * 10, 78), (x + s * 6, 79), (x, 76)],
                NIGHT,
            );
            self.oval(x + s * 2, 65, 3, 4, GOLD);
            self.rect(x + s * 2, 62, 2, 3, LEMON);
        }
        self.oval(65, 65, 18, 20, NIGHT);
        self.oval(65, 69, 15, 15, EMBER);
        self.oval(65, 68, 14, 14, CORAL);
        self.oval(65, 69, 14, 11, 0xffb776);
        self.shape(
            &[
                (48, 69),
                (49, 56),
                (59, 47),
                (75, 50),
                (82, 59),
                (79, 69),
                (75, 60),
                (69, 64),
                (70, 60),
                (64, 64),
                (55, 65),
                (60, 60),
                (53, 63),
            ],
            NIGHT,
        );
        self.path(&[(51, 55), (56, 51), (64, 48), (71, 49), (75, 52)], RUST);
        self.path(&[(53, 56), (59, 53), (68, 53)], PLUM);
        self.oval(59, 69, 2, 3, NIGHT);
        self.dot(58, 68, LIGHT);
        self.path(&[(68, 70), (71, 68), (75, 69)], NIGHT);
        self.path(&[(68, 71), (71, 69), (75, 70)], NIGHT);
        self.oval(56, 73, 3, 1, RED);
        self.oval(74, 73, 3, 1, RED);
        self.oval(65, 76, 4, 3, BERRY);
        self.rect(61, 73, 9, 2, LIGHT);
        self.rect(64, 74, 2, 1, BERRY);
        self.rect(63, 77, 5, 2, RED);
    }
}
