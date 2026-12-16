//! Pennants, stage lights and sidewalk lamps are anchored at the fascia.
//! The glow radii never overlap the footprint of the door.
use super::{CEDAR, Counter, FLAGS, GILT, GLOW, INK, MINT, Paint, Period};

impl Paint<'_> {
    fn glow(&mut self, x: i32, y: i32, radius: i32, color: u32, intensity: i32) {
        let sq = radius * radius;
        for j in -radius..=radius {
            for i in -radius..=radius {
                let d = sq - i * i - j * j;
                if d > 0 {
                    self.ink(x + i, y + j, color, (d * intensity / sq) as u8);
                }
            }
        }
    }

    // Alternating strand lights sag from three fixed brass anchors. The
    // afternoon breeze rolls along each flag from its fastened upper edge.
    pub(super) fn garland(&mut self) {
        let period = self.street.period;
        if period == Period::Late {
            return;
        }
        let lit = period == Period::Show;
        let length = self.width - 9;
        let cloth = FLAGS[self.street.town].0;
        let count = if period == Period::Setup {
            length / 2
        } else {
            length
        };
        let dip = if lit { 5 } else { 3 };
        for i in 0..=count {
            let x = i + 4;
            let span = length / 2;
            let d = i % span;
            let y = -31 + 4 * d * (span - d) * dip / (span * span);
            self.dot(x, y, CEDAR);
            if d == 0 {
                self.glyph(x - 1, y - 1, &[".#.", "#a#", ".#."]);
            } else if i % 8 == 4 {
                let phase = (self.t / 2 - i / 4).rem_euclid(16);
                if lit {
                    let bulb = [GILT, MINT, 0xff8594, GLOW][(i as usize / 8) % 4];
                    self.glow(x, y + 2, 5, bulb, 57 + (phase - 8).abs() * 9);
                    self.band(x - 1, y + 1, 3, bulb);
                    self.dot(x, y + 2, GLOW);
                    self.dot(x, y + 3, bulb);
                } else {
                    let fly = if phase < 5 {
                        1
                    } else if phase > 10 {
                        -1
                    } else {
                        0
                    };
                    let ink = if i % 16 == 4 { cloth } else { GILT };
                    self.band(x - 2, y + 1, 5, ink);
                    self.band(x - 1, y + 2, 3, ink);
                    self.dot(x + fly, y + 3, ink);
                    self.dot(x - 1, y + 1, GLOW);
                }
            }
        }
    }

    pub(super) fn banner(&mut self) {
        let x = if self.door < self.width / 2 {
            self.width - 9
        } else {
            8
        };
        let (cloth, emblem) = FLAGS[self.street.town];
        let after = self.street.period == Period::Late;
        let length = if after { 4 } else { 10 };
        self.band(x - 4, -26, 9, INK);
        self.band(x - 4, -25, 9, GILT);
        for i in 0..length {
            let sway = [0, 1, 1, 0, -1, -1, 0, 0][((self.t + i) / 3 % 8) as usize] * i / 7;
            let at = x + sway;
            let w = if i > 7 { 10 - i } else { 3 };
            self.band(at - w, -24 + i, w * 2 + 1, cloth);
            self.dot(
                at - w,
                -24 + i,
                if self.street.stamp { GILT } else { CEDAR },
            );
            self.dot(at + w, -24 + i, INK);
            if !after && (1..=5).contains(&i) {
                for col in 0..5 {
                    if emblem[i as usize - 1] & (16 >> col) != 0 {
                        self.dot(at - 2 + col, -24 + i, GLOW);
                    }
                }
            }
        }
        if self.street.stamp && !after {
            self.glyph(x - 1, -18, &[".a.", "a+a", ".a."]);
        }
    }

    pub(super) fn lamps(&mut self) {
        let light = match self.counter {
            Counter::Library | Counter::Station | Counter::Landing => MINT,
            Counter::Clinic => 0xff8b94,
            _ => GILT,
        };
        for x in [4, self.width - 5] {
            if (x - self.door).abs() < self.traffic + 2 {
                continue;
            }
            let beat = (self.t + x).rem_euclid(24);
            let swing = [0, -1, -1, 0, 1, 1][(beat / 4) as usize];
            let u = x + swing;
            self.glow(u, -13, 9, light, 65 + (beat - 12).abs() * 4);
            self.dot(x, -19, INK);
            self.glyph(
                u - 2,
                -18,
                &[
                    ".###.", "##a##", "#o+o#", "#a+a#", "#a+a#", "#oao#", ".###.",
                ],
            );
            self.dot(u, -15, if beat < 15 { GLOW } else { light });
            // A subdued, tapered reflection appears under the hanging lamp.
            for j in 0..10 {
                let radius = 2 + j / 3;
                for k in -radius..=radius {
                    self.ink(u + k, -11 + j, light, ((10 - j) * 5) as u8);
                }
            }
            if self.width < 60 {
                break;
            }
        }
    }

    pub(super) fn pulse(&mut self) {
        let x = if self.door < self.width / 2 {
            self.width - 10
        } else {
            9
        };
        let t = self.t % 40;
        if t < 15 {
            let y = -20 + [0, 0, 0, 0, -1, -2, 2, 0, 0, 0, 0, 0, 0, 0, 0][t as usize];
            self.glow(x - 7 + t, y, 4, 0xffbabe, 94);
            self.dot(x - 7 + t, y, GLOW);
        }
    }

    pub(super) fn music(&mut self) {
        let x = self.bay();
        for offset in [0, 14] {
            let age = (self.t + offset) % 32;
            if age > 15 {
                continue;
            }
            let sway = [0, 1, 2, 2, 1, 0, -1, -1][(age / 2) as usize];
            let y = -31 - age;
            self.glyph(x - 1 + sway, y, &[".aa", ".+.", ".+.", "aa."]);
        }
    }
}
