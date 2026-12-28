//! The actual Rochester Gym is a special native block recipe, not
//! a stock Johto Gym. Keep its original six source blocks and southern warp.
use super::*;
#[path = "rochester_gym_art.rs"]
mod art;
const MAP: &str = "MnRochester";
const GLASS: Paint = [0.053, 0.24, 0.30];
const STONEWORK: Paint = [0.44, 0.39, 0.39];

fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == [48, 28]
    })?;
    let (l, t) = (t.column as usize, t.row as usize);
    if l + 12 > g.width || t + 8 > g.height {
        return None;
    }
    (0..8)
        .all(|y| {
            (0..12).all(|x| {
                let t = cells[(t + y) * g.width + l + x];
                let s = &t.source;
                let (b, glyph) = art::source(x, y);
                frame.scenery_map_at(t.column, t.row) == MAP
                    && s.tileset_id.as_ref() == "johto_modern"
                    && s.metatile_id == b
                    && s.tile_index == glyph
                    && s.subtile_column as usize == x % 4
                    && s.subtile_row as usize == y % 4
            })
        })
        .then_some([l, t])
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    let Some([l, t]) = plot(frame, cells, g) else {
        return;
    };
    if (0..8).any(|y| (0..12).any(|x| reserved[(t + y) * g.width + l + x])) {
        return;
    }
    for y in t..t + 8 {
        reserved[y * g.width + l..y * g.width + l + 12].fill(true);
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some([l, t]) = plot(frame, cells, g) else {
        return;
    };
    if (0..8).any(|y| {
        (0..12).any(|x| {
            let i = (t + y) * g.width + l + x;
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        })
    }) {
        return;
    }
    let (west, _, _, _) = g.bounds(l, t);
    let (_, _, _, south) = g.bounds(l + 11, t + 7);
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [52., 34.]) >= 0.5;
    let start = mesh.solid.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid: g,
        west,
        south,
    };
    shell(&mut h, snow, start);
    let range = start..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range.clone());
    let (x, _, z, _) = g.bounds(l + 5, t + 7);
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(x, z),
        });
    for y in t..t + 8 {
        claimed[y * g.width + l..y * g.width + l + 12].fill(true);
    }
    super::super::mark_authored_rect(mesh, g, [l, t, 12, 8], "northstar/rochester-gym");
}

