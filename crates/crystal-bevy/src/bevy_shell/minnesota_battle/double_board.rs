//! Four native portraits and their gauges share the 160 × 96 battle field.
//! The other 48 rows remain available to the usual narration and menus.

use super::super::double_motion::{Particle, Pose};
use super::{CORAL, EDGE, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel, SKY, SLATE};
use super::{battle_hud_hp_pixels, button, plate, visible_hp_zone};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    Idle,
    Actor,
    Target,
}

pub(super) struct Readout<'a> {
    pub(super) name: &'a str,
    pub(super) level: u8,
    pub(super) hp: u16,
    pub(super) max_hp: u16,
    pub(super) status: Option<&'a str>,
    pub(super) focus: Focus,
}

// Three-pixel digits leave room for ten-letter names at the native scale.
fn level_label(card: &mut Panel, level: u8, ink: Ink) -> usize {
    let digits = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 2, 2, 2],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
    ];
    let mut x = 75;
    for digit in level.to_string().bytes().rev() {
        x -= 4;
        for (row, bits) in digits[usize::from(digit - b'0')].into_iter().enumerate() {
            for dx in 0..3 {
                if bits & (4 >> dx) != 0 {
                    card.rect(x + dx, 4 + row, 1, 1, ink);
                }
            }
        }
    }
    card.rect(x - 4, 4, 1, 5, ink);
    card.rect(x - 4, 8, 3, 1, ink);
    x - 4
}

/// The immersive HUD samples each gauge from this same live texture.
pub(in crate::bevy_shell) fn gauge_origin(position: usize) -> (usize, usize) {
    let ally = position >= 2;
    let x = if ally { 81 } else { 1 };
    let y = if ally { 50 } else { 1 } + position % 2 * 23;
    (x, y)
}

pub(super) fn gauge(field: &mut Panel, position: usize, mon: &Readout<'_>) {
    let ally = position >= 2;
    let accent = if mon.focus == Focus::Target {
        GOLD
    } else if ally {
        MINT
    } else {
        CORAL
    };
    let mut card = plate(78, 22, accent);
    let ink = if mon.focus != Focus::Idle {
        card.rect(3, 2, 72, 9, accent);
        NIGHT
    } else {
        PAPER
    };
    let end = level_label(
        &mut card,
        mon.level,
        if ink == NIGHT { ink } else { accent },
    );
    let name: String = mon
        .name
        .to_uppercase()
        .chars()
        .take((end - 3) / 6)
        .collect();
    card.label(3, 3, &name, ink);

    let mut right = 74;
    if ally {
        let value = format!("{}/{}", mon.hp.min(999), mon.max_hp.min(999));
        right -= value.len() * 6;
        card.label(right + 1, 12, &value, PAPER);
    }
    if let Some(status) = mon.status {
        right -= 20;
        card.label(right, 12, status, CORAL);
    }
    let width = right - 6;
    let fill = battle_hud_hp_pixels(mon.hp, mon.max_hp);
    let (color, shade) = match visible_hp_zone(fill) {
        0 => (CORAL, [214, 67, 65]),
        1 => (GOLD, [223, 134, 55]),
        _ => (MINT, [44, 176, 156]),
    };
    let lit = (usize::from(fill) * width).div_ceil(48);
    card.rect(4, 12, width + 2, 7, EDGE);
    card.rect(5, 13, width, 5, SLATE);
    card.rect(5, 13, lit, 3, color);
    card.rect(5, 16, lit, 2, shade);
    card.rect(5, 13, lit, 1, color.map(|part| part.saturating_add(48)));
    for i in 1..4 {
        card.rect(5 + width * i / 4, 13, 1, 1, EDGE);
        card.rect(5 + width * i / 4, 17, 1, 1, EDGE);
    }
    let (x, y) = gauge_origin(position);
    for (i, pixel) in card.pixels.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            let offset = 4 * ((y + i / card.width) * field.width + x + i % card.width);
            field.pixels[offset..offset + 4].copy_from_slice(pixel);
        }
    }
}

