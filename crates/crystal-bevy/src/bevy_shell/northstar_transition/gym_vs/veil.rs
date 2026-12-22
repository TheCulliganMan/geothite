//! A hummed note travels over a trail of bootprints. Gloamowl answers.
use super::super::landscape;
use super::{Canvas, Portrait, portrait};

const SNOW: u32 = 0xe7f7ff;
const GLOW: u32 = 0xffd38e;
const INK: u32 = 0x181535;

pub(super) fn draw(c: &mut Canvas, frame: u16, owl: Option<&Portrait>) {
    let f = i32::from(frame);
    let (cx, cy) = (c.width / 2, c.height / 2);
    let moon = cx + 25 - f / 3;
    for row in 0..c.height {
        let step = (row - cy + 80).clamp(0, 88) / 4;
        c.span(
            0,
            row,
            c.width,
            landscape::mix(0x130f32, 0xac79b3, step, 22),
        );
    }
    for (r, ink) in [(29, 0x976ec5), (25, 0xc59ade), (22, 0xffefdd)] {
        c.disc(moon, cy - 30, r, ink);
    }
    for layer in 0..2 {
        for tree in -1..c.width / 8 + 5 {
            let x = tree * 8 - f / (4 - layer * 2);
            let base = cy + 11 + layer * 7;
            let h = 12 + (tree * 13).rem_euclid(17) + (x - moon).abs().min(103) / 3;
            let ink = if layer == 0 { 0x554381 } else { INK };
            landscape::pine(c, x, base, h, ink);
        }
    }
    for x in 0..c.width {
        let hill = ((x + f) as f32 * 0.05).sin();
        let y = cy + 8 + (hill * 5.0) as i32;
        c.line(x, y, x, c.height, 0x8a87cf);
        c.line(x, y, x, y + 2, SNOW);
        let drift = cy + 30 - (hill * 8.0) as i32;
        c.line(x, drift, x, c.height, 0xbcc9f3);
        c.line(x, drift, x, drift + 3, SNOW);
    }
    for i in 0..6 {
        let x = cx - 38 + i * 6 + i % 2 * 8;
        let y = cy + 62 - i * 9;
        let r = 4 - i / 2;
        c.disc(x, y + 1, r, SNOW);
        c.disc(x, y, r, 0x655e9f);
        c.span(x - r / 2, y + r + 2, r + 1, 0x655e9f);
    }
    let glide = (f - 9).max(0);
    let x = moon - glide * glide / 18;
    let y = cy - 17 + glide * 3;
    // One voice starts below the trees. The answering rings spread from the owl.
    for age in [f - 12, f - 19, f - 26] {
        if age > 0 {
            let radius = age * 4;
            for dx in -radius..=radius {
                let dy = (radius * radius - dx * dx).isqrt() * 3 / 5;
                for side in [-1, 1] {
                    c.dot(moon + dx, cy - 19 + dy * side, 0xffd6fb);
                }
            }
        }
    }
    if let Some(owl) = owl {
        portrait(c, owl, x, y, 29 + glide * 3, 0xecc5ff);
    }
    for i in 0..3 {
        let age = (f - i * 6).clamp(0, 21);
        if (1..21).contains(&age) {
            let x = cx - 32 + age + ((age as f32 * 0.45).sin() * 5.0) as i32;
            let y = cy + 21 - age * 3;
            for (r, ink) in [(3, INK), (2, GLOW)] {
                c.disc(x, y, r, ink);
                c.line(x + r, y, x + r, y - 9, ink);
                c.line(x + r, y - 9, x + r + 4, y - 6, ink);
            }
        }
    }
    for i in 0..c.width * c.height / 290 {
        let px = (i * 83 + i * i * 3 - f).rem_euclid(c.width);
        let py = (i * 47 + (1 + i % 3) * f) % c.height;
        if i % 9 == 0 {
            c.glint(px, py, 1, SNOW);
        } else {
            c.dot(px, py, SNOW);
        }
    }
}
