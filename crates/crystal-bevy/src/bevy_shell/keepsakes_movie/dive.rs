//! Crossing the waterline, then looking up through the reeds at Kettlurk.
use image::{Rgba, RgbaImage};

use super::super::keepsakes_lake::{
    self as lake, BLUE, ICE, Ink, LAKE, MIST, NIGHT, PINE, bar, put,
};
use super::super::northstar_title_creature::Creature;
use super::{mix, smooth, starlight};

const ABYSS: Ink = Rgba([3, 6, 24, 255]);
const RIM: Ink = Rgba([38, 149, 186, 255]);

pub(super) fn draw(out: &mut RgbaImage, creature: &Creature, age: i32) {
    lake::depths(out, age + 36);
    // The last drifting light falls behind the silhouette. See it through
    // the hollow chest as the arms come out of the dark.
    let surge = (age - 265).max(0).pow(2);
    let depth = smooth(age, 104) - smooth(age - 267, 52);
    let beam = smooth(age - 54, 62).min(smooth(304 - age, 47));
    for y in 0..144_i32 {
        // Refraction bends the shaft slightly as it widens with depth.
        let center = 114 - y / 3 + swells(y / 2, age / 3) - (age - 128) / 16;
        let spread = 18 + y / 4;
        for x in 0..160_i32 {
            let p = out.get_pixel_mut(x as u32, y as u32);
            let dark = (y * 2 + (x - 80).abs() / 2).min(124);
            let water = mix(*p, ABYSS, dark * depth / 256, 256);
            let d = (x - center).abs();
            let band = (spread - d).max(0) * beam / spread;
            *p = mix(water, RIM, band * (162 - y) / 162, 340);
        }
    }
    starlight::sink(out, age);
    if age >= 24 {
        approach(out, creature, age, surge);
    }
    if age < 138 {
        school(out, age);
    }
    lake::bubbles(out, age + surge / 8);
}

fn school(out: &mut RgbaImage, age: i32) {
    for i in 0..16 {
        let dir = if i % 2 == 0 { -1 } else { 1 };
        let flee = (age - 48 - i % 5 * 5).max(0);
        let x = 80 + dir * (8 + i * 19 % 65 - age / 4 + flee * flee / 22);
        let y = 33 + i * 43 % 59 + swells(i * 13, age / 2) / 3 + (i % 3 - 1) * flee * flee / 61;
        let r = if i % 3 == 0 { 4 } else { 3 };
        let c = if y > 55 { NIGHT } else { PINE };
        let face = if flee > 3 { dir } else { -dir };
        bar(out, x - r, y, 2 * r + 1, c);
        bar(out, x - r + 2, y - 1, 2 * r - 2, c);
        bar(out, x - r + 1, y + 1, 2 * r - 1, c);
        bar(out, x - 1, y - 2, 3, BLUE);
        put(out, x + face * (r - 1), y, ICE);
        let flick = (age / 4 + i) % 3 - 1;
        for v in -2i32..=2 {
            put(out, x - face * (r + 1 + v.abs()), y + v + flick, c);
        }
    }
}

