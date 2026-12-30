//! Cast iron benches share their paving with the rest of the sidewalk.
//! The model occupies only the two blocked northern quadrants.
use bevy::math::{IVec2, Vec3};
use crystal_render_api::northern_districts::city_bench;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::street_model::Front;
use crate::mesh::{GridGeometry, TerrainMeshData, housewares};
use crate::minnesota::frame_snow_cover;
use crate::model_storage::include_model;

const CITY: &str = "MnMinneapolis";
static BENCH: Front = Front::large(
    include_model!("models/northstar_furnishings/millbench.glb"),
    [32., 16.],
    12_000,
);

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &[bool],
) {
    if frame.map_id.as_ref() != CITY
        && !frame.source_regions.iter().any(|region| region.map_id.as_ref() == CITY)
    {
        return;
    }
    for (i, tile) in cells.iter().enumerate() {
        let first = &tile.source;
        if first.metatile_id != 0x8e || first.subtile_column != 0 || first.subtile_row != 0 {
            continue;
        }
        let (left, top) = (i % grid.width, i / grid.width);
        if left + 4 > grid.width || top + 4 > grid.height {
            continue;
        }
        let height = mesh.footing_heights[i];
        let complete = (0..16).all(|k| {
            let j = i + k / 4 * grid.width + k % 4;
            let t = cells[j];
            let s = &t.source;
            !claimed[j]
                && mesh.authored_cells[j].is_none()
                && mesh.footing_heights[j] == height
                && frame.scenery_map_at(t.column, t.row) == CITY
                && usize::from(s.subtile_column) == k % 4
                && usize::from(s.subtile_row) == k / 4
                && city_bench(
                    &s.tileset_id,
                    s.metatile_id,
                    s.subtile_column,
                    s.subtile_row,
                    s.tile_index,
                )
        });
        if !complete {
            continue;
        }
        let p = frame.scenery_grid_origin_at(tile.column, tile.row)
            + IVec2::new(left as i32 + 2, top as i32 + 1);
        let snow = frame_snow_cover(frame, CITY, p.as_vec2().to_array()) >= 0.5;
        let (west, _, _, south) = grid.bounds(left, top + 1);
        // Leave the ground unclaimed so the ordinary path finish continues
        // underneath the slats and across the two clear walking squares.
        BENCH.place_street(
            &mut mesh.solid,
            Vec3::new(west, height, south),
            housewares::unit(grid),
            snow,
        );
    }
}
