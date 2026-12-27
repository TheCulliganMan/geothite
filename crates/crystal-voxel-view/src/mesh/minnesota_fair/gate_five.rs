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
/// Regional visual-source projection aliases the exact same indexed art
/// to Johto/Kanto vocabulary before the mesher sees the cells. Verified
/// against both complete 16-glyph drawings and native collision quadrants:
/// Fair native 05 WALL => johto 05, 06 LADDER => johto 06 (all glyph 07);
/// St Paul native 13 WALL => kanto 13, 05 LADDER => kanto 05 (all glyph 4b).
fn family_matches(owner: &str, family: &str) -> bool {
    match owner {
        "MnStateFairgrounds" => matches!(family, "mn_state_fair_native" | "johto"),
        "MnStPaul" => matches!(family, "kanto_glacier_rail" | "kanto"),
        _ => false,
    }
}

/// Match actual projected source, not merely a ladder-looking floor color.
/// Exact local coordinates, source owner, metatile, phase and original glyph
/// are required for each cell. Never claim another tree, cellar or warp.
fn gate_cell(
    owner: &str,
    family: &str,
    block: u16,
    pt: [i32; 2],
    phase: [u8; 2],
    glyph: u16,
) -> bool {
    let Some((anchor, _, course)) = profile(owner) else {
        return false;
    };
    let [x, z] = [pt[0] - anchor[0], pt[1] - anchor[1]];
    if !family_matches(owner, family)
        || !(0..12).contains(&x)
        || !(0..4).contains(&z)
        || course[(x / 4) as usize] != block
        || phase != [(x % 4) as u8, z as u8]
    {
        return false;
    }
    let col = (x % 4) as u16;
    let expected = match (owner, block) {
        ("MnStateFairgrounds", 6) => 7,
        ("MnStateFairgrounds", 5) => [0x1e, 0x2e, 0x2e, 0x3e][z as usize] + col % 2,
        ("MnStPaul", 5) => 0x4b,
        ("MnStPaul", 0x13) => [0x2a, 0x3a, 0x2a, 0x3a][z as usize] + col % 2,
        _ => return false,
    };
    glyph == expected
}

/// Exact native ladder course is a pedestrian threshold, not a raster sign
/// or missing texture. Accept even if the camera crops the adjacent posts.
fn threshold(owner: &str, family: &str, block: u16, pt: [i32; 2]) -> bool {
    profile(owner).is_some_and(|(a, _, c)| {
        family_matches(owner, family)
            && c[1] == block
            && (a[0] + 4..a[0] + 8).contains(&pt[0])
            && (a[1]..a[1] + 4).contains(&pt[1])
    })
}

/// Preempt only the native Gate Five source artwork from generic live
/// trees/signs. Never reserve an unrelated border, ordinary floor or ride.
pub(in crate::mesh) fn gate_art(frame: &VisualWorldFrame, cell: &VisualTile) -> bool {
    let owner = frame.source_map_at(cell.column, cell.row);
    let o = frame.source_grid_origin_at(cell.column, cell.row);
    gate_cell(
        owner,
        cell.source.tileset_id.as_ref(),
        cell.source.metatile_id,
        [o.x + cell.column as i32, o.y + cell.row as i32],
        [cell.source.subtile_column, cell.source.subtile_row],
        cell.source.tile_index,
    )
}