// The first pass of light finds the antlers. The second carries across
// the shoulders as Kettlurk closes the distance, then rushes through frame.
fn approach(out: &mut RgbaImage, creature: &Creature, age: i32, surge: i32) {
    let mut layer = RgbaImage::new(160, 144);
    creature.draw_entrance(&mut layer, ((age - 24) * 4 / 5) as u32);
    let rise = smooth(age - 24, 88);
    let close = smooth(age - 178, 64);
    let hold = smooth(age - 224, 42);
    // Keep the water beyond the torso visible even at the closest point.
    // Project around the chest, with a small recoil before the upward thrust.
    // Enter from the left, keeping the falling light clear of the face.
    let cx = 60 + 19 * smooth(age - 75, 36) / 256 + 4 * close / 256;
    let cy =
        174 - 95 * rise / 256 - 9 * smooth(age - 106, 55) / 256 + 10 * close / 256 + 6 * hold / 256
            - surge / 9;
    let scale = 97
        + 159 * rise / 256
        + 43 * smooth(age - 109, 65) / 256
        + 110 * close / 256
        + 15 * hold / 256
        + surge / 18;
    let reveal = smooth(age - 82, 49);
    let crest = smooth(age - 85, 33).min(smooth(157 - age, 37));
    let ripple: [i32; 160] = std::array::from_fn(|x| swells(x as i32, age / 3));
    for y in 0..144 {
        let sy = 88 + ((y - cy) * 256).div_euclid(scale);
        if !(44..132).contains(&sy) {
            continue;
        }
        for x in 0..160 {
            let sx = 80 + ((x - cx) * 256).div_euclid(scale);
            let Some(&px) = layer.get_pixel_checked(sx as u32, sy as u32) else {
                continue;
            };
            if px[3] == 0 {
                continue;
            }
            // Only the original material catches light. Preserve the ink
            // of the face and the negative space between the two currents.
            let wave = (x + y * 2 - age + ripple[x as usize]).rem_euclid(101);
            let caustic = (18 - (wave - 57).abs()).max(0);
            let sweep = (21 - (sy - 57 - (age - 240) * 2).abs()).max(0);
            let crown = (72 - sy).clamp(0, 14) * crest / 256;
            let light = (caustic + sweep + crown).min(29);
            let color = if px[0] == 0 {
                ABYSS
            } else if px[1] < 105 {
                mix(NIGHT, BLUE, light + 3, 40)
            } else {
                let blue = mix(LAKE, RIM, i32::from(px[1]) - 105, 150);
                mix(blue, ICE, light, 29)
            };
            let shadow = if px[1] > 105 {
                Rgba([9, 24, 49, 255])
            } else {
                ABYSS
            };
            put(out, x, y, mix(shadow, color, reveal, 256));
        }
    }
}

// One rolling wave spans the cut. Its leading edge is opaque, while its
// trailing face reveals motion just below the surface.
pub(super) fn crossing(out: &mut RgbaImage, below: &RgbaImage, t: i32) {
    for x in 0..160 {
        let wave = swells(x, t);
        let line = 154 - 170 * smooth(t, 36) / 256 + wave;
        for y in line.max(0)..144 {
            let d = y - line;
            let src_y = (y - line.max(0)).min(143);
            let c = *below.get_pixel(x as u32, src_y as u32);
            let color = match d {
                0..=1 => MIST,
                2..=4 => ICE,
                _ => c,
            };
            put(out, x, y, color);
        }
    }
}

fn swells(x: i32, t: i32) -> i32 {
    let p = x as f32 * 0.1;
    let phase = t as f32 * 0.12;
    (5.0 * (p + phase).sin() + 2.0 * (2.8 * p - phase).sin() + 1.5 * (4.1 * p + phase).cos()) as i32
}

/// Leave through an expanding break in the water's ceiling. A short curtain
/// of refracted water hides the cut, without a solid-color flash.
pub(super) fn breach(out: &mut RgbaImage, t: i32) {
    if !(-24..=24).contains(&t) {
        return;
    }
    for x in 0..160 {
        let wave = swells(x, t);
        let front = 162 - 188 * smooth(t.abs(), 24) / 256 + wave;
        let shift = if t < 0 { 0 } else { 144 - front };
        let lip = 11 + swells(x + 32, t + 10) / 2;
        for y in shift.max(0)..(front + shift).min(144) {
            let edge = if t < 0 { front - y } else { y - shift };
            let ink = if edge < 4 {
                MIST
            } else if edge < lip {
                ICE
            } else {
                let d = (y + wave * 2 - t * 4).rem_euclid(144);
                let shimmer = (19 - (d - 65).abs()).max(0);
                let foam = (x * 59 + (y - 4 * t) * 31 + x * x * 7).rem_euclid(73);
                let fleck = if foam < 2 && (edge < 25 || d % 53 < 8) {
                    16
                } else {
                    0
                };
                mix(
                    Rgba([38, 140, 182, 255]),
                    MIST,
                    (shimmer + wave + 11 + fleck).min(45),
                    45,
                )
            };
            put(out, x, y, ink);
        }
    }
}
