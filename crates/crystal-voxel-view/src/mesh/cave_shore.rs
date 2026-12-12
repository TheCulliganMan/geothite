//! Thin rock rims on authored water-corner art. The full water plane and its
//! live atlas sample remain at zero; these are decorative rims, not shelves.
use bevy::prelude::Vec3;
use crystal_render_api::{VisualTile, VisualTileSource};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_top, cave_cliff, cave_pool_uv};
use crate::profile::SOURCE_TILE_HEIGHT;

const WEST: u8 = 1;
const NORTH: u8 = 2;
const EAST: u8 = 4;
const NORTH_EAST_CORNER: u8 = 8;
const NORTH_WEST_CORNER: u8 = 16;

/// Identifies shore glyphs whose support stays level with the pool. The same
/// glyphs on dry blocks can be vertical shelf faces.
pub(super) fn is_water_edge(source: &VisualTileSource) -> bool {
    edges(source).is_some()
}

fn edges(s: &VisualTileSource) -> Option<u8> {
    // The Sump sheet gives the last two water quadrants their own bank
    // beside two dry boulders. They continue the main pool to the north.
    if s.tileset_id.as_ref() == "mn_iron_sump_rock" && s.metatile_id == 0x44 && s.subtile_row < 2 {
        return match (s.subtile_column, s.tile_index) {
            (0..=2, 0x14) => Some(0),
            (3, 0x15) => Some(EAST),
            _ => None,
        };
    }
    if !matches!(s.tileset_id.as_ref(), "cave" | "dark_cave")
        || s.subtile_column >= 4
        || s.subtile_row >= 4
    {
        return None;
    }
    let (x, y, t) = (s.subtile_column, s.subtile_row, s.tile_index);
    match s.metatile_id {
        0x25 if x == 3 && t == 0x15 => Some(EAST),
        0x26 if x == 0 && t == 0x17 => Some(WEST),
        0x27 if y == 0 && t == 0x26 => Some(NORTH),
        0x3d if y == 0 && x < 3 && t == 0x26 => Some(NORTH),
        0x3d if y == 0 && x == 3 && t == 0x0b => Some(NORTH | EAST),
        0x3d if y > 0 && x == 3 && t == 0x15 => Some(EAST),
        0x3e if y == 0 && x > 0 && t == 0x26 => Some(NORTH),
        0x3e if y == 0 && x == 0 && t == 0x0a => Some(NORTH | WEST),
        0x3e if y > 0 && x == 0 && t == 0x17 => Some(WEST),
        // Gunflint's open-water corner uses the same nib as dark caves.
        0x32 if (x, y, t) == (3, 0, 0x25) => Some(NORTH_EAST_CORNER),
        0x33 if (x, y, t) == (0, 0, 0x27) => Some(NORTH_WEST_CORNER),
        // Northstar's split banks have a dry shelf on one side. Only the
        // top two rows of the wet half carry rim art. The bottom is open.
        0x41 | 0x55 if s.tileset_id.as_ref() == "cave" => match (x, y, t) {
            (2, 0, 0x26) => Some(NORTH),
            (3, 0, 0x0b) => Some(NORTH | EAST),
            (3, 1, 0x15) => Some(EAST),
            _ => None,
        },
        0x42 | 0x56 if s.tileset_id.as_ref() == "cave" => match (x, y, t) {
            (0, 0, 0x0a) => Some(NORTH | WEST),
            (1, 0, 0x26) => Some(NORTH),
            (0, 1, 0x17) => Some(WEST),
            _ => None,
        },
        _ => None,
    }
}
/// Keep wet source corners backed by the nearest live pool's own paint/phase.
/// Native rock may cover that water, but fading it must not expose a void.
pub(super) fn water_underlay_source(cells: &[&VisualTile], index: usize) -> Option<usize> {
    let target = cells.get(index)?;
    edges(&target.source)?;
    let donor_sheet = match target.source.tileset_id.as_ref() {
        "mn_iron_sump_rock" => "cave",
        sheet => sheet,
    };
    cells
        .iter()
        .enumerate()
        .filter(|(_, tile)| {
            tile.source.tileset_id.as_ref() == donor_sheet
                && tile.source.tile_index == 0x14
                && tile
                    .animation_frames
                    .as_ref()
                    .is_some_and(|f| f.len() > 1 && f.contains(&tile.texture))
        })
        .min_by_key(|(_, tile)| {
            tile.column
                .abs_diff(target.column)
                .saturating_add(tile.row.abs_diff(target.row))
        })
        .map(|(index, _)| index)
}

