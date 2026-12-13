//! Project the elevated deck down onto its banks in the classic view.
//! All sampling happens once, in regional pixels, before clipping the camera.

use std::collections::BTreeMap;

use bevy::math::Vec2;
use crystal_render_api::glacier_line;

use super::{Cell, Ink};

type Surface = BTreeMap<(i32, i32), Cell>;

fn cell(surface: &mut Surface, x: i32, y: i32) -> &mut Cell {
    surface.entry((y, x)).or_insert_with(|| Cell {
        x,
        y,
        pixels: [Ink::Clear; 64],
        opacity: [0; 64],
    })
}

// Viewed edge-on, the web can hide a complete 16-pixel actor. Keep
// the silhouette discernible through it while the rail stays in front.
pub(super) fn opacity(ink: Ink, squared: f32) -> u8 {
    match ink {
        Ink::Clear | Ink::Shadow if squared < 100. => 96,
        Ink::Clear | Ink::Shadow => 0,
        Ink::Rail | Ink::Brass => 255,
        Ink::Timber | Ink::Coping => 210,
        _ => 170,
    }
}

// The sun comes from the northwest. Only the raised part projects a
// shadow, and the offset retreats to the rail as each grade levels out.
fn cast(surface: &mut Surface, a: [f32; 3], b: [f32; 3]) {
    // The classic platform is a solid bed, even at the two upper galleries.
    // Its sleepers and the town frontage stay on the background layer.
    let middle = std::array::from_fn(|i| a[i].midpoint(b[i]));
    if a[2].max(b[2]) < glacier_line::BRIDGE_HEIGHT || glacier_line::raised_platform(middle) {
        return;
    }
    let project = |[x, y, z]: [f32; 3]| Vec2::new(x, y) * 32. + Vec2::new(7., 9.) * z;
    let start = project(a);
    let end = project(b);
    let span = end - start;
    let inverse = span.length_squared().recip();
    let low = ((start.min(end) - 19.) / 8.).floor().as_ivec2();
    let high = ((start.max(end) + 19.) / 8.).ceil().as_ivec2();
    for x in low.x..high.x {
        // Even the next span's rounded shadow reaches over a block into
        // the station. Clip its spill at the same 8px column as the deck.
        if glacier_line::raised_platform([x as f32 / 4., middle[1], middle[2]]) {
            continue;
        }
        for y in low.y..high.y {
            let origin = Vec2::new(x as f32, y as f32) * 8. + 0.5 - start;
            let block = cell(surface, x, y);
            for (i, shade) in block.opacity.iter_mut().enumerate() {
                if !matches!(block.pixels[i], Ink::Clear | Ink::Shadow) {
                    continue;
                }
                let delta = origin + Vec2::new((i % 8) as f32, (i / 8) as f32);
                let t = (delta.dot(span) * inverse).clamp(0., 1.);
                let d = (delta - span * t).length_squared();
                if d >= 19. * 19. {
                    continue;
                }
                let height = a[2] + (b[2] - a[2]) * t;
                let opacity = ((height - glacier_line::BRIDGE_HEIGHT) / 1.5).clamp(0., 1.);
                let density = if d < 14. * 14. {
                    158.
                } else if d < 17. * 17. {
                    110.
                } else {
                    56.
                };
                // Adjacent spans must never accumulate a dark seam.
                *shade = (*shade).max((density * opacity) as u8);
            }
        }
    }
}

// A stepped capital, bonded granite courses and a flared foot. The
// darkest courses tuck under the steel. A short amber reflector marks
// the inner corner of each road opening just below the capital.
fn stone(dx: i32, row: i32, height: i32, inside: i32) -> Option<Ink> {
    let from_foot = height - row;
    let width = match (row, from_foot) {
        (0..=3, _) => 12,
        (4..=8, _) => 15 - row,
        (_, 0..=5) => 7,
        _ => 6,
    };
    if dx.abs() > width {
        return None;
    }
    let joint = row / 4;
    let ink = match (row, from_foot) {
        _ if dx.abs() == width || from_foot == 0 => Ink::Recess,
        (0..=1, _) => Ink::Recess,
        (2, _) => Ink::Coping,
        (3, _) | (_, 2) => Ink::Iron,
        (_, 1) => Ink::Mortar,
        (_, 3) => Ink::Granite,
        (4..=8, _) => Ink::Mortar,
        (10..=15, _) if (1..=4).contains(&(dx * inside)) => {
            if (row + dx * inside).rem_euclid(5) < 3 {
                Ink::Brass
            } else {
                Ink::Recess
            }
        }
        _ if dx == -width + 1 => Ink::Coping,
        _ if row % 4 == 0 || (dx + 4 * joint).rem_euclid(9) == 0 => Ink::Mortar,
        _ if dx > 3 || row < 10 => Ink::Ballast,
        _ if dx > 1 || (joint + dx.div_euclid(5)).rem_euclid(4) == 0 => Ink::Masonry,
        _ => Ink::Granite,
    };
    Some(ink)
}

fn abutment(surface: &mut Surface, point: [f32; 3], [east, south]: [i32; 2]) {
    let [x, y, z] = point;
    let inside = east + south;
    let center = (Vec2::new(x, y) * 32.).round().as_ivec2();
    // The front face of a pier always drops south on the map. On a
    // north-south railway it projects out from the east side of the deck.
    let (left, top) = if east != 0 {
        (center.x, center.y + 21)
    } else {
        (center.x + 24, center.y - 13)
    };
    let height = (z * 10.).round() as i32;
    for row in 0..=height + 3 {
        for dx in -13_i32..=15 {
            let (u, v) = (left + dx, top + row);
            let block = cell(surface, u.div_euclid(8), v.div_euclid(8));
            let i = (v.rem_euclid(8) * 8 + u.rem_euclid(8)) as usize;
            if !matches!(block.pixels[i], Ink::Clear | Ink::Shadow) {
                continue;
            }
            if row <= height
                && let Some(ink) = stone(dx, row, height, inside)
            {
                block.pixels[i] = ink;
                // The broad cap projects over the road. Only the short
                // shaft and its stone foot sit at ground level.
                block.opacity[i] = if row < 9 { opacity(ink, 0.) } else { 0 };
            } else if (dx - 2).abs() <= 9 && row >= height - 3 {
                block.opacity[i] = 175;
            }
        }
    }
}

pub(super) fn finish(surface: &mut Surface) {
    let points = glacier_line::path();
    for pair in points.windows(2) {
        cast(surface, pair[0], pair[1]);
    }
    for (i, &point) in points.iter().enumerate() {
        if glacier_line::has_pier(i)
            && let Some(direction) = glacier_line::road_opening(point)
        {
            abutment(surface, point, direction);
        }
    }
    surface.retain(|_, c| c.pixels != [Ink::Clear; 64] || c.opacity != [0; 64]);
}
