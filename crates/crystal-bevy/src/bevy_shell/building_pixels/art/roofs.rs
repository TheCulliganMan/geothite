//! Folded roof planes, attic bays and the twin pitches of a barn loft.

use super::{BEAM, BRASS, CEDAR, GOLD, ICE, IVORY, Kind, LIGHT, LINE, LIT, SNOW, STONE, Sprite};

impl Sprite {
    /// Rear slope. The returns run at a different pitch and catch light
    /// on the left, so even an unobstructed roof reads as a solid hip.
    pub(super) fn slope(&mut self, top: i32, y: i32) {
        let p = self.roof;
        let w = self.w;
        let metal = matches!(self.kind, Kind::Harbor | Kind::Shop | Kind::Barn);
        let rise = y - top;
        let hip = (rise * 2 / 3).min(16);
        for j in 0..rise {
            let row = top + j;
            let left = 1 + (rise - j) * hip / rise;
            let crease = left + j * 3 / 4;
            let band = j / 5;
            for x in left..w - left {
                let side = x.min(w - 1 - x);
                let u = if side < crease {
                    side - left - j / 5
                } else {
                    x
                };
                let tile = (u + 4 * (band % 2)).rem_euclid(8);
                let lip = (j + i32::from((2..=5).contains(&tile)) * 4) % 5;
                let tone: usize = if metal {
                    match u.rem_euclid(8) {
                        0 => 1,
                        1 => 3,
                        _ if j < rise / 3 => 3,
                        _ if rise - j <= 4 => 1,
                        _ => 2,
                    }
                } else {
                    match (lip, tile) {
                        (4, _) | (3, 0 | 7) => 1,
                        (0, 2..=6) => 3,
                        (1, 2..=3) if (u / 8 + band) % 3 == 0 => 3,
                        _ if j < rise / 3 && tile < 6 => 3,
                        _ => 2,
                    }
                };
                let ink = if side == left {
                    LINE
                } else if side == left + 1 || side == crease {
                    p[if x < w / 2 { 4 } else { 1 }]
                } else if side == crease + 1 {
                    p[1]
                } else if side < crease && x > w / 2 {
                    p[tone.saturating_sub(1)]
                } else if side < crease && !metal {
                    p[(tone + 1).min(4)]
                } else if j >= rise - 3 {
                    p[tone.saturating_sub(1)]
                } else {
                    p[tone]
                };
                let ink = if self.snow && ink != LINE && side > left + 1 {
                    // Snow has depth, a broken lower edge and a sheltered
                    // blue-grey return on the other roof face. Leave shingles
                    // and eaves visible below the drift. The silhouette, doors
                    // and window/lamp art are drawn exactly as before.
                    let run = x / 5;
                    let scallop = [0, 1, 3, 4, 3, 1, 0, 1, 2][run.rem_euclid(9) as usize];
                    let cover = (rise * 2 / 3 + scallop - 1).clamp(2, (rise - 3).max(2));
                    if j < cover {
                        if j == cover - 1 { 0x9dbfd3 }
                        else if j == cover - 2 || (x > w / 2 && side < crease) { 0xc9e3eb }
                        else if j % 7 == 4 && x % 13 < 5 { 0xe1f1f3 }
                        else { SNOW }
                    } else if j == cover && x % 5 < 2 { 0xc9e3eb }
                    else { ink }
                } else { ink };
                self.dot(x, row, ink);
            }
        }
        self.courses(hip, top, w - hip * 2, &[LINE, p[4], p[3], p[1]]);
        self.courses(0, y - 2, w, &[LINE, p[4], p[2], p[0], LINE]);
        for x in [0, w - 4] {
            self.rect(x, y - 3, 4, 5, LINE);
            self.courses(x + 1, y - 2, 2, &[LIGHT, BRASS, BEAM]);
        }
        if self.snow {
            self.drift(hip, top + 1, w - hip * 2);
            self.drift(2, y - 3, w - 4);
        }
    }

    /// A projecting timber wing. The dark apron to the right falls over
    /// the lower roof, then the exposed rafters pick up a thin ivory rim.
    pub(super) fn cross_gable(&mut self, c: i32, top: i32, y: i32, half: i32) {
        let p = self.roof;
        let post = if self.kind == Kind::Lodge {
            CEDAR
        } else {
            self.wall
        };
        let rise = y - top - 4;
        for d in -half..=half {
            let x = c + d;
            let at = top + d.abs() * rise / half;
            if d > 0 {
                self.rect(x + 1, at + 1, 4, y - at + 1, p[1]);
            }
            let side = if d < 0 { 3 } else { 2 };
            self.rect(x, at, 1, y - at + 3, post[side]);
            if d % 5 == 0 {
                self.rect(x, at, 1, y - at + 3, post[1]);
            }
            if d == 0 || d.abs() == half / 2 + 1 {
                self.rect(x - 1, at, 2, y - at + 4, BEAM);
            }
            self.courses(
                x,
                at,
                1,
                &[
                    LINE,
                    p[if d < 0 { 4 } else { 2 }],
                    p[side],
                    p[1],
                    LINE,
                    post[4],
                    post[1],
                    BEAM,
                ],
            );
            if self.snow {
                self.courses(x, at, 1, &[SNOW, SNOW, ICE]);
            }
        }
        let span = half - 3;
        self.courses(
            c - span,
            y - 1,
            span * 2 + 1,
            &[BEAM, post[4], post[2], BEAM, LINE],
        );
        for dx in [-span + 2, span - 2] {
            self.courses(c + dx - 1, y, 3, &[LINE, BRASS, BEAM, LINE, BEAM]);
        }
        if rise >= 13 {
            let height = (rise * 2 / 3).clamp(8, 14);
            self.window(c - 6, y - height - 2, 13, height, false);
            for x in [c - 9, c + 7] {
                self.rect(x, y - height + 1, 3, height - 3, p[0]);
                for j in (0..height - 4).step_by(3) {
                    self.rect(x, y - height + 1 + j, 2, 2, p[2]);
                }
            }
            self.courses(c - 4, y - height - 5, 9, &[BEAM, post[4], post[1]]);
        }
    }

