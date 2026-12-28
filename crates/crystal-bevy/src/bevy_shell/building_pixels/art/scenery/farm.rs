//! Farmyard silhouettes sit on the blocked side of each field boundary.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LIGHT, LINE, LIT, PINE, PORCH, SNOW,
    SLATE, STONE, Sprite, TRIM, WALL,
};

// Parking aprons stay within the same native blocked plot. Two shallow
// compacted tire tracks and irregular slush edges separate packed snow from
// actual cultivated fields; most of the apron still reads as continuous snow.
fn farm_winter_yard_ink(x: i32, y: i32, w: i32, h: i32, top: i32) -> u32 {
    let wave = (x / 13 + x / 31).rem_euclid(4) - 1;
    let rut = (y - (h - 8 + wave)).abs().min((y - (h - 16 + wave)).abs());
    let weather = (x / 7 * 13 + x / 19 * 5 + y / 4 * 17).rem_euclid(13);
    let grain = (x * 13 + y * 19 + x / 7 * 23).rem_euclid(71);
    if y < top + 3 {
        if weather < 4 { 0xc3d4df } else { 0xd5e6ef }
    } else if x > 7 && x < w - 9 && rut <= 1 && weather < 9 {
        if grain < 9 { 0x9babb6 } else if rut == 0 { 0xc1c9cb } else { 0xcddbe4 }
    } else if x > 8 && x < w - 10 && rut <= 3 && weather < 4 {
        0xd5e1e6
    } else if grain < 2 {
        0xcbdce6
    } else if grain < 6 || y > h - 4 {
        0xe8f1f7
    } else {
        0xdceaf2
    }
}

impl Sprite {
    fn yard(&mut self, top: i32) {
        for y in top..self.h {
            let edge = 1 + (self.h - y) / 9;
            for x in edge..self.w - edge {
                let fleck = (x / 3 * 13 + y * 19 + x / 7 * 23) % 71;
                self.dot(
                    x,
                    y,
                    if self.snow {
                        farm_winter_yard_ink(x, y, self.w, self.h, top)
                    } else { match fleck {
                        0..=2 => IVORY[2],
                        3..=6 => 0xf8de89,
                        _ if y < top + 4 => CEDAR[2],
                        _ if y % 11 == 0 => 0xdfb065,
                        _ => 0xe7bf73,
                    } },
                );
            }
        }
    }

    fn fence(&mut self, base: i32) {
        for y in [base - 13, base - 7] {
            self.courses(
                2, y, self.w - 4,
                if self.snow { &[SNOW, ICE, 0xb5b2ac, BEAM] }
                else { &[BEAM, IVORY[4], IVORY[2], BEAM] },
            );
            if self.snow {
                // Powder on the upper rail, not an indiscriminate white face.
                for x in (5..self.w - 5).step_by(7) {
                    self.rect(x, y + 1, 3, 1, SNOW);
                }
            }
        }
        let count = (self.w - 8) / 14;
        for n in 0..=count {
            let x = 4 + (self.w - 9) * n / count;
            self.rect(x - 2, base - 16, 5, 17, LINE);
            self.rect(x - 1, base - 15, 3, 15, CEDAR[2]);
            self.rect(x - 1, base - 15, 1, 14, CEDAR[4]);
            self.courses(
                x - 2, base - 17, 5,
                if self.snow { &[LINE, SNOW, ICE] }
                else { &[LINE, IVORY[4], BEAM] },
            );
            if self.snow {
                self.dot(x - 2, base - 16, SNOW);
                self.dot(x + 2, base - 16, ICE);
                self.rect(x - 1, base - 14, 2, 2, 0xcbdde6);
            }
            for y in [base - 12, base - 6] {
                self.dot(x, y, LINE);
            }
        }
    }

