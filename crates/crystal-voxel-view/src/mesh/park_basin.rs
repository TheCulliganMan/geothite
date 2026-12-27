//! Route 4's two formal basins share the elevated native plaza. The source
//! painter reused water glyphs in nonwalkable ornamental border blocks; an
//! ordinary sea-level recess pulls them into artificial canyons. Fit only
//! those authenticated map cells after all native terrace and bank shaping.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, append_top, ice_ground, new_bark,
};
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::VisualWorldFrame;

const MAP: &str = "MnR04C00R00";
/// Temporary CPU-only ownership label on the sculpture's actual vertices.
/// Cleared before final shader/vertex publication.
pub(super) const SCULPTURE: [f32; 2] = [42971., 13517.];

fn point(frame: &VisualWorldFrame, t: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
}
fn basin(frame: &VisualWorldFrame, t: &VisualTile) -> Option<usize> {
    let s = &t.source;
    if frame.scenery_map_at(t.column, t.row) != MAP
        || !matches!(
            s.tileset_id.as_ref(),
            "park" | "mn_river_park" | "mn_live_water" | "mn_live_ice" | "mn_live_ice_hole"
        )
        || s.tile_index != 0x14
        || !matches!(
            s.metatile_id,
            0x07 | 0x08 | 0x09 | 0x0c | 0x0d | 0x40..=0x47
        )
    {
        return None;
    }
    let p = point(frame, t);
    if !(48..68).contains(&p.x) {
        return None;
    }
    if (12..36).contains(&p.y) {
        Some(0)
    } else if (40..56).contains(&p.y) {
        Some(1)
    } else {
        None
    }
}

fn plaza_level(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    mesh: &TerrainMeshData,
) -> Option<f32> {
    let mut heights = cells
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let p = point(frame, t);
            (frame.scenery_map_at(t.column, t.row) == MAP
                && (52..64).contains(&p.x)
                && (36..40).contains(&p.y)
                && matches!(t.source.tileset_id.as_ref(), "park" | "mn_river_park")
                && t.source.metatile_id == 1)
                .then(|| mesh.footing_heights.get(i).copied())
                .flatten()
                .filter(|h| h.is_finite())
        })
        .collect::<Vec<_>>();
    heights.sort_by(f32::total_cmp);
    (!heights.is_empty()).then(|| heights[heights.len() / 2])
}

fn remove_sampled_water(surface: &mut SurfaceMeshData, slots: &[Option<usize>], g: &GridGeometry) {
    let mut indices = Vec::with_capacity(surface.indices.len());
    for tri in surface.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let center = ids
            .map(|i| Vec3::from_array(surface.positions[i]))
            .into_iter()
            .sum::<Vec3>()
            / 3.;
        let sample = new_bark::sampled_cell(&ids.map(|i| surface.uvs[i]), g)
            .filter(|&i| slots.get(i).is_some_and(Option::is_some));
        // Imported atlas copies outside the actual basin are not its water.
        let match_local = sample.is_some_and(|i| {
            let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
            center.x >= w - g.tile_width
                && center.x <= e + g.tile_width
                && center.z >= n - g.tile_height
                && center.z <= s + g.tile_height
        });
        if !match_local {
            indices.extend_from_slice(tri);
        }
    }
    surface.indices = indices;
}
fn remove_old_ice(
    surface: &mut SurfaceMeshData,
    slots: &[Option<usize>],
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let mut indices = Vec::with_capacity(surface.indices.len());
    for tri in surface.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let p = ids.map(|i| Vec3::from_array(surface.positions[i]));
        let center = (p[0] + p[1] + p[2]) / 3.;
        let owner = new_bark::cell_at(g, center.x, center.z)
            .filter(|&i| slots.get(i).is_some_and(Option::is_some));
        let lake_ice = ids.iter().all(|&i| {
            let uv = surface.uvs[i];
            uv[0] > 90000. && (uv[1] / 100000.).round() == 11.
        });
        let hole = owner.is_some_and(|i| cells[i].source.tileset_id.as_ref() == "mn_live_ice_hole")
            && ids.iter().all(|&i| surface.normals[i][1] > 0.80);
        let keep_sculpture = ids.iter().any(|&i| surface.uvs[i] == SCULPTURE);
        if owner.is_none() || keep_sculpture || !(lake_ice || hole) {
            indices.extend_from_slice(tri);
        }
    }
    surface.indices = indices;
}

