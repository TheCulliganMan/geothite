//! The Moorhead riverwalk and the Red River Co-op press south of the
//! Mart. The west end of the press is the live service point.

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::street_model::{self, Front};
use crate::mesh::{GridGeometry, TerrainMeshData, append_top, housewares};
use crate::minnesota;
use crate::model_storage::include_model;

static PRESS: Front = Front::large(
    include_model!("models/northstar_furnishings/redriverpress.glb"),
    [64., 32.],
    49_000,
);

static GUARD: Front = Front::large(
    include_model!("models/northstar_furnishings/riverguard.glb"),
    [8., 32.],
    20_000,
);

/// Follow the river rail through the old town and the grain yard. Only
/// the original $44 stripes carry ironwork. The River Access lane and
/// the trees between the two districts interrupt the run naturally.
pub(in crate::mesh) fn promenade(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    if frame.map_id.as_ref() != "MnMoorhead"
        && !frame.source_regions.iter().any(|r| r.map_id.as_ref() == "MnMoorhead")
    {
        return;
    }
    for (i, t) in cells.iter().enumerate() {
        let stripe = &t.source;
        if stripe.metatile_id != 0x44 || stripe.subtile_column != 0 || stripe.subtile_row != 0 {
            continue;
        }
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let (col, row) = (i % grid.width, i / grid.width);
        if p.x != 20 || col + 2 > grid.width || row + 4 > grid.height {
            continue;
        }
        let valid = (0..4).all(|z| {
            let index = i + z * grid.width;
            !claimed[index] && mesh.authored_cells[index].is_none()
                && [0x4a, 0x06].into_iter().enumerate().all(|(x, glyph)| {
                    let tile = cells[index + x];
                    let s = &tile.source;
                    frame.scenery_map_at(tile.column, tile.row) == "MnMoorhead"
                        && s.tileset_id.as_ref() == "johto_modern"
                        && s.metatile_id == 0x44
                        && s.subtile_column as usize == x
                        && s.subtile_row as usize == z
                        && s.tile_index == glyph
                })
        });
        if !valid {
            continue;
        }
        let (west, _, _, south) = grid.bounds(col, row + 3);
        let snow = minnesota::frame_snow_cover(frame, "MnMoorhead", p.as_vec2().to_array()) >= 0.5;
        if !GUARD.place_street(
            &mut mesh.solid,
            Vec3::new(west, 0., south),
            housewares::unit(grid),
            snow,
        ) {
            continue;
        }
        for z in 0..4 {
            let index = i + z * grid.width;
            claimed[index] = true;
            mesh.authored_cells[index] = Some("northstar/river-guard");
            append_top(
                &mut mesh.textured,
                grid.bounds(col, row + z).into(),
                0.,
                grid.uv(col + 1, row + z),
            );
        }
    }
}

pub(in crate::mesh) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    let local = |t: &VisualTile| {
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
    };
    let Some(start) = cells.iter().position(|t| {
        t.source.metatile_id == 0x80
            && t.source.tileset_id.as_ref() == "johto_modern"
            && frame.scenery_map_at(t.column, t.row) == "MnMoorhead"
            && local(t) == IVec2::new(44, 32)
    }) else {
        return;
    };
    let (col, row) = (start % grid.width, start / grid.width);
    if col + 8 > grid.width || row + 4 > grid.height {
        return;
    }
    let bed = (0..32).map(|j| (start + j / 8 * grid.width + j % 8, j % 8, j / 8));
    if bed.clone().any(|(i, x, z)| {
        let tile = cells[i];
        let s = &tile.source;
        claimed[i]
            || reserved[i]
            || mesh.authored_cells[i].is_some()
            || frame.scenery_map_at(tile.column, tile.row) != "MnMoorhead"
            || s.tileset_id.as_ref() != "johto_modern"
            || s.metatile_id != 0x80 + (x / 4) as u16
            || usize::from(s.subtile_column) != x % 4
            || usize::from(s.subtile_row) != z
    }) {
        return;
    }
    let Some(lawn) = cells.iter().position(|t| {
        t.source.tileset_id.as_ref() == "johto_modern"
            && t.source.metatile_id == 0
            && t.source.tile_index == 0
            && frame.scenery_map_at(t.column, t.row) == "MnMoorhead"
    }) else {
        return;
    };
    let Some(parts) = PRESS.parts() else { return };
    let (Some(driver), Some(pinion), Some(die)) =
        (parts.get("Flywheel"), parts.get("Pinion"), parts.get("Die"))
    else {
        return;
    };
    let (west, _, _, south) = grid.bounds(col, row + 3);
    let anchor = Vec3::new(west, 0., south);
    let unit = housewares::unit(grid);
    let snow = minnesota::frame_snow_cover(frame, "MnMoorhead", [48., 34.]) >= 0.5;
    if !PRESS.place_street(&mut mesh.solid, anchor, unit, snow) {
        return;
    }

    // The existing 20:12 mill drive matches the two pitch circles. The
    // crank pin drives the sliding die in the same vertex/shadow passes.
    street_model::axle(&mut mesh.solid, driver, anchor, unit, [31.938, 23.322], 86_757.);
    street_model::axle(&mut mesh.solid, pinion, anchor, unit, [43.138, 23.322], 86_749.);
    die.append(&mut mesh.solid, anchor, unit, Quat::IDENTITY, |_, _, ink, _| {
        (ink, [86_766., 2.019])
    });
    for (i, x, z) in bed {
        claimed[i] = true;
        mesh.authored_cells[i] = Some("northstar/red-river-press");
        append_top(
            &mut mesh.textured,
            grid.bounds(col + x, row + z).into(),
            0.,
            grid.uv(lawn % grid.width, lawn / grid.width),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};

    const GRID: GridGeometry = GridGeometry {
        width: 4,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };

    #[test]
    fn apricorn_press_respects_the_whole_plot_and_the_reading_square() {
        let mut view = frame(
            9,
            4,
            (0..36)
                .map(|i| {
                    let x = i % 9;
                    let id = match x {
                        0..=3 => 0x80,
                        4..=7 => 0x81,
                        _ => 0,
                    };
                    let mut tile = source_with_tile(id, x % 4, i / 9, 0);
                    tile.tileset_id = "johto_modern".into();
                    tile
                })
                .collect(),
        );
        view.map_id = "MnMoorhead".into();
        view.grid_origin = IVec2::new(44, 32);
        let grid = GridGeometry { width: 9, ..GRID };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 36],
            ..Default::default()
        };
        let mut claims = [false; 36];
        let cells = view.tiles.iter().collect::<Vec<_>>();
        let mut reserved = [false; 36];
        reserved[34] = true;
        append(&mut mesh, &view, &cells, &grid, &mut claims, &reserved);
        assert!(mesh.solid.positions.is_empty());
        reserved[34] = false;
        append(&mut mesh, &view, &cells, &grid, &mut claims, &reserved);
        assert_eq!(mesh.textured.quad_count(), 32);
        for role in [86_749., 86_757., 86_766.] {
            assert!(mesh.solid.uvs.iter().any(|uv| uv[0] == role));
        }
        assert!(
            claims
                .iter()
                .enumerate()
                .all(|(i, &taken)| taken == (i % 9 < 8))
        );
        assert!(mesh.solid.positions.iter().all(|&[x, y, z]| x > 0.
            && x < 64.
            && y >= 0.
            && z > 0.
            && z < 32.));
        assert!(
            mesh.solid
                .positions
                .iter()
                .any(|&[x, y, z]| x < 16. && z < 16. && y > 16.)
        );
    }
}
