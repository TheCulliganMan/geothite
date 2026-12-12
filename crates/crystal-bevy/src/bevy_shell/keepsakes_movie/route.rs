//! Continuous footwork across match cuts from the lakeshore to the city.
use super::super::keepsakes_runners::{Runner, Runners, Step};
use super::{BRIDGE, FAIR, FROST, RUN, chase, fair, ice, mix, smooth, stone_arch};
use image::{Rgba, RgbaImage};

// A bank of windblown snow crosses the camera. In the city, a striped fair
// awning briefly crosses the lens before the cut to the ice cream stand.
fn wipe(out: &mut RgbaImage, next: &RgbaImage, age: i32, awning: bool) {
    let front = 183 - (age * 221 / 24);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let d = x as i32 - front + (y as i32 - 72) / 4;
        if d < 0 {
            continue;
        }
        let edge = if awning { 12 } else { 7 };
        let tint = if awning && (x as i32 + y as i32 / 2 + age * 8).rem_euclid(20) < 10 {
            Rgba([222, 60, 66, 255])
        } else {
            Rgba([255, 249, 227, 255])
        };
        if d >= edge {
            *p = *next.get_pixel(x, y);
        } else {
            *p = mix(*p, tint, (d + 1).min(4), 4);
        }
    }
}

fn team(out: &mut RgbaImage, models: Option<&Runners>, t: i32) {
    let elapsed = t - FROST;
    let go = (t - 1003).max(0);
    let departure = if go < 58 {
        go * go / 75
    } else {
        45 + (go - 58) * 3 / 2
    };
    for (runner, home, phase) in [
        (Runner::Kindlit, 124, 0),
        (Runner::Birchit, 80, 2),
        (Runner::Pouchid, 36, 4),
    ] {
        let offsets = match runner {
            Runner::Kindlit => [0, 10, 6, 10, 4, -2, 8, 2, 9],
            Runner::Birchit => [0, 8, 5, 0, -1, -2, 6, 1, 2],
            Runner::Pouchid => [0, 1, -9, -6, -8, -8, -1, -3, -4],
        };
        let section = (elapsed.max(0) / 66).min(7) as usize;
        let u = smooth(elapsed - section as i32 * 66, 66);
        let x = home
            + departure
            + ((256 - u) * offsets[section] + u * offsets[section + 1] + 128).div_euclid(256);
        let distance = elapsed + 28 + x;
        let lift = Step::cross_ridge(runner, distance, out, x, models);
        if elapsed > 5 && t < BRIDGE && lift < 3 {
            for i in 0..7 {
                let a = (elapsed + i * 5 + phase * 9) % 19;
                let dy = a * (19 - a) * (2 + i % 4) / 42;
                let px = x - 9 - a * (4 + i % 3) / 4;
                let c = if i % 3 == 0 {
                    Rgba([151, 211, 249, 255])
                } else {
                    Rgba([246, 255, 255, 255])
                };
                super::super::keepsakes_lake::put(out, px, 120 - dy, c);
            }
        }
    }
}

pub(super) fn draw(out: &mut RgbaImage, t: i32, models: Option<&Runners>) {
    let modeled = models.is_some();
    if t < FROST {
        chase::draw(out, (t - RUN) as u32, models);
        if t >= FROST - 24 {
            let mut next = RgbaImage::new(160, 144);
            ice::draw(&mut next, t - FROST + 24, modeled);
            let mut layer = RgbaImage::new(160, 144);
            team(&mut layer, models, t);
            ice::runners(&mut next, &layer, t - FROST + 24);
            wipe(out, &next, t - FROST + 24, false);
        }
    } else if t < BRIDGE {
        let elapsed = t - FROST + 24;
        ice::draw(out, elapsed, modeled);
        let mut layer = RgbaImage::new(160, 144);
        team(&mut layer, models, t);
        ice::runners(out, &layer, elapsed);
        if t >= BRIDGE - 24 {
            let mut next = RgbaImage::new(160, 144);
            stone_arch::draw(&mut next, t - BRIDGE + 24, modeled);
            lamps(&mut next, t - BRIDGE + 24);
            team(&mut next, models, t);
            wipe(out, &next, t - BRIDGE + 24, false);
        }
    } else if t < FAIR {
        stone_arch::draw(out, t - BRIDGE + 24, modeled);
        lamps(out, t - BRIDGE + 24);
        team(out, models, t);
        if t >= FAIR - 24 {
            let mut next = RgbaImage::new(160, 144);
            fair::draw(&mut next, 0, modeled);
            wipe(out, &next, t - FAIR + 24, true);
        }
    } else {
        fair::draw(out, t - FAIR, modeled);
    }
}
// Cast iron lamps frame the runners as they pass along the stone deck.
fn lamps(out: &mut RgbaImage, t: i32) {
    use super::super::keepsakes_lake::{bar, put};
    let steel = Rgba([32, 53, 79, 255]);
    let edge = Rgba([92, 130, 146, 255]);
    let light = Rgba([255, 244, 193, 255]);
    let glass = Rgba([255, 200, 119, 255]);
    for x in [95 - t, 264 - t, 433 - t] {
        if !(-12..=171).contains(&x) {
            continue;
        }
        for j in 0..44 {
            let w = if j < 4 {
                4
            } else if j < 11 || j == 39 {
                2
            } else {
                1
            };
            bar(out, x - w, 112 - j, w * 2 + 1, steel);
            put(out, x - w, 112 - j, edge);
        }
        for j in 0..12_i32 {
            let w = match j {
                0 | 1 | 11 => 3,
                2..=4 => 4,
                5..=9 => 5,
                _ => 6,
            };
            bar(out, x - w, 69 - j, w * 2 + 1, steel);
            if (2..=9).contains(&j) {
                bar(out, x - w + 1, 69 - j, 2 * w - 1, light);
                put(out, x + w - 1, 69 - j, glass);
                put(out, x - 1, 69 - j, edge);
            }
        }
        for j in 0..4 {
            bar(out, x - 3 + j, 57 - j, 7 - 2 * j, steel);
        }
        bar(out, x - 1, 53, 3, steel);
    }
}
