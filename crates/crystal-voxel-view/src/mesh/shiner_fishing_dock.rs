//! Exact Route15 Shiner fishing dock, separate from the covered bridge.
//! Native all-FLOOR timber art: 56 glyphs after the source dock extension.
//! A flush walk surface, genuine timber edge plates and piles below it.
use super::*;
use bevy::prelude::IVec2;

fn native(p: [i32; 2]) -> Option<(u16, u16)> {
    let [x, z] = p;
    if !(28..32).contains(&z) || !(68..82).contains(&x) {
        return None;
    }
    let block = match x / 4 {
        17 => 0x8b,
        18 | 19 => 0x8c,
        20 => 0x8d,
        _ => return None,
    };
    let art = match block {
        0x8b => [
            101, 100, 100, 100, 96, 97, 98, 99, 110, 111, 110, 111, 103, 102, 102, 102,
        ],
        0x8c => [
            100, 100, 100, 100, 96, 97, 98, 99, 110, 111, 110, 111, 102, 102, 102, 102,
        ],
        0x8d => [
            100, 100, 109, 35, 96, 97, 109, 35, 110, 111, 109, 57, 102, 102, 109, 35,
        ],
        _ => unreachable!(),
    };
    Some((block, art[(z % 4 * 4 + x % 4) as usize]))
}

fn floor(out: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], p: [i32; 2], snow: bool) {
    let [x, z] = p;
    let u = e - w;
    let v = s - n;
    let border = matches!(z, 28 | 31);
    // The classic edge timbers run lengthwise, and the middle boards cross
    // the dock. These are wide cedar planks, not a tiled orange stamp.
    let shade = 0.92 + (x.wrapping_mul(29) + z.wrapping_mul(11)).rem_euclid(9) as f32 * 0.016;
    let clear = [0.46, 0.29, 0.15];
    let frosted = if border {
        [0.81, 0.87, 0.9]
    } else {
        [0.71, 0.8, 0.83]
    };
    let base = if snow { frosted } else { clear };
    let seam = if snow {
        [0.39, 0.49, 0.54]
    } else {
        [0.18, 0.11, 0.064]
    };
    let grain = |points: [[f32; 3]; 4]| {
        points.map(|q| {
            let a = (q[0] - w) / u;
            let b = (q[2] - n) / v;
            let (along, cross) = if border { (a, b) } else { (b, a) };
            let course = if border { z } else { x };
            let origin = if border { x } else { z };
            [
                course.rem_euclid(12) as f32 + cross,
                crate::scenery_finish::TOWN_TIMBER_BASE
                    + (origin.rem_euclid(4) as f32 + along) * 2.1,
            ]
        })
    };
    let face = |out: &mut SurfaceMeshData, a: f32, b: f32, ink: [f32; 3], gain: f32| {
        let q = if border {
            [
                [w, 0., n + v * a],
                [w, 0., n + v * b],
                [e, 0., n + v * b],
                [e, 0., n + v * a],
            ]
        } else {
            [
                [w + u * a, 0., n],
                [w + u * a, 0., s],
                [w + u * b, 0., s],
                [w + u * b, 0., n],
            ]
        };
        append_quad_colors(
            out,
            q,
            [0., 1., 0.],
            grain(q),
            [[ink[0] * gain, ink[1] * gain, ink[2] * gain, 1.]; 4],
        );
    };
    // Flush bevel paint forms the exposed corners and shadowed joints. No
    // gaps under boots and no extra floor above the source datum.
    face(out, 0., 0.037, seam, 1.);
    face(out, 0.037, 0.080, base, shade * 1.12);
    face(out, 0.080, 0.940, base, shade);
    face(out, 0.940, 0.970, base, shade * 0.72);
    face(out, 0.970, 1., seam, 1.);
}

fn side(out: &mut SurfaceMeshData, p: [[f32; 3]; 4], n: [f32; 3], color: [f32; 4]) {
    append_quad_colors(
        out,
        p,
        n,
        [crate::scenery_finish::ATLAS_PAINT_UV; 4],
        [color; 4],
    );
}