/// Trim only transparent padding. Keep native pixels on small portraits and
/// scale oversized art uniformly around each position's ground contact.
pub(super) fn portrait(
    field: &mut Panel,
    position: usize,
    focus: Focus,
    pixels: &[u8],
    cel: Option<&[u8]>,
    stride: usize,
    pose: Pose,
) {
    if pose.scale <= 0.0 || stride == 0 {
        return;
    }
    let pixels = pixels.as_chunks::<4>().0;
    let (mut left, mut top, mut right, mut bottom) = (stride, pixels.len(), 0, 0);
    for (i, pixel) in pixels.iter().enumerate() {
        if pixel[3] != 0 {
            left = left.min(i % stride);
            top = top.min(i / stride);
            right = right.max(i % stride + 1);
            bottom = bottom.max(i / stride + 1);
        }
    }
    if right <= left || bottom <= top {
        return;
    }
    let (cx, base) = [(99, 49), (139, 46), (20, 96), (60, 96)][position];
    let (w, h) = (right - left, bottom - top);
    let side = w.max(h).max(39);
    let scaled = |extent| (((extent * 39 / side) as f32 * pose.scale).round() as usize).max(1);
    let (width, height) = (scaled(w), scaled(h));
    let x_offset = pose.offset[0].round() as i32;
    let mut y_offset = pose.offset[1].round() as i32;
    if position < 2 {
        // Follow the horizontal path along the ground. A departing or
        // airborne portrait casts a smaller shadow, clear of both gauges.
        let lift = (-pose.offset[1] / 42.).clamp(0., 0.3);
        let shadow = pose.scale * (1. - lift);
        for (dy, radius) in [12, 17, 18, 15, 10].into_iter().enumerate() {
            let radius = (radius as f32 * shadow).round() as i32;
            let center = cx as i32 + x_offset;
            let left = (center - radius).clamp(80, 160) as usize;
            let right = (center + radius).clamp(80, 160) as usize;
            if right > left {
                field.rect(left, base - 4 + dy, right - left, 1, [42, 62, 72]);
            }
        }
    } else if pose.scale == 1. && bottom == pixels.len() / stride {
        // A cropped shoulder must meet the narration strip even when the
        // original move lifts its user. Whole figures may leave the ground.
        y_offset = y_offset.max(0);
    }
    // Register every cel to the resting feet and center. Fitting each
    // drawing separately would erase jumps and resize the body on a wingbeat.
    let margin = |padding: usize| if cel.is_some() { padding as i32 } else { 0 };
    let pixels = cel.map_or(pixels, |data| data.as_chunks::<4>().0);
    let sample = |offset: i32, start: usize, extent: usize, size: usize| {
        start as i32 + ((2 * offset + 1) * extent as i32).div_euclid(2 * size as i32)
    };
    for y in -margin(top)..height as i32 + margin(pixels.len() / stride - bottom) {
        let py = base as i32 - height as i32 + y + y_offset;
        if !(0..base as i32).contains(&py) {
            continue;
        }
        let row = sample(y, top, h, height) as usize;
        if row >= pixels.len() / stride {
            continue;
        }
        for x in -margin(left)..width as i32 + margin(stride - right) {
            let column = sample(x, left, w, width) as usize;
            if column >= stride {
                continue;
            }
            let [r, g, b, a] = pixels[row * stride + column];
            let px = cx as i32 - (width / 2) as i32 + x + x_offset;
            if a != 0 && on_field(px, py) {
                let ink = [r, g, b].map(|v| (f32::from(v) + pose.flash * f32::from(255 - v)) as u8);
                field.rect(px as usize, py as usize, 1, 1, ink);
            }
        }
    }
    let color = match focus {
        Focus::Idle => return,
        Focus::Actor => MINT,
        Focus::Target => GOLD,
    };
    let y = base - height - 7;
    for dy in 0..6 {
        let radius = 5 - dy;
        field.rect(cx - radius, y + dy, radius * 2 + 1, 1, EDGE);
        if dy > 0 && radius > 0 {
            field.rect(cx - radius + 1, y + dy, radius * 2 - 1, 1, color);
        }
    }
}

fn on_field(x: i32, y: i32) -> bool {
    (0..160).contains(&x) && (0..96).contains(&y) && !(x < 80 && y < 46 || x >= 80 && y >= 50)
}

pub(super) fn sparks(field: &mut Panel, particles: Vec<Particle>) {
    for particle in particles {
        let radius = i32::from(particle.radius);
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs() + dy.abs() > radius {
                    continue;
                }
                let x = particle.center[0].round() as i32 + dx;
                let y = particle.center[1].round() as i32 + dy;
                if on_field(x, y) {
                    field.rect(x as usize, y as usize, 1, 1, particle.color);
                }
            }
        }
    }
}

pub(super) fn commands(entries: &[String], right: bool) -> Panel {
    let mut panel = plate(160, 48, MINT);
    panel.label(4, 7, "DOUBLES", MINT);
    for i in 0..2 {
        let x = 11 + i * 16;
        let color = if i == usize::from(right) { GOLD } else { SLATE };
        for (dy, radius) in [3, 4, 5, 5, 5, 5, 5, 5, 5, 4, 3].into_iter().enumerate() {
            let ink = match dy {
                0..=4 => color,
                5 => EDGE,
                _ => PAPER,
            };
            panel.rect(x + 4 - radius, 18 + dy, 2 * radius + 1, 1, ink);
        }
        panel.rect(x + 2, 21, 5, 5, NIGHT);
        panel.rect(x + 3, 22, 3, 3, color);
    }
    let side = if right { "RIGHT" } else { "LEFT" };
    panel.label(24 - side.len() * 3, 34, side, GOLD);
    for (i, label) in entries.iter().take(4).enumerate() {
        button(&mut panel, i, label, 47, 54);
    }
    panel
}

pub(super) fn targets(move_name: &str, entries: &[String]) -> Panel {
    let mut panel = plate(160, 48, GOLD);
    panel.label(5, 4, "TARGET", GOLD);
    panel.label(50, 4, &move_name.to_uppercase(), PAPER);
    panel.rect(5, 13, 150, 1, SLATE);
    panel.rect(112, 16, 44, 28, LAKE);
    panel.label(117, 21, "A PICK", MINT);
    panel.label(117, 32, "B BACK", SKY);
    for (i, entry) in entries.iter().take(3).enumerate() {
        let y = 17 + i * 10;
        let ink = if entry.starts_with('>') {
            panel.rect(4, y - 1, 105, 9, GOLD);
            NIGHT
        } else {
            PAPER
        };
        panel.label(6, y, entry, ink);
    }
    panel
}
