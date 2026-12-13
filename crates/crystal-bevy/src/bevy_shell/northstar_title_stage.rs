//! One star-led entrance, followed by a quiet pulse before Kettlurk gathers.
use image::{Rgba, RgbaImage};

use super::keepsakes_lake;
use super::northstar_opening::{LOOP_FRAMES, REVEAL_FRAMES};

const STAR: Rgba<u8> = Rgba([68, 101, 120, 255]);
const WATER: Rgba<u8> = Rgba([74, 139, 156, 255]);
const LIGHT: Rgba<u8> = Rgba([123, 190, 198, 255]);
const MIST: Rgba<u8> = Rgba([198, 231, 231, 255]);

/// Follow the reach of each hand. Water climbs toward the near wrist on
/// the intake and leaves the other wrist as the current crosses the torso.
/// Each arc meets the lake at its own depth and seeds a short impact ring.
pub(super) fn spray(out: &mut RgbaImage, frame: u32) {
    let phase = frame as i32 - REVEAL_FRAMES as i32;
    for side in [-1, 1] {
        let intake = phase >= 0 && side < 0;
        let age = if phase < 0 {
            frame as i32 - 74
        } else if intake {
            phase - 18
        } else {
            phase - 373
        };
        if !(0..105).contains(&age) {
            continue;
        }
        for i in 0..11 {
            let elapsed = age - i * 3;
            let duration = 37 + (i * 7) % 21;
            let depth = i * 5 % 9;
            let lake_x = 80 + side * (59 + i * 13 % 19);
            let lake_y = 120 + depth;
            let impact = if intake { elapsed } else { elapsed - duration };
            if (0..20).contains(&impact) && i % 3 == 0 {
                keepsakes_lake::ring(
                    out,
                    lake_x,
                    lake_y,
                    impact / 2,
                    if impact < 8 { LIGHT } else { WATER },
                );
            }
            if !(0..duration).contains(&elapsed) {
                continue;
            }
            let t = if intake { duration - elapsed } else { elapsed };
            // Ballistic flight between the wrist and the water surface.
            let wrist = 80 + side * 46;
            let x = wrist + (lake_x - wrist) * t / duration;
            let y = 103 + (lake_y - 103) * t / duration - t * (duration - t) / 31;
            let ink = if depth < 3 {
                WATER
            } else if i % 2 == 0 {
                LIGHT
            } else {
                MIST
            };
            keepsakes_lake::put(out, x, y, ink);
            if depth > 3 {
                keepsakes_lake::put(out, x, y + 1, LIGHT);
            }
            if depth > 6 {
                keepsakes_lake::put(out, x + side, y, WATER);
            }
        }
    }
}

/// Draws the existing star and two brief side-water crests behind the creature.
/// The hollow, planted feet and lettering are outside this layer's paint area.
pub(super) fn draw(out: &mut RgbaImage, title: &RgbaImage, frame: u32) {
    if frame < REVEAL_FRAMES {
        if let Some(radius) = entrance_radius(frame) {
            illuminate_star(out, title, radius, Some((radius / 4).min(6)));
        }
        if (44..80).contains(&frame) {
            gather_water(out, title, ((frame - 44) / 4) as usize);
        }
        // Two plumes peel away from the wrists at full extension.
        if (80..116).contains(&frame) {
            let t = ((frame - 80) / 4) as i32;
            for i in 0..3 {
                let x = 24 - t * (i + 1);
                let y = 106 - (8 - t) * t * (i + 1) / 5 + 2 * t;
                for x in [x, 159 - x] {
                    if (0..160).contains(&x) {
                        out.put_pixel(x as u32, y as u32, if t < 6 { MIST } else { LIGHT });
                        out.put_pixel(x as u32, y as u32 + 1, WATER);
                    }
                }
            }
        }
    } else {
        let phase = (frame - REVEAL_FRAMES) % LOOP_FRAMES;
        if (8..40).contains(&phase) {
            // A small, low-contrast core pulse anticipates the near-side hand.
            // The broad entrance illumination never repeats in the idle loop.
            let radius = [0, 2, 4, 5, 5, 4, 2, 0][((phase - 8) / 4) as usize];
            illuminate_star(out, title, radius, None);
        }
    }
}

