//! The actual Glacier Rail Winona Mart is a special native block recipe, not
//! a stock Johto Market. Keep its original four courses and southern warp.
use super::*;
#[path = "winona_mart_art.rs"]
mod art;
const MAP: &str = "MnWinona";
const GLASS: Paint = [0.053, 0.24, 0.30];
const BRICK: Paint = [0.37, 0.21, 0.14];
const PLANT: Paint = [0.09, 0.29, 0.12];
const RED: Paint = [0.68, 0.18, 0.14];
fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == [12, 40]
    })?;
    let (l, t) = (t.column as usize, t.row as usize);
    if l + 8 > g.width || t + 8 > g.height {
        return None;
    }
    (0..8)
        .all(|y| {
            (0..8).all(|x| {
                let t = cells[(t + y) * g.width + l + x];
                let s = &t.source;
                let (b, glyph) = art::source(x, y);
                frame.scenery_map_at(t.column, t.row) == MAP
                    && s.tileset_id.as_ref() == "johto_glacier_rail"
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
    if (0..8).any(|y| (0..8).any(|x| reserved[(t + y) * g.width + l + x])) {
        return;
    }
    for y in t..t + 8 {
        reserved[y * g.width + l..y * g.width + l + 8].fill(true);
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
        (0..8).any(|x| {
            let i = (t + y) * g.width + l + x;
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        })
    }) {
        return;
    }
    let (west, _, _, _) = g.bounds(l, t);
    let (_, _, _, south) = g.bounds(l + 7, t + 7);
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [14., 46.]) >= 0.5;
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
    let (x, _, z, _) = g.bounds(l + 3, t + 7);
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(x, z),
        });
    for y in t..t + 8 {
        claimed[y * g.width + l..y * g.width + l + 8].fill(true);
    }
    super::super::mark_authored_rect(mesh, g, [l, t, 8, 8], "northstar/winona-mart");
}
fn shell(h: &mut Structure<'_>, snow: bool, start: usize) {
    h.block(
        [0.10, 7.90],
        [0., 0.18],
        [0.10, 7.90],
        if snow { art::SNOW } else { [0.47, 0.42, 0.33] },
    );
    h.block([0.30, 7.70], [0.18, 3.72], [0.80, 7.50], BRICK);
    h.block([0.12, 7.88], [3.35, 3.82], [0.46, 7.66], art::DARK);
    h.block([0.17, 7.83], [3.65, 3.77], [0.39, 7.70], art::GOLD);
    // Dormer supports, dark blue cheeks and a bright sill under the clock.
    h.block([0.60, 3.06], [3.82, 5.46], [0.46, 2.12], art::BLUE);
    for x in [0.65, 3.02] {
        h.block(
            [x - 0.055, x + 0.055],
            [3.96, 5.46],
            [0.34, 0.48],
            art::LIGHT,
        );
    }
    h.block([0.41, 3.25], [3.89, 4.05], [0.29, 0.81], art::LIGHT);
    for (q, c) in art::roof(snow)
        .into_iter()
        .chain(art::badges())
        .chain(art::canopy(snow))
    {
        h.panel(q, c);
    }
    // The roof bag is supported by its own compact enameled plinth, rather
    // than floating over the awning. The original access stays at x=3.
    for x in [5.17, 5.89] {
        h.block([x - 0.12, x + 0.12], [3.77, 5.08], [0.56, 1.50], art::BLUE);
    }
    for x in [0.46, 1.83, 4.18, 7.51] {
        h.block([x - 0.09, x + 0.09], [0.26, 3.34], [0.53, 0.80], art::GOLD);
    }
    h.block([2.02, 3.98], [0.19, 2.67], [0.50, 0.81], art::DARK);
    for (l, r) in [(2.18, 2.93), (3.07, 3.82)] {
        glass(h, l, r, 0.90, 2.45, 0.49, start);
        h.block([l, r], [0.36, 0.75], [0.39, 0.51], art::BLUE);
        h.block(
            [r - 0.09, r - 0.025],
            [1.00, 1.18],
            [0.23, 0.41],
            art::IVORY,
        );
    }
    h.block([2.96, 3.04], [0.22, 2.60], [0.30, 0.52], art::GOLD);
    glass(h, 0.66, 1.62, 0.75, 2.43, 0.76, start);
    glass(h, 4.46, 6.61, 0.62, 2.40, 0.76, start);
    for x in [1.93, 4.07] {
        h.block([x - 0.13, x + 0.13], [1.42, 1.94], [0.30, 0.55], art::DARK);
        h.block([x - 0.08, x + 0.08], [1.52, 1.86], [0.21, 0.31], art::IVORY);
    }
    for (a, b) in [(0.39, 1.49), (6.37, 7.57)] {
        h.block([a, b], [0.20, 0.57], [0.22, 0.70], BRICK);
        h.block([a - 0.03, b + 0.03], [0.51, 0.65], [0.18, 0.73], art::GOLD);
        if snow {
            h.block([a, b], [0.65, 0.73], [0.23, 0.68], art::SNOW);
        }
        for i in 0..4 {
            let x = a + 0.14 + i as f32 * (b - a - 0.28) / 3.;
            let y = 0.95 + 0.13 * (i % 2) as f32;
            h.block([x - 0.08, x + 0.08], [0.57, y], [0.32, 0.55], PLANT);
            h.block(
                [x - 0.12, x + 0.12],
                [y - 0.04, y + 0.08],
                [0.27, 0.60],
                if snow { art::SNOW } else { RED },
            );
        }
    }
    // Right-hand red pennant is in the source storefront; keep it clear of glass.
    h.panel(
        [
            [6.63, 1.74, 0.24],
            [7.35, 1.74, 0.24],
            [7.35, 2.73, 0.24],
            [6.63, 2.73, 0.24],
        ],
        RED,
    );
    h.panel(
        [
            [6.63, 1.74, 0.24],
            [6.99, 1.49, 0.24],
            [7.35, 1.74, 0.24],
            [7.35, 1.74, 0.24],
        ],
        RED,
    );
    h.block([6.87, 7.11], [2.03, 2.12], [0.20, 0.23], art::IVORY);
    h.block([6.95, 7.03], [1.93, 2.22], [0.19, 0.23], art::IVORY);
}
fn glass(h: &mut Structure<'_>, l: f32, r: f32, b: f32, t: f32, d: f32, start: usize) {
    h.block(
        [l - 0.08, r + 0.08],
        [b - 0.08, t + 0.08],
        [d - 0.03, d + 0.09],
        art::GOLD,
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
        art::DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_stays_inside_authentic_plot() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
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
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 6.5
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(o.normals.iter().flatten().all(|p| p.is_finite()));
        }
    }
    #[test]
    fn complete_native_glyphs_claim_only_this_address() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..8 {
            for x in 0..8 {
                let (b, v) = art::source(x, y);
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = "johto_glacier_rail".into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(8, 8, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(12, 40);
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut r = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert!(r.iter().all(|x| *x));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 64],
            ..Default::default()
        };
        let mut c = vec![false; 64];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert!(c.iter().all(|x| *x));
        assert_eq!(m.rigid_buildings.len(), 1);
        f.tiles[1].source.tile_index = 0;
        let mut r = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert!(!r.contains(&true));
    }
}
