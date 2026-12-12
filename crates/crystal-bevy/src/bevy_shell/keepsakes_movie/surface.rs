//! Kettlurk breaks the water and turns to meet the title camera.
use image::{Rgba, RgbaImage};

use super::super::keepsakes_lake::{BLUE, ICE, MIST, bar, put, ring};
use super::super::northstar_title_creature::Creature;
use super::{mix, smooth, starlight};

pub(super) fn draw(out: &mut RgbaImage, creature: &Creature, age: i32) {
    let mut layer = RgbaImage::new(160, 144);
    let pose = (age - 15).max(0) as u32;
    if pose < 180 {
        creature.draw_entrance(&mut layer, pose);
    } else {
        creature.settle(&mut layer, pose - 180);
    }
    // The body crests with the thunder, hangs momentarily, and settles
    // into the same waterline as the title creature.
    let height = 76 - 85 * smooth(age - 18, 63) / 256 + 9 * smooth(age - 84, 53) / 256;
    let moon = smooth(age - 71, 63).min(smooth(281 - age, 36));
    let flash = smooth(age - 68, 12).min(smooth(112 - age, 32));
    let dark = Rgba([5, 8, 25, 255]);
    for (x, y, pixel) in layer.enumerate_pixels() {
        let y = y as i32 + height;
        let x = x as i32;
        if pixel[3] == 0 || y > 114 {
            continue;
        }
        // Lightning catches the antlers first. Runoff then rolls in a
        // sloping band over the neck and down both outstretched arms.
        let d = y + (x - 80).abs() / 2 - 2 * (age - 49);
        let shimmer = (18 - d.abs()).max(0);
        let color = if pixel[1] > 105 {
            let wet = mix(BLUE, *pixel, moon, 256);
            let rim = (95 - y).clamp(0, 60) * flash / 256;
            mix(wet, MIST, rim + shimmer * 3, 124)
        } else {
            mix(dark, *pixel, moon, 348)
        };
        put(out, x, y, color);
    }
    for y in 115..144 {
        let depth = y - 115;
        let phase = age as f32 * 0.12 + depth as f32 * 2.6;
        let drift = (phase.sin() * (depth as f32 * 0.22 + 1.0)) as i32;
        for x in 16..144 {
            let sx = x + drift;
            let sy = 114 - depth - (depth * 7 % 4);
            if let Some(p) = layer.get_pixel_checked(sx as u32, (sy - height) as u32)
                && p[3] != 0
            {
                let c = *out.get_pixel(sx as u32, sy as u32);
                let dst = out.get_pixel_mut(x as u32, y as u32);
                *dst = mix(*dst, c, 52 - depth + (depth * 17 % 19), 96);
            }
        }
    }
    // The first two pressure waves are already spreading when the curtain
    // of water falls away. Let their high edges sink as the spray rises.
    for start in [-13, 1, 18, 28, 44, 68, 92, 118, 163, 201] {
        let t = age - start;
        if (0..112).contains(&t) {
            let fade = if start < 18 { 59 } else { 34 };
            ring(
                out,
                80,
                115,
                5 + t * 4 / 5,
                mix(ICE, BLUE, smooth(t - fade + 18, 18), 256),
            );
        }
    }
    for side in [-1, 1] {
        spray(out, side, age - 38);
        spray(out, side, age - 66);
        // Runoff falls from the wrists and leaves a row of small impact rings.
        for i in 0..6 {
            let a = age - 94 - i * 8;
            if (0..34).contains(&a) {
                let x = 80 + side * (36 + i * 3);
                if a < 15 {
                    let y = 103 + a * a / 17;
                    put(out, x, y, ICE);
                    put(out, x, y - 1, MIST);
                } else {
                    ring(out, x, 116, (a - 15) / 2, BLUE);
                }
            }
        }
    }
    // Carry the last star to the flag as the lake recedes.
    let travel = smooth(age - 209, 67);
    let y = 26 + 46 * travel / 256;
    let flare = (18 - (age - 223).abs()).max(0);
    starlight::star(out, 34, y, 3 + (age - 185).clamp(0, 38) / 6 + flare / 3);
}

fn spray(out: &mut RgbaImage, side: i32, t: i32) {
    if !(0..96).contains(&t) {
        return;
    }
    for i in 0..30 {
        let p = t - (i * 17 % 21);
        let length = 42 + i * 19 % 33;
        if !(0..length).contains(&p) {
            continue;
        }
        let x = 80 + side * (11 + i * 29 % 25 + p * (10 + i % 13) / 22);
        let amplitude = 13 + i * 13 % 43;
        let lift = amplitude * 4 * p * (length - p) / (length * length);
        let y = 115 - lift;
        let color = if i % 3 == 0 { ICE } else { MIST };
        if p < length / 3 {
            // The root of each jet stretches into a tapered ribbon before
            // breaking apart into individual drops along the parabola.
            for j in 1..=(length / 3 - p).min(lift) {
                bar(
                    out,
                    x - side * j / 2,
                    y + j,
                    2,
                    if j < 5 { ICE } else { BLUE },
                );
            }
        }
        put(out, x, y, color);
        if i % 3 != 0 {
            bar(out, x - 1, y + 1, 2, ICE);
            put(out, x, y + 2, Rgba([51, 153, 185, 255]));
        }
    }
}
