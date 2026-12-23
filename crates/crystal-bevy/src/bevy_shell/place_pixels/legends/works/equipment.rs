//! Multi-tile equipment. All dimensions are native pixels.

use super::{
    AMBER, BLUE, CORAL, Color, DARK, GOLD, ICE, INK, IRON, LIGHT, MINT, Plan, RED, RUST, SLATE,
    STEEL, TEAL, WHITE,
};

impl Plan<'_> {
    pub(super) fn pipe(&mut self, x: i32, y: i32, length: i32, vertical: bool, coat: Color) {
        let mut strip = |s: i32, t: i32, len: i32, w: i32, c: Color| {
            if vertical {
                self.rect(x + t, y + s, w, len, c);
            } else {
                self.rect(x + s, y + t, len, w, c);
            }
        };
        strip(0, 1, length, 10, INK);
        strip(0, 2, length, 7, coat);
        strip(0, 3, length, 1, STEEL);
        strip(0, 8, length, 1, DARK);
        for a in (0..length - 4).step_by(32) {
            strip(a, 0, 5, 12, INK);
            strip(a + 1, 1, 3, 10, SLATE);
            strip(a + 1, 2, 3, 2, LIGHT);
        }
    }

    pub(super) fn valve(&mut self, x: i32, y: i32) {
        self.disc(x, y, 8, INK);
        self.disc(x, y, 7, RED);
        self.disc(x, y - 1, 6, CORAL);
        self.disc(x, y, 5, DARK);
        self.rect(x - 1, y - 6, 3, 13, RED);
        self.rect(x - 6, y - 1, 13, 3, CORAL);
        self.disc(x, y, 2, INK);
        self.dot(x, y, GOLD);
    }

    pub(super) fn fan(&mut self, x: i32, y: i32, r: i32, blade: Color) {
        self.disc(x, y, r, INK);
        self.disc(x, y - 1, r - 1, SLATE);
        self.disc(x, y, r - 2, DARK);
        for v in -r..=r {
            for u in -r..=r {
                if u * u + v * v > (r - 3) * (r - 3) {
                    continue;
                }
                let (a, b) = if u.abs() > v.abs() {
                    (u.abs(), v * u.signum())
                } else {
                    (v.abs(), -u * v.signum())
                };
                if b >= a / 3 - 3 && b < a / 2 + 3 {
                    self.dot(x + u, y + v, if b == a / 3 - 3 { LIGHT } else { blade });
                }
            }
        }
        self.disc(x, y, 4, INK);
        self.disc(x, y, 3, SLATE);
        self.disc(x, y - 1, 2, STEEL);
        self.dot(x, y, DARK);
    }

    pub(super) fn turbine(&mut self, x: i32, y: i32, accent: Color) {
        self.bevel(x, y, 32, 32, [STEEL, SLATE, DARK]);
        self.fan(x + 15, y + 13, 12, accent);
        self.rect(x + 2, y + 26, 28, 4, INK);
        for i in (4..25).step_by(4) {
            self.rect(x + i, y + 27, 2, 2, IRON);
        }
        self.rect(x + 26, y + 27, 3, 2, accent);
    }

    pub(super) fn screen(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Color) {
        self.bevel(x, y, w, h, [STEEL, SLATE, DARK]);
        self.rect(x + 3, y + 3, w - 6, h - 6, INK);
        self.rect(x + 4, y + 4, w - 8, h - 8, 0x123952);
        for v in (5..h - 5).step_by(3) {
            self.rect(x + 4, y + v, w - 8, 1, DARK);
        }
        let mid = y + h / 2;
        for u in 5..w - 5 {
            let a = match u % 20 {
                8 => 2,
                9 => -1,
                10 => -4,
                11 => 3,
                12 => 1,
                _ => 0,
            };
            self.rect(x + u, mid + a, 1, if a == 0 { 1 } else { 2 }, ink);
        }
        self.rect(x + 5, y + 5, 4, 1, MINT);
    }

    pub(super) fn desk(&mut self, x: i32, y: i32, w: i32) {
        self.bevel(x, y, w, 16, [LIGHT, BLUE, DARK]);
        self.rect(x + 1, y + 10, w - 2, 4, IRON);
        for u in (3..w - 12).step_by(16) {
            self.rect(x + u, y + 3, 11, 6, DARK);
            for v in [4, 6] {
                for k in [1, 3, 5, 7, 9] {
                    self.dot(x + u + k, y + v, STEEL);
                }
            }
            self.rect(x + u + 3, y + 8, 5, 1, STEEL);
        }
        self.rect(x + w - 7, y + 11, 4, 2, ICE);
    }

    pub(super) fn terminal(&mut self, x: i32, y: i32) {
        self.screen(x, y, 32, 20, MINT);
        self.desk(x, y + 16, 32);
    }

    pub(super) fn tag(&mut self, x: i32, y: i32) {
        self.bevel(x + 10, y + 16, 12, 15, [WHITE, GOLD, RUST]);
        self.rect(x + 15, y + 19, 2, 6, INK);
        self.rect(x + 15, y + 26, 2, 2, INK);
    }

    pub(super) fn crate_box(&mut self, x: i32, y: i32, paint: Color) {
        self.rect(x, y, 32, 32, INK);
        self.bevel(x + 1, y, 30, 30, [GOLD, paint, RUST]);
        self.rect(x + 2, y + 12, 28, 2, INK);
        self.rect(x + 3, y + 14, 26, 1, AMBER);
        for u in [5, 23] {
            self.rect(x + u, y, 4, 30, DARK);
            self.rect(x + u + 1, y + 1, 2, 11, BLUE);
            self.rect(x + u + 1, y + 15, 2, 13, IRON);
            self.rect(x + u, y + 12, 4, 4, INK);
            self.rect(x + u + 1, y + 13, 2, 2, STEEL);
        }
        self.rect(x + 11, y + 17, 10, 7, LIGHT);
        for k in [12, 14, 15, 18] {
            self.rect(x + k, y + 18, 1, 3, IRON);
        }
    }

    pub(super) fn grille(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.rect(x, y, w, h, INK);
        for u in (2..w - 1).step_by(6) {
            self.rect(x + u, y, 3, h, SLATE);
            self.rect(x + u, y, 1, h, STEEL);
        }
        for v in [y, y + h - 6] {
            self.bevel(x, v, w, 6, [BLUE, IRON, DARK]);
        }
    }

    pub(super) fn breaker(&mut self, x: i32, y: i32, off: bool) {
        self.bevel(x, y, 32, 32, [LIGHT, SLATE, INK]);
        self.stripes(x + 2, y + 2, 28, 6, GOLD);
        self.rect(x + 6, y + 9, 20, 20, DARK);
        self.rect(x + 8, y + 10, 16, 18, INK);
        for u in [11, 19] {
            self.rect(x + u, y + 13, 2, 12, STEEL);
        }
        let v = if off { y + 20 } else { y + 10 };
        self.bevel(
            x + 7,
            v,
            18,
            8,
            [
                WHITE,
                if off { ICE } else { CORAL },
                if off { TEAL } else { RED },
            ],
        );
    }

    pub(super) fn cabinet(&mut self, x: i32, y: i32, w: i32) {
        self.bevel(x, y, w, 32, [STEEL, SLATE, DARK]);
        for v in [y + 3, y + 12, y + 21] {
            self.rect(x + 2, v, w - 4, 8, DARK);
            self.rect(x + 3, v + 1, w - 6, 5, BLUE);
            self.rect(x + w / 2 - 4, v + 2, 8, 3, IRON);
            self.rect(x + w / 2 - 3, v + 2, 6, 1, LIGHT);
            self.rect(x + 4, v + 2, 3, 2, GOLD);
        }
    }
}
