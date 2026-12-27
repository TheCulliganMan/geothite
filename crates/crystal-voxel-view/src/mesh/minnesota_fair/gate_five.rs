//! Two authentic Gate 5 entrances. Native ladder/warp logic is untouched;
//! only source-proven adjacent walls/signs and visible flat threshold finish change.
use crate::mesh::{
    GridGeometry, TerrainMeshData,
    minnesota_architecture::south_districts::mobility_authored::{self, Asset},
};
use crate::mesh::{append_solid_quad, fair_paving};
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
/// Exact native ladder course is a pedestrian threshold, not a raster sign
/// or missing texture. Accept even if the camera crops the adjacent posts.
fn threshold(owner: &str, family: &str, block: u16, pt: [i32; 2]) -> bool {
    profile(owner).is_some_and(|(a, ts, c)| {
        ts == family
            && c[1] == block
            && (a[0] + 4..a[0] + 8).contains(&pt[0])
            && (a[1]..a[1] + 4).contains(&pt[1])
    })
}

/// Preempt only the native Gate Five source artwork from generic live
/// trees/signs. Never reserve an unrelated border, ordinary floor or ride.
pub(in crate::mesh) fn gate_art(frame: &VisualWorldFrame, cell: &VisualTile) -> bool {
    let owner = frame.scenery_map_at(cell.column, cell.row);
    let Some((a, ts, c)) = profile(owner) else {
        return false;
    };
    let o = frame.scenery_grid_origin_at(cell.column, cell.row);
    let [x, z] = [
        o.x + cell.column as i32 - a[0],
        o.y + cell.row as i32 - a[1],
    ];
    (0..12).contains(&x)
        && (0..4).contains(&z)
        && cell.source.tileset_id.as_ref() == ts
        && cell.source.metatile_id == c[(x / 4) as usize]
        && i32::from(cell.source.subtile_column) == x % 4
        && i32::from(cell.source.subtile_row) == z
}

pub(in crate::mesh) fn append_thresholds(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    let mut count = 0;
    for (i, t) in cells.iter().enumerate() {
        let owner = frame.scenery_map_at(t.column, t.row);
        let o = frame.scenery_grid_origin_at(t.column, t.row);
        let pt = [o.x + t.column as i32, o.y + t.row as i32];
        if claimed[i]
            || reserved[i]
            || mesh.authored_cells[i].is_some()
            || !threshold(
                owner,
                t.source.tileset_id.as_ref(),
                t.source.metatile_id,
                pt,
            )
            || !gate_art(frame, t)
        {
            continue;
        }
        let [w, e, n, s]: [f32; 4] = grid.bounds(i % grid.width, i / grid.width).into();
        let first = mesh.solid.positions.len();
        // Weathered flush limestone courses with fine blue-gray joints lead
        // both real exit squares. No stair, curb,
        // collision or support-height change is supplied by this mesh.
        let joint = 0.045 * (s - n);
        let tone = if (pt[0] + pt[1]).rem_euclid(3) == 0 {
            [0.45, 0.48, 0.46, 1.]
        } else {
            [0.50, 0.53, 0.50, 1.]
        };
        append_solid_quad(
            &mut mesh.solid,
            [
                [w, 0., n],
                [w, 0., n + joint],
                [e, 0., n + joint],
                [e, 0., n],
            ],
            [0., 1., 0.],
            [0.33, 0.36, 0.35, 1.],
        );
        append_solid_quad(
            &mut mesh.solid,
            [
                [w, 0., n + joint],
                [w, 0., s],
                [e, 0., s],
                [e, 0., n + joint],
            ],
            [0., 1., 0.],
            tone,
        );
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            owner,
            [pt[0] as f32 + 0.5, pt[1] as f32 + 0.5],
        );
        fair_paving::winter_colors(&mut mesh.solid, first, snow, false);
        claimed[i] = true;
        mesh.authored_cells[i] = Some("northstar/fair-gate-threshold");
        count += 1;
    }
    if count > 0 {
        bevy::log::info!("northstar Gate Five limestone threshold: {count} source cells");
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
        bevy::log::info!("northstar dimensional Gate Five: {owner} {anchor:?}");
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
    fn threshold_accepts_only_exact_ladder_lanes() {
        assert!(threshold(
            "MnStateFairgrounds",
            "mn_state_fair_native",
            6,
            [184, 140]
        ));
        assert!(threshold(
            "MnStateFairgrounds",
            "mn_state_fair_native",
            6,
            [187, 143]
        ));
        assert!(threshold("MnStPaul", "kanto_glacier_rail", 5, [56, 0]));
        assert!(!threshold(
            "MnStateFairgrounds",
            "mn_state_fair_native",
            5,
            [184, 140]
        ));
        assert!(!threshold(
            "MnStateFairgrounds",
            "mn_state_fair_native",
            6,
            [188, 140]
        ));
    }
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
