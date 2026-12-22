//! Flint's quiet signal sets the mine fan roaring and the quarry dust flying.

use std::f32::consts::TAU;

use super::super::landscape;
use super::Canvas;

const INK: u32 = 0x1c162a;
const SUN: u32 = 0xffedab;

pub(super) fn draw(c: &mut Canvas, frame: u16) {
    let (x, y) = (c.width / 2, c.height / 2);
    let f = i32::from(frame);
    let gust = (f - 12).max(0);
    quarry(c, x, y);
    fan(c, x - 26, y - 9, f, gust);
    let lift = (12 - f).max(0).pow(2) * 90 / 144;
    signal(c, x + 4, y - 43 + lift);
    if gust > 0 {
        sandstorm(c, x, y, gust);
    }
}

fn quarry(c: &mut Canvas, x: i32, y: i32) {
    for row in 0..c.height {
        let step = (row - y + 76).clamp(0, 96) / 4;
        c.span(0, row, c.width, landscape::mix(0x953e46, SUN, step, 24));
    }
    c.disc(x + 23, y - 30, 22, SUN);
    // Terraced iron ore benches catch the last light along their upper lips.
    for (level, rock, rim) in [
        (0, 0xb45238, 0xf8a358),
        (1, 0x632d38, 0xd36a3c),
        (2, INK, 0x914339),
    ] {
        for col in 0..c.width {
            let dx = col - x;
            let edge = (dx.abs().min(100) + level * 7) / 17;
            let ledge = (col / 13 + level * 7) % 5;
            let top = y - 8 + level * 35 - edge * 11 + ledge * 2;
            c.line(col, top, col, c.height, rock);
            c.line(col, top, col, top + 2 + (col / 4 * 13) % 7, rim);
            if col % 11 < 2 {
                c.line(col, top + 4, col - 2, top + 21, rock);
            }
        }
    }
}

fn fan(c: &mut Canvas, x: i32, y: i32, f: i32, gust: i32) {
    for d in -35i32..=35 {
        let cap = (d.abs() - 25).max(0);
        c.line(x + d, y - 35 + cap, x + d, y + 54, INK);
        c.line(x + d, y - 33 + cap, x + d, y + 38, 0x4a3b49);
        let stripe = if (d + 35) % 12 < 6 { 0xffb64d } else { INK };
        c.line(x + d, y + 40, x + d - 6, y + 48, stripe);
    }
    for (r, ink) in [(34, INK), (32, 0xb99678), (31, 0x635463), (28, INK)] {
        c.disc(x, y, r, ink);
    }
    for i in 0..12 {
        let (dy, dx) = (i as f32 * TAU / 12.0).sin_cos();
        c.disc(x + (30.0 * dx) as i32, y + (30.0 * dy) as i32, 1, SUN);
    }
    let angle = f as f32 * 0.04 + (gust * gust) as f32 * 0.004;
    for dy in -26i32..=26 {
        for dx in -26i32..=26 {
            let radius = (dx * dx + dy * dy).isqrt();
            if radius > 26 {
                continue;
            }
            let turn = (dy as f32).atan2(dx as f32) - angle - radius as f32 * 0.023;
            let sector = turn.rem_euclid(TAU / 6.0);
            let ink = if sector < 0.08 {
                0xffdf95
            } else if sector < 0.44 {
                0x848297
            } else if sector < 0.62 {
                0x393044
            } else {
                landscape::mix(0xb14032, 0xffad44, radius, 26)
            };
            c.dot(x + dx, y + dy, ink);
        }
    }
    c.disc(x, y, 8, INK);
    c.disc(x, y, 6, 0xbf8053);
    c.disc(x - 1, y - 1, 3, SUN);
}

fn signal(c: &mut Canvas, x: i32, y: i32) {
    // Palm facing out, thumb folded over three curled fingers.
    let hand = [
        "   ###",
        "  #hhm#",
        "  #hmms#",
        "  #hmms#",
        "  #hmms#",
        "  #hmms#",
        "  #mssm#",
        "  #hmms#",
        "  #hmms#",
        "  #hmms###",
        "  #hmm#hhh###",
        "  #hmm#hmm#hh###",
        "  #hmm#hms#hm#hh##",
        "  #mmm#hms#hm#hmms#",
        " ##mmm#hms#hm#hmms#",
        "#hhhhh##ss#ms#hms#",
        "#hmmmmmh###ss#sms#",
        "#hmmmmmmm#s###ss#",
        " #hhmmss##ssmm##",
        " #hmmm#ssmmmmms#",
        "  #hmmm#mmmmms#",
        "   #hmmmmmmmss#",
        "    #hmmmmmss#",
        "    #mmmmmsss#",
    ];
    for (row, pixels) in hand.iter().enumerate() {
        for (col, pixel) in pixels.bytes().enumerate() {
            let ink = match pixel {
                b'#' => INK,
                b'h' => 0xffc171,
                b'm' => 0xcd8046,
                b's' => 0x8d4538,
                _ => continue,
            };
            for line in 0..3 {
                c.span(x + col as i32 * 3, y + row as i32 * 3 + line, 3, ink);
            }
        }
    }
    // The same pale forearm wraps as his battle portrait.
    for row in y + 72..c.height {
        let d = row - y - 72;
        let left = x + 10 + d / 7;
        let width = 34 + d.min(40) / 4;
        c.span(left, row, width, INK);
        for dx in 2..width - 2 {
            let shade = match (d - dx / 5).rem_euclid(10) {
                _ if d < 2 => INK,
                0..=1 => 0x605069,
                2..=3 => 0xaa8790,
                _ if dx < 20 => 0xffeed2,
                _ => 0xd9b6a0,
            };
            c.dot(left + dx, row, shade);
        }
    }
}

fn sandstorm(c: &mut Canvas, x: i32, y: i32, gust: i32) {
    for i in 0..160 {
        let speed = 5 + i * 13 % 7;
        let px = x - 68 - (i * 47 % 158) + gust * speed;
        let py = y - 35 + (i * 83 % 121) - gust * (1 + i % 3);
        let length = (speed - 3) * gust / 8;
        let ink = if i % 3 == 0 { SUN } else { 0xef923e };
        c.line(px - length, py + length / 4, px, py, ink);
        if i % 9 == 0 {
            c.disc(px, py, 2, 0x7e3930);
            c.span(px - 1, py - 1, 3, SUN);
        }
    }
}
