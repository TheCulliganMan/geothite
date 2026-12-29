//! Native Route 15 water wildlife retains its original provenance. Only the
//! exact two-by-two drawings are replaced; adjacent live water supplies the
//! surface phase, not an opaque blue atlas card.
use super::*;
use bevy::prelude::IVec2;

pub(crate) fn source(s: &VisualTileSource) -> bool {
    if s.tileset_id.as_ref() != "mn_shiner_narrows" {
        return false;
    }
    let art = match s.metatile_id {
        0xc7 => [0xc6, 0xc5, 0xc4, 0xc3],
        0xc8 => [0xc2, 0xc1, 0xc0, 0xbf],
        _ => return false,
    };
    (1..=2).contains(&s.subtile_column)
        && (1..=2).contains(&s.subtile_row)
        && s.tile_index == art[((s.subtile_row - 1) * 2 + s.subtile_column - 1) as usize]
}

const PLOTS: [(i32, i32, u16); 3] = [(16, 6, 0xc7), (16, 7, 0xc7), (19, 6, 0xc8)];
fn plot(p: [i32; 2]) -> Option<u16> {
    PLOTS.iter().find_map(|&(x, z, b)| {
        ((x * 4 + 1..=x * 4 + 2).contains(&p[0]) && (z * 4 + 1..=z * 4 + 2).contains(&p[1]))
            .then_some(b)
    })
}

