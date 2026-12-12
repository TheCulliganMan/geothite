//! Lake light at both ends of the trip. Draw the far shore once, then sample
//! it in horizontal strips so the reflected trees break up in the waves.
use image::{Pixel, Rgba, RgbaImage};

use super::super::keepsakes_lake::{self as lake, BLUE, ICE, Ink, MIST, NIGHT, PINE, bar, put};
use super::super::northstar_shore;
use super::starlight::{self, GOLD};
use super::{SURFACE, mix};

const SILHOUETTE: Ink = Rgba([8, 14, 35, 255]);
const WATER: Ink = Rgba([12, 31, 62, 255]);

pub(super) fn lake(out: &mut RgbaImage, t: i32, modeled: bool) {
    lake::shore(out, t);
    let phase = t as f32 * 0.012;
    for x in 0..160 {
        let u = x as f32 * 0.048;
        let fold = (u * 1.38 + phase * 0.6).sin() * 8.0 + (u * 2.7 + phase).sin() * 2.2;
        let edge = 24.0 + fold + ((x - 60) as f32 * 0.12);
        let fringe = 33.0 + (u + phase * 0.52 - 1.0).sin() * 11.0;
        let shaft = 0.8 + 0.13 * (u * 14.0 - phase).sin() + 0.07 * (u * 27.0 - phase).cos();
        for y in 0..57 {
            let p = out.get_pixel_mut(x as u32, y as u32);
            if *p == SILHOUETTE
                || *p == MIST
                || *p == ICE
                || (*p == NIGHT && y > 15)
                || (*p == PINE && y >= 35)
            {
                continue;
            }
            let sky = match y {
                0..=35 => mix(SILHOUETTE, Rgba([44, 45, 97, 255]), y, 35),
                36..=47 => mix(
                    Rgba([44, 45, 97, 255]),
                    Rgba([153, 75, 135, 255]),
                    y - 35,
                    12,
                ),
                _ => mix(
                    Rgba([153, 75, 135, 255]),
                    Rgba([255, 162, 118, 255]),
                    y - 47,
                    10,
                ),
            };
            let band = |base: f32| {
                let d = base - y as f32;
                let light = (1.0 - if d > 0.0 { d / 24.0 } else { -d / 3.5 }).max(0.0);
                (light * light * shaft * 127.0) as i32
            };
            let haze = mix(sky, Rgba([174, 101, 242, 255]), band(fringe), 165);
            let light = mix(haze, Rgba([57, 247, 188, 255]), band(edge), 158);
            *p = if modeled {
                light
            } else {
                light.map_with_alpha(|v| (v & 240) | (v >> 4), |a| a)
            };
        }
    }
    for i in 0..67 {
        let x = (i * 73 + 27) % 160;
        let y = (i * i * 13 + i * 5 + 7) % 43;
        let glow = ((t / 4 + 9 * i) % 35 - 17).abs();
        put(out, x, y, mix(BLUE, MIST, glow, 20));
    }
    // Low, sunlit undersides of cloud banks.
    for (x, y, w) in [
        (0, 45, 34),
        (12, 44, 13),
        (64, 50, 45),
        (81, 49, 18),
        (117, 46, 29),
        (26, 53, 31),
    ] {
        let x = x + (t % SURFACE) / 11 - 7;
        bar(out, x, y, w, Rgba([239, 135, 154, 255]));
        bar(out, x + 3, y + 1, w / 3, Rgba([255, 186, 127, 255]));
    }
    if modeled {
        // The outcrop belongs to the same locked shot as the lighthouse.
        northstar_shore::shore(out, 80);
    }
    lighthouse(out, t);
    water(out, t);
    for side in [-1, 1] {
        for i in 0..24 {
            let x = if side == 1 { i } else { 159 - i };
            let h = (23 - i) * (7 + (i * 13) % 21) / 23;
            for j in 0..h {
                let lean = (j * (i % 7 - 2) + j * ((t / 18 + i) % 5 - 2) / 3) / 11;
                put(out, x + side * lean, 143 - j, SILHOUETTE);
                if i % 5 == 0 && j + 6 > h {
                    put(out, x + side * lean + side, 143 - j, PINE);
                }
            }
        }
    }
}

