//! Two authentic Gate 5 entrances. The native ladder/warp lane is never
//! claimed: only the original adjacent wall/sign cells are replaced.
use crate::mesh::{
    GridGeometry, TerrainMeshData,
    minnesota_architecture::south_districts::mobility_authored::{self, Asset},
};
use crystal_render_api::{VisualTile, VisualWorldFrame};

fn profile(owner: &str) -> Option<([i32; 2], &'static str, [u16; 3])> {
    // St Paul x28/29 y1 -> Fair x92/93 y69; return trigger y70.
    // These are 8px visual-cell coordinates of original three-block lots.
    match owner {
        "MnStPaul" => Some(([52, 0], "kanto_glacier_rail", [0x13, 0x05, 0x13])),
        "MnStateFairgrounds" => Some(([180, 140], "mn_state_fair_native", [0x05, 0x06, 0x05])),
        _ => None,
    }
}
pub(in crate::mesh) fn append_gate(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    for tile in cells {
        if tile.source.subtile_column != 0 || tile.source.subtile_row != 0 {
            continue;
        }
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let Some((anchor, family, course)) = profile(owner) else {
            continue;
        };
        let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
        if [origin.x + tile.column as i32, origin.y + tile.row as i32] != anchor {
            continue;
        }
        let (left, top) = (tile.column as usize, tile.row as usize);
        if left + 12 > grid.width || top + 4 > grid.height {
            continue;
        }
        let index = |x: usize, y: usize| (top + y) * grid.width + left + x;
        if !(0..4).all(|y| {
            (0..12).all(|x| {
                let j = index(x, y);
                let t = cells[j];
                let s = &t.source;
                frame.scenery_map_at(t.column, t.row) == owner
                    && s.tileset_id.as_ref() == family
                    && s.metatile_id == course[x / 4]
                    && usize::from(s.subtile_column) == x % 4
                    && usize::from(s.subtile_row) == y % 4
                    && ((4..8).contains(&x)
                        || (!claimed[j] && !reserved[j] && mesh.authored_cells[j].is_none()))
            })
        }) {
            continue;
        }
        let (west, _, _, _) = grid.bounds(left, top);
        let (_, _, _, south) = grid.bounds(left + 11, top + 3);
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            owner,
            [anchor[0] as f32 + 6., anchor[1] as f32 + 2.],
        ) >= 0.5;
        if !mobility_authored::append(Asset::GateFive, &mut mesh.solid, grid, west, south, snow) {
            continue;
        }
        // Deliberately no rigid cutaway covering the passage; the two
        // real posts and overhead lintel remain visible while walking.
        for y in 0..4 {
            for x in (0..4).chain(8..12) {
                let j = index(x, y);
                claimed[j] = true;
                mesh.authored_cells[j] = Some("northstar/fair-gate-five");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_profile_authenticates_exact_two_native_warp_courses() {
        assert_eq!(
            profile("MnStPaul"),
            Some(([52, 0], "kanto_glacier_rail", [0x13, 0x05, 0x13]))
        );
        assert_eq!(
            profile("MnStateFairgrounds"),
            Some(([180, 140], "mn_state_fair_native", [0x05, 0x06, 0x05]))
        );
        assert!(
            profile("MnR05C00R02").is_none(),
            "retired wooded entrance never qualifies"
        );
    }
}
