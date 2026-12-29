//! Flowering pads and rings at the Route 15 pier. Only the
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

fn surface(out: &mut SurfaceMeshData, bounds: [f32; 4], base: f32, seed: f32) {
    let [west, east, north, south] = bounds;
    let span = (east - west).min(south - north);
    let center = Vec3::new((west + east) * 0.5, base, (north + south) * 0.5);
    // Two blossoms and a patch of floating pads turn with the same
    // surface current as the rest of the lake.
    super::freshwater::pads(out, center, span, seed);
    let phase = seed * std::f32::consts::TAU;
    let waterline = center + Vec3::Y * (0.009 * span);
    for (radius, ink) in [(0.361, [0.29, 0.61, 0.70, 1.]), (0.442, [0.43, 0.73, 0.77, 1.])] {
        let uv = [super::shore_ecology::ROOTED_WATER_UV, -1. - phase];
        let point = |r: f32, t: f32| {
            (waterline + Vec3::new(t.cos(), 0., t.sin() * 0.9) * r * span).to_array()
        };
        for k in 0..24 {
            if matches!(k, 2 | 3 | 7 | 11 | 12 | 14 | 20) {
                continue;
            }
            let start = phase + std::f32::consts::TAU * k as f32 / 24.;
            let end = start + std::f32::consts::TAU / 24.;
            let band = [point(radius, start), point(radius, end),
                point(radius + 0.013, end), point(radius + 0.013, start)];
            append_quad(out, band, Vec3::Y.to_array(), [uv; 4], ink);
        }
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
            mesh.authored_cells[k] = Some("northstar/shiner-blooms");
        }
        if crate::minnesota::frame_snow_cover(frame, "MnR15C00R00", p.map(|v| v as f32 + 1.)) >= 0.5
        {
            continue;
        }
        let (w, _, n, _) = g.bounds(x, z);
        let (_, e, _, s) = g.bounds(x + 1, z + 1);
        let seed = if t.source.metatile_id == 0xc8 { 0.35 } else if p[1] == 25 { 0.63 } else { 0.92 };
        surface(&mut mesh.solid, [w, e, n, s], base, seed);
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
    fn lilies_and_ripples_fit_inside_their_patch() {
        for seed in [0.35, 0.63, 0.92] {
            let mut m = SurfaceMeshData::default();
            surface(&mut m, [0., 16., 0., 16.], -2., seed);
            assert!(m.positions.len() > 20);
            assert!(
                m.positions.iter().all(|p| (0. ..16.).contains(&p[0])
                    && (0. ..16.).contains(&p[2])
                    && p[1] > -3.)
            );
            assert!(m.positions.iter().any(|p| p[1] > -1.85));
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
    fn live_native_complete_centers_reuse_water_and_dormant_winter_has_no_blooms() {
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
        // no blooms can bridge the new winter source.
        view.tiles[17].source.tileset_id = "mn_live_ice".into();
        let changed = build(&view);
        assert_eq!(changed.textured.positions.len(), 8 * 4);
    }
}
