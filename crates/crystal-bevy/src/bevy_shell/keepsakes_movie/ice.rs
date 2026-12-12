//! First light over the frozen lake. The ridges and tree line are locked
//! together. The ice, the runners and their reflections share one track.

use image::{Rgba, RgbaImage};

use super::super::keepsakes_lake::{Ink, bar, put};
use super::mix;

const WHITE: Ink = Rgba([255, 253, 242, 255]);
const SNOW: Ink = Rgba([219, 247, 255, 255]);
const BLUE: Ink = Rgba([107, 165, 228, 255]);
const SHADOW: Ink = Rgba([43, 65, 114, 255]);
const PINE: Ink = Rgba([23, 61, 90, 255]);
const SKY: Ink = Rgba([88, 113, 202, 255]);
const PINK: Ink = Rgba([255, 186, 171, 255]);
const LILAC: Ink = Rgba([169, 178, 230, 255]);
const ICE: Ink = Rgba([112, 207, 233, 255]);
const LIGHT: Ink = Rgba([255, 233, 157, 255]);
const RED: Ink = Rgba([222, 64, 83, 255]);

fn spruce(out: &mut RgbaImage, x: i32, base: i32, height: i32, deep: Ink, light: Ink) {
    for y in 0..height {
        let tier = height / 4;
        let r = ((y + 1) / 8 + y % tier / 3).min(height / 5);
        bar(out, x - r, base - height + y, 2 * r + 1, deep);
        if y % tier < tier - 1 {
            bar(out, x - r, base - height + y, r + 1, light);
        }
        if y % tier == tier - 3 {
            put(out, x - r - 1, base - height + y, light);
            put(out, x + r, base - height + y, light);
        }
    }
}

fn hut(out: &mut RgbaImage, x: i32, y: i32, t: i32) {
    // A cedar ice house with a stovepipe, a yellow window and a flag.
    for a in 0..6 {
        let age = (t / 3 + 7 * a) % 42;
        let cx = x + 6 - age / 3 + (((age as f32) * 0.27).sin() * 1.6) as i32;
        let cy = y - 21 - age / 2;
        let r = 1 + age / 12;
        for dx in -r..=r {
            if let Some(c) = out.get_pixel_mut_checked((cx + dx) as u32, cy as u32) {
                *c = mix(*c, WHITE, 45 - age, 58);
            }
        }
    }
    for j in 0..13 {
        bar(out, x - 11, y - j, 23, SHADOW);
        bar(
            out,
            x - 9,
            y - j,
            13,
            if j % 3 == 0 {
                Rgba([161, 56, 86, 255])
            } else {
                RED
            },
        );
        bar(out, x + 4, y - j, 7, Rgba([123, 56, 91, 255]));
        bar(out, x - 7, y - j.min(8), 5, PINE);
        if (5..=9).contains(&j) {
            bar(out, x, y - j, 4, if j == 7 { SHADOW } else { LIGHT });
            put(out, x + 2, y - j, SHADOW);
        }
    }
    for j in 0..6 {
        bar(out, x - 13 + 2 * j, y - 12 - j, 26 - 4 * j, SNOW);
        bar(out, x + 4 - j, y - 12 - j, 8 - j, LILAC);
        bar(out, x + 6, y - 15 - j, 2, PINE);
    }
    bar(out, x - 9, y - 18, 17, WHITE);
    bar(out, x - 14, y + 1, 30, WHITE);
    bar(out, x - 12, y + 2, 27, BLUE);
    for j in 0..12 {
        put(out, x + 17, y - j, SHADOW);
        if j > 6 {
            bar(out, x + 18, y - j, j - 5, RED);
        }
    }
}

