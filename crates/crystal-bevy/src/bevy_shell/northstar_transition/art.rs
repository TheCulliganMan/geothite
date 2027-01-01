//! Pixel drawing, entrance mattes and the shared eight-point reveal.

use super::duel::Intro;
use super::{landscape, lift_bridge, moonrise};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Aurora,
    Beacon,
    Geode,
    Duel(Intro),
    Eclipse,
}

pub(super) struct Canvas {
    pub(super) width: i32,
    pub(super) height: i32,
    pixels: Vec<[u8; 4]>,
}

fn color(ink: u32) -> [u8; 4] {
    let [_, r, g, b] = ink.to_be_bytes();
    [r, g, b, 255]
}

impl Canvas {
    pub(super) fn span(&mut self, x: i32, y: i32, width: i32, ink: u32) {
        if y < 0 || y >= self.height || width <= 0 {
            return;
        }
        let row = y * self.width;
        let start = row + x.clamp(0, self.width);
        let end = row + (x + width).clamp(0, self.width);
        self.pixels[start as usize..end as usize].fill(color(ink));
    }

    pub(super) fn dot(&mut self, x: i32, y: i32, ink: u32) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            self.pixels[(y * self.width + x) as usize] = color(ink);
        }
    }

    pub(super) fn sample(&self, x: i32, y: i32) -> u32 {
        let x = x.clamp(0, self.width - 1);
        let y = y.clamp(0, self.height - 1);
        let [r, g, b, _] = self.pixels[(y * self.width + x) as usize];
        u32::from_be_bytes([0, r, g, b])
    }

    pub(super) fn disc(&mut self, x: i32, y: i32, radius: i32, ink: u32) {
        for dy in -radius..=radius {
            let half = (radius * radius - dy * dy).isqrt();
            self.span(x - half, y + dy, 2 * half + 1, ink);
        }
    }

    pub(super) fn line(&mut self, x: i32, y: i32, end_x: i32, end_y: i32, ink: u32) {
        let (dx, dy) = (end_x - x, end_y - y);
        let steps = dx.abs().max(dy.abs()).max(1);
        for i in 0..=steps {
            self.dot(x + dx * i / steps, y + dy * i / steps, ink);
        }
    }

    pub(super) fn glint(&mut self, x: i32, y: i32, size: i32, ink: u32) {
        self.span(x - size, y, 2 * size + 1, ink);
        self.line(x, y - size, x, y + size, ink);
        self.dot(x, y, 0xfffee2);
    }
}

pub(super) fn paint_card(
    width: i32,
    height: i32,
    card: super::gym_vs::Card,
    matchup: &super::gym_vs::Matchup,
    entry: u16,
    still: bool,
) -> Vec<u8> {
    let mut canvas = Canvas {
        width,
        height,
        pixels: vec![[0; 4]; (width * height) as usize],
    };
    super::gym_vs::draw(&mut canvas, card, matchup, entry, still);
    canvas.pixels.into_flattened()
}

const WIPE_END: f32 = 0.36;

pub(super) fn opaque(progress: f32, still: bool) -> bool {
    if still { progress * 3.0 >= 1.0 } else { progress >= WIPE_END }
}

pub(super) fn paint(
    (width, height): (i32, i32),
    style: Style,
    progress: f32,
    reveal: f32,
    still: bool,
    hold_ticks: u64,
    loobit: Option<&image::RgbaImage>,
) -> Vec<u8> {
    let mut canvas = Canvas {
        width,
        height,
        pixels: vec![[0; 4]; (width * height) as usize],
    };
    let t = if still { 0.72 } else { progress };
    let center = (
        width / 2,
        height / 2
            - match style {
                Style::Duel(_) | Style::Geode => 0,
                Style::Beacon => 21,
                Style::Aurora | Style::Eclipse => 15,
            },
    );
    if let Style::Duel(intro) = style {
        intro.draw(&mut canvas, t, loobit);
    } else {
        landscape::draw(&mut canvas, style, center, t);
        if !still {
            super::wild::draw(&mut canvas, style, t);
        }
        north_star(&mut canvas, center, t, if still { 0 } else { hold_ticks });
    }
    if still {
        let opacity = (progress * 3.0).min(1.0) * (1.0 - reveal);
        for pixel in &mut canvas.pixels {
            pixel[3] = (255.0 * opacity) as u8;
        }
    } else if !opaque(progress, false) {
        enter(&mut canvas, style, progress / WIPE_END);
    } else if reveal > 0.0 {
        open(&mut canvas, center, reveal);
    }
    canvas.pixels.into_flattened()
}

