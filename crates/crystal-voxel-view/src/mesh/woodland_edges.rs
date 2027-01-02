// Interleave neighboring species on occupied plots at a map connection.
// Keep each root, elevation, calendar stage and the native terrace convention.

use crystal_render_api::VisualWorldFrame;
use crystal_render_api::woodland::{self, Join};

use super::GridGeometry;
use super::new_bark::GroveRecipe;
use crate::foliage::{GroveFamily, Tree};
use crate::minnesota;

#[derive(Clone, Copy)]
struct Plot {
    center: [i32; 2],
    tree: Tree,
}

impl Plot {
    fn new(grove: &GroveRecipe, grid: &GridGeometry) -> Option<Self> {
        let GroveFamily::Minnesota { tree, .. } = grove.family else { return None };
        // Keep the low screens that protect views of doors and landmarks.
        if matches!(tree.clear_form(), Tree::ScreenSpruce | Tree::ScreenCedar) {
            return None;
        }
        let [w, e, n, s] = grove.understory_bounds.map_or(grove.bounds, |plot| plot.bounds);
        let center = [
            (((w + e) * 0.5 - grid.origin_x) / grid.tile_width).round() as i32,
            (((n + s) * 0.5 - grid.origin_z) / grid.tile_height).round() as i32,
        ];
        Some(Self { center, tree })
    }
}

pub(super) fn mix(frame: &VisualWorldFrame, grid: &GridGeometry, groves: &mut [GroveRecipe]) {
    const REACH: i32 = 8;
    let mut plots = Vec::new();
    for (i, a) in frame.source_regions.iter().enumerate() {
        for b in &frame.source_regions[i + 1..] {
            let regions = [a, b];
            let names = regions.map(|r| r.map_id.as_ref());
            if !names.into_iter().all(minnesota::outdoors)
                || minnesota::chunk(names[0]).unwrap_or(names[0])
                    == minnesota::chunk(names[1]).unwrap_or(names[1])
            {
                continue;
            }
            let Some(join) = Join::between(
                regions.map(|r| (r.origin - frame.grid_origin).to_array()),
                regions.map(|r| r.size.as_ivec2().to_array()),
            ) else { continue };
            let extent = [grid.width as i32, grid.height as i32];
            let axis = join.axis;
            let line = join.start[axis];
            let along = 1 - axis;
            if line <= 0 || line >= extent[axis] || join.start[along] >= extent[along]
                || join.start[along] + join.length <= 0
            {
                continue;
            }
            // Snapshot the original species before changing any planting.
            // A second crossing in the same view must not propagate a swap.
            if plots.is_empty() {
                plots.extend(groves.iter().map(|g| Plot::new(g, grid)));
            }
            let seed = join.seed(names);
            let mut rows = vec![[None; 2]; extent[along] as usize / 2 + 1];
            let position = |p: Plot| {
                let distance = p.center[axis] - line;
                let side = usize::from(distance >= 0);
                let row = p.center[along] - join.start[along];
                if distance.abs() >= REACH || !(0..join.length).contains(&row)
                    || !(0..extent[along]).contains(&p.center[along])
                    || !(0..extent[axis]).contains(&p.center[axis])
                    || frame.source_map_at(p.center[0] as u32, p.center[1] as u32)
                        != names[join.first ^ side]
                {
                    return None;
                }
                Some((p.center[along] as usize / 2, side, distance, row / 2))
            };
            for plot in plots.iter().flatten() {
                let Some((i, side, distance, _)) = position(*plot) else { continue };
                if distance.abs() <= 2 {
                    rows[i][side] = Some(plot.tree);
                }
            }
            for (grove, original) in groves.iter_mut().zip(&plots) {
                let Some(plot) = *original else { continue };
                let Some((i, side, distance, row)) = position(plot) else { continue };
                let [Some(west), Some(east)] = rows[i] else { continue };
                let donor = [east, west][side];
                if donor.is_winter() != plot.tree.is_winter() {
                    continue;
                }
                let cluster = woodland::variation(seed, 1, row / 3);
                let detail = woodland::variation(seed, distance, row);
                let favored = (cluster & 1) as usize;
                let chance = (REACH - distance.abs()) * if side == favored { 3 } else { 9 };
                if (detail % 100) < chance as u32
                    && let GroveFamily::Minnesota { tree, .. } = &mut grove.family
                {
                    // Fit the new silhouette below the original sightline.
                    let scale = plot.tree.height(grove.coordinates) / donor.height(grove.coordinates);
                    grove.tile_height *= scale.min(1.);
                    *tree = donor;
                }
            }
        }
    }
}
