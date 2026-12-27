use super::{
    Course, GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame, drawing, fixture::Fixture,
};
use crate::{interior_models::Model, profile::SOURCE_TILE_HEIGHT};
use bevy::prelude::UVec2;
use std::sync::OnceLock;

// Only two complete all-WALL source blocks: the basalt/blue ice bank and
// recessed drain grille. The polar stops, actual ICE, exit and lit source
// lighthouses/crest remain exactly the host's original state.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    course: &Course,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    if frame.map_id.as_ref() != "MnDuluthGym"
        || frame.source_map_size_core_tiles != Some(UVec2::new(18, 20))
        || course.bank != "mn_gym_8_spotlight"
    {
        return;
    }
    static ROCK: OnceLock<Model> = OnceLock::new();
    static GRILLE: OnceLock<Model> = OnceLock::new();
    for (i, tile) in cells.iter().enumerate() {
        let (x, y) = (i % grid.width, i / grid.width);
        if x + 3 >= grid.width || y + 3 >= grid.height {
            continue;
        }
        let src = &tile.source;
        if src.subtile_column != 0 || src.subtile_row != 0 || !matches!(src.metatile_id, 5 | 6) {
            continue;
        }
        let (col, row) = (
            frame.grid_origin.x + x as i32,
            frame.grid_origin.y + y as i32,
        );
        if col < 0 || row < 0 || col % 4 != 0 || row % 4 != 0 || col + 3 >= 36 || row + 3 >= 40 {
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
        let q = [i, i + 2, i + 2 * grid.width, i + 2 * grid.width + 2];
        let motif = if src.metatile_id == 5 {
            "grille"
        } else {
            "frost"
        };
        if q.iter().any(|&p| {
            drawing(
                course,
                cells,
                claimed,
                [p, p + 1, p + grid.width, p + grid.width + 1],
            ) != Some(motif)
        }) {
            continue;
        }
        for (k, p) in q.into_iter().enumerate() {
            Fixture::new(
                mesh,
                grid,
                p,
                [col / 2 + (k % 2) as i32, row / 2 + (k / 2) as i32],
            )
            .picture([0., 16.], [0., 0.], [0., 16.]);
        }
        // The rear bank reads as a northern rock amphitheatre; side banks remain
        // moderate and the foreground is an intentionally low cutaway. Internal
        // chute dividers stay short so the actual next ice tile is always visible.
        let (model, height) = if src.metatile_id == 5 {
            (
                GRILLE.get_or_init(|| {
                    Model::parse(crate::model_storage::include_model!(
                        "models/northstar_furnishings/northstar_gym_ice_chute_grille.mesh.json"
                    ))
                    .expect("authored harbor grille")
                }),
                3.3,
            )
        } else {
            (
                ROCK.get_or_init(|| {
                    Model::parse(crate::model_storage::include_model!(
                        "models/northstar_furnishings/northstar_gym_ice_basalt_bank.mesh.json"
                    ))
                    .expect("authored harbor bank")
                }),
                if row == 0 {
                    24.
                } else if row >= 36 {
                    4.5
                } else if col == 0 || col >= 32 {
                    16.
                } else {
                    8.5
                },
            )
        };
        let start = mesh.solid.positions.len();
        let (w, _, n, _) = grid.bounds(x, y);
        let (_, e, _, s) = grid.bounds(x + 3, y + 3);
        model.append_fitted(
            &mut mesh.solid,
            [w, e, n, s],
            0.,
            height * grid.tile_height / SOURCE_TILE_HEIGHT,
        );
        if height > 8. {
            mesh.solid
                .cutaway_ranges
                .push(start..mesh.solid.positions.len());
        }
        for p in parts {
            claimed[p] = true;
            mesh.authored_cells[p] = Some("northstar/gym/harbor");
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
    fn harbor_architecture_owns_only_full_basalt_and_grille_not_any_ice_or_lit_control() {
        let course = super::super::COURSES
            .iter()
            .find(|c| c.map == "MnDuluthGym")
            .unwrap();
        let mut f = VisualWorldFrame {
            map_id: course.map.into(),
            source_map_size_core_tiles: Some(UVec2::new(18, 20)),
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
        for id in 0u16..=0x15 {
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
                let c: Vec<_> = tiles.iter().collect();
                append(&mut m, frame, course, &c, &g, &mut claimed);
                (m, claimed)
            };
            let owns = matches!(id, 5 | 6);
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
