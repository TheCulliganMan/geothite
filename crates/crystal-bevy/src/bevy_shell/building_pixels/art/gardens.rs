//! Plantings sit inside the existing wall footprint. The gate and the
//! steps around each live door stay clear, even on a four-square house.

use super::{
    BEAM, BERRY, BRASS, CEDAR, GOLD, ICE, IVORY, Kind, LIGHT, LINE, PINE, PORCH, Plot, Ramp, SNOW,
    STONE, Sprite, WALL,
};

const LEAVES: Ramp = [0x183642, 0x175143, 0x337748, 0x6ab347, 0xbdde63];
const AUTUMN: Ramp = [0x492239, 0x90313e, 0xc64d36, 0xf98439, 0xffcb54];
const FROST: Ramp = [PINE[0], PINE[1], PINE[2], ICE, SNOW];
pub(super) const CROWN: &[&str] = &[
    "     oooo      ",
    "  ooo#++#oo    ",
    " o#+##+#=##oo  ",
    "o#++#=##=+#=#o ",
    "o#=#=#+###==o  ",
    " o==##=#====.oo",
    "o+#=#=.=###==.o",
    "o#=#==.=#==..o ",
    " o===...==...o ",
    "  o..o....ooo  ",
    "   oo oooo     ",
];

impl Sprite {
    // A recessed roof can expose several WALL squares to the street texture.
    // Work behind the final silhouette, before filling narrow gaps with paving.
    // Both CLEAR and the fallback street have zero relief at this point.
    pub(super) fn wall_plantings(&mut self, plot: Plot) {
        self.depth = WALL;
        for y in (0..self.h).step_by(16) {
            for x in (0..self.w).step_by(16) {
                let door = self.door >= 0
                    && y == self.h - 16
                    && (x + 8 - self.door).abs() <= if self.double { 8 } else { 0 };
                if door || !plot.covers(plot.x + x / 8, plot.y + y / 8) {
                    continue;
                }
                let start = (y * self.w + x) as usize;
                let stride = self.w as usize;
                let offset = |i: usize| start + i / 16 * stride + i % 16;
                // Leave tight gable notches alone. Count only up to the point
                // where the building already owns most of this square.
                if (0..256).filter(|&i| self.pixels[offset(i)] >> 26 != 0).nth(128).is_some() {
                    continue;
                }
                let original: [_; 256] = std::array::from_fn(|i| self.pixels[offset(i)]);
                let cap = if self.snow { SNOW } else { STONE[4] };
                let leaves = if self.snow { FROST } else { LEAVES };
                let phase = (x / 16 + y / 16 + (self.seed % 3) as i32) % 3;
                self.courses(
                    x, y + 10, 16,
                    &[LINE, cap, STONE[2], STONE[3], STONE[1], LINE],
                );
                self.rect(x + 4 + phase * 3, y + 12, 1, 3, STONE[1]);
                self.motif(x + phase % 2, y + phase, CROWN, leaves);
                for (i, ink) in original.into_iter().enumerate() {
                    if ink >> 26 != 0 {
                        self.pixels[offset(i)] = ink;
                    }
                }
            }
        }
    }

    pub(super) fn forecourt(&mut self) {
        if self.w < 64 || self.h <= 32 {
            return;
        }
        self.depth = PORCH;
        let far = if self.door < self.w / 2 {
            self.w - 8
        } else {
            7
        };
        let near = self.w - 1 - far;
        let bottom = self.h - 1;
        let side = if far == 7 { 1 } else { -1 };
        match self.kind {
            Kind::House | Kind::Inn => {
                if self.kind == Kind::House && !self.snow {
                    self.pickets(far, side);
                }
                if self.snow {
                    self.spruce(far, bottom);
                } else if self.kind == Kind::House && self.seed % 4 == 1 {
                    self.planter(far + side, bottom);
                } else if self.kind == Kind::Inn || self.seed % 3 == 1 {
                    self.climber(far, side);
                    self.planter(far, bottom);
                } else {
                    self.tree(far, bottom);
                }
                self.flowerbed(near, bottom);
            }
            Kind::Lodge => {
                self.spruce(near, bottom);
                if self.door < 0 {
                    self.spruce(far, bottom);
                }
            }
            Kind::Books | Kind::Bakery | Kind::Shop => {
                if self.kind == Kind::Books && self.h > 64 || self.kind == Kind::Bakery {
                    self.climber(far, side);
                }
                self.planter(far, bottom);
                if self.w >= 96 {
                    self.planter(near, bottom);
                }
            }
            Kind::Barn => {
                for (dx, dy) in [(-3, 0), (5, 0), (0, -5)] {
                    let x = far + dx * side - 4;
                    self.rect(x, bottom + dy - 7, 10, 7, LINE);
                    self.courses(
                        x + 1,
                        bottom + dy - 6,
                        8,
                        &[LIGHT, GOLD, BRASS, GOLD, BRASS],
                    );
                    for offset in [2, 7] {
                        self.rect(x + offset, bottom + dy - 6, 1, 5, BEAM);
                    }
                }
            }
            Kind::Glasshouse => {
                self.flowerbed(far, bottom);
                self.flowerbed(near, bottom);
            }
            _ => {}
        }
    }

