//! Rochester's freestanding native clock tower. The 2D plot stands above
//! ordinary FLOOR for its upper image and has only two lower movement rows
//! of masonry, including the west door. Only the base can occlude players.
use super::*;
use bevy::prelude::IVec2;
#[path = "rochester_clock_art.rs"]
mod art;
const MAP: &str = "MnRochester";
const ORIGIN: IVec2 = IVec2::new(20, 40);
const LABEL: &str = "northstar/rochester-clock-tower";
const FLOOR_LABEL: &str = "northstar/rochester-clock-approach";
const BRICK: Paint = [0.34, 0.115, 0.082];
const MORTAR: Paint = [0.16, 0.047, 0.032];
const LIMESTONE: Paint = [0.65, 0.56, 0.44];
const COPPER_TOP: Paint = [0.054, 0.32, 0.29];
const COPPER_SHADE: Paint = [0.021, 0.13, 0.13];
const GLASS: Paint = [0.042, 0.23, 0.32];
const SNOW: Paint = [0.88, 0.94, 0.98];

// Exact full-floor stock modern recipes from the archived same native
// bank. These are not a color inference: 2D's ClockTower plot explicitly
// requires ordinary FLOOR in all upper four native movement rows.
const FLOORS: &[(u16, [u16; 16])] = &[
    (0x00, [0; 16]),
    (0x01, [6; 16]),
    (0x02, [5; 16]),
    (0x04, [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5]),
    (0x06, [47; 16]),
    (0x07, [0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0]),
    (0x71, [60; 16]),
    (
        0x7f,
        [54, 54, 54, 54, 6, 6, 6, 6, 54, 54, 54, 54, 6, 6, 6, 6],
    ),
    (0xa3, [5, 5, 5, 5, 6, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6]),
    (0xa4, [5, 6, 6, 6, 5, 6, 6, 6, 5, 5, 6, 6, 5, 5, 6, 6]),
    (0xac, [6, 6, 5, 5, 6, 6, 6, 5, 6, 6, 5, 5, 6, 6, 6, 5]),
    (0xad, [6, 6, 5, 6, 6, 6, 6, 6, 5, 6, 6, 5, 5, 5, 5, 5]),
];
const DOOR: [u16; 16] = [
    26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58,
];
const BLOCKED: [u16; 16] = [
    30, 31, 30, 31, 19, 21, 19, 21, 19, 21, 19, 21, 62, 63, 62, 63,
];

