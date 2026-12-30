//! Timber spans and walks. Match complete dry panels on their source
//! maps after terrain fitting. The deck and water keep their own supports.

use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, Panel, SurfaceMeshData, TerrainMeshData, fishing};

const SPRUCE: [f32; 3] = [0.018, 0.208, 0.138];
const BRASS: [f32; 3] = [0.96, 0.534, 0.092];
const CEDAR: [f32; 3] = [0.346, 0.147, 0.054];
const HEARTWOOD: [f32; 3] = [0.164, 0.073, 0.037];
const IRON: [f32; 3] = [0.058, 0.079, 0.087];

#[derive(Clone, Copy)]
enum Span {
    Brook,
    Boardwalk,
    CampWalk,
    WestPier,
    EastPier,
    Step,
}

// Local movement-square address and number of 32px deck panels.
fn sites(map: &str) -> &'static [([i32; 2], usize, Span)] {
    match map {
        "MnLakeItasca" => &[([22, 25], 1, Span::Brook)],
        // The two inner floor rows of the Young Mississippi crossing.
        // Both outer stake rows stay with their original post models.
        "MnR14C00R00" => &[([42, 37], 6, Span::Boardwalk)],
        "MnBoundaryWaters" => &[
            ([42, 24], 3, Span::CampWalk),
            ([12, 16], 6, Span::WestPier),
            ([90, 12], 6, Span::WestPier),
        ],
        "MnR18C00R00" => &[
            ([16, 22], 8, Span::EastPier),
            ([12, 34], 5, Span::EastPier),
            ([14, 33], 1, Span::Step),
        ],
        _ => &[],
    }
}

// The geometry projection can substitute individual donor cells while
// retaining the native artwork. Resolve dry ground at the address in the
// owning map, including a connected map's offset, just as on fishing piers.
fn dry(frame: &VisualWorldFrame, map: &str, tile: &VisualTile) -> bool {
    frame.source_map_at(tile.column, tile.row) == map
        && !crate::cave_water::live_outdoor_water(tile, map)
        && tile.source.tile_index != 0x14
        && !matches!(tile.source.metatile_id, 0x35 | 0x76 | 0x79 | 0x7a)
}