fn support(out: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], p: [i32; 2]) {
    let [x, z] = p;
    let u = e - w;
    let v = s - n;
    let unit = u.min(v);
    let lip = -unit * 0.16;
    let fascia = [0.27, 0.145, 0.075, 1.];
    let bead = [0.12, 0.09, 0.055, 1.];
    // Continuous grounded fascia from the authentic deck's own exposed edge.
    // The eastern dock joins its native dry sill, never a trip edge.
    if z == 28 {
        side(
            out,
            [[e, lip, n], [w, lip, n], [w, 0., n], [e, 0., n]],
            [0., 0., -1.],
            fascia,
        );
    }
    if z == 31 {
        side(
            out,
            [[w, lip, s], [e, lip, s], [e, 0., s], [w, 0., s]],
            [0., 0., 1.],
            fascia,
        );
    }
    if x == 68 {
        side(
            out,
            [[w, lip, n], [w, lip, s], [w, 0., s], [w, 0., n]],
            [-1., 0., 0.],
            fascia,
        );
    }
    if !matches!(z, 28 | 31) || !matches!(x, 68 | 72 | 76 | 80) {
        return;
    }
    // Four paired pilings sit inside the original timber footprint, never
    // on navigable water or the fishing edge; all remain below the walk.
    let cx = w + u * 0.43;
    let cz = if z == 28 { n + v * 0.24 } else { s - v * 0.24 };
    let radius = unit * 0.105;
    let bottom = -unit * 0.54;
    let ring = |i: i32| {
        let a = i as f32 * std::f32::consts::TAU / 8.;
        [cx + radius * a.cos(), cz + radius * a.sin()]
    };
    for i in 0..8 {
        let a = ring(i);
        let b = ring(i + 1);
        let norm = Vec3::new((a[0] + b[0]) * 0.5 - cx, 0., (a[1] + b[1]) * 0.5 - cz).normalize();
        side(
            out,
            [
                [a[0], bottom, a[1]],
                [a[0], lip, a[1]],
                [b[0], lip, b[1]],
                [b[0], bottom, b[1]],
            ],
            norm.to_array(),
            if i % 2 == 0 { fascia } else { bead },
        );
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
        || t.priority
        || frame.source_map_at(t.column, t.row) != "MnR15C00R00"
        || t.source.tileset_id.as_ref() != "mn_shiner_narrows"
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let p = (frame.source_grid_origin_at(t.column, t.row)
        + IVec2::new(t.column as i32, t.row as i32))
    .to_array();
    let Some((b, glyph)) = native(p) else {
        return false;
    };
    let src = &t.source;
    if b != src.metatile_id
        || glyph != src.tile_index
        || [src.subtile_column, src.subtile_row] != p.map(|v| v.rem_euclid(4) as u8)
    {
        return false;
    }
    let snowy =
        crate::minnesota::frame_snow_cover(frame, "MnR15C00R00", p.map(|v| v as f32 + 0.5)) >= 0.5;
    let bounds = g.bounds(index % g.width, index / g.width).into();
    floor(&mut mesh.solid, bounds, p, snowy);
    support(&mut mesh.solid, bounds, p);
    mesh.authored_cells[index] = Some("northstar/shiner-fishing-dock");
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actual_expanded_dock_matches_56_native_timber_glyphs_only() {
        let mut count = 0;
        for z in 0..72 {
            for x in 0..128 {
                if let Some((_, g)) = native([x, z]) {
                    count += 1;
                    assert!(matches!(g, 96..=103 | 110 | 111));
                }
            }
        }
        assert_eq!(count, 56);
        assert_eq!(native([78, 29]), Some((0x8c, 98)));
        assert_eq!(native([82, 29]), None);
        assert_eq!(native([76, 56]), None, "covered bridge is independent");
    }
    #[test]
    fn dock_floor_is_flush_both_seasons_and_real_support_never_obstructs_it() {
        let b = [0., 8., 0., 8.];
        for p in [[68, 28], [72, 29], [81, 31]] {
            let build = |snow| {
                let mut m = SurfaceMeshData::default();
                floor(&mut m, b, p, snow);
                m
            };
            let clear = build(false);
            let snow = build(true);
            assert_eq!(clear.positions, snow.positions);
            assert_eq!(clear.indices, snow.indices);
            assert_ne!(clear.colors, snow.colors);
            let area: f32 = clear
                .indices
                .chunks_exact(3)
                .map(|t| {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|i| Vec3::from_array(clear.positions[i as usize]));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum();
            assert!((area - 64.).abs() < 0.001);
            assert!(clear.positions.iter().all(|q| q[1] == 0.));
            let mut posts = SurfaceMeshData::default();
            support(&mut posts, b, p);
            assert!(
                posts.positions.iter().all(|q| (0. ..=8.).contains(&q[0])
                    && (0. ..=8.).contains(&q[2])
                    && q[1] <= 0.)
            );
            if p == [68, 28] {
                assert!(posts.positions.iter().any(|q| q[1] < -3.));
            }
        }
    }
    #[test]
    fn actual_native_fishing_dock_claims_all_56_and_no_dry_sill_or_changed_source() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut sources = Vec::new();
        for z in 28..32 {
            for x in 68..84 {
                let (b, g) = native([x, z]).unwrap_or((
                    0x8d,
                    if x == 82 {
                        109
                    } else if z == 30 {
                        57
                    } else {
                        35
                    },
                ));
                let mut s = source_with_tile(b, (x % 4) as u8, (z % 4) as u8, g);
                s.tileset_id = "mn_shiner_narrows".into();
                sources.push(s);
            }
        }
        let mut view = frame(16, 4, sources);
        view.map_id = "MnR15C00R00".into();
        view.grid_origin = IVec2::new(68, 28);
        let grid = GridGeometry {
            width: 16,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let build = |view: &VisualWorldFrame| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 64],
                footing_heights: vec![0.; 64],
                ..Default::default()
            };
            for (i, t) in view.tiles.iter().enumerate() {
                append(&mut mesh, view, t, &grid, i, shape_for_source(&t.source));
            }
            assert_eq!(mesh.footing_heights, vec![0.; 64]);
            mesh
        };
        for snow in [false, true] {
            view.snow_ground = Some(snow);
            let m = build(&view);
            assert_eq!(m.authored_cells.iter().filter(|v| v.is_some()).count(), 56);
        }
        view.tiles[0].source.tile_index = 0x97;
        assert_eq!(
            build(&view)
                .authored_cells
                .iter()
                .filter(|v| v.is_some())
                .count(),
            55
        );
    }
}