fn shell(h: &mut Structure<'_>, snow: bool, start: usize) {
    h.block(
        [0.12, 11.88],
        [0., 0.22],
        [0.12, 7.88],
        if snow { art::SNOW } else { STONEWORK },
    );
    h.block([0.32, 11.68], [0.22, 4.25], [0.82, 7.64], STONEWORK);
    // Heavy charcoal sill, smooth pale masonry and real projecting gilt ledge.
    h.block([0.21, 11.79], [0.22, 0.48], [0.42, 7.68], art::EDGE);
    h.block(
        [0.22, 11.78],
        [2.74, 3.08],
        [0.49, 7.69],
        [0.75, 0.68, 0.55],
    );
    h.block([0.18, 11.82], [3.12, 3.49], [0.36, 7.72], art::EDGE);
    h.block([0.16, 11.84], [3.50, 3.65], [0.30, 7.68], art::GOLD);
    h.block([0.24, 11.76], [3.66, 4.22], [0.56, 7.67], art::RED);
    if snow {
        h.block([0.18, 11.82], [3.65, 3.72], [0.34, 0.53], art::SNOW);
    }
    // Native exterior pillars hold the two distinct challenge pennants.
    for x in [0.48, 11.52] {
        h.block([x - 0.25, x + 0.25], [0.38, 5.85], [0.56, 1.02], STONEWORK);
        h.block([x - 0.32, x + 0.32], [5.74, 5.94], [0.36, 1.06], art::GOLD);
        if snow {
            h.block([x - 0.29, x + 0.29], [5.94, 6.02], [0.40, 1.02], art::SNOW);
        }
    }
    for x in [2.13, 9.87] {
        h.block(
            [x - 0.06, x + 0.06],
            [0.45, 2.74],
            [0.54, 0.80],
            [0.75, 0.68, 0.55],
        );
    }
    // Physical rear glazing and upper cyan clerestory panes under the roof.
    for (l, r) in [(0.78, 3.78), (6.16, 8.71), (8.91, 11.22)] {
        glass(h, l, r, 0.60, 2.58, 0.77, start);
    }
    for (l, r) in [(2.05, 3.12), (3.26, 4.77), (7.23, 8.74), (8.88, 9.95)] {
        glass(h, l, r, 3.89, 4.98, 0.49, start);
    }
    for x in [3.90, 6.10] {
        h.block([x - 0.10, x + 0.10], [0.31, 2.92], [0.26, 0.60], art::GOLD);
    }
    // Original south-facing door remains the two source cells x4..5 only.
    h.block([4.05, 5.95], [0.22, 2.78], [0.43, 0.81], art::EDGE);
    for (l, r) in [(4.18, 4.94), (5.06, 5.82)] {
        glass(h, l, r, 0.59, 2.56, 0.43, start);
        h.block([l, r], [0.37, 0.54], [0.30, 0.46], art::RED);
        let x = (l + r) * 0.5;
        h.panel(
            [
                [x - 0.23, 1.49, 0.29],
                [x - 0.10, 1.48, 0.29],
                [x + 0.25, 1.94, 0.29],
                [x + 0.12, 1.96, 0.29],
            ],
            art::GOLD,
        );
    }
    h.block([4.96, 5.04], [0.26, 2.73], [0.25, 0.44], art::GOLD);
    h.block([3.81, 6.19], [2.76, 2.96], [0.15, 0.87], art::RED);
    h.block([4.03, 5.97], [0.20, 0.32], [0.10, 0.50], art::GOLD);
    for (q, c) in art::roof(snow)
        .into_iter()
        .chain(art::crest())
        .chain(art::flags())
    {
        h.panel(q, c);
    }
    // The badge has two short steel brackets, and each red flag hangs from
    // a cylindrical-looking faceted gilded wall hanger, not from thin air.
    for x in [5.62, 6.38] {
        h.block([x - 0.08, x + 0.08], [4.05, 5.11], [0.45, 0.84], art::EDGE);
    }
    for x in [1.20, 10.80] {
        h.block([x - 0.80, x + 0.80], [5.79, 5.94], [0.10, 0.68], art::GOLD);
        h.block([x - 0.69, x + 0.69], [5.75, 5.81], [0.12, 0.20], art::EDGE);
    }
}
fn glass(h: &mut Structure<'_>, l: f32, r: f32, b: f32, t: f32, d: f32, start: usize) {
    h.block(
        [l - 0.08, r + 0.08],
        [b - 0.08, t + 0.08],
        [d - 0.03, d + 0.09],
        art::EDGE,
    );
    let a = h.surface.positions.len();
    h.block([l, r], [b, t], [d - 0.07, d - 0.02], GLASS);
    let z = h.surface.positions.len();
    city_lights::mark_window(h.surface, a..z, start, false);
    let m = (l + r) * 0.5;
    h.block(
        [m - 0.035, m + 0.035],
        [b, t],
        [d - 0.09, d - 0.06],
        STONEWORK,
    );
    h.block(
        [l, r],
        [t - 0.20, t - 0.15],
        [d - 0.10, d - 0.06],
        art::GOLD,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_original_rochester_gym_source_claim() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..8 {
            for x in 0..12 {
                let (b, v) = art::source(x, y);
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = "johto_modern".into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(12, 8, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(48, 28);
        let g = GridGeometry {
            width: 12,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut rs = vec![false; 96];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(rs.iter().all(|x| *x));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 96],
            ..Default::default()
        };
        let mut c = vec![false; 96];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert!(c.iter().all(|x| *x));
        assert_eq!(m.rigid_buildings.len(), 1);
        f.tiles[1].source.tile_index ^= 1;
        let mut rs = vec![false; 96];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(!rs.contains(&true));
        for snow in [false, true] {
            let mut o = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut o,
                grid: &g,
                west: 0.,
                south: 8.,
            };
            shell(&mut h, snow, 0);
            assert!(o.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 12.
                && p[1] >= 0.
                && p[1] < 6.2
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(o.normals.iter().flatten().all(|p| p.is_finite()));
        }
    }
}