fn fit_sculpture(mesh: &mut TerrainMeshData, target: Option<f32>, unit: f32) {
    let bottom = mesh
        .solid
        .positions
        .iter()
        .zip(&mesh.solid.uvs)
        .filter(|(_, uv)| **uv == SCULPTURE)
        .map(|(p, _)| p[1])
        .fold(f32::INFINITY, f32::min);
    if !bottom.is_finite() {
        return;
    }
    let lift = target.map_or(0., |y| y - bottom - 0.025 * unit);
    for (p, uv) in mesh.solid.positions.iter_mut().zip(&mut mesh.solid.uvs) {
        if *uv == SCULPTURE {
            p[1] += lift;
            *uv = [0.; 2];
        }
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let unit = g.tile_width.min(g.tile_height);
    if cells.len() != g.width * g.height
        || !cells
            .iter()
            .any(|t| frame.scenery_map_at(t.column, t.row) == MAP)
    {
        fit_sculpture(mesh, None, unit);
        return;
    }
    let Some(plaza) = plaza_level(frame, cells, mesh) else {
        fit_sculpture(mesh, None, unit);
        return;
    };
    let mut slots = cells.iter().map(|t| basin(frame, t)).collect::<Vec<_>>();
    let mut donors = [None; 2];
    let mut frozen = [false; 2];
    for (i, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
            continue;
        };
        if matches!(
            cells[i].source.tileset_id.as_ref(),
            "mn_live_ice" | "mn_live_ice_hole"
        ) {
            frozen[b] = true;
        }
        if crate::cave_water::live_outdoor_water(cells[i], MAP) {
            donors[b] = Some(i);
        }
    }
    // A cropped alias with neither its actual water clock nor frozen marker
    // cannot authorize a substitute surface.
    for slot in &mut slots {
        if slot.is_some_and(|b| !frozen[b] && donors[b].is_none()) {
            *slot = None;
        }
    }
    if !slots.iter().any(Option::is_some) {
        fit_sculpture(mesh, None, unit);
        return;
    }
    let level = plaza - unit * 0.12;
    remove_sampled_water(&mut mesh.textured, &slots, g);
    remove_sampled_water(&mut mesh.animated_textured, &slots, g);
    remove_old_ice(&mut mesh.solid, &slots, cells, g);
    remove_old_ice(&mut mesh.animated_solid, &slots, cells, g);
    for (i, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
            continue;
        };
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        if frozen[b] {
            let points = [[w, level, n], [w, level, s], [e, level, s], [e, level, n]];
            let t = cells[i];
            let origin = frame.scenery_grid_origin_at(t.column, t.row).to_array();
            if t.source.tileset_id.as_ref() == "mn_live_ice_hole" {
                ice_ground::append_lake_hole(
                    &mut mesh.solid,
                    points,
                    g,
                    origin,
                    [t.source.subtile_column % 2, t.source.subtile_row % 2],
                );
            } else {
                ice_ground::append_lake(&mut mesh.solid, points, g, origin);
            }
        } else if let Some(donor) = donors[b] {
            let uv = g.uv(donor % g.width, donor / g.width);
            append_top(&mut mesh.animated_textured, [w, e, n, s], level, uv);
        }
        // Real swimmer/ice actor support follows the new visual sheet only
        // on native basin core cells. The authored blocked trim is unchanged.
        if cells[i].source.metatile_id == 7 {
            if let Some(height) = mesh.footing_heights.get_mut(i) {
                *height = level;
            }
        }
        // Narrow, low dressed limestone lip inside each exact wet-to-dry
        // contact. No overhang onto the public path or existing outer coping.
        for (dx, dz, bounds) in [
            (-1, 0, [w, w + unit * 0.075, n, s]),
            (1, 0, [e - unit * 0.075, e, n, s]),
            (0, -1, [w, e, n, n + unit * 0.075]),
            (0, 1, [w, e, s - unit * 0.075, s]),
        ] {
            let (x, z) = ((i % g.width) as isize + dx, (i / g.width) as isize + dz);
            if x < 0 || z < 0 || x >= g.width as isize || z >= g.height as isize {
                continue;
            }
            if slots[z as usize * g.width + x as usize].is_some() {
                continue;
            }
            let [a, b, c, d] = bounds;
            super::modeled_interiors::architecture_box(
                &mut mesh.solid,
                [a, b, level - unit * 0.04, level + unit * 0.027, c, d],
                [0.58, 0.53, 0.44],
            );
        }
    }
    fit_sculpture(
        mesh,
        slots.iter().any(|v| *v == Some(1)).then_some(level),
        unit,
    );
    if std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some() {
        eprintln!(
            "northstar shallow formal park basins: {} cells level={level} plaza={plaza} unit={unit}",
            slots.iter().filter(|v| v.is_some()).count()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn exact_park_basin_source_only_authorizes_native_water_glyphs_in_two_footprints() {
        let frame = VisualWorldFrame {
            map_id: MAP.into(),
            ..Default::default()
        };
        let mut t = super::super::tests::frame(
            1,
            1,
            vec![super::super::tests::source_with_tile(7, 0, 0, 0x14)],
        )
        .tiles
        .remove(0);
        t.source = VisualTileSource {
            tileset_id: "park".into(),
            metatile_id: 0x41,
            subtile_column: 1,
            subtile_row: 0,
            tile_index: 0x14,
        };
        t.column = 49;
        t.row = 24;
        assert_eq!(basin(&frame, &t), Some(0));
        t.row = 45;
        assert_eq!(basin(&frame, &t), Some(1));
        t.source.tile_index = 0x15;
        assert_eq!(basin(&frame, &t), None);
        t.source.tile_index = 0x14;
        t.column = 47;
        assert_eq!(basin(&frame, &t), None);
    }
}
