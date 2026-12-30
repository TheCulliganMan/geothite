//! Small groups of plants and water-worn stones on Minnesota's lake margins.
//! Aquatic plants move with their water tile. The exposed strand is fitted
//! separately, once both the dry terrace and its final waterline are known.

use std::collections::HashMap;

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::new_bark::{self, GroundMaterial};
use super::{
    Direction, GridGeometry, SurfaceMeshData, TerrainMeshData, kanto_shore, pebbles, shore_ecology,
    strata,
};
use crate::minnesota;
use crate::minnesota::habitat::Habitat;
use crate::profile::{CellShape, SolidKind};

pub(super) mod itasca;
mod kettle;
pub(super) mod margins;
mod strand;

pub(super) use strand::finish;

/// The custom drawings include the small exposed waterline faces. Carry
/// the same wet stone under the larger joints down to the current.
pub(super) fn divider_face(
    mesh: &mut SurfaceMeshData,
    positions: [[f32; 3]; 4],
    normal: [f32; 3],
    grid: &GridGeometry,
) {
    let colors = positions.map(|[x, y, z]| {
        let grain = new_bark::meadow_noise(x / grid.tile_width, z / grid.tile_height);
        let tone = (if y < -0.01 { 0.42 } else { 0.92 }) + grain * 0.47;
        [0.084 * tone, 0.126 * tone, 0.151 * tone, 1.]
    });
    super::append_quad_colors(mesh, positions, normal, [[0.; 2]; 4], colors);
}

/// Use one local water clock for the still cells between live ripples.
/// Mixed drawings around bridge supports and causeways can resolve to the
/// same water bed as the lake without retaining the animation on that slot.
/// Borrow only a live sample in the same map, never the neighboring shore.
pub(super) fn current_uvs<'a>(
    map: &'a str,
    frame: Option<&VisualWorldFrame>,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    index: usize,
    uvs: [[f32; 2]; 4],
    currents: &mut HashMap<&'a str, Option<usize>>,
) -> Option<[[f32; 2]; 4]> {
    let tile = cells[index];
    if crate::cave_water::live_pool_water(tile, map) {
        return Some(uvs);
    }
    let s = &tile.source;
    let still_bed = minnesota::outdoors(map)
        && crate::cave_water::standing_water_source(s)
        && (s.tileset_id.as_ref() == "mn_live_water"
            || super::headwaters_crossings::water_source(s)
            || super::north_shore_life::source(s)
            || (s.tileset_id.as_ref() == "johto" && s.tile_index == 0x14));
    if !still_bed && !minnesota::rapids(s) && !minnesota::kettle_channel(s) {
        return None;
    }
    let donor = (*currents.entry(map).or_insert_with(|| {
        cells.iter().position(|t| {
            crate::cave_water::live_outdoor_water(t, map)
                && frame.is_none_or(|f| f.scenery_map_at(t.column, t.row) == map)
        })
    }))?;
    let (l, r, t, b) = grid.uv(donor % grid.width, donor / grid.width);
    Some([[l, t], [l, b], [r, b], [r, t]])
}

/// Keep planted margins off boardwalks, fishing piers, paving and the backs
/// of props. Modeled bank caps still carry the source edge drawing.
fn bank_direction(
    cell: usize,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    claims: &[Option<&str>],
    grid: &GridGeometry,
    kettle: bool,
) -> Option<Direction> {
    let mut bank = None;
    for direction in Direction::ALL {
        let (dx, dz) = direction.offset();
        let x = (cell % grid.width).checked_add_signed(dx)?;
        let z = (cell / grid.width).checked_add_signed(dz)?;
        if x >= grid.width || z >= grid.height {
            return None;
        }
        let next = z * grid.width + x;
        if !matches!(
            claims[next],
            None | Some("outdoor/johto-shore" | "outdoor/kanto-shore")
        ) || cells[next].priority
        {
            return None;
        }
        if shapes[next] == CellShape::Water {
            continue;
        }
        let source = &cells[next].source;
        if !matches!(
            shapes[next],
            CellShape::ShoreBand
                | CellShape::LedgeBand { .. }
                | CellShape::RaisedTop {
                    solid: SolidKind::Bank,
                    ..
                }
        ) && !kanto_shore::source_bank(source)
            && new_bark::ground_material(source) != Some(GroundMaterial::Lawn)
            && !(kettle
                && source.tileset_id.as_ref() == "johto"
                && source.metatile_id == 1
                && source.tile_index == 6)
        {
            return None;
        }
        bank.get_or_insert(direction);
    }
    bank
}

