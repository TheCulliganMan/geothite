//! Physical west Voyageurs causeway. Match map, raw glyph, metatile and
//! subtile, then claim only the twelve original FLOOR/WALL blocks. This is
//! a bridge rendering, not an unapproved change to the native Surf graph.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, modeled_exteriors::bridge_craft_block,
    prairie_timber,
};
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};
const MAP: &str = "MnR20C00R00";
const BANK: &str = "mn_winter_tamarack";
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
fn structure(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let unit = u.min(v);
    let wood = [0.39, 0.22, 0.10];
    let dark = [0.25, 0.14, 0.07];
    let stone = [0.43, 0.45, 0.43];
    let cap = if snow {
        [0.78, 0.87, 0.91]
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
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    tiles: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    for (i, t) in tiles.iter().enumerate() {
        if claimed[i]
            || mesh.authored_cells[i].is_some()
            || frame.scenery_map_at(t.column, t.row) != MAP
            || t.source.tileset_id.as_ref() != BANK
        {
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
        let Some(local) = source(p, src.metatile_id, src.tile_index) else {
            continue;
        };
        let snow = crate::minnesota::frame_snow_cover(frame, MAP, [p.x as f32, p.y as f32]) >= 0.5;
        structure(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            local,
            snow,
        );
        claimed[i] = true;
        mesh.authored_cells[i] = Some(if is_rail(local) { RAIL } else { DECK });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
                    structure(&mut m, [0., 1., 0., 1.], q, snow);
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
