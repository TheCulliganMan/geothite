//! The actual Rochester medical clinic is a special native block recipe, not
//! a stock Johto pavilion. Keep its original four courses and southern warp.
use super::*;
#[path = "rochester_clinic_art.rs"]
mod art;
const MAP: &str = "MnRochester";
const GLASS: Paint = [0.053, 0.24, 0.30];
const BRICK: Paint = [0.37, 0.21, 0.14];
const PLANT: Paint = [0.09, 0.29, 0.12];
const RED: Paint = [0.68, 0.18, 0.14];
fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == [28, 8]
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
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [30., 14.]) >= 0.5;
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
    super::super::mark_authored_rect(mesh, g, [l, t, 8, 8], "northstar/rochester-clinic");
}

fn shell(h: &mut Structure<'_>, snow: bool, start: usize) {
    h.block(
        [0.10, 7.90],
        [0., 0.20],
        [0.10, 7.90],
        if snow { art::SNOW } else { [0.49, 0.43, 0.32] },
    );
    h.block([0.32, 7.68], [0.20, 3.37], [0.76, 7.46], BRICK);
    // The native clinic has a narrow warm sandstone cornice band, red eave
    // and actual teal window bays, not a tall glazed hospital slab.
    h.block([0.20, 7.80], [2.84, 3.17], [0.54, 7.65], art::CREAM);
    h.block([0.13, 7.87], [3.17, 3.41], [0.34, 7.70], art::RED_DARK);
    h.block([0.18, 7.82], [3.40, 3.49], [0.28, 7.72], art::CYAN);
    if snow {
        h.block([0.20, 7.80], [3.49, 3.56], [0.30, 0.52], art::SNOW);
    }
    for x in [0.45, 7.55] {
        h.block([x - 0.12, x + 0.12], [0.32, 3.10], [0.52, 0.82], art::GOLD);
    }
    for (l, r) in [(0.89, 1.75), (4.52, 7.15)] {
        glass(h, l, r, 0.62, 2.63, 0.75, start);
    }
    // Complete original entrance x2..3, physically modeled paired glazed
    // sliding leaves and modest red/ivory awning above.
    h.block([2.03, 3.97], [0.20, 2.72], [0.43, 0.78], art::RED_DARK);
    for (l, r) in [(2.15, 2.93), (3.07, 3.85)] {
        glass(h, l, r, 0.64, 2.51, 0.43, start);
        h.block([l, r], [0.32, 0.54], [0.28, 0.44], art::RED);
        h.block([l, r], [1.06, 1.12], [0.29, 0.37], art::RED_HIGH);
    }
    h.block([2.96, 3.04], [0.25, 2.64], [0.27, 0.46], art::GOLD);
    h.block([1.84, 4.16], [0.20, 0.32], [0.12, 0.61], art::RED);
    for (q, c) in art::roof(snow)
        .into_iter()
        .chain(art::emblem())
        .chain(art::canopy(snow))
    {
        h.panel(q, c);
    }
    // Two low blue clerestory strips beside the physical center medallion.
    for (l, r) in [(0.68, 2.63), (5.37, 7.32)] {
        h.block([l, r], [3.53, 3.74], [0.41, 0.58], art::RED_DARK);
        for i in 0..4 {
            let x = l + 0.10 + i as f32 * (r - l - 0.20) / 4.;
            h.block([x, x + 0.22], [3.57, 3.70], [0.36, 0.44], art::CYAN);
        }
    }
    h.block([3.60, 4.40], [3.38, 4.64], [0.45, 0.78], art::RED_DARK);
    // Separate red medical cross, exactly on the right street-facing sign.
    h.block([6.05, 7.35], [1.11, 2.44], [0.23, 0.59], art::RED_DARK);
    h.block([6.11, 7.29], [1.17, 2.38], [0.15, 0.24], art::WHITE);
    h.block([6.51, 6.89], [1.33, 2.22], [0.10, 0.16], art::RED);
    h.block([6.29, 7.11], [1.55, 1.98], [0.09, 0.15], art::RED);
    // Native planters remain within the original storefront and retain their
    // dark wood and distinct winter cap, not a garden on the sidewalk.
    for (a, b) in [(0.50, 1.70), (4.53, 6.03)] {
        h.block([a, b], [0.23, 0.58], [0.16, 0.64], BRICK);
        h.block([a - 0.03, b + 0.03], [0.51, 0.65], [0.13, 0.68], art::GOLD);
        if snow {
            h.block([a, b], [0.65, 0.72], [0.18, 0.62], art::SNOW);
        }
        for i in 0..4 {
            let x = a + 0.15 + i as f32 * (b - a - 0.30) / 3.;
            let y = 0.90 + 0.12 * (i % 2) as f32;
            h.block([x - 0.06, x + 0.06], [0.57, y], [0.29, 0.52], PLANT);
            h.block(
                [x - 0.10, x + 0.10],
                [y - 0.04, y + 0.07],
                [0.25, 0.57],
                if snow { art::SNOW } else { RED },
            );
        }
    }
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
        art::RED_DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_native_clinic_occupies_only_original_lot() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..8 {
            for x in 0..8 {
                let (b, v) = art::source(x, y);
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = "johto_modern".into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(8, 8, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(28, 8);
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut rs = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(rs.iter().all(|v| *v));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 64],
            ..Default::default()
        };
        let mut c = vec![false; 64];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert!(c.iter().all(|v| *v));
        assert_eq!(m.rigid_buildings.len(), 1);
        f.tiles[1].source.tile_index ^= 1;
        let mut rs = vec![false; 64];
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
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 5.4
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(o.normals.iter().flatten().all(|p| p.is_finite()));
        }
    }
}
