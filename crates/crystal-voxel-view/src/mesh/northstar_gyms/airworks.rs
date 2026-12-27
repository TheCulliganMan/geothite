use super::{
    Course, GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame, drawing, fixture::Fixture,
};
use crate::{interior_models::Model, profile::SOURCE_TILE_HEIGHT};
use bevy::prelude::UVec2;
use std::sync::OnceLock;

// Complete St Cloud source wind plant, both original static assemblies and
// directly authenticated off/on first trainer fan-control states. The second
// trainer's asymmetric fan/lamp remains independent; no synthetic state.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    course: &Course,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    if frame.map_id.as_ref() != "MnStCloudGym"
        || frame.source_map_size_core_tiles != Some(UVec2::new(22, 18))
        || course.bank != "mn_gym_5_spotlight"
    {
        return;
    }
    static TURBINE: OnceLock<Model> = OnceLock::new();
    for (i, tile) in cells.iter().enumerate() {
        let (x, y) = (i % grid.width, i / grid.width);
        if x + 3 >= grid.width || y + 3 >= grid.height {
            continue;
        }
        let src = &tile.source;
        if src.subtile_column != 0
            || src.subtile_row != 0
            || !matches!(src.metatile_id, 0x04 | 0x07 | 0x12 | 0x13)
        {
            continue;
        }
        let (col, row) = (
            frame.grid_origin.x + x as i32,
            frame.grid_origin.y + y as i32,
        );
        if col < 0 || row < 0 || col % 4 != 0 || row % 4 != 0 || col + 3 >= 44 || row + 3 >= 36 {
            continue;
        }
        let parts = std::array::from_fn::<_, 16, _>(|k| i + (k / 4) * grid.width + k % 4);
        if parts.iter().any(|&p| {
            claimed[p]
                || mesh.authored_cells[p].is_some()
                || cells[p].source.metatile_id != src.metatile_id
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
        let qs = [i, i + 2, i + 2 * grid.width, i + 2 * grid.width + 2];
        let lower = if src.metatile_id == 0x07 {
            "vent"
        } else {
            "control"
        };
        if qs.iter().enumerate().any(|(q, &p)| {
            drawing(
                course,
                cells,
                claimed,
                [p, p + 1, p + grid.width, p + grid.width + 1],
            ) != Some(if q < 2 { "fan" } else { lower })
        }) {
            continue;
        }
        for (q, p) in qs.into_iter().enumerate() {
            let mut f = Fixture::new(
                mesh,
                grid,
                p,
                [col / 2 + (q % 2) as i32, row / 2 + (q / 2) as i32],
            );
            f.picture([0., 16.], [0., 0.], [0., 16.]);
        }
        let first_s = mesh.solid.positions.len();
        let first_t = mesh.textured.positions.len();
        let (w, _, n, _) = grid.bounds(x, y);
        let (_, e, _, s) = grid.bounds(x + 3, y + 3);
        TURBINE
            .get_or_init(|| {
                Model::parse(crate::model_storage::include_model!(
                    "models/northstar_furnishings/northstar_gym_airworks_turbine.mesh.json"
                ))
                .expect("authored airworks turbine")
            })
            .append_fitted(
                &mut mesh.solid,
                [w, e, n, s],
                0.,
                16. * grid.tile_height / SOURCE_TILE_HEIGHT,
            );
        // The two native lower control faces keep their live trainer status on
        // the raised service raceway; the rear fan no longer uses a stretched decal.
        if lower == "control" {
            for (q, p) in qs.into_iter().enumerate().skip(2) {
                let mut f = Fixture::new(mesh, grid, p, [col / 2 + (q % 2) as i32, row / 2 + 1]);
                f.inlay([4., 12.], [4.1, 10.7], [4.1, 14.], [3., 5., 13., 12.]);
            }
        }
        mesh.solid
            .cutaway_ranges
            .push(first_s..mesh.solid.positions.len());
        if first_t < mesh.textured.positions.len() {
            mesh.textured
                .cutaway_ranges
                .push(first_t..mesh.textured.positions.len());
        }
        for p in parts {
            claimed[p] = true;
            mesh.authored_cells[p] = Some("northstar/gym/airworks");
            // The exact replaced all-WALL block now has a level-zero authored
            // base; drop the old wall support without touching any walkable cell.
            mesh.footing_heights[p] = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::IVec2;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn airworks_turbo_owns_complete_native_machinery_but_not_air_crossings_or_live_lamps() {
        let course = super::super::COURSES
            .iter()
            .find(|c| c.map == "MnStCloudGym")
            .unwrap();
        let mut f = VisualWorldFrame {
            map_id: course.map.into(),
            source_map_size_core_tiles: Some(UVec2::new(22, 18)),
            grid_origin: IVec2::new(4, 4),
            ..Default::default()
        };
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for id in [
            0u16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0x12, 0x13, 0x14, 0x15, 0x16,
            0x17,
        ] {
            let qs = course.blocks[id as usize];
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
                        tile_index: qs[y / 2 * 2 + x / 2].1[y % 2 * 2 + x % 2] as u16,
                    },
                    texture: Default::default(),
                    animation_frames: None,
                    priority: false,
                }
            });
            let project = |frame: &VisualWorldFrame, tiles: &[VisualTile]| {
                let mut m = TerrainMeshData {
                    authored_cells: vec![None; 16],
                    footing_heights: vec![7.25; 16],
                    ..Default::default()
                };
                let mut claimed = vec![false; 16];
                let cells: Vec<_> = tiles.iter().collect();
                append(&mut m, frame, course, &cells, &g, &mut claimed);
                (m, claimed)
            };
            let owns = matches!(id, 0x04 | 0x07 | 0x12 | 0x13);
            let (m, claims) = project(&f, &tiles);
            assert_eq!(claims, [owns; 16]);
            assert_eq!(m.footing_heights, [if owns {0.} else {7.25}; 16]);
            if owns {
                assert!(m.solid.indices.len() > 1000);
                assert!(
                    m.solid.positions.iter().all(|p| p[0] >= -0.001
                        && p[0] <= 32.001
                        && p[2] >= -0.001
                        && p[2] <= 32.001)
                );
                f.boundary_warps = vec![IVec2::new(2, 2)].into();
                let (unchanged, refused) = project(&f, &tiles);
                assert!(!refused.iter().any(|b| *b));
                assert_eq!(unchanged.footing_heights,[7.25;16]);
                f.boundary_warps = Vec::new().into();
                tiles[3].source.tile_index = u16::MAX;
                let (unchanged, refused) = project(&f, &tiles);
                assert!(!refused.iter().any(|b| *b));
                assert_eq!(unchanged.footing_heights,[7.25;16]);
            }
        }
    }
}
