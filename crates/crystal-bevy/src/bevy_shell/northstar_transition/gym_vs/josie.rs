//! A farm photobomb caught in Josie's viewfinder and stamped on the print.
use super::super::landscape;
use super::{Canvas, Portrait, portrait};

const INK: u32 = 0x241833;
const PAPER: u32 = 0xfff2cd;
const RED: u32 = 0xdc4056;

pub(super) fn draw(c: &mut Canvas, frame: u16, duck: Option<&Portrait>) {
    let f = i32::from(frame);
    let (x, y) = (c.width / 2, c.height / 2);
    let print = f >= 15;
    let drop = (25 - f).clamp(0, 10).pow(2) * (y + 62) / 100;
    let cy = if print { y - 8 - drop } else { y };
    farm(c, x, cy);
    if let Some(duck) = duck {
        let leap = (11 - f).max(0);
        portrait(
            c,
            duck,
            x + 8 + leap * 5,
            cy + 43 + leap * leap / 2,
            71,
            PAPER,
        );
    }
    if !print {
        let radius = 47 - f.min(10);
        for side in [-1, 1] {
            for sign in [-1, 1] {
                let (a, b) = (x + side * radius, y + sign * radius);
                for i in 0..2 {
                    c.line(a, b - sign * i, a - side * 12, b - sign * i, PAPER);
                    c.line(a - side * i, b, a - side * i, b - sign * 12, PAPER);
                }
            }
        }
        c.disc(x - 58, y - 54, 4, INK);
        c.disc(x - 58, y - 54, 3, RED);
        camera(c, x + 55, y - 54);
        // Two shutter curtains meet without a white flash.
        let gap = (14 - f).min(4) * (y + 1) / 4;
        for row in 0..c.height {
            if (row - y).abs() >= gap {
                c.span(0, row, c.width, INK);
            }
        }
        return;
    }

    // The exposed square stays fixed inside the paper as it slides out.
    for row in 0..c.height {
        let dy = row - cy;
        let grain = if row % 13 < 2 { 0x432139 } else { 0x5b3042 };
        if !(-50..64).contains(&dy) {
            c.span(0, row, c.width, grain);
        } else {
            c.span(0, row, x - 51, grain);
            c.span(x + 52, row, c.width, grain);
            if (-45..46).contains(&dy) {
                c.span(x - 51, row, 6, PAPER);
                c.span(x + 46, row, 6, PAPER);
            } else {
                c.span(x - 51, row, 103, PAPER);
            }
            c.span(x + 52, row + 1, 3, INK);
        }
    }
    c.span(x - 42, cy + 53, 30, 0x865341);
    c.span(x - 42, cy + 56, 17, 0xca906a);
    if f >= 26 {
        let r = 4 + (30 - f).max(0);
        let (px, py) = (x + 33, cy + 52);
        c.disc(px, py, r + 6, RED);
        c.disc(px, py, r + 4, PAPER);
        c.disc(px, py + 2, r - 1, RED);
        for delta in [-1i32, 0, 1] {
            c.disc(px + delta * r, py - 4 + delta.abs(), 1, RED);
        }
        c.glint(px + 10, py - 9, (34 - f).clamp(0, 4), PAPER);
    }
}

fn farm(c: &mut Canvas, x: i32, y: i32) {
    for row in 0..c.height {
        let step = (row - y + 70).clamp(0, 60) / 5;
        let ink = match row - y {
            ..=-9 => landscape::mix(0x4499c7, 0xade6de, step, 12),
            -8..=5 => 0xffd998,
            6..=20 => 0xbac95a,
            21..=39 => 0x7ea451,
            _ => 0x568448,
        };
        c.span(0, row, c.width, ink);
    }
    for (cx, cy) in [(x - 32, y - 40), (x + 59, y - 30)] {
        for (dx, r) in [(-11, 4), (-4, 7), (6, 5), (14, 3)] {
            c.disc(cx + dx, cy, r, PAPER);
        }
        c.span(cx - 21, cy + 2, 43, PAPER);
        for dy in 3..=7 {
            c.span(cx - 17, cy + dy, 35, 0xafe2df);
        }
    }
    c.disc(x + 22, y - 22, 15, 0xffd998);
    c.disc(x + 22, y - 22, 13, 0xffed91);
    c.span(x + 26, y - 16, 26, PAPER);
    for i in 0..c.width / 8 {
        c.disc(i * 8, y + 5, 5 + i * 11 % 9, 0x307369);
    }
    // Silo and gambrel roof behind the fence.
    c.disc(x - 41, y - 17, 8, INK);
    for j in -17..=10 {
        c.span(x - 49, y + j, 16, 0x897889);
        c.span(x - 45, y + j, 12, if j % 7 == 0 { 0xc4826a } else { PAPER });
    }
    let barn = x - 19;
    for h in 0..=36 {
        let width = 19 - (h - 20).max(0) / 2 - (h - 29).max(0) * 3 / 2;
        let row = y + 11 - h;
        c.span(barn - width, row, 2 * width + 1, RED);
        for dx in -width..=width {
            if dx % 5 == 0 {
                c.dot(barn + dx, row, 0xb93351);
            }
        }
        if h >= 20 {
            for sign in [-1, 1] {
                c.span(barn + sign * width - 2, row, 5, INK);
                c.dot(barn + sign * (width - 3), row, PAPER);
            }
        }
    }
    for dy in -17..=-11 {
        c.span(barn - 3, y + dy, 7, PAPER);
        if (-16..=-12).contains(&dy) {
            c.span(barn - 2, y + dy, 5, INK);
        }
    }
    c.span(barn - 9, y - 6, 19, PAPER);
    for dx in [-8, 8] {
        c.line(barn + dx, y - 5, barn + dx, y + 11, PAPER);
        c.line(barn + dx, y - 5, barn - dx, y + 11, PAPER);
    }
    for i in 0..c.width / 11 + 1 {
        c.line(i * 11, y + 16, i * 11, y + 34, INK);
        c.line(i * 11 + 1, y + 16, i * 11 + 1, y + 34, PAPER);
    }
    for dy in [20, 27] {
        c.span(0, y + dy, c.width, PAPER);
        c.span(0, y + dy + 1, c.width, 0xc67750);
    }
    for i in 0..c.width / 3 {
        let a = (i * 53 + i * i) % c.width;
        let b = y + 33 + i * 23 % 39;
        c.line(a, b, a - 2, b - 3, 0x396b47);
        c.line(a, b, a + 1, b - 2, 0xa9c74e);
        if i % 3 == 0 {
            c.span(a - 3, b - 4, 3, if i % 2 == 0 { PAPER } else { 0xffc54c });
        }
    }
}

pub(super) fn camera(c: &mut Canvas, x: i32, y: i32) {
    for dy in -4..=4 {
        c.span(x - 7, y + dy, 15, if dy < -1 { PAPER } else { 0xe38f56 });
    }
    c.span(x - 4, y - 5, 7, PAPER);
    c.disc(x, y, 4, INK);
    c.disc(x, y, 2, 0x489ab7);
    c.dot(x - 1, y - 1, PAPER);
    c.dot(x + 5, y - 3, RED);
}
