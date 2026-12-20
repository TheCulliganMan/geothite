//! The Duluth lift span carries the sign up as a lake freighter enters the harbor.

use super::art::Canvas;
use super::{duel, landscape};

const STEEL: u32 = 0x201837;
const EDGE: u32 = 0xbe5972;
const LAMP: u32 = 0xffdc87;
pub(super) const TOWER_OFFSET: i32 = 55;

pub(super) fn draw(canvas: &mut Canvas, t: f32) {
    let road = crossing(canvas, t);
    duel::lettering(canvas, canvas.width / 2, road - 22, t);
}

pub(super) fn crossing(canvas: &mut Canvas, t: f32) -> i32 {
    let (cx, cy) = (canvas.width / 2, canvas.height / 2);
    let water = cy + 45;
    harbor(canvas, cx, water, t);
    freighter(canvas, cx - 128 + (174.0 * t) as i32, water + 2);

    let progress = ((t - 0.19) / 0.46).clamp(0.0, 1.0);
    let rise = (34.0 * progress * progress * (3.0 - 2.0 * progress)).round() as i32;
    let road = water - 8 - rise;
    for side in [-1, 1] {
        tower(canvas, cx + side * TOWER_OFFSET, water, rise);
        let approach = cx + side * (TOWER_OFFSET + 7);
        for y in water - 8..water - 4 {
            canvas.line(approach, y, approach + side * canvas.width, y, STEEL);
        }
    }
    truss(canvas, cx, cy - 48);
    truss(canvas, cx, road);
    road
}

fn harbor(canvas: &mut Canvas, cx: i32, water: i32, t: f32) {
    let sun = cx + 23;
    let sky = [0x161639, 0x503774, 0xb94678, 0xff775e, 0xffcb75];
    for y in 0..water {
        let level = (y + 128 - water).clamp(0, 127) as usize;
        let band = level / 32;
        let ink = landscape::mix(sky[band], sky[band + 1], (level as i32 % 32) / 4, 8);
        canvas.span(0, y, canvas.width, ink);
    }
    for i in 0..canvas.width * water / 230 {
        let x = (i * 73 + i * i * 7) % canvas.width;
        let y = (i * 47 + i * i * 3) % (water - 50).max(1);
        canvas.dot(x, y, 0xffbcad);
    }
    canvas.disc(sun, water - 25, 15, 0xffb55e);
    canvas.disc(sun, water - 25, 13, 0xfff1a0);
    for i in 0..canvas.width / 6 {
        let x = (i * 53 + (t * 13.0) as i32) % canvas.width;
        let y = water - 14 - i * 23 % 57;
        canvas.span(x, y, 4 + i * 11 % 29, 0xff936d);
    }
    for x in (0..canvas.width).step_by(5) {
        let height = 3 + (x * 13 % 7) + (x - cx).abs().min(100) / 9;
        for d in 1..=height {
            canvas.span(x, water - d, 5, 0x673260);
        }
        canvas.span(x, water - (height / 2), 2, LAMP);
    }
    for y in water..canvas.height {
        let d = y - water;
        let base = landscape::mix(0xb04b73, 0x131937, d.min(41), 41);
        canvas.span(0, y, canvas.width, base);
        let ripple = ((d as f32 * 2.3 + t * 9.0).sin() * 5.0) as i32;
        for i in 0..canvas.width / 19 {
            let x = (i * 41 + d * 73 + ripple).rem_euclid(canvas.width);
            canvas.span(x, y, 3 + i * d % 13, 0x643164);
        }
        if d % 3 != 2 && d < 72 {
            let r = 14 - d / 6;
            canvas.span(sun - r + ripple, y, 2 * r, 0xff7951);
            canvas.span(sun - r / 2 + ripple, y, r, LAMP);
        }
    }
}

fn freighter(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.span(x - 42, y + 1, 68, 0xff9881);
    canvas.span(x - 31, y, 61, 0xffefd2);
    for d in 0..7 {
        let ink = if d < 2 { 0xec553f } else { STEEL };
        canvas.span(x - 25 - d / 3, y - d, 48 + d, ink);
    }
    for d in 7..=13 {
        canvas.span(x - 24, y - d, 11, 0xffce80);
        canvas.span(x + 14, y - d, 11, 0xffce80);
    }
    for dx in [-23, -20, -17, 15, 18, 21] {
        canvas.span(x + dx, y - 11, 2, STEEL);
    }
    canvas.span(x + 12, y - 14, 15, STEEL);
    canvas.line(x + 17, y - 14, x + 17, y - 20, STEEL);
    for d in 14..=18 {
        canvas.span(x - 21, y - d, 5, if d == 16 { 0xe34339 } else { STEEL });
    }
    for dx in [-10, -3, 4] {
        canvas.span(x + dx, y - 7, 6, 0x9f334b);
    }
    canvas.glint(x + 17, y - 20, 1, LAMP);
}

fn tower(canvas: &mut Canvas, x: i32, water: i32, rise: i32) {
    let top = water - 100;
    for dx in [-7, -6, 0, 6, 7] {
        canvas.line(x + dx, top, x + dx, water, STEEL);
    }
    for y in (top..water).step_by(10) {
        canvas.line(x - 6, y, x + 6, y + 10, STEEL);
        canvas.line(x + 6, y, x - 6, y + 10, STEEL);
        canvas.span(x - 7, y, 15, STEEL);
    }
    // Each counterweight descends as far as the roadway rises.
    for d in 0..10 {
        canvas.span(x - 4, top + 8 + rise + d, 9, if d == 0 { EDGE } else { STEEL });
        canvas.span(x - 9, water - 6 + d, 19, STEEL);
    }
    canvas.disc(x, top, 6, STEEL);
    canvas.disc(x, top, 4, EDGE);
    canvas.disc(x, top, 3, STEEL);
    canvas.glint(x, top - 7, 2, 0xff6849);
}

fn truss(canvas: &mut Canvas, cx: i32, y: i32) {
    canvas.span(cx - 48, y + 1, 97, STEEL);
    for x in (cx - 48..cx + 48).step_by(12) {
        canvas.line(x, y - 6, x + 6, y, STEEL);
        canvas.line(x + 6, y, x + 12, y - 6, STEEL);
        canvas.dot(x + 6, y + 1, LAMP);
    }
    canvas.span(cx - 48, y - 7, 97, EDGE);
    canvas.span(cx - 48, y - 6, 97, STEEL);
    canvas.span(cx - 48, y, 97, STEEL);
    canvas.span(cx - 48, y + 2, 97, STEEL);
}
