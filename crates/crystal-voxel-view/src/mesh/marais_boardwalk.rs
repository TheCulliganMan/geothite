//! Original Grand Marais wood approach: east-west cedar courses and
//! weathered joints. Every fragment remains exactly at the original datum.
use super::*;
use bevy::prelude::IVec2;
const LABEL: &str = "northstar/marais-cedar-approach";
fn position(frame: &VisualWorldFrame, t: &VisualTile) -> Option<IVec2> {
    if t.priority {
        return None;
    }
    let a = &t.source;
    let map = frame.scenery_map_at(t.column, t.row);
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    crystal_core::northstar::marais_boardwalk::site(
        map,
        &a.tileset_id,
        p.x,
        p.y,
        a.metatile_id,
        a.subtile_column as usize,
        a.subtile_row as usize,
        a.tile_index,
    )
    .then_some(p)
}
// Reserve before all legacy stamp/yard classifiers, while retaining the
// original zero-height walking datum. These are already authenticated FLOOR.
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<(usize, IVec2)> {
    cells
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let p = position(frame, t)?;
            if reserved[i] {
                return None;
            }
            reserved[i] = true;
            Some((i, p))
        })
        .collect()
}
// Exposed cedar meets the existing perpendicular full-width pier. Native
// grade and walking footing are unchanged; narrow grain and joints run
// east-west, so the long narrow approach no longer reads as urban stone.
pub(super) fn cell(out: &mut SurfaceMeshData, b: [f32; 4], base: f32, p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let course = p.y.rem_euclid(12) as f32;
    let along = (p.x + (p.y * 5).rem_euclid(4)).rem_euclid(4) as f32;
    let tint = 0.92 + ((p.y * 17).rem_euclid(11) as f32) * 0.015;
    let cover = if snow {
        0.86 + 0.07 * ((p.y * 11).rem_euclid(7) as f32 / 6.)
    } else {
        0.
    };
    let color = |rgb: [f32; 3], shade: f32| {
        let frost = [0.79, 0.88, 0.93];
        let c =
            std::array::from_fn::<_, 3, _>(|i| rgb[i] * shade * (1. - cover) + frost[i] * cover);
        [c[0], c[1], c[2], 1.]
    };
    let wood = color([0.47, 0.235, 0.113], tint);
    let joint = color([0.19, 0.091, 0.047], 1.);
    let bevel = color([0.56, 0.33, 0.18], tint);
    let strip = |out: &mut SurfaceMeshData, a: f32, d: f32, l: f32, r: f32, k: [f32; 4]| {
        let pts = [
            [w + u * l, base, n + v * a],
            [w + u * l, base, n + v * d],
            [w + u * r, base, n + v * d],
            [w + u * r, base, n + v * a],
        ];
        let uv = pts.map(|q| {
            [
                course + (q[2] - n) / v,
                crate::scenery_finish::TOWN_TIMBER_BASE + (along + (q[0] - w) / u) * 2.1,
            ]
        });
        append_quad_colors(out, pts, [0., 1., 0.], uv, [k; 4]);
    };
    // One actual native horizontal timber board per glyph. End seams never
    // form a raised curb, and all strips exactly meet the neighboring tile.
    strip(out, 0., 0.025, 0., 1., joint);
    strip(out, 0.025, 0.065, 0., 1., bevel);
    if along == 0. {
        strip(out, 0.065, 0.975, 0., 0.028, joint);
        strip(out, 0.065, 0.975, 0.028, 1., wood);
    } else {
        strip(out, 0.065, 0.975, 0., 1., wood);
    }
    strip(out, 0.975, 1., 0., 1., joint);
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    sites: &[(usize, IVec2)],
    claimed: &mut [bool],
) {
    for &(i, p) in sites {
        if claimed[i] || mesh.authored_cells[i].is_some() {
            continue;
        }
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnGrandMarais",
            [p.x as f32 + 0.5, p.y as f32 + 0.5],
        ) >= 0.5;
        let base = mesh.footing_heights[i];
        cell(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            base,
            p,
            snow,
        );
        mesh.authored_cells[i] = Some(LABEL);
        claimed[i] = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_source_reserves_only_one_timber_half_and_preserves_support() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut timber = source_with_tile(0xad, 1, 0, 67);
        timber.tileset_id = "mn_marais_shore".into();
        let mut path = source_with_tile(0xad, 2, 0, 6);
        path.tileset_id = "mn_marais_shore".into();
        let mut f = frame(2, 1, vec![timber, path]);
        f.map_id = "MnGrandMarais".into();
        f.grid_origin = IVec2::new(53, 40);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let mut reserved = [false; 2];
        assert_eq!(
            reserve(&f, &cells, &mut reserved),
            vec![(0, IVec2::new(53, 40))]
        );
        assert_eq!(reserved, [true, false]);
        f.tiles[0].source.tile_index = 6;
        let cells = f.tiles.iter().collect::<Vec<_>>();
        assert!(reserve(&f, &cells, &mut [false; 2]).is_empty());
    }
    #[test]
    fn east_west_wood_is_flush_whole_and_keeps_snow_coverage() {
        for p in [IVec2::new(50, 48), IVec2::new(51, 48), IVec2::new(52, 48)] {
            let draw = |snow| {
                let mut m = SurfaceMeshData::default();
                cell(&mut m, [0., 0.5, 0., 0.5], 0.137, p, snow);
                m
            };
            let dry = draw(false);
            let cold = draw(true);
            assert_eq!(dry.positions, cold.positions);
            assert_ne!(dry.colors, cold.colors);
            assert!(dry.positions.iter().all(|q| q[1] == 0.137));
            let area: f32 = dry
                .indices
                .chunks_exact(3)
                .map(|t| {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|i| Vec3::from_array(dry.positions[i as usize]));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum();
            assert!((area - 0.25).abs() < 1e-6);
            for (q, uv) in dry.positions.iter().zip(&dry.uvs) {
                assert!((uv[0] - (p.y.rem_euclid(12) as f32 + q[2] / 0.5)).abs() < 1e-5);
            }
            assert!(
                cold.colors
                    .iter()
                    .all(|c| c[0] > 0.70 && c[1] > 0.75 && c[2] > 0.75)
            );
        }
    }
}

