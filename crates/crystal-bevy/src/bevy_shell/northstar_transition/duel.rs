//! Trainer scenes share the same hand-cut display lettering.

use super::art::{self, Canvas};
use super::{faceoff, lift_bridge, moonrise};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Intro {
    Moonrise,
    Faceoff,
    LiftBridge,
    Compass,
    TeamIce,
}

impl Intro {
    pub(super) const ROTATION: [Self; 4] =
        [Self::Moonrise, Self::Faceoff, Self::LiftBridge, Self::Compass];

    pub(super) fn draw(self, canvas: &mut Canvas, t: f32, loobit: Option<&image::RgbaImage>) {
        match self {
            Self::Moonrise => moonrise::draw(canvas, t, loobit),
            Self::Faceoff => faceoff::draw(canvas, t),
            Self::LiftBridge => lift_bridge::draw(canvas, t),
            Self::Compass => racing_stripes(canvas, t),
            Self::TeamIce => super::gym_vs::relay_opening(canvas, (t * 35.).clamp(0., 35.) as u16),
        }
    }
}

const INK: u32 = 0x101331;
const BLUE: [u32; 6] = [0x112052, 0x123470, 0x14549a, 0x087ab4, 0x12b9c9, 0x85fff2];
const RED: [u32; 6] = [0x4b1038, 0x751439, 0xaa1739, 0xdb2734, 0xff5538, 0xffbb63];

/// Draws the two sides converging, then lets the impact settle before the reveal.
fn racing_stripes(canvas: &mut Canvas, t: f32) {
    let (cx, cy) = (canvas.width / 2, canvas.height / 2);
    let travel = (t * 338.0) as i32;
    for y in -cy..canvas.height - cy {
        // The fracture is stationary. Thin streaks travel towards it at two speeds.
        let tooth = (y + 12).rem_euclid(31);
        let split = -y * 2 / 3 + (tooth / 2).min((31 - tooth) * 2) - 6;
        for x in -cx..canvas.width - cx {
            let d = (x - split).abs();
            let side = if x < split { BLUE } else { RED };
            let lane = y + x / 5;
            let stripe = lane.div_euclid(5);
            let shift = if stripe & 1 == 0 { travel } else { travel / 2 };
            let head = (d + stripe * 53 + shift).rem_euclid(127);
            let mut shade = match d {
                0..=4 => 5,
                5..=20 => 4,
                21..=44 => 3,
                45..=75 => 2,
                76..=108 => 1,
                _ => 0,
            };
            if head < 35 && lane.rem_euclid(5) == 0 {
                shade = (shade + 2).min(5);
            } else if shade < 4 && stripe.rem_euclid(4) == 1 && head < 76 {
                shade += 1;
            }
            let ink = if d < 2 { 0xfffbd9 } else { side[shade] };
            canvas.dot(cx + x, cy + y, ink);
        }
    }

    let impact = ((t - 0.2) * 5.0).clamp(0.0, 1.0);
    let settle = ((t - 0.4) * 8.0).clamp(0.0, 1.0);
    let radius = (impact * (68.0 - settle * 9.0)) as i32;
    if radius >= 6 {
        compass(canvas, cx, cy, radius);
    }
    if t > 0.4 {
        for i in 0..32 {
            let angle = i as f32 * 2.4;
            let speed = 100.0 + (i * 37 % 116) as f32;
            let distance = 32.0 + (t - 0.4) * speed;
            let (dy, dx) = angle.sin_cos();
            let x = cx + (distance * dx) as i32;
            let y = cy + (distance * dy) as i32;
            let tail = (speed / 23.0) * (1.0 - t);
            canvas.line(
                x,
                y,
                x - (dx * tail) as i32,
                y - (dy * tail) as i32,
                0xffdf75,
            );
            canvas.disc(x, y, i % 2, 0xfffee1);
        }
    }
    let gap = ((1.0 - impact).powi(2) * (cx + 48) as f32) as i32;
    split_lettering(canvas, (cx - gap, cy), (cx + gap, cy), t);
}

fn compass(canvas: &mut Canvas, cx: i32, cy: i32, radius: i32) {
    let rim = radius * 2 / 3;
    canvas.disc(cx, cy, rim, INK);
    canvas.disc(cx, cy, rim - 2, 0xffcf64);
    canvas.disc(cx, cy, rim - 4, INK);
    for y in -radius..=radius {
        for x in -radius..=radius {
            let depth = radius * 2 - art::rose(x, y);
            let lit = (x < 0) ^ (y < 0) ^ (x.abs() > y.abs());
            let ink = match depth {
                ..0 => continue,
                0..=10 => INK,
                11..=17 => 0xfff0a4,
                _ if lit => 0xffc347,
                _ => 0xd96822,
            };
            canvas.dot(cx + x, cy + y, ink);
        }
    }
}

pub(super) fn lettering(canvas: &mut Canvas, cx: i32, cy: i32, t: f32) {
    split_lettering(canvas, (cx, cy), (cx, cy), t);
}

// Both halves use the center of the finished sign as their registration point.
pub(super) fn split_lettering(canvas: &mut Canvas, v: (i32, i32), s: (i32, i32), t: f32) {
    let glint = ((t - 0.65) * 360.0) as i32;
    for (pad, drop, ink) in [(3, 4, INK), (3, 0, INK), (1, 3, 0xf98236), (0, 0, 0)] {
        for row in 0..35 {
            let mut stroke = |left: i32, right: i32| {
                let (cx, cy) = if left < 0 { v } else { s };
                let x = left + (17 - row) / 5;
                let y = cy - 18 + row + drop;
                let width = right - left;
                for dy in -pad..=pad {
                    let shade = match row {
                        _ if pad > 0 => ink,
                        0..=14 => 0xffffff,
                        15..=17 => 0xfff5c5,
                        18..=31 => 0xffd747,
                        _ => 0xffaf37,
                    };
                    canvas.span(cx + x - pad, y + dy, width + 2 * pad, shade);
                }
                if pad == 0 {
                    let shine = glint - row / 2;
                    let start = shine.max(x);
                    let end = (shine + 6).min(x + width);
                    if end > start {
                        canvas.span(cx + start, y, end - start, 0xffffff);
                    }
                }
            };
            let inset = row / 3;
            stroke(-36 + inset, -25 + inset);
            stroke(-13 - inset, -2 - inset);
            match row {
                0..=7 => stroke(2 + (6 - row).max(0), 35 - (4 - row).max(0)),
                8..=12 => stroke(2, 13),
                13..=21 => stroke(2 + (row - 15).max(0), 35 - (19 - row).max(0)),
                22..=26 => stroke(24, 35),
                _ => stroke(2 + (row - 30).max(0), 35 - (row - 28).max(0)),
            }
        }
    }
}
