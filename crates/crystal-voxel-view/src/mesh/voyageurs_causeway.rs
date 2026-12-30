//! The Voyageurs causeway and the timber edges of the Headwaters boardwalk.
//! Both crossings have two blocked courses on either side of a dry lane.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, modeled_exteriors::bridge_craft_block,
    prairie_timber,
};
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};
const MAP: &str = "MnR20C00R00";
const BANK: &str = "mn_winter_tamarack";
const HEADWATERS: &str = "MnR14C00R00";
const HEADWATERS_EDGE: &str = "northstar/headwaters-boardwalk-rail";
const DECK: &str = "northstar/voyageurs-causeway-deck";
const RAIL: &str = "northstar/voyageurs-causeway-rail";
const NORTH: [u16; 16] = [32, 32, 32, 32, 48, 48, 48, 48, 6, 6, 6, 6, 6, 6, 6, 6];
const SOUTH: [u16; 16] = [6, 6, 6, 6, 6, 6, 6, 6, 32, 32, 32, 32, 48, 48, 48, 48];
fn source(p: IVec2, block: u16, glyph: u16) -> Option<IVec2> {
    if !(76..100).contains(&p.x) || !(80..88).contains(&p.y) {
        return None;
    }
    let (b, g) = if p.y < 84 {
        (0x82, NORTH)
    } else {
        (0x81, SOUTH)
    };
    (block == b && glyph == g[(p.y.rem_euclid(4) * 4 + p.x.rem_euclid(4)) as usize])
        .then_some(p - IVec2::new(76, 80))
}
fn is_rail(p: IVec2) -> bool {
    p.y < 2 || p.y >= 6
}
fn structure(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    p: IVec2,
    snow: bool,
    headwaters: bool,
) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let unit = u.min(v);
    let wood = [0.39, 0.22, 0.10];
    let dark = [0.25, 0.14, 0.07];
    let stone = [0.43, 0.45, 0.43];
    let cap = if snow {
        [0.78, 0.87, 0.91]
    } else if headwaters {
        [0.066, 0.207, 0.166]
    } else {
        [0.69, 0.45, 0.22]
    };
    let brace = if snow {
        [0.57, 0.63, 0.66]
    } else {
        [0.49, 0.30, 0.14]
    };
    // Every course is one level board plane; its thickness and joist
    // belong below datum, so neither actor height nor route changes.
    prairie_timber::cell(mesh, b, p, snow);
    let boxy = |out: &mut SurfaceMeshData,
                a: f32,
                d: f32,
                lo: f32,
                hi: f32,
                c: f32,
                f: f32,
                ink: [f32; 3]| {
        bridge_craft_block(
            out,
            [
                w + a * u,
                w + d * u,
                lo * unit,
                hi * unit,
                n + c * v,
                n + f * v,
            ],
            0.015 * unit,
            ink,
            3.,
            unit,
        );
    };
    boxy(mesh, 0., 1., -0.18, -0.005, 0., 1., dark);
    if !is_rail(p) {
        return;
    }
    let outer = p.y == 0 || p.y == 7;
    if !outer {
        return;
    }
    let (lo, hi) = if p.y == 0 { (0.14, 0.46) } else { (0.54, 0.86) };
    // True continuous guardrails and timber beams on the blocked edge,
    // with open spaces between posts and stone supports beneath the span.
    boxy(mesh, 0., 1., 0.22, 0.34, lo, hi, wood);
    boxy(mesh, 0., 1., 0.82, 0.98, lo, hi, brace);
    boxy(mesh, 0., 1., 0.98, 1.06, lo - 0.04, hi + 0.04, cap);
    if p.x % 4 == 0 || p.x == 23 {
        let post = if p.x == 23 { 0.60 } else { 0.08 };
        boxy(
            mesh,
            post,
            post + 0.31,
            -0.18,
            1.09,
            lo - 0.04,
            hi + 0.04,
            wood,
        );
        boxy(
            mesh,
            post - 0.025,
            post + 0.335,
            1.09,
            1.17,
            lo - 0.075,
            hi + 0.075,
            cap,
        );
        if headwaters {
            // Small bronze straps echo the plates at the walking surface.
            for z in [lo - 0.06, hi + 0.04] {
                boxy(mesh, post + 0.055, post + 0.255, 0.76, 1.07, z, z + 0.02, [0.60, 0.36, 0.10]);
            }
        }
    }
    if p.x % 8 == 0 || p.x == 23 {
        let end = if p.x == 23 {
            [0.48, 0.98]
        } else {
            [0.02, 0.52]
        };
        boxy(
            mesh,
            end[0],
            end[1],
            -1.15,
            -0.18,
            lo - 0.10,
            hi + 0.10,
            stone,
        );
        boxy(
            mesh,
            (end[0] - 0.02).max(0.),
            (end[1] + 0.02).min(1.),
            -0.30,
            -0.12,
            lo - 0.13,
            hi + 0.13,
            dark,
        );
    }
}
// Native round Headbutt trees sit on small source plots, not tall forest
// squares. Ground keeps the same regional shader and actual local phase.
fn landing_lawn(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let at = [
        [p.x as f32, p.y as f32],
        [p.x as f32, p.y as f32 + 1.],
        [p.x as f32 + 1., p.y as f32 + 1.],
        [p.x as f32 + 1., p.y as f32],
    ];
    super::append_quad_colors(
        mesh,
        [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
        [0., 1., 0.],
        at.map(|[x, z]| [66000. + x, -90000. + z]),
        at.map(|p| super::new_bark::regional_lawn_vertex(MAP, Some(snow), p)),
    );
}
fn landing_tree(mesh: &mut TerrainMeshData, b: [f32; 4], p: IVec2, unit: f32, snow: bool) {
    use crate::foliage::GroveFamily;
    let start = mesh.solid.positions.len();
    crate::foliage::append_family_grove(
        mesh,
        b,
        0.,
        unit,
        p.to_array(),
        [false; 4],
        GroveFamily::ParkBroadleaf,
    );
    // The mature park-tree mesh is genuinely rounded but its conventional
    // crown overhangs four tiles. Fit only this compact source's authored
    // crown to the two-glyph blocked footprint and preserve proper normals.
    let center = [(b[0] + b[1]) * 0.5, (b[2] + b[3]) * 0.5];
    let extent = mesh.solid.positions[start..]
        .iter()
        .fold([0.0f32; 3], |a, v| {
            [
                a[0].max((v[0] - center[0]).abs()),
                a[1].max(v[1]),
                a[2].max((v[2] - center[1]).abs()),
            ]
        });
    let scale = [
        unit * 0.91 / extent[0].max(unit * 0.01),
        unit * 2.05 / extent[1].max(unit * 0.01),
        unit * 0.91 / extent[2].max(unit * 0.01),
    ];
    for i in start..mesh.solid.positions.len() {
        let v = &mut mesh.solid.positions[i];
        v[0] = center[0] + (v[0] - center[0]) * scale[0];
        v[1] *= scale[1];
        v[2] = center[1] + (v[2] - center[1]) * scale[2];
        let n = mesh.solid.normals[i];
        mesh.solid.normals[i] =
            bevy::prelude::Vec3::new(n[0] / scale[0], n[1] / scale[1], n[2] / scale[2])
                .normalize_or_zero()
                .to_array();
    }
    if snow {
        // Compact evergreen round crowns collect snow on exposed upper
        // facets; trunk and undersides retain woodland pigment.
        for i in start..mesh.solid.positions.len() {
            let y = mesh.solid.positions[i][1];
            let ny = mesh.solid.normals[i][1];
            if y > unit * 0.25 && ny > 0.22 {
                let weight = (ny * 0.76).clamp(0., 0.76);
                for k in 0..3 {
                    mesh.solid.colors[i][k] =
                        mesh.solid.colors[i][k] * (1. - weight) + [0.82, 0.90, 0.94][k] * weight;
                }
            }
        }
    }
}
fn append_landing(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    tiles: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let valid = |t: &VisualTile| {
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        matches!(t.source.metatile_id, 0x5d | 0x61)
            && t.source.subtile_column == p.x.rem_euclid(4) as u8
            && t.source.subtile_row == p.y.rem_euclid(4) as u8
            && crystal_core::northstar::winter_scenery::causeway_native_source(
                frame.scenery_map_at(t.column, t.row),
                &t.source.tileset_id,
                p.x,
                p.y,
                t.source.metatile_id,
                t.source.tile_index,
            )
    };
    for (i, t) in tiles.iter().enumerate() {
        if claimed[i] || mesh.authored_cells[i].is_some() || !valid(t) {
            continue;
        }
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let snow = crate::minnesota::frame_snow_cover(frame, MAP, [p.x as f32, p.y as f32]) >= 0.5;
        if t.source.tile_index == 228 {
            landing_lawn(
                &mut mesh.solid,
                g.bounds(i % g.width, i / g.width).into(),
                p,
                snow,
            );
            claimed[i] = true;
            mesh.authored_cells[i] = Some("northstar/voyageurs-headbutt-lawn");
            continue;
        }
        if t.source.tile_index != 230 || i % g.width + 1 >= g.width || i / g.width + 1 >= g.height {
            continue;
        }
        let ids = [i, i + 1, i + g.width, i + g.width + 1];
        if !ids.iter().zip([230, 231, 234, 235]).all(|(&j, glyph)| {
            !claimed[j]
                && mesh.authored_cells[j].is_none()
                && valid(tiles[j])
                && tiles[j].source.tile_index == glyph
        }) {
            continue;
        }
        for (j, k) in ids.into_iter().zip(0..4) {
            let q = p + IVec2::new(k % 2, k / 2);
            landing_lawn(
                &mut mesh.solid,
                g.bounds(j % g.width, j / g.width).into(),
                q,
                snow,
            );
            claimed[j] = true;
            mesh.authored_cells[j] = Some("northstar/voyageurs-headbutt-crown");
        }
        let (w, _, n, _) = g.bounds(i % g.width, i / g.width);
        landing_tree(
            mesh,
            [w, w + 2. * g.tile_width, n, n + 2. * g.tile_height],
            p,
            g.tile_width.min(g.tile_height),
            snow,
        );
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    tiles: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    append_landing(mesh, frame, tiles, g, claimed);
    for (i, t) in tiles.iter().enumerate() {
        if claimed[i] || mesh.authored_cells[i].is_some() {
            continue;
        }
        let map = frame.scenery_map_at(t.column, t.row);
        if !matches!(map, MAP | HEADWATERS) {
            continue;
        }
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let src = &t.source;
        if src.subtile_column != p.x.rem_euclid(4) as u8
            || src.subtile_row != p.y.rem_euclid(4) as u8
        {
            continue;
        }
        let (local, owner) = if map == HEADWATERS {
            // The foreground posts carry priority in the flat drawing. Match
            // their actual layout here before generic fence placement. The
            // four dry rows remain the fitted atlas_promenade walking deck.
            let local = p - IVec2::new(84, 72);
            if !is_rail(local)
                || !crystal_core::northstar::winter_scenery::causeway_native_source(
                    map, &src.tileset_id, p.x, p.y, src.metatile_id, src.tile_index,
                )
            {
                continue;
            }
            (local, HEADWATERS_EDGE)
        } else {
            if src.tileset_id.as_ref() != BANK {
                continue;
            }
            let Some(local) = source(p, src.metatile_id, src.tile_index) else {
                continue;
            };
            (local, if is_rail(local) { RAIL } else { DECK })
        };
        // Reserve the sides of the boardwalk here. The shore fitter
        // lowers their outside corners into the river, so build the rigid
        // timber only when the finished planks have a known elevation.
        if map != HEADWATERS {
            let snow = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5;
            structure(
                &mut mesh.solid,
                g.bounds(i % g.width, i / g.width).into(),
                local,
                snow,
                false,
            );
        }
        claimed[i] = true;
        mesh.authored_cells[i] = Some(owner);
    }
}

/// Extend the finished deck height across its blocked outer rows. Reading
/// the elevation at the same column preserves the grade at both landings.
pub(super) fn finish_boardwalk(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    tiles: &[&VisualTile],
    g: &GridGeometry,
) {
    if frame.map_id.as_ref() != HEADWATERS
        && !frame.source_regions.iter().any(|r| r.map_id.as_ref() == HEADWATERS)
    {
        return;
    }
    for (i, &claim) in mesh.authored_cells.iter().enumerate() {
        if claim != Some(HEADWATERS_EDGE) {
            continue;
        }
        let tile = tiles[i];
        let p = frame.scenery_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let local = p - IVec2::new(84, 72);
        let row = i / g.width;
        let delta = local.y.clamp(2, 5) - local.y;
        let level = row.checked_add_signed(delta as isize)
            .filter(|&z| z < g.height)
            .map(|z| z * g.width + i % g.width)
            .filter(|&k| frame.scenery_map_at(tiles[k].column, tiles[k].row) == HEADWATERS)
            .and_then(|k| mesh.footing_heights.get(k).copied())
            .filter(|y| y.is_finite())
            .unwrap_or(0.);
        let first = mesh.solid.positions.len();
        let snow = crate::minnesota::frame_snow_cover(frame, HEADWATERS, p.as_vec2().to_array()) >= 0.5;
        structure(&mut mesh.solid, g.bounds(i % g.width, row).into(), local, snow, true);
        for point in &mut mesh.solid.positions[first..] {
            point[1] += level;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_landing_has_real_snowcap_and_stays_in_authentic_blocked_quadrant() {
        let mut clear = TerrainMeshData::default();
        let mut snow = TerrainMeshData::default();
        landing_tree(&mut clear, [0., 2., 0., 2.], IVec2::new(100, 80), 1., false);
        landing_tree(&mut snow, [0., 2., 0., 2.], IVec2::new(100, 80), 1., true);
        assert_eq!(clear.solid.positions, snow.solid.positions);
        assert!(
            clear.solid.positions.len() > 100
                && clear.solid.positions.iter().all(|p| p[0] >= 0.
                    && p[0] <= 2.
                    && p[2] >= 0.
                    && p[2] <= 2.
                    && p[1] <= 2.06)
        );
        assert_ne!(clear.solid.colors, snow.solid.colors);
        assert!(
            snow.solid
                .normals
                .iter()
                .all(|n| n.iter().all(|v| v.is_finite()))
        );
    }
    #[test]
    fn west_voyageurs_exact_192_native_cells_have_flat_deck_and_blocked_rail_supports() {
        let mut roles = [0, 0];
        for y in 80..88 {
            for x in 76..100 {
                let p = IVec2::new(x, y);
                let (b, g) = if y < 84 { (0x82, NORTH) } else { (0x81, SOUTH) };
                let glyph = g[(y % 4 * 4 + x % 4) as usize];
                let q = source(p, b, glyph).unwrap();
                assert!(source(p, b, glyph ^ 1).is_none());
                assert!(source(p, b ^ 1, glyph).is_none());
                roles[usize::from(is_rail(q))] += 1;
                for snow in [false, true] {
                    let mut m = SurfaceMeshData::default();
                    structure(&mut m, [0., 1., 0., 1.], q, snow, false);
                    assert!(!m.positions.is_empty());
                    assert!(m.positions.iter().all(|v| v[0] >= -0.001
                        && v[0] <= 1.001
                        && v[2] >= -0.001
                        && v[2] <= 1.001));
                    if !is_rail(q) {
                        assert!(m.positions.iter().all(|v| v[1] <= 0.001));
                    }
                }
            }
        }
        assert_eq!(roles, [96, 96]);
        assert!(source(IVec2::new(100, 82), 0x82, 6).is_none());
    }
}