// Distance along one octant of a compass rose, in half pixels.
pub(super) fn rose(x: i32, y: i32) -> i32 {
    let a = x.abs().max(y.abs());
    let b = x.abs().min(y.abs());
    (2 * a + 7 * b).min(6 * a - 3 * b)
}

fn north_star(canvas: &mut Canvas, (cx, cy): (i32, i32), t: f32, hold_ticks: u64) {
    let arrival = ((t - 0.22) / 0.35).clamp(0.0, 1.0);
    // A single comet banks into the pole star, then the light gathers for the iris.
    let flight = |p: f32| {
        let x = (1.0 - p).powi(2) * (cx + 32) as f32;
        let y = (p * 3.65).sin() * (1.0 - p) * 44.0;
        (cx - x as i32, cy - y as i32)
    };
    let (x, y) = flight(arrival);
    for i in (0..32).rev() {
        let p = (t - 0.22) / 0.35 - i as f32 / 64.0;
        if (0.0..1.0).contains(&p) {
            let (ax, ay) = flight(p);
            let (bx, by) = flight((p + 0.016).min(1.0));
            canvas.line(ax, ay, bx, by, if i > 16 { 0xf6a559 } else { 0xfff5aa });
            if i % 5 == 0 {
                canvas.dot(ax, ay + (i * 7 % 9) - 4, 0xffdc8e);
            }
        }
    }
    let bloom = ((t - 0.46) * 8.0).clamp(0.0, 1.0);
    let settle = ((t - 0.59) * 6.0).clamp(0.0, 1.0);
    let surge = ((t - 0.82).max(0.0) / 0.18).powi(2);
    let mut radius = (5.0 + 18.0 * bloom - 9.0 * settle + 14.0 * surge) as i32;
    if hold_ticks != 0 {
        // Keep the star moving without replaying the wipe, flashing the
        // field or exposing a partly uploaded arena. Use the LCD tick rate.
        let phase = (hold_ticks % 120) as f32 * std::f32::consts::TAU / 120.0;
        radius -= (2.0 * (1.0 - phase.cos())).round() as i32;
        for i in 0..8 {
            let angle = phase + i as f32 * std::f32::consts::FRAC_PI_4;
            let (dy, dx) = angle.sin_cos();
            let orbit = 34.0 + 5.0 * (3.0 * angle + phase).sin();
            canvas.glint(x + (dx * orbit) as i32, y + (dy * orbit) as i32, 1 + i % 2, 0xffcc69);
        }
    }
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let d = rose(dx, dy);
            if d <= radius * 2 {
                let ink = if d < radius || dx == 0 || dy == 0 {
                    0xfffee3
                } else if (dx < 0) ^ (dy < 0) ^ (dx.abs() > dy.abs()) {
                    0xffe677
                } else {
                    0xff9c45
                };
                canvas.dot(x + dx, y + dy, ink);
            }
        }
    }
    if t > 0.56 {
        for i in 0..12 {
            let (dy, dx) = (i as f32 * std::f32::consts::TAU / 12.0 + t).sin_cos();
            let r = (t - 0.56) * (110 + (i * 29) % 80) as f32;
            canvas.glint(x + (dx * r) as i32, y + (dy * r) as i32, i % 2, 0xffcc69);
        }
    }
}

