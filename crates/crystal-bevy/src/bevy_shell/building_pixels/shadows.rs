//! Project the finished elevation onto the walk, including the few pixels
//! beyond its plot. Store only the light change, never a copy of the street.

use super::super::tileset_collision_tokens;
use super::nightlife::Fixtures;
use super::plots::Plot;
use super::{
    CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y, Cache, ResolvedRenderSource,
    resolved_render_source_at,
};

pub(super) struct Patch {
    x: i32,
    y: i32,
    light: [i8; 64],
}

fn tint(rgb: &mut [u8], light: i8) {
    let strength = i32::from(light);
    for (channel, (c, gold)) in rgb.iter_mut().zip([255, 194, 96]).enumerate() {
        let old = i32::from(*c);
        let diff = if strength > 0 {
            gold - old
        } else {
            old * [8, 7, 4][channel] / 8
        };
        *c = (old + strength * diff / 256) as u8;
    }
}

pub(super) fn project(
    plot: Plot,
    relief: &[u32],
    rgb: &mut [[u8; 3]],
    fixtures: &Fixtures,
    night: bool,
    morning: bool,
) -> Vec<Patch> {
    let w = plot.width * 8;
    let h = plot.full_height;
    let reach = if night {
        5
    } else if morning {
        15
    } else {
        10
    };
    let depth = |x: i32, y: i32| {
        if (0..w).contains(&x) && (0..h).contains(&y) {
            // The relief channel distinguishes real brickwork and projecting
            // trim from the map pixels visible in the gaps around the roof.
            (relief[(y * w + x) as usize] >> 26) as i32
        } else {
            0
        }
    };
    let mut patches = Vec::new();
    let extent = (reach + 7) / 8;
    for ty in 0..plot.height + extent {
        for tx in 0..plot.width + extent {
            let outside = tx >= plot.width || ty >= plot.height;
            let mut patch = Patch {
                x: tx,
                y: ty,
                light: [0; 64],
            };
            for (i, pixel) in patch.light.iter_mut().enumerate() {
                let x = tx * 8 + i as i32 % 8;
                let y = ty * 8 + i as i32 / 8;
                if !outside && depth(x, y) != 1 {
                    continue;
                }
                // Match the slope of the sun on the wall. A projecting gable
                // reaches farther than a recessed door or a garden fence.
                let mut light = 0;
                for dy in 1..=reach {
                    let dx = if morning { dy } else { (dy + 1) / 2 };
                    let z = depth(x - dx, y - dy);
                    if z < 2 {
                        continue;
                    }
                    let distance = (reach / 2 + z.min(8) * reach / 16).min(reach);
                    if dy <= distance {
                        let edge = (distance - dy) * 3 + ((x ^ y) & 1);
                        let shade = if night { 54 } else { 96 };
                        light = -(shade * (edge + 2).min(12) / 12 - dy).max(0);
                        break;
                    }
                }
                // Splayed, divided amber rectangles follow the actual lit
                // glass. The crossbars leave the cooler pavement showing.
                let row = y - h;
                if night && (0..10).contains(&row) {
                    for (center, width) in fixtures.low_windows(h) {
                        let u = (x - center - row / 3).abs();
                        let edge = width / 2 + row / 3 - u;
                        if edge < -1 {
                            continue;
                        }
                        let mullion = if u == 0 || row == 4 { 3 } else { 1 };
                        let spill = (10 - row) * (edge + 2).min(5) * 2 / mullion;
                        light = light.max(spill);
                    }
                }
                if outside {
                    *pixel = light as i8;
                } else {
                    tint(&mut rgb[(y * w + x) as usize], light as i8);
                }
            }
            if outside && patch.light.iter().any(|&v| v != 0) {
                patches.push(patch);
            }
        }
    }
    patches
}

impl Cache {
    pub(super) fn pavement(
        &self,
        sources: &[ResolvedRenderSource<'_>],
        west: i32,
        north: i32,
        data: &mut [u8],
    ) {
        let w = i32::from(CLASSIC_SCROLL_TILES_X);
        let h = i32::from(CLASSIC_SCROLL_TILES_Y);
        for building in &self.buildings {
            let Some(fixtures) = &building.fixtures else {
                continue;
            };
            let site = &sources[building.source];
            let left = site.origin_x + building.plot.x - west;
            let top = site.origin_y + building.plot.y - north;
            for patch in &fixtures.pavement {
                let col = left + patch.x;
                let row = top + patch.y;
                if !(0..w).contains(&col)
                    || !(0..h).contains(&row)
                    || self.owners.get((row * w + col) as usize).is_some_and(Option::is_some)
                {
                    continue;
                }
                let (source, x, y) = resolved_render_source_at(sources, west + col, north + row);
                if !(0..source.width).contains(&x) || !(0..source.height).contains(&y) {
                    continue;
                }
                let block = (y / 4 * i32::from(source.map.attributes.width) + x / 4) as usize;
                let quadrant = (y % 4 / 2 * 2 + x % 4 / 2) as usize;
                let Some(terrain) = source
                    .map
                    .blocks
                    .get(block)
                    .and_then(|&id| tileset_collision_tokens(source.tileset, id))
                    .and_then(|cells| cells.get(quadrant))
                else {
                    continue;
                };
                if terrain != "FLOOR" {
                    continue;
                }
                for (i, &value) in patch.light.iter().enumerate() {
                    if value != 0 {
                        let u = col * 8 + i as i32 % 8;
                        let v = row * 8 + i as i32 / 8;
                        let start = ((v * w * 8 + u) * 4) as usize;
                        tint(&mut data[start..start + 3], value);
                    }
                }
            }
        }
    }
}
