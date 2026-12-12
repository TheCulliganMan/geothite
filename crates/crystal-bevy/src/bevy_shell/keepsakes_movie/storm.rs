//! The light dies over the water before the crown breaks through.
use super::super::keepsakes_lake::{bar, put};
use super::{mix, smooth};
use image::{Rgba, RgbaImage};

pub(super) fn squall(out: &mut RgbaImage, age: i32) {
    let horizon = Rgba([141, 46, 86, 255]);
    let dark = Rgba([6, 9, 28, 255]);
    let cyan = Rgba([145, 235, 254, 255]);
    let lightning = (31 - (age - 82).abs()).max(0);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let (x, y) = (x as i32, y as i32);
        let glow = (55 - (y - 60).abs()).max(0);
        let storm = mix(dark, horizon, glow, 67);
        let strength = if y < 59 { 137 } else { 100 };
        let c = mix(*p, storm, strength, 188);
        let rim = (62 - (x - 78).abs()).max(0);
        *p = mix(c, cyan, rim * lightning / 32, 112);
    }
    for side in [-1, 1] {
        for i in 0..11 {
            let x = 80 + side * (11 + i * 4);
            let y = 60 - i * 2 - (i * i * 7 + 3) % 6 + age / 21;
            let color = mix(dark, horizon, i * 3, 51);
            bar(out, x - 10, y, 18 + i, color);
            bar(out, x - 4, y - 1, 10, color);
        }
    }
    // A single fork of sheet lightning holds behind the silhouette.
    if (79..108).contains(&age) {
        let light = mix(horizon, cyan, 108 - age, 29);
        for y in 0..63_i32 {
            let x = 110 - y / 2 + ((y / 6) * 7 % 11) - 5;
            let dx = 110 - (y + 1) / 2 + (((y + 1) / 6) * 7 % 11) - 5;
            bar(out, x.min(dx), y, (x - dx).abs() + 1, light);
            if (19..37).contains(&y) {
                put(out, 104 + (y - 19) / 2, y, light);
            }
        }
    }
    for i in 0..66_i32 {
        let x = (17 + i * 83 - age / 2).rem_euclid(166) - 3;
        let y = (19 + i * i * 47 + age * (2 + i % 2)) % 152 - 5;
        let rain = mix(dark, cyan, 21 + i % 15, 86);
        for j in 0..=i % 4 + 1 {
            put(out, x - j / 3, y + j, rain);
        }
    }
    // The darkening cloud leaves the North Star alone in the last beat.
    let night = smooth(age - 204, 62);
    if night > 0 {
        for p in out.pixels_mut() {
            *p = mix(*p, dark, night, 440);
        }
    }
}