    fn pickets(&mut self, x: i32, step: i32) {
        for dx in -5..20 {
            let post = x + dx * step;
            if post.abs_diff(self.door) < 13 {
                break;
            }
            self.courses(post, self.h - 5, 1, &[BEAM, IVORY[3], BEAM]);
            if (dx + 5) % 5 == 1 {
                self.rect(post - 1, self.h - 8, 4, 8, BEAM);
                self.rect(post, self.h - 9, 2, 1, BEAM);
                self.rect(post, self.h - 8, 2, 7, IVORY[3]);
                self.rect(post, self.h - 8, 1, 6, IVORY[4]);
            }
        }
    }

    fn tree(&mut self, x: i32, bottom: i32) {
        let color = if self.seed.is_multiple_of(3) {
            AUTUMN
        } else {
            LEAVES
        };
        self.rect(x - 3, bottom - 23, 6, 22, LINE);
        self.rect(x - 2, bottom - 20, 4, 19, CEDAR[1]);
        self.rect(x - 2, bottom - 16, 1, 12, CEDAR[3]);
        for i in 0..6 {
            self.rect(x - i - 1, bottom - 9 - i, 3, 2, BEAM);
            self.rect(x + i - 1, bottom - 12 - i, 3, 2, BEAM);
        }
        let inward = if x < self.w / 2 { 1 } else { -1 };
        for (dx, dy) in [(3, 17), (-2, 20), (1, 25), (4, 29), (0, 34)] {
            self.motif(x - 7 + dx * inward, bottom - dy, CROWN, color);
        }
        self.flowerbed(x, bottom);
    }

    pub(super) fn spruce(&mut self, x: i32, bottom: i32) {
        let p = if self.snow { FROST } else { PINE };
        self.rect(x - 2, bottom - 12, 5, 12, LINE);
        self.rect(x - 1, bottom - 8, 2, 7, CEDAR[2]);
        for i in 0..4 {
            let tip = bottom - 32 + i * 6;
            let span = 4 + i;
            for d in -span..=span {
                let v = i32::abs(d);
                let y = tip + v * 8 / span;
                let fringe = tip + 10 + (v + i) % 3;
                self.rect(x + d, y, 1, fringe - y, p[0]);
                if v == span {
                    continue;
                }
                self.rect(
                    x + d,
                    y + 1,
                    1,
                    fringe - y - 2,
                    p[if d > 1 { 1 } else { 2 }],
                );
                let rise = if self.snow { 4 } else { 2 };
                self.rect(
                    x + d,
                    y + 1,
                    1,
                    (rise - v / 3).max(1),
                    p[if d > 1 { 3 } else { 4 }],
                );
            }
        }
        if self.snow {
            self.drift(x - 6, bottom - 2, 12);
        }
    }

    fn flowerbed(&mut self, x: i32, bottom: i32) {
        self.rect(x - 6, bottom - 4, 13, 5, LINE);
        self.courses(x - 5, bottom - 3, 11, &[CEDAR[4], CEDAR[2], CEDAR[1]]);
        if self.snow {
            self.drift(x - 6, bottom - 5, 13);
            return;
        }
        for dx in -6..=6 {
            let dy = (dx * dx + dx + 8) % 5;
            self.rect(x + dx, bottom - 6 - dy / 2, 1, 4 + dy / 2, LEAVES[1]);
            self.dot(x + dx, bottom - 6 - dy / 2, LEAVES[3]);
        }
        for (dx, y) in [(-4, 7), (0, 9), (4, 6)] {
            let petals = if dx == 0 { GOLD } else { BERRY[3] };
            self.rect(x + dx - 1, bottom - y, 3, 2, BERRY[1]);
            self.rect(x + dx - 1, bottom - y - 1, 3, 2, petals);
            self.dot(x + dx, bottom - y, LIGHT);
        }
    }

    // Trailing vines bend around the cornice and drop in unequal lengths.
    fn climber(&mut self, x: i32, dir: i32) {
        let top = if self.kind == Kind::Books {
            10
        } else {
            self.h - 32
        };
        for i in (top..(top + 28).min(self.h - 7)).step_by(5) {
            let offset = (i / 5 % 3 - 1) * dir;
            self.greenery(x + offset, i + 5, 1);
        }
        for i in 0..4 {
            let a = x + dir * i * 4;
            self.greenery(a, top + 3 + i % 2 * 2, 1);
            for j in 0..[7, 3, 6, 2][i as usize] {
                let l = a + dir * (j % 2);
                self.rect(
                    l - 1,
                    top + 1 + j,
                    3 - j / 4,
                    1,
                    if j < 2 { PINE[1] } else { 0x814794 },
                );
                self.dot(l, top + 1 + j, if j % 3 == 1 { 0xffd2f6 } else { 0xcf8bdf });
            }
        }
    }
}
