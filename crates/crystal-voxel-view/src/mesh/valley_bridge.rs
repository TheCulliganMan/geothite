use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

const MAP: &str = "MnR03C00R00";
const BANK: &str = "mn_outdoor_headwaters_stairs";
const OWNER: &str = "northstar/river-valley-limestone-span";

// Exact 96px source span. The 2D overlay's three block columns are
// 83 (rail/deck), 84 (deck/deck), 85 (deck/rail). All nine blocks
// use the same native raw lawn glyph except the two outer rail courses.
fn source(p: IVec2, block: u16, glyph: u16) -> Option<IVec2> {
    if !(36..48).contains(&p.x) || !(4..16).contains(&p.y) {
        return None;
    }
    let q = p - IVec2::new(36, 4);
    let expected = 0x83 + (q.x / 4) as u16;
    let raw = if q.x == 0 || q.x == 11 { 0x4a } else { 0x06 };
    (block == expected && glyph == raw).then_some(q)
}
fn stone(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    world: IVec2,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    c: [f32; 3],
) {
    let [w, e, n, s] = b;
    let nx = |x| w + (e - w) * (x - world.x as f32);
    let nz = |z| n + (s - n) * (z - world.y as f32);
    if x1 <= x0 || z1 <= z0 {
        return;
    }
    let uv = |x, z| [66000. + x, -80000. + z];
    append_quad_colors(
        mesh,
        [
            [nx(x0), 0., nz(z0)],
            [nx(x0), 0., nz(z1)],
            [nx(x1), 0., nz(z1)],
            [nx(x1), 0., nz(z0)],
        ],
        [0., 1., 0.],
        [uv(x0, z0), uv(x0, z1), uv(x1, z1), uv(x1, z0)],
        [[c[0], c[1], c[2], 1.]; 4],
    );
}
fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, winter: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let base = if winter {
        [0.77, 0.84, 0.87]
    } else {
        [0.62, 0.56, 0.44]
    };
    let joint = if winter {
        [0.55, 0.64, 0.67]
    } else {
        [0.35, 0.30, 0.24]
    };
    // Source artist's 18 by 12 pixel limestone courses. Continuous world
    // joints at 2.25×1.5 subtiles; each surface exactly fills its original
    // level walking panel, no texture atlas or disguised movement obstacle.
    let x = p.x as f32;
    let z = p.y as f32;
    let paint = |mesh: &mut SurfaceMeshData, a: f32, d: f32, c: f32, f: f32, ink| {
        stone(
            mesh,
            b,
            p,
            a.max(x),
            d.min(x + 1.),
            c.max(z),
            f.min(z + 1.),
            ink,
        );
    };
    for row in (z / 1.5).floor() as i32..=((z + 1.) / 1.5).floor() as i32 {
        let north = row as f32 * 1.5;
        let south = north + 1.5;
        let offset = if row % 2 == 0 { 0. } else { 1.125 };
        for col in ((x - offset) / 2.25).floor() as i32..=((x + 1. - offset) / 2.25).floor() as i32
        {
            let west = col as f32 * 2.25 + offset;
            let east = west + 2.25;
            let tone = 0.91 + 0.023 * (col * 5 + row * 7).rem_euclid(8) as f32;
            let ink = base.map(|c| c * tone);
            let bright = ink.map(|c| c * 1.11);
            let dim = ink.map(|c| c * 0.87);
            paint(mesh, west, east, north, north + 0.026, joint);
            paint(mesh, west, west + 0.026, north + 0.026, south, joint);
            paint(
                mesh,
                west + 0.026,
                east,
                north + 0.026,
                north + 0.060,
                bright,
            );
            paint(
                mesh,
                west + 0.026,
                east - 0.037,
                north + 0.060,
                south - 0.030,
                ink,
            );
            paint(mesh, east - 0.037, east, north + 0.060, south - 0.030, dim);
            paint(mesh, west + 0.026, east, south - 0.030, south, dim);
        }
    }
    let side = p.x.min(11 - p.x);
    if side > 1 {
        return;
    }
    let stone = if winter {
        [0.56, 0.66, 0.71]
    } else {
        [0.43, 0.40, 0.34]
    };
    let cap = if winter {
        [0.86, 0.94, 0.97]
    } else {
        [0.73, 0.67, 0.55]
    };
    let shadow = if winter {
        [0.46, 0.55, 0.60]
    } else {
        [0.28, 0.29, 0.28]
    };
    let xspan = |a: f32, d: f32| {
        if p.x < 6 {
            [w + u * a, w + u * d]
        } else {
            [e - u * d, e - u * a]
        }
    };
    let boxy = |out: &mut SurfaceMeshData,
                a: f32,
                d: f32,
                y: f32,
                h: f32,
                c: f32,
                f: f32,
                ink: [f32; 3]| {
        let [l, r] = xspan(a, d);
        super::modeled_interiors::architecture_box(
            out,
            [l, r, y * u, h * u, n + c * v, n + f * v],
            ink,
        );
    };
    if side == 1 {
        // Broad low coping remains within the inner half of the native
        // no-walk rail strip. Match the source's raised cap, not the deck.
        boxy(mesh, 0., 0.91, 0., 0.065, 0.015, 0.985, stone);
        boxy(mesh, 0.025, 0.95, 0.065, 0.125, 0.015, 0.985, cap);
        return;
    }
    // True stone parapet with recessed openings and separate pier blocks.
    // The outer silhouette is quiet and repeated, unlike a generic wall
    // billboard or a massive intrusive column over a walking square.
    boxy(mesh, 0.04, 0.90, 0., 0.18, 0., 1., stone);
    boxy(mesh, 0.09, 0.82, 0.64, 0.76, 0., 1., stone);
    boxy(mesh, 0.015, 0.93, 0.76, 0.86, 0., 1., cap);
    let pier = p.y % 3 == 0 || p.y == 11;
    if pier {
        boxy(mesh, 0.11, 0.83, 0.18, 0.74, 0.07, 0.54, stone);
        boxy(mesh, 0.025, 0.93, 0.86, 0.99, 0.01, 0.60, cap);
        boxy(mesh, 0.11, 0.83, 0.4, 0.44, 0.07, 0.54, shadow);
    } else {
        for z in [0.17, 0.63] {
            boxy(mesh, 0.26, 0.62, 0.18, 0.64, z, z + 0.18, stone);
            boxy(mesh, 0.20, 0.69, 0.21, 0.27, z - 0.04, z + 0.22, cap);
            boxy(mesh, 0.20, 0.69, 0.55, 0.61, z - 0.04, z + 0.22, cap);
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if mesh.authored_cells[index].is_some()
        || frame.scenery_map_at(t.column, t.row) != MAP
        || t.source.tileset_id.as_ref() != BANK
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    if t.source.subtile_column != p.x.rem_euclid(4) as u8
        || t.source.subtile_row != p.y.rem_euclid(4) as u8
    {
        return false;
    }
    let Some(local) = source(p, t.source.metatile_id, t.source.tile_index) else {
        return false;
    };
    let winter = crate::minnesota::frame_snow_cover(frame, MAP, [p.x as f32, p.y as f32]) >= 0.5;
    cell(
        &mut mesh.solid,
        g.bounds(index % g.width, index / g.width).into(),
        local,
        winter,
    );
    mesh.authored_cells[index] = Some(OWNER);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valley_exact_source_span_has_level_deck_and_parapet_only_in_rail_cells() {
        for snow in [false, true] {
            let (mut deck, mut rail) = (0, 0);
            for z in 4..16 {
                for x in 36..48 {
                    let p = IVec2::new(x, z);
                    let block = 0x83 + (x - 36) as u16 / 4;
                    let glyph = if x == 36 || x == 47 { 0x4a } else { 6 };
                    let q = source(p, block, glyph).unwrap();
                    assert!(source(p, block, glyph ^ 1).is_none());
                    assert!(source(p, block + 1, glyph).is_none());
                    let mut m = SurfaceMeshData::default();
                    cell(&mut m, [0., 8., 0., 8.], q, snow);
                    assert!(m.positions.iter().all(|p| p[0] >= -0.0001
                        && p[0] <= 8.0001
                        && p[2] >= -0.0001
                        && p[2] <= 8.0001
                        && p[1] >= 0.));
                    let mut floor_area = 0.;
                    for f in m.indices.chunks_exact(3) {
                        let tri = [0, 1, 2]
                            .map(|i| bevy::prelude::Vec3::from_array(m.positions[f[i] as usize]));
                        if tri.iter().all(|v| v.y == 0.) {
                            floor_area += (tri[1] - tri[0]).cross(tri[2] - tri[0]).length() * 0.5;
                        }
                    }
                    if (2..10).contains(&q.x) {
                        deck += 1;
                        assert!((floor_area - 64.).abs() < 0.005);
                        assert!(
                            m.positions.iter().all(|p| p[1] == 0.),
                            "native walking course remains level"
                        );
                    } else {
                        rail += 1;
                        assert!(m.positions.iter().any(|p| p[1] > 0.));
                    }
                }
            }
            assert_eq!((deck, rail), (96, 48));
        }
        assert!(source(IVec2::new(35, 4), 0x83, 6).is_none());
        assert!(source(IVec2::new(48, 15), 0x85, 6).is_none());
    }
}
