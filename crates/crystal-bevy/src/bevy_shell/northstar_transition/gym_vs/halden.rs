//! Halden's last long paddle stroke as the thunder catches up with him.

use super::super::landscape;
use super::Canvas;

const INK: u32 = 0x0e1331;
const FOAM: u32 = 0xc1fcff;
const IVORY: u32 = 0xffebc1;

pub(super) fn draw(c: &mut Canvas, frame: u16) {
    let f = i32::from(frame);
    let (cx, shore) = (c.width / 2, c.height / 2 + 4);
    let strike = cx + 31 - f / 4;
    storm(c, strike, shore, f);
    let x = cx - 28 + f + (f - 12).max(0) / 2;
    let y = shore + 29 + ((f as f32 * 0.2).sin() * 2.0) as i32;
    canoe(c, x, y, f);
    for i in 0..c.width * c.height / 245 {
        let speed = i % 4 + 3;
        let x = (i * 79 + i * i * 3 - f * 2).rem_euclid(c.width);
        let y = (i * 53 + i / 3 + speed * f) % c.height;
        c.line(
            x,
            y,
            x - 2,
            y + speed,
            if speed == 6 { FOAM } else { 0x609ac7 },
        );
    }
}

fn storm(c: &mut Canvas, strike: i32, shore: i32, f: i32) {
    for y in 0..shore {
        let step = (y - shore + 80).max(0) / 4;
        c.span(0, y, c.width, landscape::mix(0x181637, 0x7cdaea, step, 20));
    }
    for i in 0..c.width / 5 {
        let x = (i * 71 - f).rem_euclid(c.width + 64) - 64;
        c.span(x, shore - 66 + i * 19 % 43, 18 + i * 29 % 55, 0x40497e);
    }
    // Trace one branching bolt, then let its narrow reflection die away.
    let power = (14 - (f - 24).abs()).max(0);
    let light = landscape::mix(0x5672a6, FOAM, power, 14);
    let path = [
        (16, -76),
        (-5, -48),
        (9, -50),
        (-11, -25),
        (1, -29),
        (-16, 0),
    ];
    for (i, pair) in path.windows(2).enumerate() {
        if f < 12 + i as i32 * 2 {
            continue;
        }
        let (a, b) = pair[0];
        let (u, v) = pair[1];
        for dx in -2i32..=2 {
            let ink = if dx.abs() == 2 { 0x648be0 } else { light };
            c.line(strike + a + dx, shore + b, strike + u + dx, shore + v, ink);
        }
        if i == 2 {
            c.line(strike + 9, shore - 50, strike + 28, shore - 35, light);
            c.line(strike + 28, shore - 35, strike + 24, shore - 14, light);
        }
    }
    for layer in [0, 1] {
        for i in -1..c.width / 5 + 6 {
            let x = i * 5 - f / (4 - layer * 2);
            let h = 7 + (i * 13 + layer * 9).rem_euclid(15) + (x - strike).abs().min(85) / 5;
            let ink = if layer == 0 { 0x295481 } else { INK };
            landscape::pine(c, x, shore + 3, h - layer * 5, ink);
        }
    }
    for y in shore..c.height {
        let d = y - shore;
        let ink = landscape::mix(0x2882aa, 0x101936, d.min(64) / 4, 16);
        c.span(0, y, c.width, ink);
        for i in 0..c.width / 14 {
            let x = (d * 47 + i * 71 - f * (1 + d / 16)).rem_euclid(c.width);
            c.span(
                x,
                y,
                3 + i * d % 13,
                if d % 4 == 1 { 0x60bad0 } else { 0x1b4167 },
            );
        }
        if d % 3 != 1 && f >= 20 && d < 68 {
            let drift = (d * 31 + f / 2) % 13;
            c.span(strike - 25 + drift, y, 3 + d % 10, light);
        }
    }
}

fn canoe(c: &mut Canvas, x: i32, y: i32, f: i32) {
    let pull = (f - 6).clamp(0, 20);
    let head = x - 4 - pull / 2;
    for i in 0..5 {
        c.span(x - 67 - i * 2, y + i * 2, 99 - i * 4, 0x194569);
        c.span(x - 78 + (f * 3 + i * 7) % 22, y + i * 2, 21 - 3 * i, FOAM);
    }
    // Silver swept hair, high ivory collar and maroon coat.
    for i in 0..21 {
        let left = head - 7 + (x - 10 - head) * i / 20;
        c.span(left, y - 33 + i, 15 + i / 4, INK);
        c.span(
            left + 2,
            y - 33 + i,
            11 + i / 4,
            if i < 4 { IVORY } else { 0xb2364d },
        );
    }
    c.disc(head, y - 39, 8, INK);
    c.disc(head + 2, y - 38, 5, 0xffbc81);
    c.span(head + 6, y - 38, 3, 0xffbc81);
    c.dot(head + 5, y - 39, INK);
    for i in 0..7 {
        c.span(
            head - 12 + i,
            y - 46 + i,
            15 - i / 2,
            if i < 4 { FOAM } else { 0x6086a2 },
        );
    }
    for dx in -51i32..=51 {
        let edge = dx.abs();
        let rim = y - 14 - edge.pow(3) / 13500;
        let keel = y - (edge - 32).max(0).pow(2) / 15;
        c.line(x + dx, rim, x + dx, keel, INK);
        if keel > rim + 5 {
            c.line(x + dx, rim + 2, x + dx, keel - 2, 0xae3543);
            c.dot(x + dx, rim + 4, 0xff9040);
        }
        c.dot(x + dx, rim, IVORY);
    }
    c.span(x + 21, y - 1, 20, FOAM);
    c.span(x + 33, y - 3, 12, FOAM);
    // The hands track the shaft as the blade catches and sweeps aft.
    let grip = x - 3 + pull / 3;
    let blade = x + 27 - pull * 2 - (f - 26).max(0);
    let tip = y + 10 - (6 - f).max(0) * 2 - (f - 26).max(0) * 2;
    for i in 0..=46 {
        let px = grip + (blade - grip) * i / 46;
        let py = y - 36 + (tip - y + 36) * i / 46;
        if i == 1 || i == 19 {
            for dy in -2..=2 {
                c.line(head, y - 28 + dy, px, py + dy, 0x68253d);
            }
            c.disc(px, py, 3, IVORY);
        }
        let r = if i < 33 { 1 } else { 4 };
        c.span(px - r, py, 2 * r + 1, INK);
        c.span(px - r + 1, py, r, 0xffb451);
    }
    for i in 0..22 {
        let age = f - 8 - i * 7 % 19;
        if (0..14).contains(&age) {
            let dx = age * (2 + i % 3);
            let rise = age * (14 - age) / (2 + i % 4);
            c.glint(blade - dx, y + 6 - rise, i % 2, FOAM);
        }
    }
}
