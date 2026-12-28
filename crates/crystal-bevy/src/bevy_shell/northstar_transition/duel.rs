//! Trainer scenes share the same hand-cut display lettering.

use super::art::{self, Canvas};
use super::{faceoff, lift_bridge, moonrise};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Intro {
    Moonrise,
    Faceoff,
    LiftBridge,
    Compass,
    Woodland,
    Prairie,
    City,
    Cave,
    TeamIce,
}

impl Intro {
    #[cfg(test)]
    pub(super) const ALL: [Self; 9] = [
        Self::Moonrise,
        Self::Faceoff,
        Self::LiftBridge,
        Self::Compass,
        Self::Woodland,
        Self::Prairie,
        Self::City,
        Self::Cave,
        Self::TeamIce,
    ];

    /// No landmarks are drawn in unrelated regions. Trainer identity takes
    /// precedence in the caller; these are ordinary location choices only.
    pub(super) fn location(map: &str, cave: bool) -> Self {
        if cave || map.contains("Cave") || map.starts_with("MnIron") {
            return Self::Cave;
        }
        if matches!(map, "MnDuluth" | "MnDuluthOreBridge" | "MnDuluthOreDeck") {
            return Self::LiftBridge;
        }
        if map.contains("Rink") || map == "MnStPaulWestsideArena" {
            return Self::Faceoff;
        }
        if let Some(route) = map
            .strip_prefix("MnR")
            .and_then(|s| s.get(..2))
            .and_then(|s| s.parse::<u8>().ok())
        {
            return match route {
                2 | 16 => Self::Prairie,
                4 => Self::City,
                7 | 11 | 15 | 17 | 18 | 20 => Self::Moonrise,
                _ => Self::Woodland,
            };
        }
        if map.contains("Lake")
            || map == "MnMilleLacs"
            || map.contains("Shore")
            || map.contains("RainyRiver")
        {
            return Self::Moonrise;
        }
        if matches!(map, "MnMoorhead" | "MnMankato" | "MnFieldMargin") {
            return Self::Prairie;
        }
        if [
            "MnRochester",
            "MnMinneapolis",
            "MnStPaul",
            "MnStCloud",
            "MnDuluth",
            "MnWinona",
        ]
        .iter()
        .any(|name| map.starts_with(name))
        {
            return Self::City;
        }
        Self::Woodland
    }

    pub(super) fn draw(self, canvas: &mut Canvas, t: f32, loobit: Option<&image::RgbaImage>) {
        match self {
            Self::Moonrise => moonrise::draw(canvas, t, loobit),
            Self::Faceoff => faceoff::draw(canvas, t),
            Self::LiftBridge => lift_bridge::draw(canvas, t),
            Self::Compass => racing_stripes(canvas, t),
            Self::Woodland | Self::Cave => {
                let center = (canvas.width / 2, canvas.height / 2);
                let style = if self == Self::Cave {
                    art::Style::Geode
                } else {
                    art::Style::Aurora
                };
                super::landscape::draw(canvas, style, center, t);
            }
            Self::Prairie | Self::City => local_horizon(canvas, t, self == Self::City),
            Self::TeamIce => super::gym_vs::relay_opening(canvas, (t * 35.).clamp(0., 35.) as u16),
        }
    }
}