// A leaf has a narrow base, a broad shoulder and a pointed tip. Its two
// sides carry different lightness when viewed from opposite camera angles.
fn leaf(
    mesh: &mut SurfaceMeshData,
    base: Vec3,
    tip: Vec3,
    shoulder: Vec3,
    dark: [f32; 4],
    light: [f32; 4],
) {
    let middle = base.lerp(tip, 0.57);
    let points = [base, middle - shoulder, tip, middle + shoulder];
    let n = (tip - base).cross(shoulder).normalize();
    for (corners, normal) in [
        (points, n),
        ([points[0], points[3], points[2], points[1]], -n),
    ] {
        super::append_quad_colors(
            mesh,
            corners.map(|p| p.to_array()),
            normal.to_array(),
            [[0.; 2]; 4],
            [dark, dark, light, light],
        );
    }
}

fn rice(mesh: &mut SurfaceMeshData, root: Vec3, along: Vec3, out: Vec3, variation: f32) {
    let green = [0.071, 0.18, 0.043, 1.];
    let lime = [0.40, 0.56, 0.094, 1.];
    let bronze = [0.39, 0.16, 0.035, 1.];
    let straw = [0.95, 0.66, 0.20, 1.];
    let up = Vec3::Y * along.length();
    for i in 0..7 {
        let spread = (i as f32 - 3.) * 0.1;
        let height = (variation + i as f32 * 0.618).fract();
        let base = root + along * (spread * 0.62) + out * (height * 0.15 - 0.075);
        let tip = base + up * (0.37 + 0.37 * height) + along * (spread * 0.72) + out * 0.09;
        leaf(
            mesh,
            base,
            tip,
            (along + out * (height - 0.5)) * 0.039,
            green,
            lime,
        );
        if i == 2 || i == 4 {
            // Two seed panicles rise above each fan of strap leaves.
            let stem = base + up * (0.74 + height * 0.13) + along * spread;
            for side in [along, out] {
                leaf(mesh, base, stem, side * 0.022, green, lime);
                leaf(
                    mesh,
                    stem - up * 0.10,
                    stem + up * 0.16 + along * 0.07,
                    side * 0.052,
                    bronze,
                    straw,
                );
            }
        }
    }
}


fn stones(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    along: Vec3,
    out: Vec3,
    variation: f32,
    winter: bool,
) {
    let up = Vec3::Y * along.length();
    let basalt = [[0.24, 0.26, 0.29], [0.058, 0.071, 0.098]];
    let iron = [[0.54, 0.21, 0.11], [0.25, 0.061, 0.02]];
    let frost = [[0.86, 0.95, 1.], [0.16, 0.36, 0.48]];
    for (x, z, radius) in [(-0.119, 0., 0.26), (0.231, 0.135, 0.126)] {
        let palette = if winter {
            frost
        } else if variation + x > 0.73 {
            iron
        } else {
            basalt
        };
        let lift = if winter {
            0.29
        } else {
            0.44 + variation * 0.32
        };
        pebbles::append(mesh, variation + z, palette, |p| {
            let height = p.y * lift + 0.16;
            root + along * (x + p.x * radius)
                + out * (z + p.z * radius * 0.72)
                + up * (height * radius)
        });
    }
}

