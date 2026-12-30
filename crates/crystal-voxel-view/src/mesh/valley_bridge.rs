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
    deck_cell(p - IVec2::new(36, 4), block, glyph)
}

fn deck_cell(q: IVec2, block: u16, glyph: u16) -> Option<IVec2> {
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
// Route 5 has a much shorter compacted deck. Only the outer 8px
// on each side carry the wrought iron rails. Join them along the road
// and break the supports at the same stations across the stream.
fn footbridge(out: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let unit = e - w;
    let (x, z) = (p.x as f32, p.y as f32);
    let bed = if snow { [0.713, 0.818, 0.89] } else { [0.533, 0.425, 0.299] };
    let seed = super::new_bark::lattice(p.x - 15, p.y + 7);
    stone(out, b, p, x, x + 1., z, z + 1., bed.map(|c| c * (0.984 + 0.032 * seed)));
    if p.x != 0 && p.x != 11 {
        // Tie the gravel to the two abutments. A narrow course of
        // limestone setts runs between the posts, flush with the walk.
        if matches!(p.y, 0 | 3) {
            let dz = s - n;
            let edge = if p.y == 0 { n } else { s - 0.32 * dz };
            let top = if snow { [0.82, 0.88, 0.91] } else { [0.46, 0.39, 0.302] };
            let ink = top.map(|c| c * (0.87 + seed * 0.25));
            super::modeled_exteriors::bridge_craft_block(
                out,
                [w, e, -0.054 * unit, 0.024 * unit, edge, edge + 0.32 * dz],
                unit * 0.024,
                ink,
                -1.,
                unit,
            );
        }
        // Small flecks of aggregate in the same dry road, without
        // joints across the walk or ridges against a character's feet.
        let gravel = |out: &mut SurfaceMeshData, u: f32, v: f32, size: f32, tone: f32| {
            let i = out.positions.len();
            stone(out, b, p, x + u, x + u + size, z + v, z + v + 0.054, bed.map(|c| tone * c));
            for vertex in &mut out.positions[i..] {
                vertex[1] += 0.006 * unit;
            }
        };
        let grit = super::new_bark::lattice(p.x + 32, p.y - 24);
        gravel(out, seed * 0.76, grit * 0.87, 0.065 + 0.09 * grit, 0.72);
        gravel(out, 0.88 - grit * 0.75, seed * 0.83, 0.086, 1.12);
        return;
    }

    let mid = (w + e) * 0.5;
    let iron = [0.057, 0.084, 0.106];
    let rim = [0.158, 0.227, 0.239];
    let cap = if snow { [0.85, 0.92, 0.96] } else { rim };
    let mut bar = |half: f32, bottom: f32, top: f32, a: f32, d: f32, ink| {
        let edge = half * unit;
        let bounds = [
            mid - edge, mid + edge, bottom * unit, top * unit,
            n + a * (s - n), n + d * (s - n),
        ];
        super::modeled_exteriors::bridge_craft_block(out, bounds, unit * 0.029, ink, -1., unit);
    };
    bar(0.418, -0.06, 0.143, 0., 1., [0.323, 0.289, 0.246]);
    bar(0.448, 0.143, 0.211, 0., 1., if snow { cap } else { bed });
    bar(0.072, 0.355, 0.463, 0., 1., iron);
    bar(0.075, 1.044, 1.167, 0., 1., iron);
    bar(0.119, 1.162, 1.249, 0., 1., cap);
    for at in [0.251, 0.749] {
        let end = (p.y == 0 && at < 0.5) || (p.y == 3 && at > 0.5);
        if end {
            bar(0.157, 0.205, 1.32, at - 0.151, at + 0.151, iron);
            bar(0.211, 0.215, 0.422, at - 0.194, at + 0.194, rim);
            bar(0.177, 0.943, 1.004, at - 0.171, at + 0.171, [0.57, 0.321, 0.106]);
            bar(0.205, 1.309, 1.409, at - 0.199, at + 0.199, cap);
        } else {
            bar(0.047, 0.393, 1.1, at - 0.044, at + 0.044, iron);
            bar(0.083, 0.742, 0.854, at - 0.078, at + 0.078, rim);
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
        || !matches!(t.source.metatile_id, 0x83..=0x85)
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    let s = &t.source;
    if s.subtile_column != p.x.rem_euclid(4) as u8 || s.subtile_row != p.y.rem_euclid(4) as u8 {
        return false;
    }
    let map = frame.scenery_map_at(t.column, t.row);
    let b = g.bounds(index % g.width, index / g.width).into();
    let snow = || crate::minnesota::frame_snow_cover(frame, map, p.as_vec2().to_array()) >= 0.5;
    let owner = match (map, s.tileset_id.as_ref()) {
        (MAP, BANK) => {
            let Some(q) = source(p, s.metatile_id, s.tile_index) else { return false };
            cell(&mut mesh.solid, b, q, snow());
            OWNER
        }
        ("MnR05C00R02", "mn_headwaters") if (40..52).contains(&p.x) && (24..28).contains(&p.y) => {
            let local = p - IVec2::new(40, 24);
            let Some(q) = deck_cell(local, s.metatile_id, s.tile_index) else { return false };
            footbridge(&mut mesh.solid, b, q, snow());
            "northstar/headwaters-iron-footbridge"
        }
        _ => return false,
    };
    mesh.authored_cells[index] = Some(owner);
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
