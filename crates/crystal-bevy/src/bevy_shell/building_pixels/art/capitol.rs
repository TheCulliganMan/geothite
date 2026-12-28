//! Wabasha Hill. All three arches fit above the approach on a 160×144
//! screen. The west arch contains the live door, the others have stone sills.
use super::{
    AMBIENT, BEAM, BRASS, COPPER, EAVE, GOLD, IVORY, LIGHT, LINE, LIT, PINE, PORCH, Ramp,
    SLATE, SNOW, STONE, Sprite, TRIM, WALL,
};

const MARBLE: Ramp = [0x302e48, 0x686889, 0xa9acc2, 0xe2dfd4, SNOW];
const GILDING: Ramp = [0x522e30, 0xa05924, 0xe89021, GOLD | LIT, LIGHT | LIT];
const QUADRIGA: &[&str] = &[
    "                +    #    ",
    "           +   #     #    ",
    "           ## #      #    ",
    "         #=##=#      #    ",
    "   +    #  ##..  +   #    ",
    "  +#   +#  ==  +##  +#    ",
    " o##o o##o ###o##o o##o   ",
    " #=#. #=#.###.#=#. #=#.   ",
    "  #=   #= ###  #=   #=    ",
    " .+##=.+##=== .+##=.+##=  ",
    "  #=#. #=#...  #=#. #=#.  ",
    " =..# =..#oo  =..# =..#   ",
    "o##o#o##o#oo#o##o#o##o#oo ",
];

impl Sprite {
    pub(super) fn capitol(&mut self) {
        let c = self.w / 2;
        let base = self.h;
        let p = MARBLE;
        self.roof = COPPER;
        self.fixtures.eave = Some(base - 24);
        self.depth = WALL;
        // A deep evergreen screen sets off the white dome. Stagger the
        // crowns so that the park behind the wings reads as a single slope.
        self.rect(0, base - 64, self.w, 36, PINE[0]);
        for i in 0..12 {
            self.spruce(4 + i * 11, base - 33 + i % 3 * 2);
        }
        for x in [20, self.w - 21] {
            self.rect(x - 1, base - 58, 3, 27, LINE);
            self.rect(x, base - 57, 1, 26, IVORY[3]);
            self.dot(x, base - 58, GOLD | LIT);
            let dir = if x < c { 1 } else { -1 };
            for u in 1..15 {
                let v = base - 55 + u / 6;
                self.rect(x + u * dir, v, 1, 10, LINE);
                self.rect(x + u * dir, v + 1, 1, 8, if u < 7 { 0x273877 } else { 0x57bdd9 });
            }
            self.courses(x + 4 * dir, base - 52, 1, &[SNOW, GOLD, SNOW]);
            self.rect(x + 4 * dir - 1, base - 51, 3, 1, SNOW);
        }
        // Recessed side galleries, raised pavilions and a continuous rusticated base.
        self.rect(0, base - 29, self.w, 28, LINE);
        self.rect(1, base - 27, self.w - 2, 24, p[3]);
        for left in [1, self.w - 26] {
            self.courses(left, base - 33, 25, &[LINE, p[4], p[2], p[1], LINE, p[4], p[2]]);
            for x in [left + 3, left + 14] {
                self.window(x, base - 24, 8, 14, false);
                self.courses(x - 1, base - 26, 10, &[p[1], p[4]]);
            }
            self.courses(left, base - 9, 25, &[p[1], p[4], p[2], p[1], p[2], p[1]]);
            for x in [left, left + 11, left + 22] {
                self.rect(x, base - 26, 3, 17, p[2]);
                self.rect(x, base - 26, 1, 17, p[4]);
            }
        }
        self.dome(c, base - 64);
        self.depth = TRIM;
        self.rect(c - 38, base - 25, 77, 24, p[1]);
        for x in [c - 24, c, c + 24] {
            for dx in -10i32..=10 {
                let y = base - 15 - (100 - dx * dx).isqrt();
                self.rect(x + dx, y, 1, base - y - 4, LINE);
                self.courses(x + dx, y, 1, &[p[3], p[2]]);
            }
            if x != self.door {
                self.window(x - 6, base - 19, 13, 11, false);
                self.courses(x - 9, base - 8, 19, &[p[4], p[2], p[1], p[3], p[1]]);
            }
        }
        self.depth = PORCH;
        for x in [c - 36, c - 12, c + 12, c + 36] {
            for (dx, shade) in [1, 4, 3, 2, 3, 1].into_iter().enumerate() {
                self.rect(x - 3 + dx as i32, base - 24, 1, 20, p[shade]);
            }
            for y in [base - 24, base - 6] {
                self.courses(x - 4, y, 9, &[LINE, p[4], p[2], p[1]]);
            }
        }
        self.courses(c - 40, base - 28, 81, &[LINE, p[4], p[3], p[1], LINE]);
        self.motif(c - 12, base - 41, QUADRIGA, GILDING);
        self.courses(c - 15, base - 28, 31, &[GOLD, BRASS, BEAM]);
    }