// Route 18's compiled dry decks are authentic native 0x88 FLOOR courses;
// the lower half of 0x89 is FLOOR and the upper half is WATER. Require the
// complete original bank/cell recipe before publishing a physical support
// surface. We never promote a borrowed terrain donor, prop or water course.
const R18_DECK: [u16; 16] = [
    0x9f, 0x9f, 0x9f, 0x9f, 0x9d, 0x9e, 0x9d, 0x9e, 0xc3, 0xc3, 0xc3, 0xc3, 0x9f, 0x9f, 0x9f, 0x9f,
];
const R18_STEP: [u16; 8] = [0x9f, 0x9f, 0x9f, 0x9f, 0x9d, 0x9e, 0x9d, 0x9e];
fn r18_native_support(
    span: Span,
    cells: &[&VisualTile],
    indices: impl Iterator<Item = usize>,
) -> bool {
    let (block, offset, recipe): (u16, u8, &[u16]) = match span {
        Span::EastPier => (0x88, 0, &R18_DECK),
        Span::Step => (0x89, 2, &R18_STEP),
        _ => return false,
    };
    let mut count = 0;
    for (j, i) in indices.enumerate() {
        let Some(tile) = cells.get(i) else {
            return false;
        };
        let s = &tile.source;
        if s.tileset_id.as_ref() != "mn_r18_shore"
            || s.metatile_id != block
            || s.subtile_column != (j % 4) as u8
            || s.subtile_row != offset + (j / 4) as u8
            || recipe.get(j) != Some(&s.tile_index)
        {
            return false;
        }
        count += 1;
    }
    count == recipe.len()
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    let mut visit = |map: &str, origin: IVec2| {
        for &(address, count, span) in sites(map) {
            let first = IVec2::from_array(address) * 2 + origin - frame.grid_origin;
            let depth = if matches!(span, Span::Step) { 2 } else { 4 };
            for i in 0..count {
                let Ok(col) = usize::try_from(first.x + 4 * i as i32) else {
                    continue;
                };
                let Ok(row) = usize::try_from(first.y) else {
                    continue;
                };
                if col + 4 > grid.width || row + depth > grid.height {
                    continue;
                }
                let start = row * grid.width + col;
                let indices = (0..4 * depth).map(|j| start + j / 4 * grid.width + j % 4);
                if !indices.clone().all(|k| dry(frame, map, cells[k])) {
                    continue;
                }
                let boardwalk = matches!(span, Span::Boardwalk);
                let pier = matches!(span, Span::EastPier | Span::Step);
                if pier && !r18_native_support(span, cells, indices.clone()) {
                    continue;
                }
                // Both floor halves must belong to this crossing. Reject
                // cropped panels, replacement props and the actual post rows.
                if boardwalk && !indices.clone().enumerate().all(|(local, k)| {
                    let s = &cells[k].source;
                    let x = address[0] * 2 + (4 * i + local % 4) as i32;
                    let y = address[1] * 2 + (local / 4) as i32;
                    s.tile_index == 6
                        && s.subtile_column == x.rem_euclid(4) as u8
                        && s.subtile_row == y.rem_euclid(4) as u8
                        && crystal_render_api::winter_scenery::causeway_native_source(
                            map, &s.tileset_id, x, y, s.metatile_id, s.tile_index,
                        )
                }) {
                    continue;
                }
                let fitted = pier || boardwalk || matches!(span, Span::WestPier);
                if fitted && !indices.clone().all(|k| {
                    mesh.footing_heights.get(k).is_some_and(|h| h.is_finite())
                }) {
                    continue;
                }
                let Some(base) = indices
                    .clone()
                    .filter_map(|k| mesh.footing_heights.get(k).copied())
                    .filter(|h| h.is_finite())
                    .reduce(f32::max)
                else {
                    continue;
                };
                let (west, _, north, _) = grid.bounds(col, row);
                let panel = Panel {
                    west,
                    north,
                    base,
                    u: grid.tile_width,
                    v: grid.tile_height * depth as f32 / 4.,
                };
                let seed = address[0] + 2 * i as i32;
                let snow=crate::minnesota::frame_snow_cover(frame,map,
                    [(address[0]*2+4*i as i32) as f32,(address[1]*2) as f32])>=0.5;
                let out = &mut mesh.solid;
                let first=out.positions.len();
                match span {
                    Span::EastPier => fishing::append(&panel, out, seed, i + 1 == count),
                    Span::WestPier => {
                        fishing::append(&panel, out, seed, false);
                        panel.moorings(out, map, i, i == 0);
                        if i == 0 {
                            panel.timber(out, [-0.07, 0.064, -2.25, 0.083, 0., 4.], CEDAR);
                        }
                    }
                    Span::Brook | Span::CampWalk | Span::Step | Span::Boardwalk => {
                        walk(&panel, out, seed);
                        if matches!(span, Span::Brook) {
                            bridge(&panel, out);
                        }
                    }
                }
                if snow {panel.snow_top(out,first);}
                // Actual dressed board crest, shared by field presentation footing and battle anchors.
                if fitted {
                    let top = panel.base + fishing::PLANK_TOP * panel.v;
                    for k in indices {
                        mesh.footing_heights[k] = top;
                    }
                }
            }
        }
    };
    if !frame
        .source_regions
        .iter()
        .any(|region| region.map_id == frame.map_id)
    {
        visit(&frame.map_id, IVec2::ZERO);
    }
    for region in frame.source_regions.iter() {
        visit(&region.map_id, region.origin);
    }
}

// Sealed plank joints over the original drawing. Survey-green nosing and
// brass joint plates stay flush on the all-direction camp trail.
fn walk(panel: &Panel, out: &mut SurfaceMeshData, seed: i32) {
    panel.timber(out, [0., 4., -0.14, 0.046, 0., 4.], HEARTWOOD);
    for index in 0..6 {
        fishing::plank(panel, out, seed, index);
    }
    for z in [0., 3.84] {
        panel.timber(out, [0., 4., -0.11, 0.089, z, z + 0.16], SPRUCE);
        for x in [0.04, 3.74] {
            panel.timber(out, [x, x + 0.22, 0.082, 0.10, z, z + 0.16], BRASS);
        }
    }
}

