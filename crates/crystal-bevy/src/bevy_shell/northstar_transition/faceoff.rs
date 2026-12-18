//! A sliding puck brakes on the faceoff dot, kicking up two fans of shaved ice.

use super::art::Canvas;
use super::{duel, landscape};

pub(super) fn draw(canvas: &mut Canvas, t: f32) {
    let (cx, cy) = (canvas.width / 2, canvas.height / 2);
    rink(canvas, cx, cy);
    // Constant deceleration. A shallow diagonal leaves the top edge of the
    // center line visible behind the puck as it comes to rest.
    let remaining = ((0.60 - t) / 0.42).clamp(0.0, 1.0).powi(2);
    let x = cx - ((cx + 52) as f32 * remaining).round() as i32;
    let y = cy + (24.0 * remaining).round() as i32;
    for i in 0..12 {
        let dy = i * 7 - 38;
        let length = ((54 + i * 31 % 45) as f32 * remaining.sqrt()) as i32;
        canvas.line(x - 30, y + dy, x - 30 - length, y + dy + length / 7, 0xfaffff);
    }
    spray(canvas, x, y, t);
    puck(canvas, x, y - 3, t);
}

fn rink(canvas: &mut Canvas, cx: i32, cy: i32) {
    const RED: u32 = 0xee425f;
    const BLUE: u32 = 0x2165b9;
    for y in 0..canvas.height {
        let d = (y - cy).abs();
        let shade = match d {
            0..=4 => RED,
            99..=105 => BLUE,
            _ => landscape::mix(0xe2ffff, 0x62bde5, (d / 6).min(15), 15),
        };
        canvas.span(0, y, canvas.width, shade);
    }
    for x in (cx % 10..canvas.width).step_by(10) {
        canvas.span(x - 2, cy, 5, 0xffd7da);
    }
    for dy in -63i32..=63 {
        let outer = (63 * 63 - dy * dy).isqrt();
        let inner = (60 * 60 - dy * dy).max(0).isqrt();
        for x in [cx - outer, cx + inner] {
            canvas.span(x, cy + dy, outer - inner + 1, BLUE);
        }
    }
    canvas.disc(cx, cy, 9, BLUE);
    for side in [-1, 1] {
        for end in [-1, 1] {
            let (x, y) = (cx + side * 62, cy + end * 47);
            for i in 0..3 {
                canvas.line(x, y + end * i, x + side * 17, y + end * i, RED);
                canvas.line(x + side * i, y, x + side * i, y + end * 11, RED);
            }
        }
    }
    // Skate cuts cross both the bare ice and the painted lines.
    for i in 0..canvas.width * canvas.height / 220 {
        let x = (i * 89 + i * i * 7) % canvas.width;
        let y = (i * 41 + i * i * 3 + i / 4) % canvas.height;
        let ink = if i % 3 == 0 { 0x86d4f3 } else { 0xd4f9ff };
        canvas.line(x, y, x + i * 17 % 39 - 19, y - 2 - i % 8, ink);
    }
}

fn spray(canvas: &mut Canvas, x: i32, y: i32, t: f32) {
    for i in 0..58 {
        let age = (t - 0.29 - (i * 17 % 29) as f32 * 0.01) / 0.43;
        if !(0.0..1.0).contains(&age) {
            continue;
        }
        let side = if i % 2 == 0 { 1 } else { -1 };
        let reach = 1.0 - (1.0 - age).powi(2);
        let dx = 29 + (reach * (i * 37 % 79) as f32) as i32;
        let dy = 32 + (reach * (9 + i * 23 % 52) as f32) as i32;
        let size = ((1.0 - age) * (2 + i % 4) as f32) as i32;
        canvas.disc(x - dx, y + side * dy + 1, size / 2, 0x4198d6);
        canvas.glint(x - dx, y + side * dy, size, 0xffffff);
    }
}

fn puck(canvas: &mut Canvas, x: i32, y: i32, t: f32) {
    // The lower lip is knurled rubber. A cool bevel catches the rink lights.
    canvas.disc(x + 2, y + 8, 49, 0x5799cd);
    canvas.disc(x, y + 6, 49, 0x0a0c24);
    for dx in (-47i32..=47).step_by(3) {
        let base = y + (49 * 49 - dx * dx).isqrt();
        canvas.line(x + dx, base, x + dx - 1, base + 4, 0x333458);
    }
    canvas.disc(x, y, 49, 0x0a0c24);
    canvas.disc(x, y - 1, 47, 0x788fc4);
    canvas.disc(x, y, 46, 0x212346);
    canvas.disc(x, y, 43, 0x526395);
    canvas.disc(x, y, 42, 0x111432);
    let shine = ((t - 0.65) * 360.0) as i32;
    if shine.abs() < 47 {
        let top = y - 1 - (47 * 47 - shine * shine).isqrt();
        canvas.glint(x + shine, top, (47 - shine.abs()).min(4), 0xd7ffff);
    }
    for dy in [-32, 32] {
        canvas.glint(x, y + dy, 4, 0xffbf43);
        for dx in [-10, 10] {
            canvas.span(x + dx - 2, y + dy, 5, 0x96dcff);
        }
    }
    duel::lettering(canvas, x, y, t);
}