// Curving standing waves cross the authored rapids. Compute both ends in
// local map coordinates, so the neighboring square starts on the same arch.
// Sink the toes and the outer ends into the animated whitewater underneath.
fn cascade(
    mesh: &mut SurfaceMeshData,
    grid: &GridGeometry,
    index: usize,
    cell: IVec2,
    cells: &[&VisualTile],
) {
    let column = index % grid.width;
    let (w, _, n, _) = grid.bounds(column, index / grid.width);
    let water = CellShape::Water.surface_height(grid.tile_height);
    let left = column > 0 && minnesota::rapids(&cells[index - 1].source);
    let right = column + 1 < grid.width && minnesota::rapids(&cells[index + 1].source);
    let section = |t: f32| {
        let x = cell.x as f32 + t;
        let z = cell.y as f32;
        // Sample more finely along the lip than along the current. The
        // short ribs curl and trail off instead of spanning the entire
        // chute in rows. Use the same profile on both sides of a join.
        let curl = new_bark::meadow_noise(x * 1.87, z * 1.21 + 7.);
        let bend = new_bark::meadow_noise(x * 0.83, z * 1.21 + 7.) + curl * 0.29;
        let pulse = new_bark::meadow_noise(x * 1.37 + 19., z * 1.73) + curl * 0.19;
        let height = if (t == 0. && !left) || (t == 1. && !right) {
            -0.02
        } else {
            (pulse * 0.39 - 0.018).clamp(-0.02, 0.17)
        };
        let point = |offset: f32, y: f32| {
            Vec3::new(
                w + t * grid.tile_width,
                water + y * grid.tile_height,
                n + (0.5 + bend * 0.53 + offset) * grid.tile_height,
            )
        };
        [
            point(-0.15, -0.025),
            point(-0.047, height * 0.83),
            point(0., height),
            point(0.044 + pulse * 0.033, height * 0.57),
            point(0.15, -0.018),
        ]
    };
    let cool = [0.063, 0.32, 0.43, 1.];
    let wave = [0.16, 0.46, 0.60, 1.];
    let spray = [0.36, 0.68, 0.76, 1.];
    let white = [0.56, 0.82, 0.91, 1.];
    let mut start = section(0.);
    for t in [0.25, 0.5, 0.75, 1.] {
        let end = section(t);
        if start[2].y > water || end[2].y > water {
            for (i, colors) in [
                (0, [cool, wave, wave, cool]),
                (1, [wave, spray, spray, wave]),
                (2, [white, spray, spray, white]),
                (3, [spray, cool, cool, spray]),
            ] {
                let corners = [start[i], start[i + 1], end[i + 1], end[i]];
                let normal = (corners[1] - corners[0])
                    .cross(corners[2] - corners[0])
                    .normalize();
                super::append_quad_colors(
                    mesh,
                    corners.map(|p| p.to_array()),
                    normal.to_array(),
                    [[shore_ecology::ROOTED_WATER_UV, 0.]; 4],
                    colors,
                );
            }
        }
        start = end;
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    if frame.map_id.as_ref() == "MnDevilsKettle" {
        kettle::append(mesh, frame, cells, shapes, grid);
    }
    for (i, tile) in cells.iter().enumerate() {
        if tile.source.tile_index == 0xe0 && shapes[i] == CellShape::ShoreBand {
            itasca::append(&mut mesh.solid, frame, cells, grid, i);
        }
        if shapes[i] != CellShape::Water || tile.priority || mesh.authored_cells[i].is_some() {
            continue;
        }
        if minnesota::rapids(&tile.source) {
            let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
            let cell = origin + IVec2::new(tile.column as i32, tile.row as i32);
            let owner = frame.scenery_map_at(tile.column, tile.row);
            // Standing waves sit across a level current. On a falling
            // sheet the water material carries the foam down the face.
            if frame.terrace_datum.is_none()
                || !super::terrace_regions::north_shore::flowing(owner, cell)
            {
                cascade(&mut mesh.solid, grid, i, cell, cells);
            }
            continue;
        }
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let Some(direction) = bank_direction(
            i,
            cells,
            shapes,
            &mesh.authored_cells,
            grid,
            owner == "MnDevilsKettle",
        ) else {
            continue;
        };
        // Ely fits a continuous margin after its ice and water levels settle.
        if !minnesota::outdoors(owner) || super::ely_kettle_pond::source(frame, tile) {
            continue;
        }
        // Sample the native map's coordinates even when the visible terrain
        // is a halo streaming in from its neighbor. Leave long open stretches.
        let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
        let cell = origin + IVec2::new(tile.column as i32, tile.row as i32);
        let phase = owner.bytes().fold(0_u32, |value, byte| {
            value.wrapping_mul(31).wrapping_add(u32::from(byte))
        });
        let x = cell.x as f32 + (phase & 255) as f32;
        let z = cell.y as f32 + (phase >> 8 & 255) as f32;
        let bed = new_bark::meadow_noise(x * 0.27 + 14., z * 0.27 - 8.);
        let variation = new_bark::meadow_noise(x + 51., z - 73.) + 0.5;
        let shingle = bed < 0.008 && bed > -0.17 && variation > 0.36;
        if !shingle && (bed < 0.008 || variation < 0.19) {
            continue;
        }
        let (west, east, north, south) = grid.bounds(i % grid.width, i / grid.width);
        let (dx, dz) = direction.offset();
        let out = Vec3::new(-dx as f32, 0., -dz as f32) * grid.tile_width.min(grid.tile_height);
        let along = Vec3::Y.cross(out);
        let water = CellShape::Water.surface_height(grid.tile_height);
        let center = Vec3::new((west + east) * 0.5, water, (north + south) * 0.5);
        // Coastal sand slopes into the first part of the water cell.
        let inset = if minnesota::shore(owner) {
            -0.14 + variation * 0.25
        } else {
            -0.17
        };
        let root = center + out * inset + along * (variation - 0.5) * 0.10;
        let first = mesh.solid.positions.len();
        let point = cell.as_vec2().to_array();
        let winter = minnesota::frame_snow_cover(frame, owner, point) > 0.45;
        let area = Habitat::at(owner, point);
        // A single bed can occupy several neighboring margin cells. Use its
        // broad sample to group like plants and the finer sample for pose.
        let mut rushes = false;
        match area {
            _ if shingle => {
                margins::shingle(&mut mesh.solid, center, along, out, variation, area, winter);
            }
            Habitat::Superior | Habitat::Iron | Habitat::Granite | Habitat::Bluffs
                if bed > 0.115 =>
            {
                strata::shallows(&mut mesh.solid, root, along, out, variation, area, winter);
                continue;
            }
            Habitat::Superior | Habitat::Iron | Habitat::Granite => {
                stones(&mut mesh.solid, root, along, out, variation, winter);
            }
            _ if winter => stones(&mut mesh.solid, root, along, out, variation, true),
            Habitat::Fen | Habitat::Bottomland | Habitat::Tamarack if bed < 0.158 => {
                margins::cattails(&mut mesh.solid, root, along, out, variation);
                rushes = true;
            }
            Habitat::Fen | Habitat::Lakes | Habitat::Pine if (0.158..0.252).contains(&bed) => {
                margins::blue_flags(&mut mesh.solid, root, along, out, variation);
                rushes = true;
            }
            _ if bed > 0.21 => {
                super::freshwater::pads(&mut mesh.solid, root, along.length(), variation);
                continue;
            }
            _ => {
                rice(&mut mesh.solid, root, along, out, variation);
                rushes = true;
            }
        }
        for (uv, p) in mesh.solid.uvs[first..].iter_mut().zip(&mesh.solid.positions[first..]) {
            let flex = if rushes { (p[1] - water).max(0.) * 0.087 } else { 0. };
            *uv = [shore_ecology::ROOTED_WATER_UV, flex];
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::UVec2;
    use crystal_render_api::VisualSourceRegion;

    use super::*;
    use crate::mesh::outdoor_water;
    use crate::mesh::tests::{frame, source_with_tile};
    use crate::profile;

    const GRID: GridGeometry = GridGeometry {
        width: 3,
        height: 3,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: -8.,
        origin_z: -8.,
    };

    fn waterside(map: &str, direction: Direction) -> VisualWorldFrame {
        let mut view = frame(3, 3, vec![source_with_tile(0x35, 0, 0, 0x14); 9]);
        let (dx, dz) = direction.offset();
        let bank = ((1 + dz) * 3 + 1 + dx) as usize;
        view.tiles[bank].source = source_with_tile(2, 0, 0, 5);
        view.map_id = map.into();
        view
    }

    #[test]
    fn still_water_borrows_only_a_live_local_ripple() {
        for map in ["MnR06C00R00", "MnR07C00R01", "MnR15C00R00", "MnR18C01R00"] {
            check_local_ripple(map);
        }
    }

    fn check_local_ripple(map: &str) {
        let mut view = waterside(map, Direction::North);
        let mut currents = HashMap::new();
        let original = [[0.; 2]; 4];
        let cells: Vec<_> = view.tiles.iter().collect();
        assert!(current_uvs(map, Some(&view), &cells, &GRID, 4, original, &mut currents).is_none());
        let image = view.tiles[5].texture.clone();
        view.tiles[5].animation_frames = Some(vec![image.clone(), image].into());
        currents.clear();
        let cells: Vec<_> = view.tiles.iter().collect();
        let uv = current_uvs(map, Some(&view), &cells, &GRID, 4, original, &mut currents)
            .expect("water in this channel");
        assert_eq!(new_bark::sampled_cell(&uv, &GRID), Some(5));
        assert!(current_uvs(map, Some(&view), &cells, &GRID, 1, original, &mut currents).is_none());
        assert!(current_uvs("Route40", None, &cells, &GRID, 4, original, &mut currents).is_none());
    }

    #[test]
    fn kettle_tip_keeps_only_the_southeast_water_quadrant_open() {
        // The corner pixel at (2,2) belongs to the same submerged toe.
        // Two blue edge strips further north are part of the wall.
        let grid = GridGeometry {
            width: 6,
            height: 4,
            ..GRID
        };
        let mut sources = vec![source_with_tile(0x35, 0, 0, 0x14); 24];
        for (row, drawing) in [
            [0x3b, 0x3c, 0x3d, 0x14],
            [0x3b, 0x3c, 0x3d, 0x14],
            [0x3b, 0x4b, 0x4d, 0x14],
            [0x4b, 0x4d, 0x14, 0x14],
        ]
        .into_iter()
        .enumerate()
        {
            for (column, glyph) in drawing.into_iter().enumerate() {
                let mut s = source_with_tile(0x8c, column as u8, row as u8, glyph);
                s.tileset_id = "mn_north_shore".into();
                assert!(minnesota::kettle_divider(&s));
                assert_eq!(
                    profile::shape_for_source(&s) == CellShape::Water,
                    row >= 2 && column >= 2
                );
                sources[row * 6 + column + 1] = s;
            }
        }
        let mut view = frame(6, 4, sources);
        view.map_id = "MnDevilsKettle".into();
        let texture = view.tiles[0].texture.clone();
        view.tiles[0].animation_frames = Some(vec![texture.clone(), texture].into());
        let cells: Vec<_> = view.tiles.iter().collect();
        let shapes = cells
            .iter()
            .map(|t| profile::shape_for_source(&t.source))
            .collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 24],
            ..Default::default()
        };
        kettle::append(&mut mesh, &view, &cells, &shapes, &grid);
        assert!(!mesh.solid.positions.is_empty());
        assert!(mesh.solid.positions.iter().all(|p| p[0] < 16. || p[2] < 8.));
        let uv = current_uvs(
            "MnDevilsKettle",
            Some(&view),
            &cells,
            &grid,
            15,
            [[0.; 2]; 4],
            &mut HashMap::new(),
        )
        .expect("authentic upstream clock");
        assert_eq!(new_bark::sampled_cell(&uv, &grid), Some(0));
        let mut foreign = cells[15].source.clone();
        foreign.tileset_id = "johto".into();
        assert!(!minnesota::kettle_channel(&foreign));
        foreign.tileset_id = "mn_north_shore".into();
        foreign.tile_index = 0x21;
        assert!(!minnesota::kettle_channel(&foreign));
    }

    #[test]
    fn kettle_divider_requires_a_complete_rock_between_two_channels() {
        let grid = GridGeometry {
            width: 6,
            height: 4,
            ..GRID
        };
        let sources = (0..24)
            .map(|index| {
                let column = index % 6;
                if column == 0 || column == 5 {
                    source_with_tile(0x35, 0, 0, 0x14)
                } else {
                    source_with_tile(0x0a, column - 1, index / 6, 0x3c)
                }
            })
            .collect();
        let mut view = frame(6, 4, sources);
        view.map_id = "MnDevilsKettle".into();
        let cells: Vec<_> = view.tiles.iter().collect();
        let mut shapes: Vec<_> = cells
            .iter()
            .map(|tile| profile::shape_for_source(&tile.source))
            .collect();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 24],
            footing_heights: vec![0.; 24],
            ..Default::default()
        };
        mesh.authored_cells[9] = Some("fixture/pier");
        kettle::append(&mut mesh, &view, &cells, &shapes, &grid);
        assert!(mesh.solid.positions.is_empty());
        mesh.authored_cells[9] = None;
        shapes[11] = CellShape::Flat;
        kettle::append(&mut mesh, &view, &cells, &shapes, &grid);
        assert!(mesh.solid.positions.is_empty());
        shapes[11] = CellShape::Water;
        kettle::append(&mut mesh, &view, &cells, &shapes, &grid);
        assert_eq!(mesh.footing_heights, [0.; 24]);
        assert!((1..=600).contains(&mesh.solid.positions.len()));
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 16.));
        for triangle in mesh.solid.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| Vec3::from_array(mesh.solid.positions[i as usize]));
            let n = Vec3::from_array(mesh.solid.normals[triangle[0] as usize]);
            assert!((b - a).cross(c - a).dot(n) > 0.);
        }
    }

    #[test]
    fn outdoor_falls_are_one_continuous_water_surface_with_low_whitewater() {
        for (map, sheet, block, glyph) in [
            ("MnMinneapolis", "mn_minneapolis_city", 0x99, 0xc8),
            ("MnDevilsKettle", "mn_north_shore", 0x80, 0x20),
        ] {
            let mut s = source_with_tile(block, 1, 1, glyph);
            s.tileset_id = sheet.into();
            assert_eq!(profile::shape_for_source(&s), CellShape::Water);
            assert_eq!(new_bark::ground_material(&s), Some(GroundMaterial::Water));
            let mut view = frame(3, 3, vec![s; 9]);
            view.map_id = map.into();
            let mesh = build(&view, None);
            assert!(!mesh.solid.positions.is_empty());
            assert!(mesh.solid.normals.iter().all(|n| n[1] > 0.));
            assert_eq!(mesh.solid.positions.len(), mesh.solid.uvs.len());
        }
    }

    fn build(view: &VisualWorldFrame, claim: Option<usize>) -> TerrainMeshData {
        let cells: Vec<_> = view.tiles.iter().collect();
        let shapes: Vec<_> = cells
            .iter()
            .map(|tile| profile::shape_for_source(&tile.source))
            .collect();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 9],
            footing_heights: vec![0.; 9],
            ..Default::default()
        };
        if let Some(i) = claim {
            mesh.authored_cells[i] = Some("fixture/pier");
        }
        let before = mesh.authored_cells.clone();
        append(&mut mesh, view, &cells, &shapes, &GRID);
        assert_eq!(mesh.footing_heights, [0.; 9]);
        assert_eq!(mesh.authored_cells, before);
        mesh
    }

    fn selected(map: &str, direction: Direction) -> VisualWorldFrame {
        let mut view = waterside(map, direction);
        for x in 0..48 {
            view.grid_origin = IVec2::new(x, 7);
            if !build(&view, None).solid.positions.is_empty() {
                return view;
            }
        }
        panic!("no natural bank detail on {map}");
    }

    #[test]
    fn margins_stay_with_water_through_the_final_terrain_fit() {
        for map in [
            "MnWinona",
            "MnLayeredFen",
            "MnDuluth",
            "MnBemidji",
            "MnR09C00R00",
            "MnBoundarySafariC01R00",
        ] {
            for direction in Direction::ALL {
                let view = selected(map, direction);
                let cells: Vec<_> = view.tiles.iter().collect();
                let mut mesh = build(&view, None);
                let before = mesh.solid.positions.clone();
                outdoor_water::finish(&mut mesh, map, &cells, &GRID);
                for (p, was) in mesh.solid.positions.iter().zip(before) {
                    assert!(
                        p[0] > 0. && p[0] < 8. && p[2] > 0. && p[2] < 8.,
                        "{map} {direction:?} {p:?}"
                    );
                    let drop = profile::WATER_HEIGHT - outdoor_water::level(8.);
                    assert_eq!(*p, [was[0], was[1] - drop, was[2]]);
                }
                for triangle in mesh.solid.indices.as_chunks::<3>().0 {
                    let [a, b, c] =
                        triangle.map(|i| Vec3::from_array(mesh.solid.positions[i as usize]));
                    let normal = Vec3::from_array(mesh.solid.normals[triangle[0] as usize]);
                    assert!(
                        (b - a).cross(c - a).dot(normal) > 0.,
                        "invalid face in {map}"
                    );
                }
            }
        }
    }

    #[test]
    fn wildflowers_reeds_and_fractured_columns_fit_inside_a_single_water_cell() {
        for direction in Direction::ALL {
            let (x, z) = direction.offset();
            let out = Vec3::new(x as f32, 0., z as f32);
            let along = Vec3::Y.cross(out);
            for inset in [-0.17, 0.11] {
                for variation in [0.19, 0.47, 0.83, 1.] {
                    let root = out * inset + along * (variation - 0.5) * 0.10;
                    let mut flowers = SurfaceMeshData::default();
                    let mut reeds = SurfaceMeshData::default();
                    let mut basalt = SurfaceMeshData::default();
                    let mut shingle = SurfaceMeshData::default();
                    margins::blue_flags(&mut flowers, root, along, out, variation);
                    margins::cattails(&mut reeds, root, along, out, variation);
                    strata::shallows(
                        &mut basalt,
                        root,
                        along,
                        out,
                        variation,
                        Habitat::Superior,
                        false,
                    );
                    margins::shingle(
                        &mut shingle,
                        Vec3::ZERO,
                        along,
                        out,
                        variation,
                        Habitat::Superior,
                        false,
                    );
                    assert_ne!(flowers.positions, reeds.positions);
                    for (kind,mesh) in [flowers, reeds, basalt, shingle].into_iter().enumerate() {
                        let budget=if kind==0 {540}else{252};
                        assert!((1..=budget).contains(&mesh.positions.len()));
                        assert!(mesh.positions.iter().any(|p| p[1] <= 0.));
                        assert!(mesh.positions.iter().all(|&[x, y, z]| x.abs() < 0.5
                            && z.abs() < 0.5
                            && (-0.08..1.1).contains(&y)));
                        for triangle in mesh.indices.as_chunks::<3>().0 {
                            let [a, b, c] =
                                triangle.map(|i| Vec3::from_array(mesh.positions[i as usize]));
                            let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                            assert!(
                                (b - a).cross(c - a).dot(normal) > 0.,
                                "unlit or reversed margin face"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn openings_decks_and_claimed_art_remain_clear() {
        let view = selected("MnBrainerd", Direction::North);
        for i in [1, 3, 4] {
            assert!(build(&view, Some(i)).solid.positions.is_empty());
        }
        for tile in [source_with_tile(1, 0, 0, 6), source_with_tile(6, 0, 0, 7)] {
            let mut dock = view.clone();
            dock.tiles[3].source = tile;
            assert!(build(&dock, None).solid.positions.is_empty());
        }
        let mut outside = view;
        for map in ["MnBrainerdGym", "MnIronSump", "LakeOfRage"] {
            outside.map_id = map.into();
            assert!(build(&outside, None).solid.positions.is_empty());
        }
    }

    #[test]
    fn changing_the_connected_host_keeps_local_habitat_and_spacing() {
        let mut view = selected("MnDuluth", Direction::South);
        let expected = build(&view, None);
        let shift = IVec2::new(-96, 0);
        let coast = VisualSourceRegion {
            map_id: view.map_id.clone(),
            origin: shift,
            size: UVec2::splat(96),
        };
        view.map_id = "MnR10C01R00".into();
        view.grid_origin += shift;
        let host = VisualSourceRegion {
            map_id: view.map_id.clone(),
            origin: IVec2::ZERO,
            size: UVec2::splat(96),
        };
        view.source_regions = [host, coast].into();
        assert_eq!(build(&view, None).solid, expected.solid);
    }

    // Restrict the 3x3 fixture to one contact, in each cardinal direction.
    // Water footing sits half a pixel above the final visible waterline.
    fn strand(view: &VisualWorldFrame, dir: Direction, level: f32) -> SurfaceMeshData {
        let (dx, dz) = dir.offset();
        let i = ((1 + dz) * 3 + 1 + dx) as usize;
        let cells: Vec<_> = view.tiles.iter().collect();
        let shapes: Vec<_> = cells
            .iter()
            .map(|t| profile::shape_for_source(&t.source))
            .collect();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![Some("fixture/reserved"); 9],
            footing_heights: vec![level; 9],
            ..Default::default()
        };
        mesh.authored_cells[i] = Some("outdoor/johto-shore");
        mesh.authored_cells[4] = None;
        mesh.footing_heights[i] = level + 3.;
        if level == 0. {
            mesh.footing_heights[4] = outdoor_water::level(8.) - profile::WATER_HEIGHT;
        }
        let support = mesh.footing_heights.clone();
        let owners = mesh.authored_cells.clone();
        finish(&mut mesh, view, &cells, &shapes, &GRID);
        assert_eq!(mesh.footing_heights, support);
        assert_eq!(mesh.authored_cells, owners);
        assert!(mesh.animated_solid.positions.is_empty());
        mesh.solid
    }

    #[test]
    fn strand_meets_both_water_levels_and_leaves_the_swim_center_clear() {
        for dir in Direction::ALL {
            let (dx, dz) = dir.offset();
            let inland = Vec3::new(dx as f32, 0., dz as f32);
            for level in [0., 6.] {
                let mut view = waterside("MnMilleLacs", dir);
                for x in 0..32 {
                    view.grid_origin = IVec2::new(x, 15);
                    let solid = strand(&view, dir, level);
                    assert!((1..=112).contains(&(solid.indices.len() / 3)));
                    let water = if level == 0. {
                        outdoor_water::level(8.)
                    } else {
                        level + profile::WATER_HEIGHT
                    };
                    assert!(solid.positions.iter().any(|p| p[1] < water));
                    assert!(solid.positions.iter().any(|p| p[1] > level));
                    for p in &solid.positions {
                        let point = Vec3::from_array(*p) - Vec3::new(4., 0., 4.);
                        assert!(point.dot(inland) > 0., "wet center {p:?}");
                    }
                    for tri in solid.indices.as_chunks::<3>().0 {
                        let [a, b, c] = tri.map(|j| Vec3::from_array(solid.positions[j as usize]));
                        let n = Vec3::from_array(solid.normals[tri[0] as usize]);
                        assert!((b - a).cross(c - a).dot(n) > 0., "reversed shore facet");
                    }
                }
            }
        }
    }

    #[test]
    fn ledges_overlap_along_an_open_bank_but_stop_at_the_next_claim() {
        let mut view = waterside("MnLeechLake", Direction::North);
        view.tiles[0].source = view.tiles[1].source.clone();
        view.tiles[2].source = view.tiles[1].source.clone();
        let cells: Vec<_> = view.tiles.iter().collect();
        let shapes: Vec<_> = cells
            .iter()
            .map(|t| profile::shape_for_source(&t.source))
            .collect();
        let contact = |clear: bool| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 9],
                footing_heights: vec![-1.5; 9],
                ..Default::default()
            };
            mesh.footing_heights[..3].fill(3.);
            if !clear {
                mesh.authored_cells[0] = Some("fixture/deck");
                mesh.authored_cells[5] = Some("fixture/buoy");
            }
            finish(&mut mesh, &view, &cells, &shapes, &GRID);
            mesh.solid
        };
        let open = contact(true);
        assert!(open.indices.as_chunks::<3>().0.iter().any(|tri| {
            let x = tri.map(|i| open.positions[i as usize][0]);
            x.iter().any(|&v| v < 0.) && x.iter().any(|&v| v > 0.)
        }));
        let isolated = contact(false);
        assert!(!isolated.positions.is_empty());
        assert!(
            isolated
                .positions
                .iter()
                .all(|p| (0.0..=8.0).contains(&p[0]))
        );
    }

    #[test]
    fn strand_skips_piers_and_follows_the_owning_map_across_the_halo() {
        for (map, x, z) in [
            ("MnMilleLacs", 40, 44),
            ("MnLeechLake", 68, 40),
            ("MnGrandMarais", 32, 56),
            ("MnGrandMarais", 38, 61),
        ] {
            let mut view = waterside(map, Direction::North);
            view.grid_origin = IVec2::new(x - 1, z);
            assert!(strand(&view, Direction::North, 0.).positions.is_empty());
        }
        let mut view = waterside("MnGrandMarais", Direction::North);
        view.grid_origin = IVec2::new(19, 17);
        let expected = strand(&view, Direction::North, 0.);
        assert!(!expected.positions.is_empty());
        let shift = IVec2::new(-96, 0);
        let region = VisualSourceRegion {
            map_id: view.map_id.clone(),
            origin: shift,
            size: UVec2::splat(96),
        };
        view.map_id = "MnR11C00R02".into();
        view.grid_origin += shift;
        view.source_regions = [
            VisualSourceRegion {
                map_id: view.map_id.clone(),
                origin: IVec2::ZERO,
                size: UVec2::splat(96),
            },
            region,
        ]
        .into();
        assert_eq!(strand(&view, Direction::North, 0.), expected);
        view.tiles[1].priority = true;
        assert!(strand(&view, Direction::North, 0.).positions.is_empty());
        assert!(
            strand(
                &waterside("Route40", Direction::North),
                Direction::North,
                0.
            )
            .positions
            .is_empty()
        );
    }
}
