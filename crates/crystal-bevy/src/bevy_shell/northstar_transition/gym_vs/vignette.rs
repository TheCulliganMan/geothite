//! Short establishing shots in the leader's badge colors.
use super::super::{landscape, lift_bridge};
use super::Canvas;

const WHITE: u32 = 0xfff4da;
const INK: u32 = 0x100f21;

pub(super) fn draw(c: &mut Canvas, slot: u8, frame: u16) {
    let d = &super::DESIGNS[usize::from(slot)];
    let (x, y) = (c.width / 2, c.height / 2);
    let f = i32::from(frame);
    let (dark, mid, lit) = (d.dark, d.middle, d.light);
    if slot == 7 {
        lift_bridge::crossing(c, f as f32 / 35.);
        for i in 0..85 {
            let sx = (i * 107 + f + i * i) % c.width;
            let sy = (i * 31 + f * (1 + i % 3)) % c.height;
            if i % 9 == 0 {
                c.glint(sx, sy, 2, WHITE);
            } else {
                c.dot(sx, sy, WHITE);
            }
        }
        return;
    }
    let horizon = y + 27;
    for row in 0..c.height {
        let ink = if row < horizon {
            landscape::mix(dark, mid, (row - y + 53).clamp(0, 80) / 5, 16)
        } else {
            INK
        };
        c.span(0, row, c.width, ink);
    }
    c.disc(x + 38, y - 27, 16, lit);
    for i in 0..12 {
        c.span(
            (i * 59 + 2 * f) % (c.width + 44) - 44,
            y - 43 + i * 4,
            12 + i * 2,
            mid,
        );
    }
    for k in -c.width / 12..=c.width / 12 {
        let sx = x + k * 12;
        let h = 12 + (k * 19).rem_euclid(23);
        if slot <= 3 {
            for row in 0..h {
                c.span(sx, horizon - row, 11, dark);
                if row % 5 == 3 && (slot != 2 || k.abs() * 2 + 12 < f) {
                    c.span(sx + 2, horizon - row, 2, lit);
                    c.span(sx + 6, horizon - row, 2, lit);
                }
            }
        } else {
            landscape::pine(c, sx, horizon, h, dark);
        }
    }
    match slot {
        0 => {
            // Hospital monitor trace writes a pulse and resolves into a heart.
            for (a, b) in [
                ((-88, 0), (-39, 0)),
                ((-39, 0), (-29, -11)),
                ((-29, -11), (-20, 13)),
                ((-20, 13), (-10, -34)),
                ((-10, -34), (1, 19)),
                ((1, 19), (10, 0)),
                ((10, 0), (80, 0)),
            ] {
                let u = b.0.min(f * 6 - 80);
                if u < a.0 {
                    break;
                }
                let v = y + a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0);
                for offset in [-1, 1, 0] {
                    let ink = if offset == 0 { WHITE } else { lit };
                    c.line(x + a.0 + offset, y + a.1, x + u + offset, v, ink);
                }
            }
            if f >= 16 {
                let r = (f - 15).min(8) + (3 - (f - 26).abs()).max(0);
                for side in [-1, 1] {
                    c.disc(x + 26 + side * (r - 1), y - 4, r, 0xf06469);
                }
                for v in 0..2 * r {
                    c.span(
                        x + 26 - 2 * r + v + 1,
                        y - 4 + v,
                        4 * r - 2 * v - 1,
                        0xf06469,
                    );
                }
                c.glint(x + 20, y - 7, 3, WHITE);
            }
        }
        1 | 3 => {
            // Quarry pick and forge hammer have different heads and targets.
            let forge = slot == 3;
            if forge {
                c.disc(x - 28, y, 24, lit);
                for v in 0..25 {
                    c.span(x - 55, y + v, 54, if v % 10 == 0 { WHITE } else { mid });
                }
                for k in 0..6 {
                    c.line(x - 50 + k * 9, y, x - 50 + k * 9, horizon, dark);
                }
                c.line(x - 28, y - 32, x - 28, y - 24, WHITE);
            }
            for v in 0i32..24 {
                let r = if forge { 12 + (v - 13).abs() } else { 15 + v };
                c.span(x - r, y + 5 + v, 2 * r, INK);
                c.span(x - r, y + 5 + v, r + 5, if v < 3 { lit } else { dark });
            }
            let lift = (18 - f).max(0) * 3 + (f - 18).clamp(0, 6);
            let hx = x - lift / 3;
            let hy = y - 3 - lift;
            for v in -2..=2 {
                c.line(x + 45, y - 15 + v, hx, hy + v, lit);
            }
            for v in -9i32..=9 {
                let r = if forge { 12 } else { 4 - v.abs() / 3 };
                let bend = if forge { 0 } else { v * v / 11 };
                c.span(
                    hx - r + bend,
                    hy + v,
                    2 * r,
                    if v < -5 || v > 5 { WHITE } else { mid },
                );
            }
            if f >= 18 {
                let t = f - 18;
                for k in -5i32..=5 {
                    c.glint(
                        x + k * t,
                        y + 4 - t * (5 - k.abs() % 3) + t * t / 4,
                        if t < 9 { 3 } else { 1 },
                        lit,
                    );
                }
                if !forge {
                    for v in 0..t.min(12) {
                        c.line(
                            x + v % 3,
                            y + 6 + v * 2,
                            x + (v + 1) % 3,
                            y + 8 + v * 2,
                            lit,
                        );
                    }
                }
            }
        }
        2 => {
            for side in [-1, 1] {
                let sx = x + side * 22;
                for v in 0..45 {
                    c.span(sx - 4, horizon - v, 9, INK);
                }
                c.line(sx, y - 29, sx, y - 16, WHITE);
                c.glint(sx, y - 30, 2, lit);
            }
            for k in -4..=4 {
                c.disc(x + k * 15, y - 53 + (k * k + f / 4) % 7, 14, dark);
            }
            let mut prev = (x - 8, y - 47);
            for (u, v) in [(8, -36), (-9, -18), (8, -18), (-6, 1), (5, 1), (-13, 27)]
                .into_iter()
                .take((f / 2) as usize)
            {
                for dx in -2..=2 {
                    c.line(
                        prev.0 + dx,
                        prev.1,
                        x + u + dx,
                        y + v,
                        if dx == 0 { WHITE } else { lit },
                    );
                }
                prev = (x + u, y + v);
            }
            c.glint(prev.0, prev.1, 3 + f % 6, WHITE);
        }
        4 => {
            for i in 0..9 {
                c.span(
                    (i * 53 + f * 7) % (c.width + 31) - 31,
                    y - 28 + i * 6,
                    31,
                    lit,
                );
            }
            for lag in [-1i32, 0, 1] {
                let bx = x - 85 + f * 5 - lag.abs() * 30;
                let by = y + 18 - f + lag * 21;
                let flap = ((f + lag * 2).rem_euclid(14) - 7).abs() * 3 - 12;
                for side in [-1, 1] {
                    for j in 0..17 {
                        let h = by + j * flap / 16 - j * (16 - j) / 12;
                        c.line(bx + side * j, h, bx + side * j, h + 5 - j / 3, INK);
                        c.dot(bx + side * j, h, WHITE);
                    }
                }
                c.disc(bx, by, 4, WHITE);
                c.span(bx + 2, by, 6, lit);
            }
        }
        5 => {
            for v in 0..c.height - horizon {
                c.span(0, horizon + v, c.width, mid);
                c.span(x + 23 + (v * 13 + f) % 19, horizon + v, 19, lit);
            }
            let bx = x - 48 + 3 * f;
            let by = horizon - 49 + (f - 17) * (f - 17) / 5;
            if by <= horizon {
                for j in -12i32..=12 {
                    let r = (144 - j * j).isqrt() / 2;
                    c.line(bx + j, by - r, bx + j, by + r, lit);
                    c.dot(bx + j, by - r, INK);
                }
                for j in 0..8 {
                    c.line(bx - 10 - j, by - j, bx - 10 - j, by + j, lit);
                }
                c.disc(bx + 6, by - 2, 2, INK);
                c.glint(bx - 3, by, 2, WHITE);
            }
            for (start, sx) in [(1, x - 46), (30, x + 44)] {
                let t = f - start;
                if (0..16).contains(&t) {
                    for k in -3..=3 {
                        c.disc(sx + k * t, horizon - t * (15 - t) / 4 + k * k, 1, WHITE);
                    }
                    c.span(sx - 2 * t, horizon + 3, 4 * t, WHITE);
                }
            }
        }
        6 => {
            let h = (f * 3).min(68);
            c.disc(x, horizon - h, 5, lit);
            landscape::pine(c, x, horizon, h.max(8), INK);
            for row in 0..h / 6 {
                let r = 3 + row * 2;
                for side in [-1, 1] {
                    c.line(
                        x,
                        horizon - h + row * 6,
                        x + r * side,
                        horizon - h + row * 6 + 8,
                        lit,
                    );
                    c.glint(x + side * r, horizon - h + row * 6 + 8, 2, WHITE);
                }
            }
            c.glint(x, horizon - h, 4 + f % 4, WHITE);
        }
        _ => unreachable!("eight gym designs"),
    }
}
