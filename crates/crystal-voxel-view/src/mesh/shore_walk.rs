//! The rail and deck form one piece at the native walking datum. Avoid
//! borrowing isolated fence posts off the neighboring Johto wall sheet.
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTerraceDatum, VisualTile, VisualWorldFrame, shore_walk::Course};

use super::housewares::{self, Suite};
use super::{GridGeometry, TerraceSourceRegion, TerrainMeshData};

pub(super) struct Walk {
    start: usize,
    course: Course,
    snow: bool,
    dark: bool,
}

fn indices(start: usize, width: usize) -> impl Iterator<Item = usize> {
    (0..4).flat_map(move |row| {
        let at = start + row * width;
        at..at + 12
    })
}

/// The two long planks in each row, their fasteners and the underlying
/// stringer have different vertex spacing. A bank that slopes sideways
/// toward open water bends them through one another. Seat each complete
/// span on a single plane through the two trail landings, including the
/// shared dry corners, before either the mesh or a walker samples it.
pub(super) fn level_decks(
    regions: &[TerraceSourceRegion],
    datum: &mut Option<Arc<VisualTerraceDatum>>,
) {
    let Some(datum) = datum else { return };
    for region in regions {
        if crate::minnesota::chunk(&region.map) != Some("MnR11") {
            continue;
        }
        let Some(&(origin, _, _)) = region.cells.first() else { continue };
        let width = region.cells.iter().take_while(|(p, _, _)| p.y == origin.y).count();
        for (start, (at, s, _)) in region.cells.iter().enumerate() {
            if !matches!(s.metatile_id, 0x85 | 0x48) || s.subtile_column != 0
                || s.subtile_row != 0 || start % width + 12 > width
            {
                continue;
            }
            let p = *at - origin;
            let Some((course, 0)) = Course::at(
                &region.map, &s.tileset_id, p.x, p.y, s.metatile_id, s.tile_index,
            ) else { continue };
            let valid = indices(start, width).enumerate().all(|(k, i)| {
                let x = k % 12;
                let q = p + IVec2::new(x as i32, (k / 12) as i32);
                region.cells.get(i).is_some_and(|(pos, source, _)| {
                    *pos == origin + q && Course::at(
                        &region.map, &source.tileset_id, q.x, q.y,
                        source.metatile_id, source.tile_index,
                    ) == Some((course, x))
                })
            });
            let offset = *at - datum.origin;
            if !valid || offset.min_element() < 0
                || (offset + IVec2::new(12, 4)).cmpgt(datum.size.as_ivec2()).any()
            {
                continue;
            }
            let size = datum.size;
            let stride = size.x as usize;
            let center = offset.y as usize * stride + offset.x as usize + 6;
            let north = datum.levels[center][0];
            let south = datum.levels[center + 3 * stride][1];
            let levels = Arc::make_mut(&mut Arc::make_mut(datum).levels);
            for z in -1..=4 {
                for x in -1..=12 {
                    let q = p + IVec2::new(x, z);
                    if q.min_element() < 0 || q.x as usize >= width {
                        continue;
                    }
                    let Some((pos, source, _)) = region.cells.get(q.y as usize * width + q.x as usize)
                    else { continue };
                    if *pos != origin + q || super::terraces::water_owns_height(source) {
                        continue;
                    }
                    let cell = offset + IVec2::new(x, z);
                    if cell.min_element() < 0 || cell.as_uvec2().cmpge(size).any() {
                        continue;
                    }
                    let index = cell.y as usize * stride + cell.x as usize;
                    let corners = [(x, z), (x, z + 1), (x + 1, z + 1), (x + 1, z)];
                    for (h, (cx, cz)) in levels[index].iter_mut().zip(corners) {
                        if (0..=12).contains(&cx) && (0..=4).contains(&cz) {
                            *h = north + (south - north) * (cz as f32 * 0.25);
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn reserve(
    frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry, reserved: &mut [bool],
) -> Vec<Walk> {
    let mut result = Vec::new();
    for (start, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if !matches!(s.metatile_id, 0x85 | 0x48) || s.subtile_column != 0 || s.subtile_row != 0
            || start % g.width + 12 > g.width || start / g.width + 4 > g.height
        {
            continue;
        }
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
        let p = origin + IVec2::new(tile.column as i32, tile.row as i32);
        let Some((course, 0)) = Course::at(
            owner, &s.tileset_id, p.x, p.y, s.metatile_id, s.tile_index,
        ) else { continue };
        let valid = indices(start, g.width).enumerate().all(|(k, i)| {
            let t = cells[i];
            let s = &t.source;
            let (x, y) = (k % 12, k / 12);
            !reserved[i] && frame.scenery_map_at(t.column, t.row) == owner
                && frame.scenery_grid_origin_at(t.column, t.row) == origin
                && s.subtile_column == (x % 4) as u8 && s.subtile_row == y as u8
                && Course::at(owner, &s.tileset_id, p.x + x as i32, p.y + y as i32,
                    s.metatile_id, s.tile_index) == Some((course, x))
        });
        let snow = crate::minnesota::frame_snow_cover(frame, owner, p.as_vec2().to_array()) >= 0.5;
        if !valid || !["Bays", "Plates", "Pylon", "Truss"].iter().all(|n| Suite::Steelspan.has(n))
            || snow && !(Suite::Steelspan.has("PylonSnow") && Suite::Steelspan.has("TrussSnow"))
        {
            continue;
        }
        for i in indices(start, g.width) {
            reserved[i] = true;
        }
        result.push(Walk { start, course, snow, dark: ((p.x + p.y) / 4) % 2 == 0 });
    }
    result
}

pub(super) fn append(
    mesh: &mut TerrainMeshData, grid: &GridGeometry, walks: &[Walk], claimed: &mut [bool],
) {
    let unit = housewares::unit(grid);
    for walk in walks {
        let left = walk.start % grid.width;
        let top = walk.start / grid.width;
        let (x, _, z, _) = grid.bounds(left + 6, top + 2);
        let center = Vec3::new(x, 0., z);
        let first = mesh.solid.positions.len();
        let deck = if walk.dark { "Bays" } else { "Plates" };
        Suite::Steelspan.attach(&mut mesh.solid, deck, center, unit, Quat::IDENTITY);
        if walk.snow {
            // Drift against the kickplates. The tread stays mostly clear.
            for i in first..mesh.solid.positions.len() {
                let [x, y, _] = mesh.solid.positions[i];
                if mesh.solid.normals[i][1] < 0.7 || y < -unit.y * 0.2 {
                    continue;
                }
                let edge = ((x - center.x).abs() / unit.x - 26.).max(0.);
                let weight = (0.15 + 0.054 * edge).min(0.93);
                for (channel, tint) in mesh.solid.colors[i].iter_mut().zip([0.77, 0.86, 0.95]) {
                    *channel += (tint - *channel) * weight;
                }
            }
        }

        let mut part = |post: bool, dx, dz, angle, span| {
            let at = center + unit * Vec3::new(dx, 0., dz);
            let scale = unit * Vec3::new(span / 32., 1., 1.);
            let turn = Quat::from_rotation_y(angle);
            let (body, cap) = if post { ("Pylon", "PylonSnow") } else { ("Truss", "TrussSnow") };
            Suite::Steelspan.attach(&mut mesh.solid, body, at, scale, turn);
            if walk.snow {
                Suite::Steelspan.attach(&mut mesh.solid, cap, at, scale, turn);
            }
        };
        let (north, south) = match walk.course {
            Course::North => (-12.48, 16.),
            Course::South => (-16., 12.48),
            Course::Overlook => (-12.48, 9.),
            Course::Crossing => (-12.48, 12.48),
        };
        for side in [-41.947, 41.947] {
            part(false, side, (north + south) * 0.5, FRAC_PI_2, south - north);
            if walk.course != Course::South {
                part(true, side, north, 0., 32.);
            }
            part(true, side, south, 0., 32.);
        }
        if walk.course == Course::Overlook {
            for dx in [-27.965, 0., 27.965] {
                part(false, dx, south, 0., 27.965);
            }
            for dx in [-13.982, 13.982] {
                part(true, dx, south, 0., 32.);
            }
        }
        for i in indices(walk.start, grid.width) {
            claimed[i] = true;
        }
        super::mark_authored_rect(mesh, grid, [left, top, 12, 4], "northstar/shore-walk");
    }
}