    // The fenced side of Nelson Farm sits behind the farmhouse. Its only
    // opening is a high hayloft, keeping the playable front door distinct.
    pub(super) fn nelson_farm(&mut self) {
        self.depth = WALL;
        self.yard(94);
        self.grain_silo();
        self.depth = TRIM;
        // A slate gambrel with a shallow ridge and two steep lower pitches.
        for dx in -35i32..=35 {
            let x = 36 + dx;
            let rise = dx.abs();
            let y = 34 + rise.min(21) / 2 + (rise - 21).max(0) * 2;
            if rise <= 32 {
                let shade = match dx {
                    -32 | 32 => LINE,
                    _ if x % 5 == 0 => BERRY[1],
                    _ if x % 5 == 1 && dx < 14 => BERRY[3],
                    _ => BERRY[2],
                };
                self.rect(x, y + 5, 1, 108 - y, shade);
            }
            self.courses(
                x,
                y,
                1,
                &[
                    LINE,
                    if self.snow { SNOW } else if dx < 0 { ICE } else { SLATE[3] },
                    if self.snow { 0xd1e7f1 } else { SLATE[2] },
                    if self.snow { ICE } else { SLATE[1] },
                    LINE,
                    IVORY[4],
                    IVORY[3],
                    BEAM,
                ],
            );
        }
        for x in [5, 64] {
            self.rect(x, 72, 3, 40, IVORY[3]);
            self.rect(x, 72, 1, 40, LIGHT);
        }
        self.courses(3, 77, 67, &[LINE, LIGHT, IVORY[3], BEAM, LINE]);
        self.courses(3, 109, 67, &[BEAM, STONE[4], STONE[2], STONE[1], LINE]);
        for x in [12, 30, 48] {
            self.window(x, 86, 13, 12, false);
            self.courses(x - 1, 84, 15, &[LINE, LIGHT]);
        }

        // Open shutters, white diagonal braces and loose straw over the sill.
        self.depth = EAVE;
        self.rect(24, 52, 25, 24, LINE);
        self.rect(25, 53, 23, 22, LIGHT);
        self.rect(27, 55, 19, 19, BEAM);
        for x in [13, 49] {
            self.rect(x, 56, 11, 18, LINE);
            self.rect(x + 1, 57, 9, 16, BERRY[1]);
            for d in 0..9 {
                self.rect(x + 1 + d, 57 + d * 14 / 8, 1, 2, IVORY[3]);
                self.rect(x + 1 + d, 71 - d * 14 / 8, 1, 2, LIGHT);
            }
        }
        for x in 27..46 {
            let y = 62 + (x - 36i32).abs() / 2 + x * 7 % 5;
            self.rect(x, y, 1, 76 - y, BRASS);
            self.rect(x, y, 1, 4, GOLD);
            self.dot(x, y, LIGHT);
        }
        self.courses(23, 74, 27, &[LINE, CEDAR[4], CEDAR[1]]);
        self.lantern(36, 43);
        self.depth = PORCH;
        self.straw_bale(55, 98);
        self.straw_bale(73, 98);
        self.straw_bale(64, 83);
        self.fence(123);
        for x in [4, 18, 39, 77, 89] {
            self.greenery(x, 126, 1);
        }
    }

    fn grain_silo(&mut self) {
        // Bands bow down across the cylinder. The ladder stays on the
        // shaded right edge, visible beside the projecting barn roof.
        for dx in -18i32..=18 {
            let x = 74 + dx;
            let crown = (18 * 18 - dx * dx).isqrt();
            let top = 24 - crown;
            let bow = 4 - dx * dx / 81;
            let shade = match dx {
                -18 | 18 => 0,
                -17..=-13 | 6..=10 => 2,
                -12..=-7 => 4,
                -6..=5 => 3,
                _ => 1,
            };
            self.rect(x, top, 1, 103 + bow - top, LINE);
            if shade == 0 {
                continue;
            }
            self.rect(x, top + 1, 1, 25 + bow - top, SLATE[shade]);
            if self.snow {let run=(24+bow-top).max(1);let cover=(run*3/4+(x%4)-1).clamp(1,run);
                self.rect(x,top+1,1,cover,SNOW);self.dot(x,top+cover+1,ICE);}

            self.rect(x, 26 + bow, 1, 75, STONE[shade]);
            self.courses(x, 24 + bow, 1, &[LINE, ICE, SLATE[2], LINE]);
            for y in (34..99).step_by(10) {
                self.courses(x, y + bow, 1, &[STONE[1], STONE[shade.max(3)]]);
            }
        }
        self.courses(69,3,11,if self.snow{&[LINE,SNOW,ICE,SLATE[1],LINE]}else{&[LINE,ICE,SLATE[3],SLATE[1],LINE]});
        for x in [84, 91] {
            self.rect(x, 21, 2, 79, LINE);
            self.rect(x, 22, 1, 77, SLATE[3]);
        }
        for y in (23..100).step_by(6) {
            self.courses(85, y, 6, &[SLATE[4], LINE]);
        }
    }