    fn dome(&mut self, c: i32, y: i32) {
        let p = if self.night {
            [LINE, 0x475a88, 0x738fb1, 0xaec6dd, 0xebfff5].map(|ink| ink | AMBIENT)
        } else {
            MARBLE
        };
        self.depth = EAVE;
        self.rect(c - 4, y + 4, 9, 7, LINE);
        for dx in [-3, 0, 3] {
            self.rect(c + dx - 1, y + 5, 2, 5, p[3]);
            self.rect(c + dx, y + 5, 1, 5, SNOW);
        }
        self.courses(c - 5, y + 3, 11, &[LINE, p[4], p[1]]);
        self.rect(c - 2, y, 5, 4, LINE);
        self.rect(c - 1, y, 3, 3, GOLD | LIT);
        self.dot(c - 1, y, LIGHT | LIT);
        for row in 0..16i32 {
            let r = (18 * 18 - (16 - row).pow(2)).isqrt();
            for dx in -r..=r {
                let u = dx * 18 / r;
                let tone = match u {
                    -18 | 18 => 0,
                    _ if row == 0 => 0,
                    -17..=-13 | 5..=11 => 2,
                    -12..=-5 => 4,
                    -4..=4 => 3,
                    _ => 1,
                };
                self.dot(c + dx, y + 10 + row, p[tone]);
            }
            for rib in [-14, -7, 0, 7, 14] {
                let x = c + rib * r / 18;
                self.dot(x, y + 10 + row, p[1]);
                self.dot(x - 1, y + 10 + row, p[if rib > 0 { 2 } else { 4 }]);
            }
        }
        self.rect(c - 22, y + 26, 45, 10, SLATE[0]);
        self.courses(c - 23, y + 25, 47, &[LINE, SNOW, p[2], LINE]);
        for dx in (-21..=21).step_by(6) {
            self.rect(c + dx - 1, y + 29, 3, 7, p[2]);
            self.rect(c + dx - 1, y + 29, 1, 7, SNOW);
        }
    }

