//! Lights count down over the stands. Hatchrush takes the bend and breaks the tape.
use super::super::landscape;
use super::{Canvas, Portrait, portrait};

const INK: u32 = 0x09192d;
const LIME: u32 = 0xb0ff54;
const WHITE: u32 = 0xf7ffdf;

pub(super) fn draw(c: &mut Canvas, frame: u16, partner: Option<&Portrait>) {
    let f = i32::from(frame);
    let (cx, cy) = (c.width / 2, c.height / 2);
    let run = (f - 10).max(0);
    stadium(c, cx, cy, f, run);
    let x = cx + 38 - run * run / 7;
    let y = cy + 14 + run * run / 10;
    let size = 30 + run * 3;
    if let Some(partner) = partner {
        for dy in -2i32..=2 {
            let half = size / 4 - dy * dy;
            c.span(x - half, y + dy + 2, 2 * half + 1, 0x0b403c);
        }
        for i in 0..run.min(10) {
            let trail = (i * 7 + f * 4) % 51;
            let h = y - size / 2 + (i * 13 % 33 - 16) * size / 45;
            let ink = if i % 3 == 0 { LIME } else { 0x42dfc1 };
            c.line(x + trail, h, x + trail + run * 3, h - run / 2, ink);
        }
        portrait(c, partner, x, y, size, WHITE);
    }
    // The loose ends peel back toward the two finish posts.
    let snap = (f - 25).max(0);
    for side in [-1, 1] {
        for i in snap * 6..=cx {
            let bend = (i * 2 + snap * 9) as f32 * 0.09;
            let y = cy + 38 - i.abs() / 7 + (bend.sin() * snap as f32) as i32;
            let x = cx + side * i;
            c.line(x, y, x, y + 6, WHITE);
            c.line(x, y + 1, x, y + 5, 0xe84658);
        }
    }
    for i in 0..44 {
        let age = f - 23 - i % 6;
        if age > 0 {
            let x = cx + (i * 17 % 19 - 9) * age;
            let y = cy + 35 - age * (i * 13 % 14) + age * age / 3;
            let ink = [LIME, WHITE, 0xff7253, 0x66edf2][i as usize % 4];
            c.span(x, y, 2 + i % 3, ink);
            c.dot(x, y + 1, ink);
        }
    }
}

fn stadium(c: &mut Canvas, cx: i32, cy: i32, f: i32, run: i32) {
    for row in 0..c.height {
        let step = (row - cy + 75).clamp(0, 66) / 3;
        let sky = landscape::mix(0x111138, 0x397798, step, 22);
        c.span(0, row, c.width, sky);
    }
    for side in [-1, 1] {
        let x = cx + side * 52;
        for dx in -2..=2 {
            c.line(x + dx, cy - 47, x + dx, cy - 8, INK);
        }
        for i in 0..15 {
            let px = x - 12 + i % 5 * 6;
            let py = cy - 55 + i / 5 * 6;
            c.disc(px, py, 4, INK);
            c.disc(px, py, 2, WHITE);
        }
    }
    for row in 0..5 {
        for i in -3..c.width / 7 + 4 {
            let x = i * 7 + row % 2 * 4 + run / 2;
            let y = cy - 28 + row * 8 - (x - cx).abs() / 8;
            let wave = (f * 8 - x - row * 7).rem_euclid(160);
            let lift = (10 - (wave - 10).abs()).max(0) / 2;
            let shirt =
                [0x245077, 0x785875, 0x25817e, 0x4d6092][(i + row * 3).rem_euclid(4) as usize];
            let ink = if lift >= 4 { 0xffb973 } else { shirt };
            c.disc(x, y - lift, 3, INK);
            c.disc(x, y + 6 - lift, 4, ink);
            if lift > 0 {
                c.line(x, y + 6, x - 4, y - 2 * lift, ink);
            }
            if lift == 5 {
                c.glint(x + 2, y - 7, 2, WHITE);
            }
        }
    }
    for row in cy + 4..c.height {
        let d = row - cy - 4;
        let ink = match d {
            0..=5 => INK,
            6..=7 => LIME,
            _ if (d + run).rem_euclid(15) < 7 => 0x19795f,
            _ => 0x136551,
        };
        c.span(0, row, c.width, ink);
        if d > 7 {
            for lane in -3..=3 {
                let x = cx + 38 + lane * d - d;
                c.span(x, row, 1 + d / 28, 0x70d898);
            }
        }
    }
    for dy in -9..=9 {
        c.span(cx - 26, cy - 50 + dy, 53, INK);
    }
    for i in 0..3 {
        let lit = f >= 2 + i * 4;
        let ink = if !lit {
            0x2d4050
        } else if f >= 10 {
            LIME
        } else {
            0xff764b
        };
        c.disc(cx + (i - 1) * 16, cy - 50, 6, ink);
    }
}