pub(in crate::mesh) fn append_thresholds(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &mut [bool],
) {
    let mut count = 0;
    for (i, t) in cells.iter().enumerate() {
        let owner = frame.source_map_at(t.column, t.row);
        let o = frame.source_grid_origin_at(t.column, t.row);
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
        reserved[i] = true;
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
    reserved: &mut [bool],
) {
    for tile in cells {
        if tile.source.subtile_column != 0 || tile.source.subtile_row != 0 {
            continue;
        }
        let owner = frame.source_map_at(tile.column, tile.row);
        let Some((anchor, _, _)) = profile(owner) else {
            continue;
        };
        let origin = frame.source_grid_origin_at(tile.column, tile.row);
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
                frame.source_map_at(t.column, t.row) == owner
                    && gate_art(frame, t)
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
        let fade_start = mesh.solid.cutaway_ranges.len();
        if !mobility_authored::append(Asset::GateFive, &mut mesh.solid, grid, west, south, snow) {
            continue;
        }
        // Only the authored arch, sign, lettering and crest share this
        // ray-tested reveal. Piers and the flat native threshold remain
        // fully opaque, and the complete span returns when the ray clears.
        for range in mesh.solid.cutaway_ranges[fade_start..].iter().cloned() {
            mesh.coverage_fade_ranges.push(range.clone());
            mesh.depth_coverage_solid_ranges.push(range);
        }
        bevy::log::info!("northstar dimensional Gate Five: {owner} {anchor:?}");
        for y in 0..4 {
            for x in (0..4).chain(8..12) {
                let j = index(x, y);
                claimed[j] = true;
                // Both masks: the projected side wall is also an exact
                // Johto pine drawing seen by the later grove matcher.
                reserved[j] = true;
                mesh.authored_cells[j] = Some("northstar/fair-gate-five");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_projected_gate_drawings_match_both_donor_and_native_families() {
        for (map, family, donor, anchor, course, center) in [
            (
                "MnStateFairgrounds",
                "mn_state_fair_native",
                "johto",
                [180, 140],
                [5, 6, 5],
                7,
            ),
            (
                "MnStPaul",
                "kanto_glacier_rail",
                "kanto",
                [52, 0],
                [0x13, 5, 0x13],
                0x4b,
            ),
        ] {
            for row in 0..4 {
                for col in 0..12 {
                    let b = course[col / 4];
                    let phase = [(col % 4) as u8, row as u8];
                    let pt = [anchor[0] + col as i32, anchor[1] + row as i32];
                    let glyph = if col >= 4 && col < 8 {
                        center
                    } else if map == "MnStPaul" {
                        [0x2a, 0x3a, 0x2a, 0x3a][row] + (col % 2) as u16
                    } else {
                        [0x1e, 0x2e, 0x2e, 0x3e][row] + (col % 2) as u16
                    };
                    for f in [family, donor] {
                        assert!(gate_cell(map, f, b, pt, phase, glyph));
                        assert!(!gate_cell(map, f, b, pt, phase, glyph ^ 1));
                        assert!(!gate_cell(map, f, b, pt, [phase[0] ^ 1, phase[1]], glyph));
                        assert!(!gate_cell(map, f, b, pt.map(|v| v + 16), phase, glyph));
                    }
                    assert!(!gate_cell("Unrelated", donor, b, pt, phase, glyph));
                    assert!(!gate_cell(map, "foreign_sheet", b, pt, phase, glyph));
                }
            }
        }
    }
    #[test]
    fn projected_fair_gate_owns_pine_aliases_before_generic_groves() {
        use crate::mesh::{new_bark, shape_for_source, tests::{frame, source_with_tile}};
        let grid = GridGeometry {
            width: 20, height: 4, tile_width: 8., tile_height: 8.,
            origin_x: 0., origin_z: 0.,
        };
        // Exact projected gate, adjacent identical real pine and lawn donor.
        let mut view = frame(20, 4, (0usize..80).map(|i| {
            let (x, z) = (i % 20, i / 20);
            let (block, glyph) = match x {
                4..=7 => (6, 7),
                0..=15 => (5, [0x1e, 0x2e, 0x2e, 0x3e][z] + (x % 2) as u16),
                _ => (1, 5),
            };
            source_with_tile(block, (x % 4) as u8, z as u8, glyph)
        }).collect());
        view.map_id = "MnStateFairgrounds".into();
        view.grid_origin = bevy::prelude::IVec2::new(180, 140);
        let cells = view.tiles.iter().collect::<Vec<_>>();
        let shapes = cells.iter().map(|t| shape_for_source(&t.source)).collect::<Vec<_>>();
        let mut mesh = TerrainMeshData { authored_cells: vec![None; 80], ..Default::default() };
        let (mut buildings, mut scenery) = ([false; 80], [false; 80]);
        append_gate(&mut mesh, &view, &cells, &grid, &mut buildings, &mut scenery);
        assert_eq!(mesh.solid.cutaway_ranges.len(), 1);
        assert_eq!(mesh.coverage_fade_ranges, mesh.solid.cutaway_ranges);
        assert_eq!(mesh.depth_coverage_solid_ranges, mesh.solid.cutaway_ranges);
        let header = mesh.solid.cutaway_ranges[0].clone();
        append_thresholds(&mut mesh, &view, &cells, &grid, &mut buildings, &mut scenery);
        assert_eq!(mesh.solid.cutaway_ranges, vec![header.clone()]);
        assert!(header.end < mesh.solid.positions.len());
        for i in 0..80 {
            assert_eq!(buildings[i], i % 20 < 12);
            assert_eq!(scenery[i], i % 20 < 12);
            assert_eq!(mesh.authored_cells[i], match i % 20 {
                4..=7 => Some("northstar/fair-gate-threshold"),
                0..=11 => Some("northstar/fair-gate-five"),
                _ => None,
            });
        }
        let mut denied = 0;
        let mut accepted = 0;
        for p in new_bark::tree_placements("MnStateFairgrounds", &cells, &grid) {
            let claimed = new_bark::claim_grove(
                &mut mesh, &cells, &shapes, &grid, "MnStateFairgrounds", p,
                &mut scenery, [180, 140],
            ).is_some();
            if p.column < 12 {
                assert!(!claimed, "gate alias must not become a grove");
                denied += 1;
            } else {
                assert!(claimed, "real neighboring tree must remain a grove");
                accepted += 1;
            }
        }
        assert_eq!((denied, accepted), (4, 2));
    }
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
