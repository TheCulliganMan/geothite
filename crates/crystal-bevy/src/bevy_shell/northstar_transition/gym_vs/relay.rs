//! Two sliding relay doors meet, the carrier locks and four lamps light.
use super::{Canvas, label};

const EDGE: u32 = 0x071522;
const FROST: u32 = 0x98deed;
const STEEL: u32 = 0x396580;

pub(super) fn meter(c: &mut Canvas, x: i32, y: i32, bars: i32) {
    for i in 0..4 {
        for h in 0..3 + i * 2 {
            c.span(
                x - 7 + i * 4,
                y - h,
                3,
                if i < bars { FROST } else { STEEL },
            );
        }
    }
}

pub(super) fn draw(c: &mut Canvas, frame: u16) {
    let f = i32::from(frame);
    let (x, y) = (c.width / 2, c.height / 2);
    let gap = (15 - f).max(0).pow(2) * x / 225;
    for row in 0..c.height {
        let band = (row - y).rem_euclid(18);
        c.span(0, row, c.width, if band == 0 { STEEL } else { EDGE });
        for dir in [-1, 1] {
            let rim = x + dir * (gap + (row - y).rem_euclid(24) / 8 * 2);
            let ink = match band {
                0 | 17 => EDGE,
                1 => STEEL,
                2..=6 => 0x294960,
                _ => 0x20394e,
            };
            c.span(if dir < 0 { rim - c.width } else { rim }, row, c.width, ink);
            c.span(rim, row, 2, STEEL);
            if band == 2 {
                c.span(rim + dir * 9 - 3, row, 6, FROST);
                c.disc(rim + dir * 17, row + 5, 2, EDGE);
            }
        }
    }
    for i in 0..32 {
        let px = (i * 73 + f / 3) % c.width;
        let py = (i * 41 + i * i + f * (1 + i % 2)) % c.height;
        c.dot(px, py, 0x7aa8bc);
    }
    for dy in -25i32..=25 {
        let half = 54 - (dy.abs() - 18).max(0);
        c.span(
            x - half,
            y + dy,
            half * 2,
            if dy.abs() == 25 { FROST } else { EDGE },
        );
    }
    let bars = (f / 6).min(4);
    meter(c, x - 37, y + 4, bars);
    for dx in -24i32..=42 {
        let phase = (dx + f * 2).rem_euclid(19);
        let v = (phase - 9).abs() - 5;
        let amp = if f < 20 {
            (dx + f).rem_euclid(3) + 1
        } else {
            1
        };
        c.span(x + dx, y + v * amp, 2, FROST);
    }
    for dir in [-1, 1] {
        let ax = x + dir * (2 + (24 - f).max(0) * 2);
        for sign in [-1, 1] {
            c.line(ax, y + sign * 15, ax + dir * 5, y + sign * 19, 0xf3b057);
            c.line(ax, y + sign * 15, ax + dir * 5, y + sign * 11, 0xf3b057);
        }
    }
    if f >= 15 {
        label(c, x, y + 34, "TEAM ICE", 1, FROST);
    }
}