fn mineral_triangle(
    out: &mut SurfaceMeshData,
    p: [[f32; 3]; 3],
    color: [f32; 4],
    g: &GridGeometry,
    origin: [i32; 2],
) {
    let v = p.map(Vec3::from_array);
    let Some(normal) = (v[1] - v[0]).cross(v[2] - v[0]).try_normalize() else {
        return;
    };
    let base = out.positions.len() as u32;
    out.positions.extend(p);
    out.normals.extend([normal.to_array(); 3]);
    out.uvs
        .extend(v.map(|p| cave_cliff::stone_uv(p, g, origin, false)));
    out.colors
        .extend(v.map(|p| cave_cliff::pigment(color, p, g, origin, false)));
    out.indices.extend([base, base + 1, base + 2]);
}

fn rim_width(p: Vec3, g: &GridGeometry, origin: [i32; 2]) -> f32 {
    let x = (p.x - g.origin_x) / g.tile_width + origin[0] as f32;
    let z = (p.z - g.origin_z) / g.tile_height + origin[1] as f32;
    (1.4 + cave_cliff::slab(x * 0.9 + 17., z * 0.9 - 29.) * 0.8) * g.tile_height
        / SOURCE_TILE_HEIGHT
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    points: [[f32; 3]; 4],
    normal: [f32; 3],
    cells: &[&VisualTile],
    g: &GridGeometry,
    index: usize,
    origin: [i32; 2],
) -> bool {
    let source = &cells[index].source;
    let Some(flags) = edges(source) else {
        return false;
    };
    let (w, e, n, s) = g.bounds(index % g.width, index / g.width);
    let expected = [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]];
    if normal != [0., 1., 0.]
        || points
            .iter()
            .zip(expected)
            .any(|(a, b)| Vec3::from_array(*a).distance(Vec3::from_array(b)) > 0.001)
    {
        return false;
    }
    let Some(water) = water_underlay_source(cells, index) else {
        return false;
    };
    // Sampling the owned animated water slot preserves the existing palette,
    // phase updates and shader provenance. No synthesized animation clock.
    append_top(
        &mut mesh.textured,
        [w, e, n, s],
        0.,
        cave_pool_uv(cells[water], g.uv(water % g.width, water / g.width)),
    );
    append_rim(mesh, source, g, index, origin, flags);
    true
}

/// The caller already laid a complete water plane. In the Northstar springs
/// two mirrored banks sometimes meet underwater, leaving no exposed edge.
pub(super) fn append_over_water_at(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    g: &GridGeometry,
    index: usize,
    origin: [i32; 2],
    level: f32,
    pool: Option<&[Option<usize>]>,
) -> bool {
    let source = &cells[index].source;
    let Some(mut flags) = edges(source) else {
        return false;
    };
    if let Some(pool) = pool {
        let col = index % g.width;
        if col > 0 && pool[index - 1].is_some() {
            flags &= !WEST;
        }
        if col + 1 < g.width && pool[index + 1].is_some() {
            flags &= !EAST;
        }
        if index >= g.width && pool[index - g.width].is_some() {
            flags &= !NORTH;
        }
    }
    let start = mesh.solid.positions.len();
    append_rim(mesh, source, g, index, origin, flags);
    for p in &mut mesh.solid.positions[start..] {
        p[1] += level;
    }
    true
}