// A lantern turning above a basalt outcrop. The beam narrows as it faces
// the camera, keeping the center of the frame clear for the rising crown.
fn lighthouse(out: &mut RgbaImage, t: i32) {
    let x = 127;
    let reach = (64.0 * (t as f32 * 0.021 + 0.32).cos()) as i32;
    let pulse = 64 - reach.abs();
    for i in 1..reach.abs() {
        let w = 1 + i / 10;
        for dy in -w..=w {
            let cx = x - reach.signum() * i;
            let cy = 35 + dy + i / 8;
            if let Some(p) = out.get_pixel_mut_checked(cx as u32, cy as u32) {
                *p = mix(*p, GOLD, (66 - i) * 3 / 4, 128);
            }
        }
    }
    for i in 0..20 {
        let w = 5 + i / 2;
        bar(out, x - w, 57 + i, w * 2 + 4, NIGHT);
        bar(
            out,
            x - w,
            57 + i,
            2 + i % 4,
            if i < 12 { BLUE } else { PINE },
        );
    }
    let stone = Rgba([232, 166, 139, 255]);
    for i in 0..19 {
        let w = 3 + i / 10;
        bar(out, x - w, 39 + i, 2 * w + 1, PINE);
        bar(out, x - w, 39 + i, w, stone);
        bar(out, x - 1, 39 + i, 2, Rgba([142, 93, 112, 255]));
        if i % 6 < 2 {
            put(out, x - 1, 39 + i, NIGHT);
        }
    }
    bar(out, x - 5, 38, 11, NIGHT);
    for j in 0..4 {
        bar(out, x - 3, 34 + j, 7, NIGHT);
        bar(out, x - 2, 34 + j, 5, GOLD);
        bar(out, x - 1, 34 + j, 2, MIST);
    }
    for j in 0..4 {
        bar(out, x - 4 + j, 33 - j, 9 - 2 * j, NIGHT);
    }
    for j in 27..31 {
        put(out, x, j, NIGHT);
    }
    starlight::glow(out, x, 35, 7 + pulse / 7, GOLD);
}

fn water(out: &mut RgbaImage, t: i32) {
    for y in 76..144 {
        let d = y - 76;
        let angle = d as f32 * 2.3 + t as f32 * 0.054;
        let drift = (angle.sin() * (1.0 + d as f32 * 0.095)) as i32;
        let depth = mix(Rgba([38, 88, 119, 255]), NIGHT, d.min(56), 56);
        for x in 0..160 {
            if d < 13 && *out.get_pixel(x, y as u32) != lake::BLUE && !(46..115).contains(&x) {
                continue;
            }
            let wave = (((x as i32 + drift) / 14 * 17 + d * 27).rem_euclid(23) - 11) / 3;
            let source_x = (x as i32 + drift + wave).clamp(0, 159) as u32;
            let source_y = (73 - d * 5 / 6 + wave / 2).clamp(0, 73) as u32;
            let sky = *out.get_pixel(source_x, source_y);
            let base = if (wave + d).rem_euclid(5) == 0 {
                WATER
            } else {
                depth
            };
            let mut c = mix(base, sky, 43 - d / 2 + wave * 2, 82);
            let sparkle = (d * 17 + t / 4).rem_euclid(28);
            let offset = x as i32 - drift;
            if (offset - 127).abs() <= 1 + d % 5 && d < 51 && sparkle < 10 {
                c = mix(c, GOLD, 55 - d, 62);
            }
            if (offset - 34).abs() <= 1 + d % 7 && d < 56 && sparkle > 11 && t >= 37 {
                c = mix(c, ICE, 58 - d, 65);
            }
            out.put_pixel(x, y as u32, c);
        }
    }
    for i in 0..100 {
        let y = 89 + i * 47 % 55;
        let x = (i * 113 + t / (3 + i % 6)) % 188 - 17;
        bar(
            out,
            x,
            y,
            i * 19 % 12 + 1,
            if i % 3 == 0 {
                WATER
            } else if y > 114 {
                PINE
            } else {
                lake::LAKE
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use image::{RgbaImage, imageops};

    #[test]
    fn headland_stays_anchored_while_its_reflection_changes() {
        for modeled in [true, false] {
            let mut frame = RgbaImage::new(160, 144);
            super::lake(&mut frame, 20, modeled);
            let land = |f: &RgbaImage| imageops::crop_imm(f, 0, 62, 25, 10).to_image();
            let water = |f: &RgbaImage| imageops::crop_imm(f, 0, 91, 25, 14).to_image();
            let anchor = land(&frame);
            let initial = water(&frame);
            for tick in [45, 79, 104, 139] {
                super::lake(&mut frame, tick, modeled);
                assert_eq!(anchor, land(&frame));
                assert_ne!(initial, water(&frame));
            }
        }
    }
}