// Local coordinates measured in the original 16-pixel motif. Narrow
// curved rings and tapering volumes, not another filled rectangle.
fn wildlife(out: &mut SurfaceMeshData, bounds: [f32; 4], base: f32, dragonfly: bool) {
    let [w, e, n, s] = bounds;
    let u = (e - w) / 16.;
    let v = (s - n) / 16.;
    let point = |p: [f32; 3]| Vec3::new(w + p[0] * u, base + p[1] * v, n + p[2] * v);
    let mut face = |q: [[f32; 3]; 4], c: [f32; 4]| {
        let mut p = q.map(point);
        let mut normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        if normal.length_squared() < 0.1 {
            return;
        }
        if normal.to_array()[1] < 0.0 {
            p.swap(1, 3);
            normal = normal * -1.;
        }
        append_quad_colors(
            out,
            p.map(|p| p.to_array()),
            normal.to_array(),
            [crate::scenery_finish::ATLAS_PAINT_UV; 4],
            [c; 4],
        );
    };
    if dragonfly {
        let dark = [0.035, 0.14, 0.16, 1.];
        let edge = [0.12, 0.28, 0.26, 1.];
        // Four swept wings, narrow veined taper and raised thorax. Each
        // wing bends toward its tip rather than reading as a billboard.
        for sign in [-1., 1.] {
            for rear in [false, true] {
                let root = if rear { 8.7 } else { 7. };
                let tip = if rear { 11.2 } else { 4.3 };
                let q = [
                    [8., 1.9, root],
                    [8. + sign * 6.4, 2.7, tip],
                    [8. + sign * 4.9, 2.3, tip + 1.6],
                    [8. + sign * 1.8, 1.9, root + 0.8],
                ];
                face(q, [0.72, 0.86, 0.81, 1.]);
                face(
                    [
                        [8., 2.0, root],
                        [8. + sign * 6.15, 2.78, tip + 0.13],
                        [8. + sign * 5.85, 2.77, tip + 0.28],
                        [8. + sign * 0.3, 2.0, root + 0.16],
                    ],
                    [0.33, 0.54, 0.49, 1.],
                );
            }
        }
        face(
            [
                [7.55, 1.7, 4.8],
                [7.65, 1.7, 13.8],
                [8.35, 1.7, 13.8],
                [8.45, 1.7, 4.8],
            ],
            dark,
        );
        face(
            [
                [7.55, 1.7, 4.8],
                [8., 2.6, 5.2],
                [8., 2.2, 13.8],
                [7.65, 1.7, 13.8],
            ],
            edge,
        );
        face(
            [
                [8.45, 1.7, 4.8],
                [8.35, 1.7, 13.8],
                [8., 2.2, 13.8],
                [8., 2.6, 5.2],
            ],
            dark,
        );
        for x in [7.15, 8.15] {
            face(
                [
                    [x, 1.8, 4.4],
                    [x, 2.05, 5.7],
                    [x + 0.7, 2.05, 5.7],
                    [x + 0.7, 1.8, 4.4],
                ],
                [0.05, 0.08, 0.09, 1.],
            );
        }
    } else {
        // Broken concentric wavelets with a small blue back and angled fin.
        for (radius, ink) in [(4.1, [0.29, 0.61, 0.70, 1.]), (6.5, [0.43, 0.73, 0.77, 1.])] {
            for k in 0..16 {
                if matches!(k, 3 | 6 | 10 | 14) {
                    continue;
                }
                let a = k as f32 * std::f32::consts::TAU / 16.;
                let b = a + std::f32::consts::TAU / 16.;
                let pt = |r: f32, t: f32| [8. + r * t.cos(), 0.09, 8. + r * 0.64 * t.sin()];
                face(
                    [
                        pt(radius, a),
                        pt(radius, b),
                        pt(radius + 0.25, b),
                        pt(radius + 0.25, a),
                    ],
                    ink,
                );
            }
        }
        face(
            [
                [5.3, 0.12, 8.8],
                [7.1, 0.75, 6.],
                [10.7, 0.17, 7.6],
                [7.6, 0.29, 9.7],
            ],
            [0.045, 0.24, 0.40, 1.],
        );
        face(
            [
                [7.1, 0.75, 6.],
                [8.5, 2.1, 6.6],
                [10.7, 0.17, 7.6],
                [9.0, 0.6, 8.1],
            ],
            [0.11, 0.40, 0.53, 1.],
        );
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let base = CellShape::Water.surface_height(g.tile_height);
    for (i, t) in cells.iter().enumerate() {
        if t.priority
            || !source(&t.source)
            || t.source.subtile_column != 1
            || t.source.subtile_row != 1
        {
            continue;
        }
        let local = |t: &VisualTile| {
            (frame.source_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32))
            .to_array()
        };
        let p = local(t);
        if frame.source_map_at(t.column, t.row) != "MnR15C00R00"
            || plot(p) != Some(t.source.metatile_id)
        {
            continue;
        }
        let x = i % g.width;
        let z = i / g.width;
        if x == 0 || z == 0 || x + 1 >= g.width || z + 1 >= g.height {
            continue;
        }
        let indices = [i, i + 1, i + g.width, i + g.width + 1];
        if !indices.into_iter().enumerate().all(|(j, k)| {
            let q = cells[k];
            let pos = local(q);
            !claimed[k]
                && mesh.authored_cells[k].is_none()
                && !q.priority
                && source(&q.source)
                && frame.source_map_at(q.column, q.row) == "MnR15C00R00"
                && q.source.metatile_id == t.source.metatile_id
                && pos == [p[0] + (j % 2) as i32, p[1] + (j / 2) as i32]
        }) {
            continue;
        }
        // The native upper-left corner of the same water drawing retains
        // its exact texture and phase. It is never an arbitrary other lake.
        let donor = i - g.width - 1;
        let d = cells[donor];
        if d.priority
            || frame.source_map_at(d.column, d.row) != "MnR15C00R00"
            || local(d) != [p[0] - 1, p[1] - 1]
            || d.source.tileset_id.as_ref() != "johto"
            || d.source.metatile_id != 0x35
            || d.source.tile_index != 0x14
            || d.source.subtile_column != 0
            || d.source.subtile_row != 0
        {
            continue;
        }
        for k in indices {
            append_top(
                &mut mesh.textured,
                g.bounds(k % g.width, k / g.width).into(),
                base,
                g.uv(donor % g.width, donor / g.width),
            );
            claimed[k] = true;
            mesh.authored_cells[k] = Some("northstar/shiner-water-wildlife");
        }
        if crate::minnesota::frame_snow_cover(frame, "MnR15C00R00", p.map(|v| v as f32 + 1.)) >= 0.5
        {
            continue;
        }
        let (w, _, n, _) = g.bounds(x, z);
        let (_, e, _, s) = g.bounds(x + 1, z + 1);
        wildlife(
            &mut mesh.solid,
            [w, e, n, s],
            base,
            t.source.metatile_id == 0xc8,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_three_native_motifs_have_only_twelve_center_glyphs() {
        assert_eq!(
            (0..128)
                .flat_map(|x| (0..72).map(move |z| [x, z]))
                .filter(|&p| plot(p).is_some())
                .count(),
            12
        );
        assert_eq!(plot([65, 25]), Some(0xc7));
        assert_eq!(plot([77, 25]), Some(0xc8));
        assert_eq!(plot([64, 24]), None);
    }
    #[test]
    fn wildlife_is_real_bounded_not_a_filled_card() {
        for dragon in [false, true] {
            let mut m = SurfaceMeshData::default();
            wildlife(&mut m, [0., 16., 0., 16.], -2., dragon);
            assert!(m.positions.len() > 20);
            assert!(
                m.positions.iter().all(|p| (0. ..16.).contains(&p[0])
                    && (0. ..16.).contains(&p[2])
                    && p[1] > -2.)
            );
            assert!(m.positions.iter().any(|p| p[1] > -0.1));
        }
    }
    #[test]
    fn exact_center_source_phase_and_bank() {
        for (id, art) in [
            (0xc7, [0xc6, 0xc5, 0xc4, 0xc3]),
            (0xc8, [0xc2, 0xc1, 0xc0, 0xbf]),
        ] {
            for j in 0..4 {
                let mut s = VisualTileSource {
                    tileset_id: "mn_shiner_narrows".into(),
                    metatile_id: id,
                    subtile_column: (j % 2 + 1) as u8,
                    subtile_row: (j / 2 + 1) as u8,
                    tile_index: art[j],
                };
                assert!(source(&s));
                s.tile_index = 0x90;
                assert!(!source(&s));
                s.tile_index = art[j];
                s.subtile_row = 0;
                assert!(!source(&s));
            }
        }
    }
    #[test]
    fn live_native_complete_centers_reuse_water_and_dormant_winter_has_no_wildlife() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut sources = Vec::new();
        for z in 24..32 {
            for x in 64..80 {
                let col = x % 4;
                let row = z % 4;
                let mut src = source_with_tile(0x35, col as u8, row as u8, 0x14);
                if let Some(b) = plot([x, z]) {
                    let art = if b == 0xc7 {
                        [0xc6, 0xc5, 0xc4, 0xc3]
                    } else {
                        [0xc2, 0xc1, 0xc0, 0xbf]
                    };
                    src = source_with_tile(
                        b,
                        col as u8,
                        row as u8,
                        art[((row - 1) * 2 + col - 1) as usize],
                    );
                    src.tileset_id = "mn_shiner_narrows".into();
                }
                sources.push(src);
            }
        }
        let mut view = frame(16, 8, sources);
        view.map_id = "MnR15C00R00".into();
        view.grid_origin = IVec2::new(64, 24);
        let g = GridGeometry {
            width: 16,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let build = |view: &VisualWorldFrame| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 128],
                footing_heights: vec![0.; 128],
                ..Default::default()
            };
            let mut claimed = vec![false; 128];
            let cells = view.tiles.iter().collect::<Vec<_>>();
            append(&mut mesh, view, &cells, &g, &mut claimed);
            assert_eq!(mesh.footing_heights, vec![0.; 128]);
            assert_eq!(
                claimed.iter().filter(|&&v| v).count(),
                mesh.authored_cells.iter().filter(|v| v.is_some()).count()
            );
            mesh
        };
        view.snow_ground = Some(false);
        let clear = build(&view);
        assert_eq!(clear.textured.positions.len(), 12 * 4);
        assert!(!clear.solid.positions.is_empty());
        // Exact runtime-shaped card replacement initially borrows a
        // still-water corner. The completed world finish must promote
        // all twelve cells to a genuine local animated source.
        let a = view.tiles[1].texture.clone();
        let b = view.tiles[2].texture.clone();
        view.tiles[1].animation_frames = Some(vec![a, b].into());
        let mut finished = build(&view);
        let cells = view.tiles.iter().collect::<Vec<_>>();
        super::super::new_bark::polish_world_surfaces_from_frame(
            &mut finished,
            &view,
            &cells,
            &g,
            &vec![CellShape::Water; 128],
        );
        let (l, r, t, b) = g.uv(1, 0);
        let expected = [[l, t], [l, b], [r, b], [r, t]];
        assert_eq!(finished.textured.positions.len(), 48);
        assert!(
            finished
                .textured
                .uvs
                .chunks_exact(4)
                .all(|uv| uv == expected)
        );
        assert!(
            finished
                .authored_cells
                .iter()
                .filter(|c| c.is_some())
                .count()
                == 12
        );
        view.snow_ground = Some(true);
        let snow = build(&view);
        assert_eq!(clear.textured.positions, snow.textured.positions);
        assert!(snow.solid.positions.is_empty());
        // Changing a single quadrant to ice prevents the entire motif;
        // no wildlife can bridge the new winter source.
        view.tiles[17].source.tileset_id = "mn_live_ice".into();
        let changed = build(&view);
        assert_eq!(changed.textured.positions.len(), 8 * 4);
    }
}