fn append_rim(
    mesh: &mut TerrainMeshData,
    source: &VisualTileSource,
    g: &GridGeometry,
    index: usize,
    origin: [i32; 2],
    flags: u8,
) {
    let (w, e, n, s) = g.bounds(index % g.width, index / g.width);
    let u = g.tile_height / SOURCE_TILE_HEIGHT;
    let width = 1.4 * u;
    let h = 0.65 * u;
    let dark = source.tileset_id.as_ref() == "dark_cave";
    let color = if dark {
        [0.31, 0.37, 0.39, 1.]
    } else {
        [0.34, 0.345, 0.31, 1.]
    };
    // These isolated pool cells depict a corner nib, not two complete
    // shore runs. Extending both sides through the whole cell makes a cross
    // projecting into open water at every step of the rock wall.
    if flags == NORTH_EAST_CORNER || flags == NORTH_WEST_CORNER {
        let p = if flags == NORTH_EAST_CORNER {
            [[e, h, n], [e - width, 0., n], [e, 0., n + width]]
        } else {
            [[w, h, n], [w, 0., n + width], [w + width, 0., n]]
        };
        let bottom = [p[0][0], 0., p[0][2]];
        for triangle in [p, [p[0], bottom, p[1]], [p[0], p[2], bottom]] {
            mineral_triangle(&mut mesh.solid, triangle, color, g, origin);
        }
        return;
    }
    for flag in [WEST, NORTH, EAST] {
        if flags & flag == 0 {
            continue;
        }
        for panel in 0..8 {
            let edge = |t: f32| match flag {
                WEST => Vec3::new(w, h, n + (s - n) * t),
                NORTH => Vec3::new(w + (e - w) * t, h, n),
                _ => Vec3::new(e, h, n + (s - n) * t),
            };
            let inner = |p: Vec3| {
                let width = rim_width(p, g, origin);
                let d = match flag {
                    WEST => Vec3::X,
                    NORTH => Vec3::Z,
                    _ => Vec3::NEG_X,
                };
                p - Vec3::Y * h + d * width
            };
            let a = edge(panel as f32 / 8.);
            let b = edge((panel + 1) as f32 / 8.);
            let (c, d) = (inner(b), inner(a));
            let p = if flag == EAST {
                [d, c, b, a]
            } else if flag == NORTH {
                [a, d, c, b]
            } else {
                [a, b, c, d]
            };
            for tri in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                mineral_triangle(&mut mesh.solid, tri.map(|p| p.to_array()), color, g, origin);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use bevy::prelude::Handle;

    use super::*;
    use crate::profile::CellShape;

    #[test]
    fn split_banks_use_the_live_pool_only_under_the_three_rim_cells() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for block in [0x41, 0x42, 0x55, 0x56] {
            let east = matches!(block, 0x41 | 0x55);
            let rim = if east {
                [(2, 0x26, NORTH), (3, 0x0b, NORTH | EAST), (7, 0x15, EAST)]
            } else {
                [(0, 0x0a, NORTH | WEST), (1, 0x26, NORTH), (4, 0x17, WEST)]
            };
            let mut tiles = Vec::new();
            for i in 0..16 {
                let wet = (i % 4 >= 2) == east;
                let mark = rim.iter().find(|(at, _, _)| *at == i);
                let glyph = mark.map_or(if wet { 0x14 } else { 0x01 }, |&(_, t, _)| t);
                tiles.push(VisualTile {
                    column: i % 4,
                    row: i / 4,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: (glyph == 0x14).then(|| vec![Handle::default(); 2].into()),
                    source: VisualTileSource {
                        tileset_id: "cave".into(),
                        metatile_id: block,
                        subtile_column: (i % 4) as u8,
                        subtile_row: (i / 4) as u8,
                        tile_index: glyph,
                    },
                });
            }
            let cells: Vec<_> = tiles.iter().collect();
            for (i, tile) in cells.iter().enumerate() {
                let expected = rim.iter().find(|(at, _, _)| *at as usize == i);
                assert_eq!(edges(&tile.source), expected.map(|&(_, _, edge)| edge));
                let donor = water_underlay_source(&cells, i);
                assert_eq!(
                    donor.is_some(),
                    expected.is_some(),
                    "block {block:#x}, cell {i}"
                );
                if let Some(donor) = donor {
                    assert_eq!(cells[donor].source.tile_index, 0x14);
                    let mut mesh = TerrainMeshData::default();
                    assert!(append_over_water_at(
                        &mut mesh,
                        &cells,
                        &grid,
                        i,
                        [0, 0],
                        0.,
                        None,
                    ));
                    assert!(mesh.textured.positions.is_empty(), "duplicate water plane");
                    assert!(!mesh.solid.positions.is_empty(), "missing mineral rim");
                    let mut lookalike = tile.source.clone();
                    lookalike.subtile_row += 2;
                    assert!(!is_water_edge(&lookalike));
                    lookalike.subtile_row -= 2;
                    lookalike.tileset_id = "dark_cave".into();
                    assert!(!is_water_edge(&lookalike));
                }
            }
        }
    }

    #[test]
    fn submerged_seam_has_no_floating_rock_between_two_live_pool_cells() {
        let grid = GridGeometry {
            width: 2,
            height: 1,
            origin_x: 0.,
            origin_z: 0.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let bank = VisualTileSource {
            tileset_id: "cave".into(),
            metatile_id: 0x55,
            subtile_column: 3,
            subtile_row: 1,
            tile_index: 0x15,
        };
        let room = crate::mesh::tests::frame(2, 1, vec![bank.clone(), bank]);
        let cells = room.tiles.iter().collect::<Vec<_>>();
        let mut mesh = TerrainMeshData::default();
        for (neighbor, dry) in [(Some(1), false), (None, true)] {
            assert!(append_over_water_at(
                &mut mesh,
                &cells,
                &grid,
                0,
                [0, 0],
                0.,
                Some(&[Some(0), neighbor])
            ));
            assert_eq!(!mesh.solid.positions.is_empty(), dry);
        }
    }

    #[test]
    fn water_edge_art_keeps_the_lower_ladder_landing_clear() {
        for (block, column, row, glyph, edge) in [
            (0x25, 3, 2, 0x15, EAST),
            (0x26, 0, 2, 0x17, WEST),
            (0x27, 2, 0, 0x26, NORTH),
        ] {
            let source = VisualTileSource {
                tileset_id: "dark_cave".into(),
                metatile_id: block,
                subtile_column: column,
                subtile_row: row,
                tile_index: glyph,
            };
            assert_eq!(edges(&source), Some(edge));
            assert_eq!(crate::cave::cave_shape(&source), Some(CellShape::Flat));
            let mut tiles = (0..16)
                .map(|i| VisualTile {
                    column: i % 4,
                    row: i / 4,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                    source: source.clone(),
                })
                .collect::<Vec<_>>();
            tiles[0].source = source.clone();
            tiles[1].source.tile_index = 0x14;
            tiles[1].animation_frames = Some(vec![Handle::default(); 2].into());
            let cells = tiles.iter().collect::<Vec<_>>();
            let g = GridGeometry {
                width: 4,
                height: 4,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut mesh = TerrainMeshData::default();
            assert!(append(
                &mut mesh,
                [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]],
                [0., 1., 0.],
                &cells,
                &g,
                0,
                [0, 0]
            ));
            assert!(
                mesh.textured.positions.iter().all(|p| p[1] == 0.),
                "water retains its datum"
            );
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| (0. ..=0.65).contains(&p[1])),
                "shore art cannot become a shelf above the lower landing"
            );
            let mut unknown = source.clone();
            unknown.tile_index = 0xff;
            assert_eq!(edges(&unknown), None);
        }
    }
    #[test]
    fn cave_pool_atlas_endpoints_stay_in_the_live_slot() {
        let mut tile = VisualTile {
            column: 12,
            row: 57,
            priority: false,
            texture: Handle::default(),
            animation_frames: Some(vec![Handle::default(); 2].into()),
            source: VisualTileSource {
                tileset_id: "dark_cave".into(),
                metatile_id: 0x27,
                subtile_column: 0,
                subtile_row: 1,
                tile_index: 0x14,
            },
        };
        let g = GridGeometry {
            width: 40,
            height: 72,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -160.,
            origin_z: -288.,
        };
        let original = g.uv(12, 57);
        let (u0, u1, v0, v1) = cave_pool_uv(&tile, original);
        for u in [u0, u1] {
            for v in [v0, v1] {
                assert_eq!((u * 40.).floor() as u32, 12);
                assert_eq!((v * 72.).floor() as u32, 57);
            }
        }
        tile.animation_frames = None;
        assert_eq!(cave_pool_uv(&tile, original), original);
        tile.animation_frames = Some(vec![Handle::default(); 2].into());
        tile.source.tile_index = 0x26;
        assert_eq!(cave_pool_uv(&tile, original), original);
        tile.source.tile_index = 0x14;
        tile.source.tileset_id = "johto".into();
        assert_eq!(cave_pool_uv(&tile, original), original);
    }
    #[test]
    fn shoreline_facets_join_at_source_seams_and_keep_water_level() {
        let g = GridGeometry {
            width: 3,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let t: Vec<_> = (0..3)
            .map(|x| VisualTile {
                column: x,
                row: 0,
                priority: false,
                texture: Handle::default(),
                animation_frames: Some(vec![Handle::default(); 2].into()),
                source: VisualTileSource {
                    tileset_id: "cave".into(),
                    metatile_id: 0x3d,
                    subtile_column: x as u8,
                    subtile_row: 0,
                    tile_index: if x == 2 { 0x14 } else { 0x26 },
                },
            })
            .collect();
        let cells: Vec<_> = t.iter().collect();
        let mut parts = Vec::new();
        for x in 0..2 {
            let (w, e, n, s) = g.bounds(x, 0);
            let mut mesh = TerrainMeshData::default();
            assert!(append(
                &mut mesh,
                [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
                [0., 1., 0.],
                &cells,
                &g,
                x,
                [11, 19]
            ));
            assert!(mesh.textured.positions.iter().all(|p| p[1] == 0.));
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| p[1] >= 0. && p[1] <= 0.65)
            );
            assert!(
                mesh.solid
                    .normals
                    .iter()
                    .all(|n| n[1] > 0. && (Vec3::from_array(*n).length() - 1.).abs() < 1e-5)
            );
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .all(|uv| (uv[1] / 100000.).round() == 6.)
            );
            let mut seam: Vec<_> = mesh
                .solid
                .positions
                .iter()
                .filter(|p| p[0] == 8.)
                .copied()
                .collect();
            seam.sort_by(|a, b| a[2].total_cmp(&b[2]));
            seam.dedup();
            parts.push(seam);
        }
        assert_eq!(parts[0], parts[1]);
        let p = Vec3::new(8., 0.65, 0.);
        let shifted = GridGeometry { origin_x: -8., ..g };
        assert_eq!(
            rim_width(p, &g, [11, 19]),
            rim_width(p - Vec3::X * 8., &shifted, [11, 19])
        );
    }
    #[test]
    fn authentic_rim_keeps_full_live_water_plane_and_zero_support() {
        let mut t = (0..2)
            .map(|x| VisualTile {
                column: x,
                row: 0,
                priority: false,
                texture: Handle::default(),
                animation_frames: Some(vec![Handle::default(); 2].into()),
                source: VisualTileSource {
                    tileset_id: "dark_cave".into(),
                    metatile_id: 0x32,
                    subtile_column: if x == 0 { 3 } else { 0 },
                    subtile_row: 0,
                    tile_index: if x == 0 { 0x25 } else { 0x14 },
                },
            })
            .collect::<Vec<_>>();
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let p = [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]];
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 2],
            ..Default::default()
        };
        assert!(append(
            &mut mesh,
            p,
            [0., 1., 0.],
            &t.iter().collect::<Vec<_>>(),
            &g,
            0,
            [0, 0]
        ));
        assert_eq!(mesh.textured.positions, p);
        assert_eq!(
            mesh.textured.uvs,
            [
                [0.53125, 0.0625],
                [0.53125, 0.9375],
                [0.96875, 0.9375],
                [0.96875, 0.0625]
            ]
        );
        assert_eq!(mesh.footing_heights, vec![0.; 2]);
        assert!(mesh.solid.positions.iter().all(|p| p[1] <= 0.65));
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[0] >= 6.6 && p[2] <= 1.4)
        );
        assert_eq!(mesh.solid.indices.len(), 9);
        assert!(
            mesh.solid
                .uvs
                .iter()
                .all(|uv| (uv[1] / 100000.).round() == 6.)
        );
        let mut other_tileset = t[0].source.clone();
        other_tileset.tileset_id = "cave".into();
        assert_eq!(edges(&other_tileset), Some(NORTH_EAST_CORNER));
        other_tileset.metatile_id = 0x33;
        other_tileset.subtile_column = 0;
        other_tileset.tile_index = 0x27;
        assert_eq!(edges(&other_tileset), Some(NORTH_WEST_CORNER));
        other_tileset.tileset_id = "johto".into();
        assert!(edges(&other_tileset).is_none());
        let mut unknown = t[0].source.clone();
        unknown.subtile_column = 2;
        assert!(edges(&unknown).is_none());
        t[1].animation_frames = None;
        assert!(!append(
            &mut TerrainMeshData::default(),
            p,
            [0., 1., 0.],
            &t.iter().collect::<Vec<_>>(),
            &g,
            0,
            [0, 0]
        ));
    }
}