pub(super) fn draw(out: &mut RgbaImage, t: i32, modeled: bool) {
    for y in 0..144 {
        let shade = match y {
            0..=39 => mix(SKY, Rgba([160, 213, 255, 255]), y, 39),
            40..=70 => mix(Rgba([160, 213, 255, 255]), PINK, y - 40, 30),
            71..=73 => SNOW,
            _ => mix(Rgba([149, 178, 231, 255]), ICE, y - 74, 70),
        };
        bar(out, 0, y, 160, shade);
    }
    for x in 0..160_i32 {
        for y in 0..67_i32 {
            let r2 = (x - 44).pow(2) + (y - 38).pow(2);
            if r2 <= 40 * 40 {
                let p = out.get_pixel_mut(x as u32, y as u32);
                *p = match r2 {
                    0..=220 => WHITE,
                    221..=278 => LIGHT,
                    594..=655 => mix(*p, WHITE, 1, 3),
                    _ => mix(
                        *p,
                        LIGHT,
                        (1600 - r2) / if modeled { 32 } else { 64 } * if modeled { 1 } else { 2 },
                        76,
                    ),
                };
            }
        }
    }
    for (x, y, w) in [
        (14, 29, 39),
        (4, 30, 21),
        (38, 42, 37),
        (94, 25, 53),
        (113, 23, 58),
        (130, 18, 22),
        (99, 48, 40),
    ] {
        bar(out, x - t / 37, y, w, SNOW);
        bar(out, x + 5 - t / 37, y + 1, w / 2, PINK);
    }
    for x in 0..160_i32 {
        let far = 53 + ((x as f32 * 0.066).sin() * 6.0) as i32 + ((x * 31) % 9) / 4;
        for y in far..71 {
            put(
                out,
                x,
                y,
                if y < far + 2 {
                    LILAC
                } else {
                    Rgba([102, 117, 180, 255])
                },
            );
        }
    }
    for i in 0..44 {
        let x = 4 * i - 3 + (i * 23) % 5;
        let h = 7 + (i * i * 53 + i * 7) % 11;
        spruce(out, x, 71, h, SHADOW, BLUE);
    }
    for (x, h) in [(7, 24), (24, 18), (81, 16), (92, 21), (143, 24), (157, 18)] {
        spruce(out, x, 71, h, PINE, LILAC);
    }
    for group in [-9, 5, 17, 85, 93, 101, 113, 147, 155, 163] {
        let h = 16 + ((group + 200) * 341) % 23;
        spruce(out, group, 72, h, PINE, SNOW);
    }
    for j in 0..3 {
        bar(out, 0, 71 + j, 160, if j == 2 { BLUE } else { SNOW });
    }
    for y in 75..144_i32 {
        let shift = t * (y - 71) / 49;
        for k in 0..5 {
            let x = (k * 57 + y * y * 5 + y * 13 - shift).rem_euclid(285) - 50;
            let w = 1 + (k * 7 + y * 19) % 25;
            let c = match (y + k) % 6 {
                0 => SNOW,
                1 => BLUE,
                2 => LILAC,
                _ => Rgba([159, 227, 246, 255]),
            };
            bar(out, x, y, w, c);
        }
        let center = 44 + (y * 29 % 17) - 8;
        if y % 4 < 2 {
            bar(
                out,
                center - 7,
                y,
                13 + y % 20,
                if y % 7 < 3 { LIGHT } else { SNOW },
            );
        }
    }
    hut(out, 143 - t / 4, 80, t);
    // A low pressure ridge interrupts the glass. Its center is trail pixel
    // 323, accounting for 24 ticks of wipe and the starting position.
    for (dx, h) in [(-11, 3), (-7, 5), (-2, 8), (4, 4), (7, 2)] {
        let x = 319 - t + dx;
        for k in 0..h {
            let w = 2 + k / 2;
            bar(out, x - k / 3, 121 - h + k, w, WHITE);
            bar(out, x - k / 3 + w, 121 - h + k, 1 + k / 4, BLUE);
        }
        bar(out, x - 2, 121, h + 1, BLUE);
        bar(out, x - 4, 122, h + 1, WHITE);
    }
    // Long hairline fractures and frost pockets slide under the paws.
    for anchor in [28, 143, 252, 346, 462] {
        let x = anchor - t;
        for i in 0..41 {
            let y = 131 + (anchor + i / 3 * 7) % 4 + i / 5;
            put(out, x + i, y, SHADOW);
            bar(out, x + i, y - 1, 3, SNOW);
            if (7..19).contains(&i) {
                put(out, x + 2 * i - 7, 138 - i / 2, BLUE);
            }
        }
    }
    for (base, y) in [
        (45, 91),
        (124, 114),
        (212, 86),
        (281, 105),
        (364, 98),
        (412, 114),
    ] {
        let x = base - t;
        let radius = 4 - ((t / 3 + base) % 11 - 5).abs();
        for i in -radius..=radius {
            put(out, x + i, y, WHITE);
            put(out, x, y + i, WHITE);
        }
    }
}

/// A dim, compressed copy of each moving limb stays on the ice. Shadows
/// turn blue and the powder spatters become pale ice chips.
pub(super) fn runners(out: &mut RgbaImage, layer: &RgbaImage, t: i32) {
    for x in 0..160 {
        for d in 1..22 {
            let y = 121 + d;
            let src = *layer.get_pixel(x, 120 - 2 * d);
            if src[3] > 0 {
                let p = out.get_pixel_mut(x, y);
                *p = mix(*p, src, 26 - d as i32, 68);
            }
        }
    }
    for (x, y, p) in layer.enumerate_pixels() {
        if p[3] == 0 {
            continue;
        }
        let shade = match p.0 {
            [111, 55, 61, _] | [78, 41, 58, _] => mix(BLUE, SHADOW, 1, 2),
            [255, 231, 172, _] if y > 113 => WHITE,
            _ => *p,
        };
        out.put_pixel(x, y, shade);
    }
    for i in 0..105_i32 {
        let d = i % 3 + 1;
        let x = (i * 73 + 34 - (t * d) / 3).rem_euclid(163) - 2;
        let y = (i * i * 31 + 11 + (t * d) / 7) % 152 - 5;
        if (80..120).contains(&y) && i % 5 != 0 {
            continue;
        }
        put(out, x, y, WHITE);
        if i % 13 == 0 {
            put(out, x + 1, y, SNOW);
        }
    }
}