    pub(super) fn paddock(&mut self) {
        let (w, h) = (self.w, self.h);
        self.yard(18);
        self.fence(25);
        for x in [4, w - 6] {
            for y in (24..h - 2).step_by(12) {
                self.rect(x - 1, y - 11, 4, 13, BEAM);
                self.rect(x, y - 11, 2, 13, IVORY[3]);
                self.courses(
                    x - 2, y - 9, 6,
                    if self.snow { &[LINE, SNOW, ICE, BEAM] }
                    else { &[LINE, IVORY[4], CEDAR[2], BEAM] },
                );
            }
        }
        // Feed rack with split timber supports, hay and a hanging brass bell.
        let y = h / 2;
        for x in [13, 35] {
            self.rect(x - 2, y - 13, 5, 28, BEAM);
            self.rect(x - 1, y - 12, 2, 26, CEDAR[3]);
        }
        for x in 11..=37i32 {
            let top = y - 7 + (x - 24).abs() / 3 + x % 3;
            self.rect(x, top, 1, y + 11 - top, GOLD);
            self.rect(x, top, 1, 5, IVORY[4]);
            if self.snow { self.rect(x, top, 1, 2 + (x % 3 == 0) as i32, SNOW); }
            if x % 4 == 0 {
                self.rect(x, y + 1, 2, 10, BEAM);
            }
        }
        for dy in [0, 9] {
            self.courses(10, y + dy, 29, &[LINE, CEDAR[4], CEDAR[2], BEAM]);
        }
        self.courses(
            9, y - 16, 36,
            if self.snow { &[LINE, SNOW, ICE, BERRY[1], LINE] }
            else { &[LINE, BERRY[3], BERRY[2], BERRY[1], LINE] },
        );
        self.motif(
            38,
            y - 11,
            &[
                "   o   ", "   o   ", "  ooo  ", " o+#=o ", " o##=o ", "o+###=o", "ooooooo",
                "   =   ",
            ],
            [LINE, BEAM, BRASS, GOLD, IVORY[4]],
        );
        let trough = w - 33;
        self.rect(trough, h - 31, 23, 12, LINE);
        self.courses(
            trough + 1,
            h - 30,
            21,
            if self.snow { &[SNOW, ICE, COPPER[2], ICE, SLATE[1]] } else { &[SLATE[4], COPPER[1], COPPER[2], ICE, SLATE[1]] },
        );
        self.rect(trough + 1, h - 25, 21, 5, SLATE[3]);
        self.rect(trough + 3, h - 25, 5, 5, SLATE[4]);
        if w > 80 {
            self.straw_bale(w - 34, 16);
            self.straw_bale(w - 51, 18);
        }
        self.depth = PORCH;
        self.fence(h - 4);
        for x in [9, w / 2, w - 11] {
            self.greenery(x, h - 1, 1);
        }
    }

    fn tire(&mut self, x: i32, y: i32, r: i32) {
        for j in -r..=r {
            for i in -r..=r {
                let d = i * i + j * j;
                if d > r * r {
                    continue;
                }
                let ink = match d {
                    0..=4 => BEAM,
                    _ if d < (r / 2 - 1).pow(2) => BRASS,
                    _ if d < (r / 2 + 1).pow(2) => IVORY[4],
                    _ if d > (r - 1).pow(2) => LINE,
                    _ if (i + j.abs()) % 5 == 0 => SLATE[2],
                    _ if i + j < 0 => SLATE[1],
                    _ => LINE,
                };
                self.dot(x + i, y + j, ink);
            }
        }
        self.dot(x - 1, y - 1, ICE);
    }