fn enter(canvas: &mut Canvas, style: Style, t: f32) {
    let (w, h) = (canvas.width, canvas.height);
    let (cx, cy) = (w / 2, h / 2);
    let (reach, rim) = match style {
        Style::Aurora => (h, 0x66ffca),
        Style::Geode => (h, 0xf294ff),
        Style::Beacon => (h, 0x57e3ff),
        Style::Eclipse => ((cx * cx + cy * cy).isqrt(), 0xffae48),
        Style::Duel(Intro::Compass) => (cx + cy * 2 / 3, 0xffae48),
        Style::Duel(Intro::Faceoff | Intro::TeamIce) => (w, 0x57cbff),
        Style::Duel(Intro::LiftBridge) => (h, 0xff865d),
        Style::Duel(Intro::Moonrise) => (cy + moonrise::WATERLINE, 0x7cffe2),
    };
    let edge = (t * (reach + 40) as f32) as i32 - 20;
    for x in 0..w {
        let dx = x - cx;
        let crest = match style {
            Style::Aurora => ((x as f32 * 0.071 + t * 3.0).sin() * 9.0) as i32 + (x / 3 * 11) % 4,
            Style::Beacon => ((x as f32 * 0.067 - t * 6.0).cos() * 11.0) as i32,
            Style::Geode => (x % 18 - 9).abs() * 3 - 14,
            Style::Duel(Intro::Moonrise) => ((dx as f32 * 0.09 + t * 5.0).sin() * 5.0) as i32,
            Style::Duel(Intro::LiftBridge) => {
                (16 - (dx.abs() - lift_bridge::TOWER_OFFSET).abs()).max(0)
            }
            _ => 0,
        };
        for y in 0..h {
            let dy = y - cy;
            let distance = match style {
                Style::Aurora | Style::Beacon => h - y + crest,
                Style::Geode => h - 2 * dy.abs() + crest,
                Style::Duel(Intro::Compass) => reach - (dx + dy * 2 / 3).abs() + (y / 4 * 13) % 6,
                Style::Duel(Intro::Faceoff | Intro::TeamIce) => {
                    x + dy.abs() * 14 / h + (y / 3 * 7) % 4
                }
                Style::Duel(Intro::LiftBridge) => h - y - crest,
                Style::Duel(Intro::Moonrise) => (dy - moonrise::WATERLINE).abs() + crest,
                Style::Eclipse => (dx * dx + dy * dy).isqrt(),
            };
            let pixel = &mut canvas.pixels[(y * w + x) as usize];
            match edge - distance {
                ..0 => pixel[3] = 0,
                0..=1 => *pixel = color(0xfff6ce),
                2..=4 | 8 => *pixel = color(rim),
                5..=7 => *pixel = color(0x181338),
                _ => {}
            }
        }
    }
}

fn open(canvas: &mut Canvas, (cx, cy): (i32, i32), t: f32) {
    let extent = canvas.width.max(canvas.height);
    let edge = (t * t * (extent * 3 + 24) as f32) as i32;
    for (y, row) in canvas
        .pixels
        .chunks_exact_mut(canvas.width as usize)
        .enumerate()
    {
        for (x, pixel) in row.iter_mut().enumerate() {
            match rose(x as i32 - cx, y as i32 - cy) - edge {
                ..0 => pixel[3] = 0,
                0..=5 => *pixel = color(0xfffee6),
                6..=13 | 21..=23 => *pixel = color(0xffbe54),
                14..=20 => *pixel = color(0x141333),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Intro, Style, paint};

    fn styles() -> impl Iterator<Item = Style> {
        [Style::Aurora, Style::Beacon, Style::Geode, Style::Eclipse]
            .into_iter()
            .chain(Intro::ROTATION.map(Style::Duel))
            .chain([Style::Duel(Intro::TeamIce)])
    }

    #[test]
    fn every_wipe_starts_clear_covers_the_switch_and_reveals_the_battle() {
        for (width, height) in [(160, 144), (256, 144), (144, 312), (344, 144)] {
            for style in styles() {
                let coverage = |t, reveal| {
                    paint((width, height), style, t, reveal, false, 0, None)
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|pixel| pixel[3] != 0)
                        .count()
                };
                let full = (width * height) as usize;
                assert_eq!(coverage(0.0, 0.0), 0, "{style:?}");
                assert!((1..full).contains(&coverage(0.18, 0.0)));
                for t in [0.36, 0.54, 0.8, 1.0] {
                    assert_eq!(coverage(t, 0.0), full, "{style:?} {width}×{height} at {t}");
                }
                let half = coverage(1.0, 0.5);
                assert!((1..full).contains(&half));
                assert_eq!(coverage(1.0, 1.0), 0, "{style:?}");
            }
        }
    }

    #[test]
    fn wild_hold_moves_without_exposing_the_field() {
        for style in [Style::Aurora, Style::Beacon, Style::Geode, Style::Eclipse] {
            let held = |ticks| paint((230, 144), style, 54.0 / 55.0, 0.0, false, ticks, None);
            let a = held(1);
            let b = held(2);
            assert_ne!(a, b);
            assert!(b.chunks_exact(4).all(|pixel| pixel[3] == 255));
        }
    }

    #[test]
    fn reduced_motion_only_changes_opacity() {
        for style in styles() {
            let still = paint((160, 144), style, 0.5, 0.0, true, 0, None);
            assert_eq!(still, paint((160, 144), style, 1.0, 0.0, true, 12, None));
            for (t, reveal) in [(0.15, 0.0), (1.0, 0.5)] {
                let fade = paint((160, 144), style, t, reveal, true, 0, None);
                for (a, b) in still.as_chunks::<4>().0.iter().zip(fade.as_chunks::<4>().0) {
                    assert_eq!(&a[..3], &b[..3]);
                    assert!(b[3] > 0 && b[3] < a[3]);
                }
            }
        }
    }
}