fn entrance_radius(frame: u32) -> Option<i32> {
    match frame {
        12..36 => Some((frame - 12) as i32),
        36..68 => Some(24 - ((frame - 36) * 24 / 32) as i32),
        _ => None,
    }
}

/// Catch the moving sky on the flag's eight points, preserving the brighter
/// entrance pulse and leaving the center light behind Kettlurk.
pub(super) fn starlight(out: &mut RgbaImage, frame: u32) {
    let phase = frame as f32 * std::f32::consts::TAU / LOOP_FRAMES as f32;
    let light = (12.0 * (phase * 2.0).sin()) as i32;
    for y in 55..90 {
        for x in 17..52 {
            let p = out.get_pixel_mut(x, y);
            if *p == STAR {
                let dx = x as i32 - 34;
                let dy = y as i32 - 72;
                let band = (12 - (dx + dy / 2 - light).abs()).max(0);
                let core = (10 - dx.abs() - dy.abs()).max(0);
                let glow = (band * 3 + core * 5) as u8;
                *p = Rgba([65 + glow, 117 + glow, 146 + glow, 255]);
            }
        }
    }
    keepsakes_lake::glint(out, 34, 72, 5 + light / 6);
}

fn illuminate_star(out: &mut RgbaImage, title: &RgbaImage, radius: i32, bright_core: Option<i32>) {
    // Use the actual visible eight-point shape from the title, not a second
    // geometric star. Native palette bands advance through that fixed shape.
    for y in 55..90 {
        for x in 17..52 {
            if x >= title.width()
                || y >= title.height()
                || x >= out.width()
                || y >= out.height()
                || *title.get_pixel(x, y) != STAR
            {
                continue;
            }
            let distance = (x as i32 - 34).abs() + (y as i32 - 72).abs();
            if distance <= radius {
                let color = if bright_core.is_some_and(|core| distance <= core) {
                    MIST
                } else {
                    LIGHT
                };
                out.put_pixel(x, y, color);
            }
        }
    }
}

fn gather_water(out: &mut RgbaImage, title: &RgbaImage, age: usize) {
    // Each crest makes one short inward approach along the side of the scene.
    // It stops outside the creature crop; the creature owns the next motion.
    const LEFT: [(u32, u32); 9] = [
        (2, 123),
        (5, 123),
        (8, 122),
        (11, 120),
        (14, 117),
        (17, 114),
        (20, 111),
        (22, 108),
        (22, 105),
    ];
    const RIGHT: [(u32, u32); 9] = [
        (157, 123),
        (154, 123),
        (151, 122),
        (148, 120),
        (145, 117),
        (142, 114),
        (139, 111),
        (137, 108),
        (137, 105),
    ];
    for (path, left) in [(LEFT, true), (RIGHT, false)] {
        let (x, y) = path[age];
        side_water_pixel(out, title, x, y, LIGHT);
        side_water_pixel(out, title, if left { x + 1 } else { x - 1 }, y, LIGHT);
        if age > 0 {
            let (tail_x, tail_y) = path[age - 1];
            side_water_pixel(out, title, tail_x, tail_y, WATER);
        }
    }
}

fn side_water_pixel(out: &mut RgbaImage, title: &RgbaImage, x: u32, y: u32, color: Rgba<u8>) {
    if (24..136).contains(&x)
        || y >= 128
        || x >= title.width()
        || y >= title.height()
        || x >= out.width()
        || y >= out.height()
    {
        return;
    }
    if matches!(
        title.get_pixel(x, y).0[..3],
        [16, 32, 57] | [30, 62, 82] | [74, 139, 156] | [123, 190, 198]
    ) {
        out.put_pixel(x, y, color);
    }
}
