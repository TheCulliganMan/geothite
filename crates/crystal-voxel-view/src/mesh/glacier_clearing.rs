//! The maintained woodland verge along the Glacier Line.

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame, glacier_line};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};

pub(super) struct ClearingCell {
    index: usize,
    global: [i32; 2],
}

// Cache only the sunlit strip. Every ground vertex uses its global 8px
// coordinates, keeping both the lighting and plant positions continuous.
const SHADE_DISTANCE: f32 = 5.;
static TRACK_DISTANCE: LazyLock<HashMap<[i32; 2], f32>> = LazyLock::new(|| {
    let mut distance = HashMap::new();
    for &[x, y, _] in glacier_line::path() {
        let (u, v) = (x * 4., y * 4.);
        for j in (v - SHADE_DISTANCE).ceil() as i32..=(v + SHADE_DISTANCE).floor() as i32 {
            for i in (u - SHADE_DISTANCE).ceil() as i32..=(u + SHADE_DISTANCE).floor() as i32 {
                let dx = u - i as f32;
                let dz = v - j as f32;
                let d = (dx * dx + dz * dz).sqrt();
                if d < SHADE_DISTANCE {
                    let nearest = distance.entry([i, j]).or_insert(SHADE_DISTANCE);
                    *nearest = nearest.min(d);
                }
            }
        }
    }
    distance
});

