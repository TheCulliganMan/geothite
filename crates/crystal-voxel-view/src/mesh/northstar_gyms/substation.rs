use bevy::prelude::{IVec2, UVec2};
use std::sync::OnceLock;

use super::{
    Course, GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame, drawing, fixture::Fixture,
};
use crate::{interior_models::Model, profile::SOURCE_TILE_HEIGHT};

// Exact 32px native all-WALL equipment footprints from Minneapolis spotlight
// and interior-art, not a guessed collision rule. Live arcs, victory crest,
// lamps, lit/unlit switches, station plaques and walkable plates retain their
// original native path. Camera-incomplete equipment falls back to the
// existing independently authenticated quadrant renderer.
fn machinery(block: u16) -> Option<(&'static Model, f32)> {
    static TRANSFORMER: OnceLock<Model> = OnceLock::new();
    static EXHAUST: OnceLock<Model> = OnceLock::new();
    match block {
        0x09 | 0x0a | 0x0e => Some((
            TRANSFORMER.get_or_init(|| {
                Model::parse(crate::model_storage::include_model!(
                    "models/northstar_furnishings/northstar_gym_substation_transformer.mesh.json"
                ))
                .expect("authored substation transformer")
            }),
            22.,
        )),
        0x0f => Some((
            EXHAUST.get_or_init(|| {
                Model::parse(crate::model_storage::include_model!(
                    "models/northstar_furnishings/northstar_gym_substation_exhaust.mesh.json"
                ))
                .expect("authored substation exhaust")
            }),
            7.,
        )),
        _ => None,
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    course: &Course,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    if frame.map_id.as_ref() != "MnMinneapolisGym"
        || frame.source_map_size_core_tiles != Some(UVec2::new(18, 22))
        || course.bank != "mn_gym_3_spotlight"
    {
        return;
    }
    for (i, tile) in cells.iter().enumerate() {
        let (x, y) = (i % grid.width, i / grid.width);
        if x + 3 >= grid.width || y + 3 >= grid.height {
            continue;
        }
        let source = &tile.source;
        if source.subtile_column != 0 || source.subtile_row != 0 {
            continue;
        }
        let col = frame.grid_origin.x + x as i32;
        let row = frame.grid_origin.y + y as i32;
        if col < 0 || row < 0 || col % 4 != 0 || row % 4 != 0 || col + 3 >= 36 || row + 3 >= 44 {
            continue;
        }
        let Some((model, height)) = machinery(source.metatile_id) else {
            continue;
        };
        let parts = std::array::from_fn::<_, 16, _>(|k| i + (k / 4) * grid.width + k % 4);
        if parts.iter().any(|&p| {
            claimed[p]
                || mesh.authored_cells[p].is_some()
                || cells[p].source.metatile_id != source.metatile_id
                || cells[p].source.tileset_id.as_ref() != course.bank
        }) {
            continue;
        }
        if frame
            .boundary_warps
            .iter()
            .any(|p| (col / 2..col / 2 + 2).contains(&p.x) && (row / 2..row / 2 + 2).contains(&p.y))
        {
            continue;
        }
        let quadrants = [i, i + 2, i + 2 * grid.width, i + 2 * grid.width + 2];
        if quadrants.iter().any(|&p| {
            !drawing(
                course,
                cells,
                claimed,
                [p, p + 1, p + grid.width, p + grid.width + 1],
            )
            .is_some_and(|name| matches!(name, "cable" | "coil" | "vent"))
        }) {
            continue;
        }
        // Original artwork remains at the ground plane as a cutaway fallback;
        // no stretching the atlas over machine bodies. Actual slender model
        // status inlays below retain the live west/east transformer glints.
        for (q, p) in quadrants.into_iter().enumerate() {
            let mut fixture = Fixture::new(
                mesh,
                grid,
                p,
                [col / 2 + (q % 2) as i32, row / 2 + (q / 2) as i32],
            );
            fixture.picture([0., 16.], [0., 0.], [0., 16.]);
        }
        let start_solid = mesh.solid.positions.len();
        let start_textured = mesh.textured.positions.len();
        let (west, _, north, _) = grid.bounds(x, y);
        let (_, east, _, south) = grid.bounds(x + 3, y + 3);
        let factor = grid.tile_height / SOURCE_TILE_HEIGHT;
        model.append_fitted(
            &mut mesh.solid,
            [west, east, north, south],
            0.,
            height * factor,
        );
        if source.metatile_id != 0x0f {
            // Small physical status badge in each lower quadrant only, from
            // its exact source phase. Both independent circuit palettes survive.
            for (q, p) in quadrants.into_iter().enumerate().skip(2) {
                let mut f = Fixture::new(mesh, grid, p, [col / 2 + (q % 2) as i32, row / 2 + 1]);
                f.inlay([7., 12.], [6., 8.], [6., 12.], [5., 4., 10., 8.]);
            }
            mesh.solid
                .cutaway_ranges
                .push(start_solid..mesh.solid.positions.len());
            mesh.textured
                .cutaway_ranges
                .push(start_textured..mesh.textured.positions.len());
        }
        for p in parts {
            claimed[p] = true;
            mesh.authored_cells[p] = Some("northstar/gym/substation");
            // The exact replaced all-WALL block now has a level-zero authored
            // base; drop the old wall support without touching any walkable cell.
            mesh.footing_heights[p] = 0.;
        }
    }
}

// A connected physical rear wall on exactly the existing beam run. Preserve
// the actual current crest, dynamic status lamp, station and all player paths.
pub(super) fn rear_wall(f: &mut Fixture<'_>) {
    f.block([0., 16., 0., 28., 0., 4.], [0.10, 0.15, 0.23]);
    f.block([0., 16., 0., 2., 0., 10.], [0.22, 0.29, 0.35]);
    f.block([0., 16., 25., 28., 0., 6.], [0.29, 0.36, 0.44]);
    f.block([0., 16., 19., 20.2, 4., 5.], [0.73, 0.32, 0.14]);
    f.block([0., 16., 4., 5., 4., 5.], [0.30, 0.38, 0.44]);
    f.block([1., 15., 7., 17., 4., 4.5], [0.16, 0.24, 0.31]);
    for x in [2., 6., 10., 14.] {
        f.block([x, x + 0.7, 7.8, 16.2, 4.5, 5.], [0.29, 0.38, 0.43]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn minneapolis_substation_whole_static_footprint_and_live_exclusions() {
        let course = super::super::COURSES
            .iter()
            .find(|c| c.map == "MnMinneapolisGym")
            .unwrap();
        let mut frame = VisualWorldFrame {
            map_id: course.map.into(),
            source_map_size_core_tiles: Some(UVec2::new(18, 22)),
            grid_origin: IVec2::new(4, 4),
            ..Default::default()
        };
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for id in [
            0x09u16, 0x0a, 0x0e, 0x0f, 0x01, 0x02, 0x03, 0x14, 0x15, 0x16, 0x17, 0x0c, 0x1b, 0x1d,
        ] {
            let q = course.blocks[id as usize];
            let mut tiles = std::array::from_fn::<_, 16, _>(|i| {
                let x = i % 4;
                let y = i / 4;
                VisualTile {
                    column: x as u32,
                    row: y as u32,
                    source: VisualTileSource {
                        tileset_id: course.bank.into(),
                        metatile_id: id,
                        subtile_column: x as u8,
                        subtile_row: y as u8,
                        tile_index: q[y / 2 * 2 + x / 2].1[y % 2 * 2 + x % 2] as u16,
                    },
                    texture: Default::default(),
                    animation_frames: None,
                    priority: false,
                }
            });
            let project = |frame: &VisualWorldFrame, tiles: &[VisualTile]| {
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None; 16],
                    footing_heights: vec![7.25; 16],
                    ..Default::default()
                };
                let mut claimed = vec![false; 16];
                let refs: Vec<_> = tiles.iter().collect();
                append(&mut mesh, frame, course, &refs, &grid, &mut claimed);
                (mesh, claimed)
            };
            let (mesh, claimed) = project(&frame, &tiles);
            let static_hardware = matches!(id, 0x09 | 0x0a | 0x0e | 0x0f);
            assert_eq!(claimed, [static_hardware; 16]);
            assert_eq!(mesh.footing_heights, [if static_hardware {0.} else {7.25}; 16]);
            if static_hardware {
                assert!(mesh.solid.indices.len() > 1000);
                assert!(
                    mesh.solid.positions.iter().all(|p| p[0] >= -0.001
                        && p[0] <= 32.001
                        && p[2] >= -0.001
                        && p[2] <= 32.001)
                );
                frame.boundary_warps = vec![IVec2::new(2, 2)].into();
                let (unchanged, refused) = project(&frame, &tiles);
                assert!(!refused.iter().any(|b| *b));
                assert_eq!(unchanged.footing_heights,[7.25;16]);
                frame.boundary_warps = Vec::new().into();
                tiles[3].source.tile_index = u16::MAX;
                let (unchanged, refused) = project(&frame, &tiles);
                assert!(!refused.iter().any(|b| *b));
                assert_eq!(unchanged.footing_heights,[7.25;16]);
            }
        }
    }
}