pub(super) fn reserve_cobbles(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<(usize, IVec2, u16)> {
    cells
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let a = &t.source;
            let p = frame.scenery_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32);
            if t.priority
                || reserved[i]
                || !crystal_core::northstar::marais_boardwalk::cobble(
                    frame.scenery_map_at(t.column, t.row),
                    &a.tileset_id,
                    p.x,
                    p.y,
                    a.metatile_id,
                    a.subtile_column as usize,
                    a.subtile_row as usize,
                    a.tile_index,
                )
            {
                return None;
            }
            reserved[i] = true;
            Some((i, p, a.tile_index))
        })
        .collect()
}

fn sand_ink(x: f32, y: f32, snow: bool) -> [f32; 4] {
    let fine = (x * 14.7 + y * 9.1).sin() * (x * 7.3 - y * 13.2).cos();
    let broad = (x * 1.3 + y * 2.1).sin() * (x * 1.9 - y * 0.9).cos();
    let t = broad * 0.024 + fine * 0.013;
    if snow {
        [0.79 + t, 0.865 + t, 0.91 + t, 1.]
    } else {
        [0.70 + t, 0.615 + t, 0.47 + t, 1.]
    }
}
// Primitive positions in the original tiny glyphs. Both halves of the
// horizontal paired stone have small independent rounded cobbles, and the
// single larger/smaller ink recipes preserve distinct size and silhouette.
fn stone_layout(glyph: u16) -> &'static [[f32; 5]] {
    match glyph {
        216 => &[[0.72, 0.53, 0.27, 0.17, 0.095]],
        217 => &[[0.25, 0.48, 0.24, 0.18, 0.105]],
        218 => &[[0.52, 0.51, 0.29, 0.23, 0.13]],
        219 => &[[0.51, 0.52, 0.16, 0.12, 0.065]],
        _ => &[],
    }
}
fn sand_cell(out: &mut SurfaceMeshData, b: [f32; 4], base: f32, p: IVec2, glyph: u16, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let point = |x: f32, y: f32| [w + u * x, base, n + v * y];
    let ink = |x: f32, y: f32| sand_ink(p.x as f32 + x, p.y as f32 + y, snow);
    for y in 0..4 {
        for x in 0..4 {
            let [x, y] = [x as f32 * 0.25, y as f32 * 0.25];
            let corners = [[x, y], [x, y + 0.25], [x + 0.25, y + 0.25], [x + 0.25, y]];
            append_quad_colors(
                out,
                corners.map(|q| point(q[0], q[1])),
                [0., 1., 0.],
                // Native dusty terrain role 6, not untextured studio
                // pigment. Sand grains follow the fixed map coordinates
                // and carry no city-brick joints, even across cells.
                corners.map(|q| [66000. + p.x as f32 + q[0], -60000. + p.y as f32 + q[1]]),
                corners.map(|q| ink(q[0], q[1])),
            );
        }
    }
    for &[cx, cy, rx, ry, h] in stone_layout(glyph) {
        let seed = ((p.x * 17 + p.y * 13).rem_euclid(31) as f32) / 31.;
        let top = base + h * v * 0.24;
        let first = out.positions.len();
        pebbles::append(out, seed, [[0.42, 0.38, 0.31], [0.19, 0.18, 0.17]], |q| {
            Vec3::new(
                w + (cx + rx * q.x) * u,
                top + q.y * h * v,
                n + (cy + ry * q.z) * v,
            )
        });
        if snow {
            for i in first..out.positions.len() {
                let up = out.normals[i][1];
                let y = out.positions[i][1];
                if up > 0.26 && y > top {
                    let t = 0.75 + up * 0.2;
                    let c = &mut out.colors[i];
                    for (j, k) in [0.82, 0.88, 0.93].into_iter().enumerate() {
                        c[j] = c[j] * (1. - t) + k * t;
                    }
                }
            }
        }
    }
}
pub(super) fn append_cobbles(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    sites: &[(usize, IVec2, u16)],
    claimed: &mut [bool],
) {
    for &(i, p, glyph) in sites {
        if claimed[i] || mesh.authored_cells[i].is_some() {
            continue;
        }
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnGrandMarais",
            [p.x as f32 + 0.5, p.y as f32 + 0.5],
        ) >= 0.5;
        sand_cell(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            mesh.footing_heights[i],
            p,
            glyph,
            snow,
        );
        mesh.authored_cells[i] = Some("northstar/marais-native-sand-cobble");
        claimed[i] = true;
    }
}
#[cfg(test)]
#[test]
fn native_marais_sand_and_cobbles_are_low_continuous_and_weathered() {
    for glyph in [6, 216, 217, 218, 219] {
        let mut clear = SurfaceMeshData::default();
        let mut snow = SurfaceMeshData::default();
        sand_cell(
            &mut clear,
            [0., 8., 0., 8.],
            0.,
            IVec2::new(13, 25),
            glyph,
            false,
        );
        sand_cell(
            &mut snow,
            [0., 8., 0., 8.],
            0.,
            IVec2::new(13, 25),
            glyph,
            true,
        );
        assert_eq!(clear.positions, snow.positions);
        assert_eq!(clear.indices, snow.indices);
        assert_eq!(clear.uvs, snow.uvs);
        for (p, uv) in clear.positions[..64].iter().zip(&clear.uvs[..64]) {
            assert!((uv[0] - (66013. + p[0] / 8.)).abs() < 0.008);
            assert!((uv[1] - (-59975. + p[2] / 8.)).abs() < 0.008);
        }
        assert_ne!(clear.colors, snow.colors);
        assert!(clear.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.
            && p[1] < 1.5));
        assert_eq!(clear.positions.iter().any(|p| p[1] > 0.), glyph != 6);
        assert_eq!(clear.indices.len() / 3, if glyph == 6 { 32 } else { 74 });
    }
    for q in 0..=4 {
        let z = q as f32 * 0.25;
        assert_eq!(
            sand_ink(13. + 1., 25. + z, false),
            sand_ink(14., 25. + z, false)
        );
    }
}