    pub(super) fn turret(&mut self, c: i32, y: i32) {
        let p = self.roof;
        self.rect(c - 10, y - 13, 21, 16, LINE);
        self.rect(c - 9, y - 12, 18, 14, self.wall[2]);
        self.window(c - 5, y - 10, 11, 10, false);
        for x in [c - 9, c + 6] {
            self.rect(x, y - 10, 4, 10, LINE);
            self.rect(
                x + 1,
                y - 9,
                2,
                7,
                if self.night { BRASS | LIT } else { 0x437798 },
            );
        }
        self.courses(c - 11, y, 23, &[LINE, LIGHT, self.wall[2], BEAM, LINE]);
        let rise = y - 13;
        for i in 0..=rise {
            let r = 1 + 10 * i * i / (rise * rise);
            self.rect(c - r, i, 2 * r + 1, 1, LINE);
            self.rect(c - r + 1, i, 2 * r - 1, 1, p[1]);
            self.rect(c - r + 1, i, r + 1, 1, p[2]);
            self.dot(c - r / 2, i, p[3]);
            self.dot(c - r + 1, i, if self.snow { SNOW } else { p[4] });
        }
        self.courses(c - 12, rise, 25, &[LINE, p[3], p[1], LINE]);
        self.courses(c - 1, 0, 3, &[LINE, GOLD, BRASS, LINE]);
    }

    pub(super) fn drift(&mut self, x: i32, y: i32, w: i32) {
        for i in 0..w {
            let pad = [0, 1, 1, 2, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 1][(i % 17) as usize];
            self.rect(x + i, y - 1, 1, 2 + pad, SNOW);
            self.dot(x + i, y + 1 + pad, ICE);
            if i % 23 == 15 {
                self.rect(x + i, y + 1, 1, 5, ICE);
                self.rect(x + i, y + 1, 1, 3, SNOW);
            }
        }
    }

    pub(super) fn chimney(&mut self, x: i32) {
        if self.night || self.snow {
            self.fixtures.chimneys.push([x, 0]);
        }
        self.rect(x - 4, 2, 8, 11, LINE);
        self.rect(x - 3, 3, 6, 9, BEAM);
        self.rect(x - 3, 3, 4, 8, 0xc16549);
        self.rect(x - 5, 0, 10, 5, LINE);
        self.courses(
            x - 4,
            1,
            8,
            &[if self.snow { SNOW } else { STONE[3] }, STONE[2], STONE[1]],
        );
        self.rect(x - 3, 7, 6, 1, BEAM);
        self.rect(x - 3, 5, 2, 1, 0xe99460);
        self.rect(x - 1, 8, 2, 1, 0xe99460);
        self.rect(x - 5, 12, 11, 1, self.roof[0]);
    }

    pub(super) fn dormer(&mut self, x: i32, y: i32) {
        self.rect(x - 6, y - 8, 14, 11, self.roof[0]);
        self.window(x - 4, y - 8, 9, 8, false);
        for dx in -7i32..=7 {
            self.courses(
                x + dx,
                y - 15 + dx.abs() * 2 / 3,
                1,
                &[
                    LINE,
                    if self.snow { SNOW } else { LIGHT },
                    self.roof[2],
                    LINE,
                ],
            );
        }
    }

    pub(super) fn canopy(&mut self, y: i32) {
        let w = self.w;
        let p = self.roof;
        for x in 0..w {
            let stripe = if x / 8 % 2 == 1 { IVORY } else { p };
            let phase = x % 8;
            let lip = y - 2 - (phase - 3).abs() / 3;
            let pole = (x % 64 - 32).abs();
            let top = if y > 20 {
                3 + pole / 3
            } else {
                1 + (7 - x).max(0) + (x - w + 8).max(0)
            };
            self.rect(x, top, 1, lip - top + 2, LINE);
            self.rect(
                x,
                top + 1,
                1,
                lip - top - 1,
                stripe[if phase < 4 { 3 } else { 2 }],
            );
            self.rect(x, top + 1, 1, 3, stripe[4]);
            if y > 20 && top + 5 < lip {
                self.dot(x, top + 4, stripe[2]);
                if phase == 7 {
                    self.rect(x, top + 4, 1, lip - top - 5, stripe[1]);
                }
            }
            self.dot(x, lip, stripe[1]);
            if x % 16 == 0 {
                self.rect(x, top, 1, lip - top, stripe[1]);
            }
        }
        if y > 20 {
            for x in (32..w).step_by(64) {
                self.courses(x - 2, 2, 5, &[LINE, GOLD, BRASS, LINE]);
                self.rect(x - 1, 0, 2, 4, BEAM);
                for dx in 1..=10 {
                    let start = dx / 5;
                    self.courses(
                        x + dx,
                        start,
                        1,
                        &[LINE, if dx < 5 { GOLD } else { p[3] }, p[2], LINE],
                    );
                }
            }
            for x in 1..w - 1 {
                let at = y - 10 + (x % 32) * (32 - x % 32) / 65;
                self.dot(x, at, BEAM);
                if x % 6 == 3 {
                    self.courses(x - 1, at + 1, 3, &[LINE, GOLD | LIT, BEAM]);
                    self.dot(x, at + 2, LIGHT | LIT);
                }
            }
        } else {
            self.courses(8, 1, w - 16, &[LINE, GOLD, BRASS, BEAM]);
        }
    }
}
