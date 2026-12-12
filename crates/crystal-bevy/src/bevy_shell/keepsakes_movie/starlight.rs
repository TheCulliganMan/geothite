//! The same spark skips across the lake, brushes the sun and dives into the current.
use image::{Rgba, RgbaImage};

use super::super::keepsakes_lake::{BLUE, ICE, Ink, MIST, bar, glint, put, ring};
use super::{mix, smooth};

pub(super) const GOLD: Ink = Rgba([255, 203, 103, 255]);
const LIGHT: Ink = Rgba([255, 248, 195, 255]);

/// Add light to the scene without washing the reflections out to a flat disc.
pub(super) fn glow(out: &mut RgbaImage, x: i32, y: i32, radius: i32, ink: Ink) {
    if radius < 1 {
        return;
    }
    let r2 = radius * radius;
    for v in (y - radius).max(0)..=(y + radius).min(143) {
        for u in (x - radius).max(0)..=(x + radius).min(159) {
            let d2 = (x - u).pow(2) + (y - v).pow(2);
            if d2 >= r2 {
                continue;
            }
            let light = (r2 - d2) * 64 / r2;
            let weight = (light * light / 64) as u16;
            let pixel = out.get_pixel_mut(u as u32, v as u32);
            for i in 0..3 {
                pixel[i] = pixel[i].saturating_add((weight * u16::from(ink[i]) / 160) as u8);
            }
        }
    }
}

pub(super) fn star(out: &mut RgbaImage, x: i32, y: i32, r: i32) {
    glow(out, x, y, r * 2, ICE);
    glint(out, x, y, r);
    if r >= 7 {
        for i in 1..=r / 2 {
            let w = (r / 2 - i) / 2;
            for side in [-1, 1] {
                for sign in [-1, 1] {
                    bar(
                        out,
                        x + i * side - w,
                        y + i * sign,
                        2 * w + 1,
                        if i > r / 3 { ICE } else { LIGHT },
                    );
                }
            }
        }
    }
    bar(out, x - 1, y, 3, LIGHT);
}

/// Sample the actual flight path at earlier ticks. Interpolate the bright
/// core between samples so the tail stays joined even at maximum speed.
fn comet(out: &mut RgbaImage, t: i32, end: i32, path: impl Fn(i32) -> (i32, i32), warm: bool) {
    let color = if warm { GOLD } else { ICE };
    for i in (0..=20).rev() {
        let a = t - i;
        if !(0..=end).contains(&a) {
            continue;
        }
        let (x, y) = path(a);
        let (last_x, last_y) = path((a - 1).max(0));
        let steps = (x - last_x).abs().max((y - last_y).abs()).max(1);
        for s in 0..steps {
            let cx = x + (last_x - x) * s / steps;
            let cy = y + (last_y - y) * s / steps;
            if let Some(p) = out.get_pixel_mut_checked(cx as u32, cy as u32) {
                *p = mix(*p, if i < 6 { LIGHT } else { color }, 21 - i, 21);
            }
            if i < 7 {
                put(out, cx, cy + 1, color);
            }
        }
        if a % 4 == 0 && i >= 6 {
            let drift = if a % 8 == 0 { -1 } else { 1 };
            put(
                out,
                x + drift * i / 5,
                y + i / 4,
                if i > 14 { color } else { MIST },
            );
        }
        if i == 0 {
            glow(out, x, y, 11, color);
            glint(out, x, y, 4);
            bar(out, x - 2, y, 5, LIGHT);
        }
    }
}

pub(super) fn opening(out: &mut RgbaImage, t: i32) {
    // The incoming streak stops at the North Star. The star stays in the
    // sky as its echo travels the rest of the way along the water.
    comet(
        out,
        t,
        40,
        |a| {
            let d = 40 - a;
            (34 + 119 * d / 40, 26 - d * (104 - d) / 100)
        },
        false,
    );
    if t >= 40 {
        star(
            out,
            34,
            26,
            9 + (13 - (t - 44).abs()).max(0) / 2 + ((t / 7) % 6 - 3).abs() / 2,
        );
    }
    if t >= 49 {
        comet(
            out,
            t - 49,
            51,
            |a| (34 + 50 * a * a / 2601, 82 + 26 * a / 51),
            false,
        );
    }
    for start in [100, 108, 119] {
        let a = t - start;
        if a >= 0 {
            ring(out, 84, 108, a * 5 / 4, if a < 25 { ICE } else { BLUE });
        }
    }
    if t >= 100 {
        let age = t - 100;
        glow(out, 84, 108, (27 - (age - 8).abs()).max(0), GOLD);
        for i in 0..18 {
            let p = age - i % 4;
            let n = 22 + i % 5 * 4;
            if p >= 0 && p < n {
                let x = 84 + (i % 2 * 2 - 1) * p * (i % 7 + 4) / 12;
                let y = 108 - p * (n - p) * (3 + i % 4) / 84;
                put(out, x, y, if i % 3 == 0 { GOLD } else { MIST });
            }
        }
    }
    if t >= 108 {
        comet(
            out,
            t - 108,
            48,
            |a| {
                (
                    84 + 30 * smooth(a, 48) / 256,
                    34 + 74 * (48 - a).pow(2) / 2304,
                )
            },
            true,
        );
    }
}

/// The impact at the end of the chase marks the point where the camera
/// crosses the waterline. Each small bounce leaves its own expanding wake.
pub(super) fn skip(out: &mut RgbaImage, t: i32) {
    if t < 252 {
        return;
    }
    comet(
        out,
        t - 252,
        109,
        |a| {
            let rem = 109 - a;
            let h = if a < 44 {
                (44 - a).pow(2) * 49 / 1936
            } else if a < 82 {
                (a - 44) * (82 - a) / 26
            } else {
                (a - 82) * (109 - a) / 22
            };
            (87 + rem * rem / 416, 86 - h)
        },
        true,
    );
    for (start, x) in [(296, 97), (334, 88), (361, 87)] {
        let dt = t - start;
        if (0..20).contains(&dt) {
            ring(out, x, 86, dt, if dt < 10 { LIGHT } else { GOLD });
        }
    }
}

pub(super) fn sink(out: &mut RgbaImage, t: i32) {
    comet(
        out,
        t,
        106,
        |a| {
            let x = 87 + ((a as f32 * 0.068).sin() * 12.0) as i32 - a / 9;
            (x, 3 + a * 3 / 4)
        },
        true,
    );
}
