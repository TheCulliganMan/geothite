//! Pixel art for the Blue Bell. The camera may be wide or tall, so the front
//! travels in screen fractions and the particles use the short axis for size.
use std::f32::consts::TAU;

use super::{Cut, smooth};

type Ink = [u8; 3];
const LIGHT: Ink = [255, 255, 248];
const ICE: Ink = [179, 234, 255];

struct Sky<'a> {
    w: i32,
    h: i32,
    rgba: &'a mut [u8],
}

impl Sky<'_> {
    // The LCD texture uses straight alpha. Fading flecks over a transparent
    // field must retain their colour instead of acquiring dark fringes.
    fn dot(&mut self, x: i32, y: i32, ink: Ink, opacity: f32) {
        if !(0..self.w).contains(&x) || !(0..self.h).contains(&y) || opacity <= 0.0 {
            return;
        }
        let start = ((y * self.w + x) * 4) as usize;
        let pixel = &mut self.rgba[start..start + 4];
        let a = opacity.min(1.0);
        let retained = (1.0 - a) * f32::from(pixel[3]) / 255.0;
        let total = a + retained;
        for k in 0..3 {
            pixel[k] = ((a * f32::from(ink[k]) + retained * f32::from(pixel[k])) / total) as u8;
        }
        pixel[3] = (255.0 * total).round() as u8;
    }

    fn star(&mut self, x: i32, y: i32, size: i32, ink: Ink, opacity: f32) {
        self.dot(x, y, LIGHT, opacity);
        for i in 1..=size {
            let fade = opacity * (1.0 - i as f32 / (size + 1) as f32);
            for side in [-1, 1] {
                self.dot(x, y + side * i, ink, fade);
                self.dot(x + side * i, y, ink, fade);
            }
        }
    }

    fn chime(&mut self, t: f32, snow: bool) {
        // A short swing on the blue strap. The clapper lags the shell.
        let alpha = smooth(t / 0.042) * smooth((0.35 - t) / 0.115);
        if alpha <= 0.0 {
            return;
        }
        let x = self.w / 2;
        let y = self.h / 2 - 33 + (6.0 * (1.0 - smooth(t / 0.095))) as i32;
        let swing = 0.52 * (t * 37.0).sin() * (1.0 - t * 2.2);
        let rim = if snow { ICE } else { [255, 225, 128] };
        for delay in [0.035, 0.135] {
            let p = (t - delay) / 0.2;
            if !(0.0..1.0).contains(&p) {
                continue;
            }
            let r = 8.0 + 37.0 * p;
            let fade = (1.0 - p) * alpha;
            for i in 0..240 {
                let (s, c) = (i as f32 * TAU / 240.0).sin_cos();
                let dx = (c * r).round() as i32;
                let dy = (s * r * 0.68).round() as i32;
                self.dot(x + dx, y + 11 + dy, [43, 107, 145], fade * 0.48);
                self.dot(x + dx, y + 10 + dy, rim, fade);
                if i % 30 == 0 {
                    self.star(x + dx, y + 10 + dy, 2, LIGHT, fade);
                }
            }
        }
        const BELL: [&[u8; 15]; 16] = [
            b"..##.......##..",
            b".#bb##...##bb#.",
            b".#bicb###bcib#.",
            b"..##bbicibb##..",
            b"...#b#####b#...",
            b"..#b##gfg##b#..",
            b"..##gfgggo###..",
            b"...#gfgggoo#...",
            b"...#gfgggoo#...",
            b"...#gggggoo#...",
            b"..#gggggggoo#..",
            b".#offgggggggo#.",
            b"#gggggggggggoo#",
            b"###############",
            b".....#ooo#.....",
            b"......###......",
        ];
        let (sin, cos) = swing.sin_cos();
        for dy in -4..19 {
            for dx in -16..=16 {
                let sx = (dx as f32 * cos - dy as f32 * sin).round() as i32 + 7;
                let sy = (dx as f32 * sin + dy as f32 * cos).round() as i32 + 3;
                if !(0..15).contains(&sx) || !(0..16).contains(&sy) {
                    continue;
                }
                let ink = match BELL[sy as usize][sx as usize] {
                    b'#' => [36, 54, 88],
                    b'b' => [43, 107, 200],
                    b'i' => ICE,
                    b'c' => [86, 193, 233],
                    b'g' => [255, 195, 65],
                    b'o' => [177, 92, 41],
                    b'f' => LIGHT,
                    _ => continue,
                };
                let lag = if sy >= 14 { (swing * -3.0).round() as i32 } else { 0 };
                self.dot(x + dx + lag, y + dy + 3, ink, alpha);
            }
        }
    }

    fn front(&mut self, cut: Cut) {
        let t = cut.progress;
        if !(0.075..0.98).contains(&t) {
            return;
        }
        let ramp = if cut.snow {
            [[86, 148, 196], [123, 184, 225], [163, 216, 245], [208, 239, 255], [244, 253, 255]]
        } else {
            [[100, 177, 183], [148, 210, 199], [196, 232, 203], [255, 239, 173], [255, 252, 225]]
        };
        // Wind shear along the leading edge and a slower curl behind it.
        // Compute the two rolling waves once per column, not per pixel.
        let columns: Vec<_> = (0..self.w).map(|x| {
            let u = x as f32 / self.w as f32;
            let u = if cut.snow { u } else { 1.0 - u };
            (u, (u * 5.0 - t * 12.0).sin_cos(), (u * 11.0 - t * 21.0).sin_cos())
        }).collect();
        for y in 0..self.h {
            let v = y as f32 / self.h as f32;
            let (s, c) = (v * 8.0 + t * 2.0).sin_cos();
            let (p, q) = (v * 13.0 + t * 5.0).sin_cos();
            let drift = (v - 0.5) * 0.14 + s * 0.055 + p * 0.035;
            for (x, &(u, (sa, ca), (sb, cb))) in columns.iter().enumerate() {
                let edge = u + drift;
                let front = (t - 0.12 - 0.203 * edge) / 0.066;
                let tail = (0.924 - t - 0.267 * (1.0 - edge)) / 0.086;
                let alpha = smooth(front) * smooth(tail);
                if alpha <= 0.0 {
                    continue;
                }
                let bend = 0.045 * (sa * c + ca * s) + 0.012 * (sb * q - cb * p);
                let flow = v + 0.145 * u + bend - t * 0.31;
                let swell = (flow * 19.0 + sa).sin();
                let wisp = (flow * 53.0 + sb * 1.8).sin();
                // A few discrete shades keep the billows in the map's pixel
                // vocabulary. A bright lip catches light on the leading edge.
                let lip = 1.0 - smooth((front - 0.69).abs() * 2.7);
                let tone = (2.4 + swell * 1.3 + wisp * 0.65 + lip * 1.5).clamp(0.0, 4.0);
                let i = ((y * self.w) as usize + x) * 4;
                self.rgba[i..i + 3].copy_from_slice(&ramp[tone as usize]);
                self.rgba[i + 3] = (alpha * 255.0) as u8;
            }
        }
    }

    fn scatter(&mut self, cut: Cut) {
        let t = cut.progress;
        let fade = smooth((t - 0.065) / 0.2) * smooth((1.0 - t) / 0.23);
        if fade <= 0.0 {
            return;
        }
        for i in 0..self.w * self.h / 120 {
            let seed = (i as u32).wrapping_mul(0x9e37_79b9);
            let z = (seed & 255) as f32 / 255.0;
            let phase = (seed >> 16) as f32 * 0.0001;
            let spin = phase + t * (6.0 + 10.0 * z);
            let travel = phase + t * (0.82 + z * 1.8) + spin.sin() * 0.04;
            let along = travel.fract();
            let x = (along * (self.w + 48) as f32) as i32 - 24;
            let x = if cut.snow { x } else { self.w - 1 - x };
            let dir = if cut.snow { 1 } else { -1 };
            let height = (seed >> 8 & 255) as f32 / 256.0 + t * 0.38 + 0.085 * spin.cos();
            let y = (height.rem_euclid(1.0) * (self.h + 12) as f32) as i32 - 6;
            let alpha = fade * (0.52 + 0.48 * z) * smooth((t - along * 0.18) * 8.0);
            if i % 9 == 0 {
                let sparkle = (0.5 + 0.5 * (spin * 2.6).cos()).powi(2);
                self.star(x, y, 1 + (3.0 * sparkle) as i32, LIGHT, alpha * sparkle);
            } else if i % 6 == 1 && t > 0.35 + z * 0.2 {
                if cut.snow {
                    // Large six-point snow crystals tumble close to the lens.
                    for arm in 0..6 {
                        let (s, c) = (spin * 0.33 + arm as f32 * TAU / 6.0).sin_cos();
                        for r in 1..=2 + (z * 2.0) as i32 {
                            let dx = (c * r as f32).round() as i32;
                            let dy = (s * r as f32).round() as i32;
                            self.dot(x + dx, y + dy, LIGHT, alpha);
                        }
                    }
                    self.dot(x, y, ICE, alpha);
                } else {
                    let (back, face) = if i % 4 == 1 {
                        ([57, 129, 92], [157, 214, 81])
                    } else {
                        ([194, 117, 49], [255, 210, 74])
                    };
                    for j in -2..=2_i32 {
                        let dy = (j as f32 * spin.sin()).round() as i32;
                        self.dot(x + j, y + dy, back, alpha);
                        if j.abs() < 2 {
                            let fold = spin.cos().signum() as i32;
                            self.dot(x + j, y + dy + fold, face, alpha);
                        }
                    }
                }
            } else {
                // Trace back along the same curved trajectory for the wake.
                let len = 1 + (z * z * 17.0) as i32;
                let speed = (self.w + 48) as f32 * (0.82 + z * 1.8);
                for j in 0..len {
                    let dt = j as f32 / speed;
                    let past = (spin - dt * (6.0 + 10.0 * z)).cos();
                    let dy = ((self.h + 12) as f32 * (0.085 * (past - spin.cos()) - dt * 0.38)).round();
                    self.dot(x - j * dir, y + dy as i32, LIGHT, alpha * (1.0 - j as f32 / len as f32));
                }
            }
        }
    }
}

pub(super) fn draw(w: i32, h: i32, cut: Cut, rgba: &mut [u8]) {
    let mut sky = Sky { w, h, rgba };
    if cut.still {
        let tint = if cut.snow { [222, 246, 255] } else { [255, 239, 183] };
        let a = (178.0 * smooth(cut.progress / 0.46) * smooth((1.0 - cut.progress) / 0.54)) as u8;
        for pixel in sky.rgba.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[tint[0], tint[1], tint[2], a]);
        }
        return;
    }
    sky.rgba.fill(0);
    sky.front(cut);
    sky.scatter(cut);
    sky.chime(cut.progress, cut.snow);
}