// East and west remain open to the trail. The piles sit outside the
// central channel and the rails stay at the water-facing edges.
fn bridge(panel: &Panel, out: &mut SurfaceMeshData) {
    for z in [0.03, 3.97] {
        panel.timber(out, [0., 4., -0.41, 0.047, z - 0.148, z + 0.148], HEARTWOOD);
        panel.timber(out, [0., 4., -0.17, 0.083, z - 0.17, z + 0.17], CEDAR);
        for x in [0.28, 3.72] {
            post(panel, out, x, z);
        }
        for (low, high, half, paint) in [
            (0.21, 0.31, 0.064, SPRUCE),
            (0.93, 1.065, 0.084, SPRUCE),
            (1.054, 1.13, 0.097, CEDAR),
        ] {
            panel.timber(out, [0.34, 3.66, low, high, z - half, z + half], paint);
        }
        for (a, b, y, h) in [
            (0.34, 1.16, 0.93, 0.27),
            (1.16, 2., 0.27, 0.93),
            (2., 2.84, 0.93, 0.27),
            (2.84, 3.66, 0.27, 0.93),
        ] {
            let profile = |d| {
                [
                    [a, y - 0.064, d],
                    [b, h - 0.064, d],
                    [b, h + 0.064, d],
                    [a, y + 0.064, d],
                ]
            };
            let back = profile(z - 0.046);
            let front = profile(z + 0.046);
            fishing::face(panel, out, front, CEDAR, [0.76, 0.76, 1., 1.]);
            let [a, b, c, d] = back;
            fishing::face(panel, out, [d, c, b, a], CEDAR, [1., 1., 0.76, 0.76]);
            for i in [0, 2] {
                fishing::face(
                    panel,
                    out,
                    [front[i], back[i], back[i + 1], front[i + 1]],
                    HEARTWOOD,
                    [1.; 4],
                );
            }
        }
    }
}