    pub(super) fn tractor(&mut self) {
        let y = self.h - 10;
        let trailer = self.w > 100;
        let x = if trailer { 44 } else { 10 };
        let body = if trailer { PINE } else { BERRY };
        self.yard(y - 24);
        self.fence(y - 24);
        self.courses(x + 1, y - 1, 68, if self.snow {
            &[0xa5b6c3, 0xc4d3db, 0xd6e4ec]
        } else { &[0xad7352, 0xc69159, 0xdca760] });
        if trailer {
            self.rect(20, y - 11, 37, 4, LINE);
            self.rect(6, y - 32, 35, 21, LINE);
            for row in 0..4 {
                self.courses(
                    7,
                    y - 31 + row * 5,
                    33,
                    &[GOLD, BRASS, BRASS, CEDAR[2], BEAM],
                );
            }
            for col in [10, 22, 34] {
                self.rect(col, y - 31, 3, 20, CEDAR[1]);
                self.rect(col, y - 31, 1, 20, CEDAR[4]);
            }
            if self.snow {
                self.courses(7, y - 32, 33, &[SNOW, ICE]);
                for col in [10, 22, 34] {
                    self.rect(col - 1, y - 33, 5, 2, SNOW);
                    self.dot(col + 3, y - 31, ICE);
                }
            }
            self.tire(23, y - 9, 9);
        }
        self.rect(x + 11, y - 24, 53, 15, LINE);
        self.rect(x + 12, y - 47, 27, 30, LINE);
        self.rect(x + 14, y - 45, 22, 22, COPPER[1]);
        self.rect(x + 16, y - 44, 19, 11, COPPER[3]);
        for i in 0..8 {
            self.rect(x + 17 + i, y - 37 - i, 3, 1, ICE);
        }
        self.rect(x + 27, y - 45, 3, 20, LINE);
        self.courses(x + 9, y - 50, 33, &[LINE, if self.snow { SNOW } else { IVORY[4] },
            if self.snow { ICE } else { body[3] }, body[2], LINE]);
        self.rect(x + 51, y - 43, 5, 20, LINE);
        self.rect(x + 52, y - 42, 2, 17, SLATE[3]);
        self.courses(
            x + 50, y - 45, 8,
            if self.snow { &[LINE, SNOW, ICE] } else { &[LINE, SLATE[4], LINE] },
        );
        if self.snow {
            for col in x + 11..x + 42 {
                let sag = ((col - x) / 6 % 3 == 1) as i32;
                self.dot(col, y - 50 - sag, SNOW);
                self.dot(col, y - 49, ICE);
            }
        }
        self.rect(x + 29, y - 29, 39, 17, LINE);
        self.rect(x + 30, y - 28, 37, 15, body[2]);
        self.courses(
            x + 30,
            y - 28,
            36,
            &[if self.snow { SNOW } else { body[4] },
              if self.snow { ICE } else { body[3] }, body[3], body[2], IVORY[4]],
        );
        for col in (46..63).step_by(3) {
            self.rect(x + col, y - 21, 2, 6, body[0]);
        }
        self.rect(x + 62, y - 26, 4, 3, GOLD | LIT);
        self.rect(x + 34, y - 12, 11, 5, LINE);
        self.rect(x + 35, y - 11, 9, 2, SLATE[3]);
        self.tire(x + 17, y - 15, 15);
        self.tire(x + 58, y - 10, 10);
        let fender = if self.snow { [LINE, SNOW, ICE, LINE] } else { [LINE, body[4], body[2], LINE] };
        for i in -16i32..=16 {
            self.courses(x + 17 + i, y - 34 + i * i / 30, 1, &fender);
        }
        if self.snow {
            for i in -8i32..=8 {
                let crest = y - 20 + i * i / 17;
                self.dot(x + 58 + i, crest, SNOW);
                self.dot(x + 58 + i, crest + 1, ICE);
            }
        }
        for x in [6, 18, self.w - 11] {
            self.greenery(x, self.h - 2, 1);
        }
    }
}
