//! Exact native St Cloud stone road crossing; preserve the original
//! FLOOR/WALL quadrants and every neighboring WATER cell.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad,
    modeled_exteriors::bridge_craft_block,
};
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};
const MAP: &str = "MnStCloud";
const BANK: &str = "mn_outdoor_modern_stairs_glacier_rail";
fn source(p: IVec2, b: u16, g: u16) -> Option<IVec2> {
    if !(44..52).contains(&p.x) || !(32..44).contains(&p.y) {
        return None;
    }
    let expected = if p.x < 48 { 0x44 } else { 0x46 };
    let glyph = if p.x == 44 || p.x == 51 { 74 } else { 6 };
    (b == expected && g == glyph).then_some(p - IVec2::new(44, 32))
}
fn rail(p: IVec2) -> bool {
    p.x < 2 || p.x >= 6
}
fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let unit = u.min(v);
    let stone = if snow {
        [0.76, 0.83, 0.86]
    } else {
        [0.62, 0.56, 0.45]
    };
    let cap = if snow {
        [0.88, 0.95, 0.98]
    } else {
        [0.73, 0.66, 0.55]
    };
    let mortar = if snow {
        [0.55, 0.63, 0.67]
    } else {
        [0.38, 0.34, 0.27]
    };
    let dark = [0.34, 0.32, 0.30];
    let brace = [0.45, 0.44, 0.40];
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
            0.018 * unit,
            ink,
            2.,
            unit,
        );
    };
    // Flat walk plane split into finished masonry courses rather than a
    // beige path quad. Mortar and exposed stone always meet at datum zero.
    let top = |out: &mut SurfaceMeshData, a: f32, d: f32, c: f32, f: f32, ink: [f32; 3]| {
        let [a, d, c, f] = [w + a * u, w + d * u, n + c * v, n + f * v];
        append_solid_quad(
            out,
            [[a, 0., c], [a, 0., f], [d, 0., f], [d, 0., c]],
            [0., 1., 0.],
            [ink[0], ink[1], ink[2], 1.],
        );
    };
    for j in 0..2 {
        let a = j as f32 * 0.5;
        let z = a + 0.5;
        let tint = 0.94 + 0.013 * (p.x * 3 + p.y * 7 + j * 5).rem_euclid(7) as f32;
        let side = if (p.y + j) % 2 == 0 { 0.45 } else { 0.70 };
        top(mesh, 0., 1., a, a + 0.025, mortar);
        top(mesh, 0., side, a + 0.025, z, stone.map(|c| c * tint));
        top(mesh, side, side + 0.016, a + 0.025, z, mortar);
        top(
            mesh,
            side + 0.016,
            1.,
            a + 0.025,
            z,
            stone.map(|c| c * (2. - tint)),
        );
    }
    boxy(mesh, 0., 1., -0.25, -0.004, 0., 1., dark);
    if !rail(p) {
        return;
    }
    if p.x != 0 && p.x != 7 {
        return;
    }
    let (a, d) = if p.x == 0 { (0.08, 0.62) } else { (0.38, 0.92) };
    boxy(mesh, a, d, 0., 0.22, 0., 1., brace);
    boxy(mesh, a + 0.06, d - 0.06, 0.22, 0.72, 0., 1., stone);
    boxy(mesh, a - 0.04, d + 0.04, 0.72, 0.90, 0., 1., cap);
    if p.y % 3 == 0 || p.y == 11 {
        let c = if p.y == 11 { 0.46 } else { 0.04 };
        boxy(mesh, a - 0.045, d + 0.045, 0., 1.02, c, c + 0.5, stone);
        boxy(mesh, a - 0.07, d + 0.07, 1.02, 1.14, c, c + 0.5, cap);
    }
    if p.y % 6 == 0 || p.y == 11 {
        boxy(mesh, a, d, -1.16, -0.25, 0.1, 0.8, brace);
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
        let Some(q) = source(p, src.metatile_id, src.tile_index) else {
            continue;
        };
        let snow = crate::minnesota::frame_snow_cover(frame, MAP, [p.x as f32, p.y as f32]) >= 0.5;
        cell(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            q,
            snow,
        );
        claimed[i] = true;
        mesh.authored_cells[i] = Some(if rail(q) {
            "northstar/stcloud-stone-parapet"
        } else {
            "northstar/stcloud-stone-deck"
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_stcloud_span_has_48_flat_deck_and_48_rail_cells() {
        let mut count = [0; 2];
        for y in 32..44 {
            for x in 44..52 {
                let p = IVec2::new(x, y);
                let b = if x < 48 { 0x44 } else { 0x46 };
                let g = if x == 44 || x == 51 { 74 } else { 6 };
                let q = source(p, b, g).unwrap();
                count[usize::from(rail(q))] += 1;
                assert!(source(p, b, g ^ 1).is_none());
                for snow in [false, true] {
                    let mut m = SurfaceMeshData::default();
                    cell(&mut m, [0., 1., 0., 1.], q, snow);
                    assert!(!m.positions.is_empty());
                    assert!(m.positions.iter().all(|v| v[0] >= -0.001
                        && v[0] <= 1.001
                        && v[2] >= -0.001
                        && v[2] <= 1.001));
                    if !rail(q) {
                        assert!(m.positions.iter().all(|v| v[1] <= 0.001));
                    }
                }
            }
        }
        assert_eq!(count, [48, 48]);
        assert!(source(IVec2::new(52, 32), 0x46, 6).is_none());
    }
}
