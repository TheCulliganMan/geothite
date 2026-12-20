//! Two letters skip onto the lake, each disturbing its own reflection.

use super::art::Canvas;
use super::{duel, landscape};

pub(super) const WATERLINE: i32 = 16;
const INK: u32 = 0x080e29;

pub(super) fn draw(canvas: &mut Canvas, t: f32, loobit: Option<&image::RgbaImage>) {
    let cx = canvas.width / 2;
    let lake = canvas.height / 2 + WATERLINE;
    shoreline(canvas, cx, lake, t);

    let surface = lake - 23;
    let v = t - 0.42;
    let s = t - 0.52;
    duel::split_lettering(
        canvas,
        (cx, drop_y(surface, v)),
        (cx, drop_y(surface, s)),
        t,
    );
    reflection(canvas, lake, t);
    splash(canvas, cx - 19, lake, v);
    splash(canvas, cx + 19, lake, s);
    if let Some(sheet) = loobit {
        paddle(canvas, sheet, cx - 55 + (t * 28.0) as i32, lake + 39, t);
    }
}

// Time zero is water contact. The letters accelerate down from above the
// screen, rebound a few pixels and settle before the highlight passes.
fn drop_y(surface: i32, age: f32) -> i32 {
    let fall = (1.0 + age / 0.24).clamp(0.0, 1.0);
    let bounce = (age / 0.14).clamp(0.0, 1.0);
    let height = (surface + 26) as f32 * (1.0 - fall * fall) + 28.0 * bounce * (1.0 - bounce);
    surface - height.round() as i32
}

fn shoreline(canvas: &mut Canvas, cx: i32, lake: i32, t: f32) {
    let sky = [0x080d2c, 0x292162, 0x3054a1, 0x18aaa9, 0x9fffc4];
    for y in 0..lake {
        let level = (y + 96 - lake).max(0) as usize;
        let band = level / 24;
        let ink = landscape::mix(sky[band], sky[band + 1], (level % 24) as i32 / 3, 8);
        canvas.span(0, y, canvas.width, ink);
    }
    for i in 0..canvas.width * lake / 156 {
        let x = (i * 37 + i * i * 11 + i / 5) % canvas.width;
        let y = (i * 53 + i * i * 7) % (lake - 12);
        let twinkle = (t * 8.0 + i as f32 * 2.3).sin();
        if i % 3 == 1 && twinkle > 0.75 {
            canvas.glint(x, y, 2, 0x8aeaff);
        } else {
            canvas.dot(x, y, if twinkle > 0.0 { 0xfff9c9 } else { 0x9794df });
        }
    }
    let moon = lake - 50 + (44.0 * (1.0 - t * 1.5).max(0.0).powi(2)) as i32;
    for (radius, ink) in [(25, 0x5080c6), (22, 0x8addff), (20, 0xeaffed)] {
        canvas.disc(cx, moon, radius, ink);
    }
    for (dx, dy, r) in [(-10, -6, 4), (-5, -11, 2), (8, 3, 6), (12, -4, 2)] {
        canvas.disc(cx + dx, moon + dy, r, 0xbcf1e7);
    }
    for layer in [0, 1] {
        let ink = if layer == 0 { 0x235379 } else { INK };
        for x in 0..canvas.width {
            let edge = (x - cx).abs().min(110);
            let hill = ((x as f32 * 0.13 + layer as f32).sin() * 3.0) as i32;
            let ridge = 3 + edge / (5 - layer) + hill - layer * 7;
            let base = lake - ridge.max(1);
            canvas.line(x, base, x, lake, ink);
            if x % (4 + layer * 3) == 0 {
                let h = 4 + (x * 31 % 13 + layer * 9) * edge / 55;
                landscape::pine(canvas, x, base + 2, h, ink);
            }
        }
    }
}

fn reflection(canvas: &mut Canvas, lake: i32, t: f32) {
    for y in lake..canvas.height {
        let depth = y - lake;
        let wave = (depth as f32 * 2.2 + t * 9.0).sin();
        let drift = (wave * (1 + depth.min(30) / 5) as f32) as i32;
        let shade = (4 + depth / 9 + depth % 3).min(14);
        for x in 0..canvas.width {
            let ink = canvas.sample(x + drift, lake - 1 - depth * 3 / 2);
            canvas.dot(x, y, landscape::mix(ink, 0x101b4b, shade, 14));
        }
        for i in 0..canvas.width / 28 {
            let x = (i * 89 + depth * 47 + drift).rem_euclid(canvas.width);
            let ink = if depth % 5 == 1 { 0x56dae2 } else { 0x255597 };
            canvas.span(x, y, 2 + (i * 3 + depth) % 9, ink);
        }
    }
}

fn splash(canvas: &mut Canvas, x: i32, y: i32, age: f32) {
    if !(0.0..0.42).contains(&age) {
        return;
    }
    let r = 6 + (age * 96.0) as i32;
    let ripple = landscape::mix(0x7cfae9, 0x255597, r - 6, 40);
    for side in [-1, 1] {
        for dx in -r..=r {
            let dy = (r * r - dx * dx).isqrt() / 5;
            canvas.dot(x + dx, y + r / 5 + side * dy, ripple);
        }
        for i in 0..8 {
            let flight = age * (3.2 + i as f32 * 0.4);
            if flight < 1.0 {
                let dx = 9 + (flight * (15 + i * 11 % 15) as f32) as i32;
                let dy = (flight * (1.0 - flight) * (30 + i * 7 % 31) as f32) as i32;
                canvas.glint(x + side * dx, y - dy, i % 2, 0x8efdf6);
            }
        }
    }
}

fn paddle(canvas: &mut Canvas, sheet: &image::RgbaImage, x: i32, y: i32, t: f32) {
    // Match the field swimmers' eastward side frames and submerged feet.
    let pose = crystal_assets::minnesota_small_sprite::FieldPose::cycle((t * 8.0) as i32);
    let frame = pose.frame(2) as u32;
    let water = y + (t * 11.0).sin().round() as i32;
    canvas.span(x - 23, water + 1, 35, 0x77dcda);
    canvas.span(x - 29, water + 3, 18, 0x498cb6);
    for row in 0..14 {
        for col in 0..16 {
            let [r, g, b, alpha] = sheet.get_pixel(15 - col, frame * 16 + row).0;
            if alpha == 0 {
                continue;
            }
            let ink = u32::from_be_bytes([0, r, g, b]);
            let left = x - 16 + 2 * col as i32;
            let top = water - 27 + 2 * row as i32;
            canvas.span(left, top, 2, ink);
            canvas.span(left, top + 1, 2, ink);
        }
    }
}