// Reserve before resolving live profiles, complete trees and detached groves.
// Every visible part of a block gets the same decision, including partial
// crowns at a chunk boundary and repeated trees in the outer scenery halo.
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<ClearingCell> {
    let mut clearing = Vec::new();
    if glacier_line::map_origin(&frame.map_id).is_none()
        && !frame
            .source_regions
            .iter()
            .any(|r| glacier_line::map_origin(&r.map_id).is_some())
    {
        return clearing;
    }
    for (index, tile) in cells.iter().enumerate() {
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let source = &tile.source;
        if !glacier_line::forest(owner, &source.tileset_id, source.metatile_id) {
            continue;
        }
        let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
        let local = [origin.x + tile.column as i32, origin.y + tile.row as i32];
        if glacier_line::clears_trees(owner, &source.tileset_id, source.metatile_id, local)
            && let Some([x, y]) = glacier_line::map_origin(owner)
        {
            reserved[index] = true;
            clearing.push(ClearingCell {
                index,
                global: [x * 4 + local[0], y * 4 + local[1]],
            });
        }
    }
    clearing
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    clearing: &[ClearingCell],
    claimed: &mut [bool],
) {
    for &ClearingCell {
        index,
        global: [x, y],
    } in clearing
    {
        claimed[index] = true;
        mesh.authored_cells[index] = Some("northstar/glacier-verge");
        mesh.footing_heights[index] = 0.;
        let (w, e, n, s) = grid.bounds(index % grid.width, index / grid.width);
        let seed = (x as u32).wrapping_mul(0x85ebca6b) ^ (y as u32).wrapping_mul(0xc2b2ae35);
        let tone = ((seed >> 12) % 7) as f32 * 0.006;
        let distances = [[x, y], [x, y + 1], [x + 1, y + 1], [x + 1, y]].map(|point| {
            TRACK_DISTANCE
                .get(&point)
                .copied()
                .unwrap_or(SHADE_DISTANCE)
        });
        append_quad_colors(
            &mut mesh.solid,
            [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
            [0., 1., 0.],
            [[0.; 2]; 4],
            distances.map(|distance| {
                let sun = ((SHADE_DISTANCE - distance) / 2.5).min(1.);
                [
                    0.145 + 0.15 * sun + tone,
                    0.305 + 0.17 * sun + tone,
                    0.075 + 0.035 * sun + tone,
                    1.,
                ]
            }),
        );

        // Leave the ballast and sloping shoulders bare. Short, irregular
        // clumps distinguish the blocked verge from the adjoining paths.
        if seed % 5 >= 3 || distances.iter().any(|&distance| distance < 3.) {
            continue;
        }
        let unit = grid.tile_width.min(grid.tile_height);
        let offset = |bits: u32| (bits % 11) as f32 * 0.03 - 0.15;
        let root = Vec3::new(
            (w + e) * 0.5 + unit * offset(seed >> 16),
            0.,
            (n + s) * 0.5 + unit * offset(seed >> 8),
        );
        sedge(&mut mesh.solid, root, unit, seed);
    }
}

fn sedge(mesh: &mut SurfaceMeshData, root: Vec3, unit: f32, seed: u32) {
    let dark = [0.053, 0.139, 0.05, 1.];
    let leaf = [0.19, 0.32, 0.072, 1.];
    let straw = [0.68, 0.65, 0.235, 1.];
    for i in 0..5 {
        let angle = (seed % 31) as f32 + i as f32 * std::f32::consts::TAU / 5.;
        let (sin, cos) = angle.sin_cos();
        let axis = Vec3::new(cos, 0., sin);
        let span = unit * (axis * 0.29 + Vec3::Y * (0.16 + 0.023 * i as f32));
        let width = Vec3::Y.cross(axis) * (unit * 0.08);
        let mid = root + span * 0.53;
        append_quad_colors(
            mesh,
            [root, mid - width, root + span, mid + width].map(|p| p.to_array()),
            span.cross(width).normalize().to_array(),
            [[0.; 2]; 4],
            [dark, leaf, straw, leaf],
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, UVec2};
    use crystal_render_api::VisualSourceRegion;

    use super::{GridGeometry, TerrainMeshData, append, reserve};
    use crate::mesh::tests::{frame, source_with_tile};
    use crate::mesh::{
        DeferredGroves, TerrainImageSamples, TileImageSample, build_terrain_mesh_internal,
    };

    #[test]
    fn detroit_and_route_fifteen_share_a_level_clearing_across_the_seam() {
        let sources = (0..32)
            .map(|i| {
                let mut s = source_with_tile(5, i % 4, i / 8, 0x1e);
                if i % 8 >= 4 {
                    s.tileset_id = "kanto".into();
                    s.metatile_id = 0x0f;
                }
                s
            })
            .collect();
        let mut view = frame(8, 4, sources);
        view.map_id = "MnDetroitLakes".into();
        view.grid_origin = IVec2::new(92, 4);
        view.source_regions = vec![
            VisualSourceRegion {
                map_id: view.map_id.clone(),
                origin: IVec2::ZERO,
                size: UVec2::new(96, 64),
            },
            VisualSourceRegion {
                map_id: "MnR15C00R00".into(),
                origin: IVec2::new(96, -12),
                size: UVec2::new(40, 80),
            },
        ]
        .into();
        let grid = GridGeometry {
            width: 8,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let render = |view: &crystal_render_api::VisualWorldFrame| {
            let mut reserved = [false; 32];
            let plots = reserve(view, &view.tiles.iter().collect::<Vec<_>>(), &mut reserved);
            assert_eq!(reserved, [true; 32]);
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 32],
                footing_heights: vec![0.; 32],
                ..Default::default()
            };
            let mut claimed = [false; 32];
            append(&mut mesh, &grid, &plots, &mut claimed);
            assert_eq!(claimed, reserved);
            assert_eq!(
                mesh.solid
                    .positions
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|quad| quad.iter().all(|p| p[1] == 0.))
                    .count(),
                32
            );
            assert!(mesh.solid.positions.iter().any(|p| p[1] > 0.));
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| (0.0..=2.1).contains(&p[1]))
            );
            mesh.solid
        };
        let before = render(&view);
        view.map_id = "MnR15C00R00".into();
        let mut regions = view.source_regions.to_vec();
        let offset = regions[1].origin;
        view.grid_origin -= offset;
        for region in &mut regions {
            region.origin -= offset;
        }
        regions.reverse();
        view.source_regions = regions.into();
        assert_eq!(before, render(&view));
    }

    #[test]
    fn a_cleared_block_never_enqueues_detached_crowns() {
        // Both pine drawings are complete, with a real backing lawn sample.
        let mut view = frame(
            5,
            4,
            (0..20)
                .map(|i| {
                    let (x, y) = (i % 5, i / 5);
                    if x == 4 {
                        return source_with_tile(1, 0, y, 5);
                    }
                    let glyph = [0x1e, 0x2e, 0x2e, 0x3e][usize::from(y)] + u16::from(x % 2);
                    source_with_tile(5, x, y, glyph)
                })
                .collect(),
        );
        view.map_id = "MnDetroitLakes".into();
        let mut samples = TerrainImageSamples::default();
        for tile in &view.tiles {
            samples.pixels.insert(
                tile.texture.id(),
                TileImageSample::Rgba([56, 145, 67, 255].repeat(64)),
            );
        }
        let profiles = crate::live_profiles::Document::default();
        for (row, count) in [(4, 0), (16, 2)] {
            view.grid_origin = IVec2::new(88, row);
            let mut groves = DeferredGroves::default();
            let mesh = build_terrain_mesh_internal(
                &view,
                Some(&samples),
                true,
                Some(&profiles),
                None,
                Some(&mut groves),
            )
            .expect("complete grove fixture should mesh");
            assert_eq!(groves.recipes.len(), count);
            for (i, label) in mesh.authored_cells.iter().enumerate() {
                assert_eq!(
                    *label == Some("northstar/glacier-verge"),
                    row == 4 && i % 5 < 4
                );
            }
        }
    }
}