fn plot(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<(usize, usize)> {
    let t = cells.iter().find(|t| {
        frame.scenery_map_at(t.column, t.row) == MAP
            && frame.scenery_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32)
                == ORIGIN
    })?;
    let (l, top) = (t.column as usize, t.row as usize);
    if l + 8 > g.width || top + 12 > g.height || t.source.metatile_id != 1 {
        return None;
    }
    // The old immutable source contained all donor05. It does not qualify:
    // actual runtime must have the same ordinary FLOOR plot the classic
    // clock renderer validates. Preserve other maps/changed source shadows.
    for z in 0..12 {
        for x in 0..8 {
            let t = cells.get((top + z) * g.width + l + x)?;
            let src = &t.source;
            if frame.scenery_map_at(t.column, t.row) != MAP
                || frame.scenery_grid_origin_at(t.column, t.row)
                    + IVec2::new(t.column as i32, t.row as i32)
                    != ORIGIN + IVec2::new(x as i32, z as i32)
                || src.tileset_id.as_ref() != "johto_modern"
                || src.subtile_column != x as u8 % 4
                || src.subtile_row != z as u8 % 4
            {
                return None;
            }
            let phase = z % 4 * 4 + x % 4;
            if z < 8 {
                let (id, recipe) = FLOORS.iter().find(|(id, _)| *id == src.metatile_id)?;
                if *id != src.metatile_id || recipe[phase] != src.tile_index {
                    return None;
                }
            } else if x < 4 {
                if src.metatile_id != 0x1a || DOOR[phase] != src.tile_index {
                    return None;
                }
            } else if src.metatile_id != 5 || BLOCKED[phase] != src.tile_index {
                return None;
            }
        }
    }
    Some((l, top))
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    let Some((l, top)) = plot(frame, cells, g) else {
        return;
    };
    // Only original blocked lower base occupies tree/model collision roles.
    if (8..12)
        .any(|z| reserved[(top + z) * g.width + l..(top + z) * g.width + l + 8].contains(&true))
    {
        return;
    }
    for z in 8..12 {
        reserved[(top + z) * g.width + l..(top + z) * g.width + l + 8].fill(true);
    }
}
fn flat(mesh: &mut SurfaceMeshData, g: &GridGeometry, index: usize, y: f32, c: Paint) {
    let (w, e, n, s) = g.bounds(index % g.width, index / g.width);
    super::super::append_solid_quad(
        mesh,
        [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
        [0., 1., 0.],
        [c[0], c[1], c[2], 1.],
    );
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some((left, top)) = plot(frame, cells, g) else {
        return;
    };
    let idx = |x: usize, z: usize| (top + z) * g.width + left + x;
    let base = mesh.footing_heights[idx(0, 8)];
    if !base.is_finite()
        || base.abs() > 0.001
        || (8..12).any(|z| {
            (0..8).any(|x| {
                let i = idx(x, z);
                claimed[i]
                    || mesh.authored_cells[i].is_some()
                    || (mesh.footing_heights[i] - base).abs() > 0.001
            })
        })
    {
        return;
    }
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [24., 50.]) >= 0.5;
    // Only proven ordinary paths are replaced by native-grade stone courses
    // to remove the legacy flat tower raster from the overhead survey. Lawn
    // uses the same regional pigment; uncommon decorative floor remains in
    // its existing native pipeline. No new support or traversal is introduced.
    for z in 0..8 {
        for x in 0..8 {
            let i = idx(x, z);
            if claimed[i]
                || mesh.authored_cells[i].is_some()
                || (mesh.footing_heights[i] - base).abs() > 0.001
            {
                continue;
            }
            let src = &cells[i].source;
            let (w, e, n, s) = g.bounds(left + x, top + z);
            let local = [20 + x as i32, 40 + z as i32];
            match src.tile_index {
                6 | 47 => {
                    let material = if src.tile_index == 47 {
                        super::super::new_bark::GroundMaterial::Pavers
                    } else {
                        super::super::new_bark::GroundMaterial::Path
                    };
                    let start = mesh.solid.positions.len();
                    let origin = frame
                        .scenery_grid_origin_at(cells[i].column, cells[i].row)
                        .to_array();
                    super::super::new_bark::city_paving::append(
                        &mut mesh.solid,
                        [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
                        g,
                        origin,
                        material,
                        0,
                    );
                    if snow {
                        for p in &mut mesh.solid.colors[start..] {
                            for k in 0..3 {
                                p[k] = p[k] * 0.20 + [0.79, 0.86, 0.92][k] * 0.80;
                            }
                        }
                    }
                }
                5 | 3 => {
                    let colors = [[0, 0], [0, 1], [1, 1], [1, 0]].map(|[dx, dz]| {
                        super::super::new_bark::regional_lawn_vertex(
                            MAP,
                            frame.snow_ground,
                            [local[0] as f32 + dx as f32, local[1] as f32 + dz as f32],
                        )
                    });
                    super::super::append_quad_colors(
                        &mut mesh.solid,
                        [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
                        [0., 1., 0.],
                        [[0.; 2]; 4],
                        colors,
                    );
                }
                _ => continue,
            }
            claimed[i] = true;
            mesh.authored_cells[i] = Some(FLOOR_LABEL);
        }
    }
    // Base covers exactly the eight-by-four WALL donor glyphs. Reserve and
    // replace their old canopy with permanent stone footing; no upper floor
    // is occupied by the tower itself.
    for z in 8..12 {
        for x in 0..8 {
            let i = idx(x, z);
            flat(
                &mut mesh.solid,
                g,
                i,
                base,
                if snow {
                    [0.78, 0.85, 0.90]
                } else {
                    [0.57, 0.53, 0.42]
                },
            );
            claimed[i] = true;
            mesh.authored_cells[i] = Some(LABEL);
        }
    }
    let (west, _, _, _) = g.bounds(left, top + 8);
    let (hinge, _, _, south) = g.bounds(left + 3, top + 11);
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
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(hinge, south),
        });
}
fn shell(h: &mut Structure<'_>, snow: bool, start: usize) {
    // The building rests only inside the original two lower movement rows:
    // four source glyphs deep. Three setbacks follow the native image.
    for (x, d, a, b) in [
        (0.08, 0.08, 0., 0.27),
        (0.20, 0.18, 0.27, 0.46),
        (0.34, 0.29, 0.46, 0.59),
    ] {
        h.block([x, 8. - x], [a, b], [d, 4. - d], LIMESTONE);
    }
    h.block([0.34, 7.66], [0.58, 4.72], [0.29, 3.71], BRICK);
    h.block([0.22, 7.78], [4.68, 4.85], [0.22, 3.78], LIMESTONE);
    h.block([0.91, 7.09], [4.81, 7.05], [0.55, 3.45], BRICK);
    h.block([0.84, 7.16], [6.93, 7.13], [0.46, 3.54], LIMESTONE);
    h.block([1.49, 6.51], [7.09, 10.26], [0.76, 3.24], BRICK);
    // Detailed brick courses on all visible faces, with wider lower pilasters.
    for (l, r, a, b, front, back) in [
        (0.34, 7.66, 0.58, 4.72, 0.29, 3.71),
        (0.91, 7.09, 4.81, 7.05, 0.55, 3.45),
        (1.49, 6.51, 7.09, 10.26, 0.76, 3.24),
    ] {
        let n = ((b - a) / 0.29) as usize;
        for row in 0..n {
            let y = a + 0.12 + row as f32 * 0.29;
            h.block(
                [l, r],
                [y, y + 0.022],
                [front - 0.024, front + 0.012],
                MORTAR,
            );
            h.block([l, r], [y, y + 0.022], [back - 0.012, back + 0.024], MORTAR);
            let count = ((r - l) / 0.85) as usize;
            for i in 0..count {
                let x = l + 0.20 + i as f32 * 0.85 + if row % 2 == 0 { 0. } else { 0.42 };
                if x > r - 0.08 {
                    continue;
                }
                h.block(
                    [x - 0.014, x + 0.014],
                    [y, y + 0.27],
                    [front - 0.024, front + 0.012],
                    MORTAR,
                );
            }
        }
    }
    for x in [0.56, 1.72, 4.42, 5.78, 7.24] {
        h.block([x - 0.16, x + 0.16], [0.59, 4.64], [0.19, 0.44], LIMESTONE);
        h.block([x - 0.24, x + 0.24], [0.62, 0.87], [0.13, 0.49], STONE);
    }
    for x in [1.15, 2.40, 3.75, 5.10, 6.48] {
        for (d, rear) in [(0.20, false), (3.78, true)] {
            if !rear && (1.9..4.1).contains(&x) {
                continue;
            }
            h.block(
                [x - 0.40, x + 0.40],
                [0.95, 3.85],
                [d - 0.05, d + 0.14],
                LIMESTONE,
            );
            let first = h.surface.positions.len();
            let a = if rear {
                [d + 0.14, d + 0.16]
            } else {
                [d - 0.095, d - 0.05]
            };
            h.block([x - 0.27, x + 0.27], [1.10, 3.68], a, GLASS);
            let end = h.surface.positions.len();
            city_lights::mark_window(h.surface, first..end, start, false);
            let z = if rear {
                [d + 0.15, d + 0.175]
            } else {
                [d - 0.12, d - 0.07]
            };
            h.block([x - 0.035, x + 0.035], [1.10, 3.68], z, COPPER_SHADE);
            h.block([x - 0.28, x + 0.28], [2.37, 2.45], z, COPPER_SHADE);
        }
    }
    // The native sill starts two cells east of the west wall. Keep the
    // face proud of the brickwork and inside the two solid base rows.
    h.block([1.91, 4.09], [0.31, 3.92], [0.09, 0.33], LIMESTONE);
    h.block([2.05, 3.95], [0.37, 3.72], [0.067, 0.14], MORTAR);
    for left in [2.12, 3.03] {
        h.block([left, left + 0.85], [0.41, 3.06], [0.051, 0.095], COPPER_SHADE);
        let pane = h.surface.positions.len();
        h.block([left + 0.09, left + 0.76], [1.78, 2.91], [0.037, 0.06], GLASS);
        let end = h.surface.positions.len();
        city_lights::mark_window(h.surface, pane..end, start, false);
        for y in [0.57, 1.05] {
            h.block([left + 0.1, left + 0.75], [y, y + 0.39], [0.028, 0.061], COPPER_TOP);
        }
        h.block([left + 0.39, left + 0.46], [1.78, 2.91], [0.02, 0.06], COPPER_TOP);
        h.block([left + 0.07, left + 0.78], [2.36, 2.43], [0.02, 0.06], COPPER_TOP);
    }
    for x in [2.87, 3.13] {
        h.block([x - 0.037, x + 0.037], [1.31, 1.73], [0.006, 0.071], [0.91, 0.55, 0.13]);
    }
    h.block([2.1, 3.9], [3.14, 3.62], [0.025, 0.086], GLASS);
    for x in [2.48, 3., 3.52] {
        h.block([x - 0.04, x + 0.04], [3.14, 3.62], [0.012, 0.064], LIMESTONE);
    }
    h.block([1.83, 4.17], [3.8, 3.99], [0.01, 0.37], COPPER_TOP);
    h.block([1.96, 4.04], [0.01, 0.35], [0.009, 0.47], LIMESTONE);
    // Native stepped spire in patinated teal copper with narrow cream bands.
    for (l, r, y0, y1, d0, d1) in [
        (1.33, 6.67, 10.20, 10.53, 0.66, 3.34),
        (2.02, 5.98, 10.53, 10.97, 0.93, 3.07),
        (2.95, 5.05, 10.97, 11.48, 1.26, 2.74),
    ] {
        h.block([l, r], [y0, y1], [d0, d1], COPPER_TOP);
        h.block(
            [l - 0.055, r + 0.055],
            [y0, y0 + 0.08],
            [d0 - 0.05, d1 + 0.05],
            LIMESTONE,
        );
        h.block(
            [l - 0.05, r + 0.05],
            [y1 - 0.08, y1],
            [d0 - 0.045, d1 + 0.045],
            COPPER_SHADE,
        );
        if snow {
            // Exposed shoulders of lower tier; snow cap is actual shallow mesh.
            let next = if y1 < 10.7 {
                0.69
            } else if y1 < 11.1 {
                0.93
            } else {
                (r - l) * 0.5
            };
            h.block([l, r.min(l + next)], [y1, y1 + 0.075], [d0, d1], SNOW);
            h.block([l.max(r - next), r], [y1, y1 + 0.075], [d0, d1], SNOW);
        }
    }
    // Two tall limestone clock pilasters and the original round enamel dial.
    for x in [1.71, 6.29] {
        h.block([x - 0.16, x + 0.16], [6.94, 10.14], [0.55, 0.83], LIMESTONE);
    }
    h.block([2.02, 5.98], [6.62, 6.84], [0.42, 0.83], GOLD);
    // Source clock is mounted at front face of top tier: a deep center
    // and thin rim/raised hour marks remain visible in angled camera.
    h.block([2.0, 6.0], [6.57, 10.34], [0.31, 0.79], BRICK);
    for (i, (q, k)) in art::clock(4., 8.45, 0.29).into_iter().enumerate() {
        let first = h.surface.positions.len();
        h.panel(q, k);
        if i < 240 && i % 5 == 4 {
            let end = h.surface.positions.len();
            city_lights::mark_window(h.surface, first..end, start, false);
        }
    }
    if snow {
        h.block([0.23, 0.96], [4.85, 4.92], [0.25, 3.75], SNOW);
        h.block([7.04, 7.77], [4.85, 4.92], [0.25, 3.75], SNOW);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::IVec2;
    #[test]
    fn native_clock_never_claims_old_forest_and_owns_only_real_base() {
        use crate::mesh::tests::{frame, source_with_tile};
        use bevy::prelude::UVec2;
        let g = GridGeometry {
            width: 8,
            height: 12,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let fixture = |active| {
            let mut tiles = Vec::new();
            for z in 0..12 {
                for x in 0..8 {
                    let phase = z % 4 * 4 + x % 4;
                    let (b, glyph) = match (active, z < 8, x < 4) {
                        (true, true, _) => (1, 6),
                        (true, false, true) => (0x1a, DOOR[phase]),
                        _ => (5, BLOCKED[phase]),
                    };
                    let mut s = source_with_tile(b, x as u8 % 4, z as u8 % 4, glyph);
                    s.tileset_id = "johto_modern".into();
                    tiles.push(s);
                }
            }
            let mut f = frame(8, 12, tiles);
            f.map_id = MAP.into();
            f.grid_origin = ORIGIN;
            f.source_map_size_core_tiles = Some(UVec2::new(40, 32));
            f
        };
        let mut reserved = vec![false; 96];
        let old = fixture(false);
        reserve(
            &old,
            &old.tiles.iter().collect::<Vec<_>>(),
            &g,
            &mut reserved,
        );
        assert!(reserved.iter().all(|v| !*v));
        let f = fixture(true);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        reserve(&f, &cells, &g, &mut reserved);
        assert_eq!(reserved.iter().filter(|v| **v).count(), 32);
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 96],
            authored_cells: vec![None; 96],
            ..Default::default()
        };
        append(&mut mesh, &f, &cells, &g, &mut vec![false; 96]);
        assert_eq!(
            mesh.authored_cells
                .iter()
                .filter(|v| **v == Some(LABEL))
                .count(),
            32
        );
        assert_eq!(mesh.footing_heights, vec![0.; 96]);
        assert!(
            mesh.solid
                .positions
                .iter()
                .filter(|p| p[1] > 0.25)
                .all(|p| p[2] >= 8. && p[2] <= 12.)
        );
    }
}