/// Layered southern crop rows or a city skyline. The establishing image
/// contains no VS lettering: that belongs to the later portrait card.
fn local_horizon(c: &mut Canvas, t: f32, city: bool) {
    let (w, h) = (c.width, c.height);
    let horizon = h * 3 / 5;
    for y in 0..horizon {
        let ink = super::landscape::mix(0x24365b, 0xf9c184, (y * 16 / horizon).min(16), 16);
        c.span(0, y, w, ink);
    }
    c.disc(w * 3 / 4, horizon - 29, 21, 0xffdf9c);
    if city {
        for layer in 0..2 {
            let step = 12 + layer * 7;
            let base = horizon + layer * 13;
            let mut x = -15;
            while x < w {
                let seed = (x + 90) * 13 + layer * 91;
                let ht = 18 + seed.rem_euclid(41);
                let ink = if layer == 0 { 0x536477 } else { 0x293952 };
                let top = base - ht;
                for y in top..base {
                    c.span(x, y, step - 2, ink);
                }
                // Rooftops step from low masonry to narrow utility towers.
                let roof = seed.rem_euclid(5);
                if roof < 3 {
                    for y in 1..=3 + roof {
                        c.span(x + 2, top - y, step - 6, ink);
                    }
                }
                if roof == 3 {
                    c.span(x + step / 3, top - 4, step / 3, ink);
                    c.line(x + step / 2, top - 12, x + step / 2, top, ink);
                }
                c.line(x + step - 3, top, x + step - 3, base - 2, 0x213147);
                for y in (base - ht + 5..base - 2).step_by(8) {
                    for col in (x + 3..x + step - 3).step_by(5) {
                        if (col + y + seed).rem_euclid(4) != 0 {
                            c.span(col, y, 2, 0xe4ab64);
                        }
                    }
                }
                x += step;
            }
            for y in base..h {
                c.span(0, y, w, 0x28384c);
            }
        }
        // The foreground is the river, not a second flat building band.
        // Long warm reflections separate the city layers in the dawn.
        for y in horizon + 14..h {
            let d = y - horizon - 14;
            c.span(
                0,
                y,
                w,
                super::landscape::mix(0x394967, 0x17283e, d * 12 / (h - horizon - 14).max(1), 12),
            );
            for i in 0..9 {
                let x = (i * 37 + d * 17 + ((t * 9.) as i32)).rem_euclid(w);
                let len = 2 + (i * 7 + d * 3).rem_euclid(13);
                if (d + i * 4).rem_euclid(3) == 0 {
                    c.span(x, y, len, if i % 4 == 0 { 0x815f59 } else { 0x4c6277 });
                }
            }
        }
    } else {
        for y in horizon..h {
            c.span(0, y, w, 0x75864f);
        }
        for x in 0..w {
            let u = x as f32;
            let ridge = horizon + ((u * 0.041).sin() * 5. + (u * 0.079 + 0.9).sin() * 3.) as i32;
            c.line(x, ridge, x, h, 0x75864f);
            if x % 17 == 5 {
                super::landscape::pine(c, x, ridge + 2, 7 + (x * 3).rem_euclid(5), 0x455e49);
            }
        }
        // A small farm and grain tower at the distant ridge. These are
        // silhouettes, not oversized generic architecture in the foreground.
        let fx = w / 4;
        let fy = horizon + 2;
        for y in fy - 13..fy {
            c.span(fx, y, 18, 0x5c6150);
        }
        for i in 0..6 {
            c.span(fx - 3 + i * 2, fy - 14 - i, 24 - i * 4, 0x394e45);
        }
        c.span(fx + 8, fy - 9, 5, 0xc4ae75);
        for y in fy - 21..fy {
            c.span(fx + 22, y, 7, 0x64705a);
        }
        c.disc(fx + 25, fy - 21, 3, 0x40534a);
        for y in horizon + 7..h {
            let depth = (y - horizon) as f32 / (h - horizon) as f32;
            let band = (depth * 13. + (depth * 3.).sin()).floor() as i32;
            let shade = if band % 2 == 0 { 0xb29b53 } else { 0x718844 };
            for x in 0..w {
                let row = (x - c.width / 2) as f32 / (8. + depth * 70.);
                let furrow = (row + (t * 0.17)).fract().abs();
                let ink = if furrow < 0.20 {
                    0x485c3f
                } else if (x * 31 + y * 19).rem_euclid(23) < 2 {
                    0xe5c879
                } else if (x * 7 + y * 13).rem_euclid(11) == 0 {
                    0x8b844e
                } else {
                    shade
                };
                c.dot(x, y, ink);
            }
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