// Tarred feet under the waterline, iron bands at the beam, and bright
// end grain inside the chamfered green and gold survey caps.
fn post(panel: &Panel, out: &mut SurfaceMeshData, x: f32, z: f32) {
    let ring = |radius, y| {
        std::array::from_fn::<_, 8, _>(|i| {
            let (s, c) = ((i as f32 + 0.5) * std::f32::consts::FRAC_PI_4).sin_cos();
            [x + c * radius, y, z + s * radius]
        })
    };
    let mut lower = ring(0.192, -0.84);
    for (r, y, paint, shade) in [
        (0.19, -0.1, HEARTWOOD, 0.35),
        (0.18, 0.12, IRON, 0.74),
        (0.155, 1.07, CEDAR, 0.74),
        (0.19, 1.11, SPRUCE, 0.83),
        (0.19, 1.18, BRASS, 0.92),
        (0.19, 1.29, SPRUCE, 0.92),
        (0.135, 1.36, SPRUCE, 1.),
    ] {
        let upper = ring(r, y);
        for i in 0..8 {
            let j = (i + 1) % 8;
            fishing::face(
                panel,
                out,
                [lower[i], upper[i], upper[j], lower[j]],
                paint,
                [shade, 1., 1., shade],
            );
        }
        lower = upper;
    }
    for i in [1, 3, 5] {
        fishing::face(
            panel,
            out,
            [lower[0], lower[i + 2], lower[i + 1], lower[i]],
            [0.64, 0.35, 0.13],
            [1.; 4],
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2, Vec3};
    use crystal_render_api::{VisualSourceRegion, VisualTileSource, VisualWorldFrame};

    use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append};
    use crate::mesh::{outdoor_water, tests as fixture};
    use crate::scenery_finish::ATLAS_PAINT_UV;

    fn render_data(frame: &VisualWorldFrame) -> (TerrainMeshData, Vec<f32>) {
        let grid = GridGeometry {
            width: frame.grid_size.x as usize,
            height: frame.grid_size.y as usize,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let count = frame.tiles.len();
        // Shore fitting may leave a shallow relief under the same dry
        // panel. The sill should land on its highest point.
        let heights: Vec<_> = (0..count)
            .map(|index| if index % 2 == 0 { 2.98 } else { 3. })
            .collect();
        let mut mesh = TerrainMeshData {
            footing_heights: heights.clone(),
            authored_cells: vec![None; count],
            ..Default::default()
        };
        append(
            &mut mesh,
            frame,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &grid,
        );
        if frame.map_id.as_ref() != "MnR18C00R00" {
            assert_eq!(mesh.footing_heights, heights);
        }
        assert!(mesh.authored_cells.iter().all(Option::is_none));
        assert!(mesh.textured.positions.is_empty());
        assert!(mesh.solid.uvs.iter().all(|uv| *uv == ATLAS_PAINT_UV));
        for tri in mesh.solid.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|index| Vec3::from_array(mesh.solid.positions[index as usize]));
            let n = Vec3::from_array(mesh.solid.normals[tri[0] as usize]);
            assert!((b - a).cross(c - a).dot(n) > 0.);
        }
        (mesh, heights)
    }
    fn render(frame: &VisualWorldFrame) -> SurfaceMeshData {
        render_data(frame).0.solid
    }

    fn boards(block: u16, column: u8, row: u8, glyph: u16, sheet: &str) -> VisualTileSource {
        let mut tile = fixture::source_with_tile(block, column, row, glyph);
        tile.tileset_id = sheet.into();
        tile
    }

    #[test]
    fn itasca_span_meets_the_water_without_blocking_either_lane() {
        let art = [
            0x9f, 0x9f, 0x9f, 0x9f, 0x9d, 0x9e, 0x9d, 0x9e, 0xc3, 0xc3, 0xc3, 0xc3, 0x9f, 0x9f,
            0x9f, 0x9f,
        ];
        let tiles = art
            .into_iter()
            .enumerate()
            .map(|(i, glyph)| {
                boards(
                    if i < 8 { 0x91 } else { 0x92 },
                    (i % 4) as u8,
                    ((i / 4 + 2) % 4) as u8,
                    glyph,
                    "mn_headwaters",
                )
            })
            .collect();
        let mut frame = fixture::frame(4, 4, tiles);
        frame.grid_origin = IVec2::new(44, 50);
        frame.map_id = "MnLakeItasca".into();
        let span = render(&frame);
        assert!(span.quad_count() < 520);
        assert!(
            span.positions
                .iter()
                .any(|p| (p[1] - (3. + 8. * 1.36)).abs() < 0.001)
        );
        for &[x, y, z] in &span.positions {
            assert!((0.0..=32.).contains(&x));
            if (2.0..30.).contains(&z) {
                assert!(y < 4., "walkway obstructed at {x}, {y}, {z}");
            }
        }
        for edge in [0., 32.] {
            let at_edge = |p: &&[f32; 3]| (p[2] - edge).abs() < 2.;
            assert!(
                span.positions
                    .iter()
                    .filter(at_edge)
                    .any(|p| p[1] < 3. + outdoor_water::level(8.))
            );
            assert!(span.positions.iter().filter(at_edge).any(|p| p[1] > 11.));
        }
        frame.grid_origin.x += 128;
        frame.map_id = "MnR08C00R00".into();
        frame.source_regions = [
            VisualSourceRegion {
                map_id: frame.map_id.clone(),
                origin: IVec2::ZERO,
                size: UVec2::splat(128),
            },
            VisualSourceRegion {
                map_id: "MnLakeItasca".into(),
                origin: IVec2::new(128, 0),
                size: UVec2::splat(96),
            },
        ]
        .into();
        assert_eq!(render(&frame), span);
        // A native ground donor changes the geometry cell alone. The
        // painted deck on the connected map must not lose its timbers.
        frame.tiles[8].source = fixture::source_with_tile(1, 0, 0, 6);
        assert_eq!(render(&frame), span);
        frame.grid_origin.x += 1;
        assert!(render(&frame).positions.is_empty());
        frame.grid_origin.x -= 1;
        frame.tiles[8].source.tile_index = 0x14;
        assert!(render(&frame).positions.is_empty());
    }

    #[test]
    fn camp_walk_fits_the_painted_and_projected_junctions() {
        let panels = [
            [
                0xcd, 0xcc, 0xcc, 0xcc, 0xc8, 0xc9, 0xca, 0xcb, 0xd0, 0xd1, 0xd0, 0xd1, 0xcf, 0xce,
                0xce, 0xce,
            ],
            [
                0xcc, 0xcc, 0xcc, 0xcc, 0xc8, 0xc9, 0xca, 0xcb, 0xd0, 0xd1, 0xd0, 0xd1, 0xce, 0xce,
                0xce, 0xce,
            ],
        ];
        let tiles = (0..48)
            .map(|i| {
                let x = i % 12;
                let z = i / 12;
                let panel = usize::from(x >= 4);
                boards(
                    0x85 + panel as u16,
                    (x % 4) as u8,
                    z as u8,
                    panels[panel][z * 4 + x % 4],
                    "mn_boundary_safari",
                )
            })
            .collect();
        let mut frame = fixture::frame(12, 4, tiles);
        frame.map_id = "MnBoundaryWaters".into();
        frame.grid_origin = IVec2::new(84, 48);
        let walk = render(&frame);
        assert!(walk.positions.iter().all(|p| p[1] < 4.));
        for x in [16., 48., 80.] {
            assert!(walk.positions.iter().any(|p| (p[0] - x).abs() < 2.));
        }
        for t in &mut frame.tiles {
            if t.column < 8 {
                t.source.metatile_id = if t.column < 4 { 0xce } else { 0xcf };
            }
        }
        for (i, ink) in [
            (2, 0xc8),
            (3, 0xc9),
            (4, 0xca),
            (5, 0xcb),
            (14, 0xd0),
            (15, 0xd1),
            (16, 0xd0),
            (17, 0xd1),
        ] {
            frame.tiles[i].source.tile_index = ink;
        }
        assert_eq!(render(&frame), walk);
        frame.tiles[0].source.metatile_id = 0x35;
        assert_eq!(render(&frame).quad_count() * 3, walk.quad_count() * 2);
        frame.map_id = "MnLakeItasca".into();
        assert!(render(&frame).positions.is_empty());
    }

    #[test]
    fn route_eighteen_half_landing_stops_short_of_the_channel() {
        let art = [
            0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x9f, 0x9f, 0x9f, 0x9f, 0x9d, 0x9e,
            0x9d, 0x9e,
        ];
        let tiles = art
            .into_iter()
            .enumerate()
            .map(|(i, glyph)| boards(0x89, (i % 4) as u8, (i / 4) as u8, glyph, "mn_r18_shore"))
            .collect();
        let mut frame = fixture::frame(4, 4, tiles);
        frame.map_id = "MnR18C00R00".into();
        frame.grid_origin = IVec2::new(28, 64);
        let (result, old) = render_data(&frame);
        let expected = 3. + super::fishing::PLANK_TOP * 4.;
        assert_eq!(
            &result.footing_heights[..8],
            &old[..8],
            "channel remains unmodified"
        );
        assert!(
            result.footing_heights[8..]
                .iter()
                .all(|v| (*v - expected).abs() < 0.00001)
        );
        let step = result.solid;
        assert!(
            step.positions
                .iter()
                .any(|p| (p[1] - expected).abs() < 0.00001)
        );
        assert!(!step.positions.is_empty());
        assert!(step.positions.iter().all(|p| (16.0..=32.).contains(&p[2])));
    }

    #[test]
    fn verified_route_eighteen_board_surface_and_actor_support_are_the_same_height() {
        let tiles = super::R18_DECK
            .into_iter()
            .enumerate()
            .map(|(i, glyph)| boards(0x88, (i % 4) as u8, (i / 4) as u8, glyph, "mn_r18_shore"))
            .collect();
        let mut frame = fixture::frame(4, 4, tiles);
        frame.map_id = "MnR18C00R00".into();
        frame.grid_origin = IVec2::new(32, 44);
        let (mesh, old) = render_data(&frame);
        let crest = 3. + super::fishing::PLANK_TOP * 8.;
        assert!(
            mesh.footing_heights
                .iter()
                .all(|h| (*h - crest).abs() < 0.00001)
        );
        // The real modeled top surface, not the original soil or a decoration,
        // is the authoritative contact plane for every native supporting cell.
        assert!(old.iter().all(|h| *h < crest));
        for z in 0..4 {
            for x in 0..4 {
                assert!(
                    mesh.solid.positions.iter().any(|p| p[0] > (x as f32) * 8.
                        && p[0] < ((x + 1) as f32) * 8.
                        && p[2] > (z as f32) * 8.
                        && p[2] < ((z + 1) as f32) * 8.
                        && (p[1] - crest).abs() < 0.00001),
                    "no actual crest witness for ({x},{z})"
                );
            }
        }
        // A stale donor cannot invent a raised dry ground/support plane.
        frame.tiles[5].source = fixture::source_with_tile(1, 1, 1, 6);
        let (rejected, old) = render_data(&frame);
        assert!(rejected.solid.positions.is_empty());
        assert_eq!(rejected.footing_heights, old);
    }
}