    pub(super) fn capitol_mall(&mut self) {
        // x36–37 is the original stair. The wider east flight carries the
        // approach straight up to x40. Both landings are walkable throughout.
        let p = MARBLE;
        self.depth = WALL;
        for y in [0, 64] {
            for j in 0..4 {
                for i in 0..12 {
                    let x = i * 16;
                    let v = y + j * 8;
                    self.rect(x, v, 16, 8, p[2]);
                    let stone = [0xc7bcb5, 0xcec5c2, 0xd9d5ca, 0xccbfbd];
                    self.rect(x, v, 15, 7, stone[((i * 3 + j) % 4) as usize]);
                    self.rect(x, v, 15, 1, p[3]);
                }
            }
            for j in [3, 28] {
                self.courses(0, y + j, self.w, &[p[2], p[4]]);
            }
            for x in [94, 157] {
                self.rect(x, y, 2, 32, p[1]);
                self.rect(x, y, 1, 32, IVORY[3]);
            }
        }
        for i in 0..8 {
            self.courses(64, 32 + i * 4, 96, &[p[4], p[3], p[2], p[1]]);
            for x in [67, 155] {
                self.rect(x, 32 + i * 4, 2, 3, IVORY[2]);
            }
        }
        // North Star inlay at the foot of the main flight.
        for dy in -13i32..=13 {
            for dx in -13i32..=13 {
                let d = dx * dx + dy * dy;
                let ink = if dx.abs().max(dy.abs()) + 3 * dx.abs().min(dy.abs()) <= 13 {
                    if dx + dy < 0 { LIGHT } else { GOLD }
                } else if d <= 105 {
                    SLATE[2]
                } else if d <= 135 {
                    BRASS
                } else {
                    continue;
                };
                self.dot(128 + dx, 80 + dy, ink);
            }
        }
        for x in [0, 32, 160] {
            // These are the three native planted terrace beds, not paving
            // or a retaining wall. The low hedge keeps exactly its outline
            // and stone border; only its horizontal surfaces collect snow.
            let (base, hedge, rim, shadow) = if self.snow {
                (0xb5ccd5, 0xd8e9ec, [SNOW, super::ICE], 0x91aebc)
            } else {
                (0x306a48, 0x629644, [0xbfd86b, 0x8cba4b], 0x457844)
            };
            self.rect(x, 32, 32, 32, base);
            for dx in 0..32 {
                let ledge = 37 + (dx + x / 4) % 13 / 4;
                self.rect(x + dx, ledge, 1, 60 - ledge, hedge);
                self.courses(x + dx, ledge, 1, &rim);
                let shade = 50 + (dx / 4 + x / 8) % 4;
                self.rect(x + dx, shade, 1, 56 - shade, shadow);
            }
            for row in 0..2 {
                for dx in (0..32).step_by(8) {
                    self.courses(x + dx, 56 + row * 4, 8, &[p[4], p[2], p[2], p[1]]);
                    self.rect(x + dx + row * 4, 57 + row * 4, 1, 2, p[1]);
                }
            }
            self.greenery(x + 10, 45, 4);
            self.greenery(x + 24, 51, 3);
        }
        self.depth = PORCH;
        for x in [59, 164] {
            self.rect(x - 4, 32, 9, 32, LINE);
            self.rect(x - 3, 33, 7, 27, p[2]);
            self.rect(x - 3, 33, 2, 27, p[4]);
            self.courses(x - 4, 59, 9, &[p[4], p[3], p[1], LINE]);
            self.rect(x - 4, 32, 9, 12, LINE);
            self.rect(x - 3, 33, 7, 9, STONE[1]);
            for dx in [-2, 1] {
                let glow = if self.night { LIGHT | LIT } else { GOLD };
                self.rect(x + dx, 34, 2, 7, glow);
            }
            self.courses(x - 3, 42, 7, &[BRASS, BEAM]);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{CLEAR, Fixtures, Kind};
    #[test]
    fn capitol_mall_retains_granite_flights_lamps_and_dormant_sprigs() {
        for night in [false, true] {
            let make = |snow| {
                let mut sprite = Sprite {
                    depth: 0, w: 192, h: 96, door: -1, kind: Kind::CapitolMall,
                    double: false, seed: 0, snow, night, roof: COPPER, wall: STONE,
                    pixels: vec![CLEAR;192*96], fixtures: Fixtures::default(),
                };
                sprite.capitol_mall();
                sprite.pixels
            };
            let clear = make(false);
            let winter = make(true);
            let thaw = make(false);
            assert_eq!(clear, thaw, "thaw restores original palette and geometry");
            for x in [0,32,160] {
                let mut summer_hedge = 0;
                for y in 32..56 {
                    for col in x..x+32 {
                        let i = y*192+col;
                        if clear[i] & 0xffffff == 0x629644 {
                            summer_hedge += 1;
                            assert!(matches!(winter[i] & 0xffffff, 0xd8e9ec | 0x91aebc | SNOW | super::super::ICE | 0x20324e | 0x255267 | 0x439897));
                        }
                    }
                }
                assert!(summer_hedge >= 100);
            }
            for y in 0..96 {
                for x in 0..192 {
                    let bed = (32..56).contains(&y) && ((0..64).contains(&x) || (160..192).contains(&x));
                    // Existing sprigs extend above the top of the hedge;
                    // only compare pavement, walls, lamps and granite edges.
                    if !bed && !(24..32).contains(&y) {
                        assert_eq!(clear[y*192+x], winter[y*192+x], "non-bed pixel ({x},{y})");
                    }
                }
            }
        }
    }
}
