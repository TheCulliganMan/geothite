//! Winona's two rooms share a north stairwell, but have different lake
//! windows and framed drawings. Sample the live sheet at the map origin.

use super::{
    Edge, GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame,
    append_quad, append_section, architecture_box,
};
#[path = "winona_joinery.rs"]
mod joinery;

const WALNUT: [f32; 3] = [0.23, 0.085, 0.039];
const OAK: [f32; 3] = [0.53, 0.27, 0.114];
const HONEY: [f32; 3] = [0.76, 0.445, 0.186];
const LINEN: [f32; 3] = [0.92, 0.775, 0.55];

enum Frame {
    Window,
    Picture,
    Railway,
}

// A shallow reveal keeps the original window art behind the sash. The
// sill starts above the 12px source blocks so the lake stays visible.
fn framed_art(
    solid: &mut SurfaceMeshData,
    texture: &mut SurfaceMeshData,
    g: &GridGeometry,
    [column, row]: [usize; 2],
    offset: usize,
    frame: Frame,
) {
    let width = match frame {
        Frame::Window | Frame::Railway => 4,
        Frame::Picture => 2,
    };
    let left = 8. * offset as f32 + 1.;
    let right = left + width as f32 * 8. - 2.;
    let pitch = (right - left) / width as f32;
    architecture_box(
        solid,
        [left - 0.8, right + 0.8, 12.6, 29.4, -1., 0.2],
        WALNUT,
    );
    if matches!(frame, Frame::Railway) {
        joinery::river_print(solid, left);
    } else {
        for x in 0..width {
            let a = left + x as f32 * pitch;
            let b = a + pitch;
            for y in 0..2 {
                let (u, v, s, t) = g.uv(column + offset + x, row + y);
                let high = 28.5 - y as f32 * 7.5;
                let low = high - 7.5;
                append_quad(
                    texture,
                    [[a, low, 0.3], [b, low, 0.3], [b, high, 0.3], [a, high, 0.3]],
                    [0., 0., 1.],
                    [[u, t], [v, t], [v, s], [u, s]],
                    [1.; 4],
                );
            }
        }
    }
    for x in [left, right] {
        architecture_box(solid, [x - 0.45, x + 0.45, 13., 29., 0.1, 1.], OAK);
    }
    architecture_box(
        solid,
        [left - 0.8, right + 0.8, 28.5, 29.3, 0.1, 1.2],
        HONEY,
    );
    architecture_box(
        solid,
        [left - 0.9, right + 0.9, 12.6, 13.5, 0.1, 1.8],
        HONEY,
    );
    if matches!(frame, Frame::Window) {
        let x = (left + right) * 0.5;
        architecture_box(solid, [x - 0.5, x + 0.5, 13.5, 28.5, 0.2, 0.95], LINEN);
        architecture_box(solid, [left, right, 19.3, 19.9, 0.25, 0.85], LINEN);
        joinery::curtains(solid, left, right);
    }
}

fn place_fixture(positions: &mut [[f32; 3]], g: &GridGeometry, column: usize, row: usize) {
    let left = g.origin_x + column as f32 * g.tile_width;
    let back = g.origin_z + row as f32 * g.tile_height;
    for [x, y, z] in positions {
        *x = left + *x * g.tile_width / 8.;
        *y *= g.tile_height / 8.;
        *z = back + *z * g.tile_height / 8.;
    }
}

// The bed fills two blocked cells below the river print. Draw its quilt
// from the live atlas, leaving the whole south edge clear for the bedside mat.
fn bed(mesh: &mut TerrainMeshData, g: &GridGeometry, column: usize, row: usize) {
    let solid = &mut mesh.solid;
    let start = solid.positions.len();
    for x in [0.5, 29.5] {
        for z in [1., 13.] {
            architecture_box(solid, [x, x + 2., 0., 4., z, z + 2.], WALNUT);
        }
    }
    architecture_box(solid, [0.4, 31.6, 2., 4.5, 0.5, 15.5], OAK);
    architecture_box(solid, [0., 1.5, 4.5, 10., 0.5, 15.5], WALNUT);
    architecture_box(solid, [0., 1.5, 10., 11., 0.5, 15.5], HONEY);
    architecture_box(solid, [1.5, 31., 4.5, 6.9, 1., 15.], LINEN);
    architecture_box(solid, [10., 31., 4.5, 6.95, 14.9, 15.3], [0.08, 0.27, 0.38]);
    place_fixture(&mut solid.positions[start..], g, column, row);
    let left = g.origin_x + column as f32 * g.tile_width;
    let back = g.origin_z + row as f32 * g.tile_height;
    let top = 7. * g.tile_height / 8.;
    for y in 0..2 {
        for x in 0..4 {
            let (u, v, s, t) = g.uv(column + x, row + y);
            let west = left + x as f32 * g.tile_width;
            let east = west + g.tile_width;
            let north = back + y as f32 * g.tile_height;
            let south = north + g.tile_height;
            append_quad(
                &mut mesh.textured,
                [
                    [west, top, north],
                    [west, top, south],
                    [east, top, south],
                    [east, top, north],
                ],
                [0., 1., 0.],
                [[u, s], [u, t], [v, t], [v, s]],
                [1.; 4],
            );
        }
    }
}

// The enamel pot sits on the north half of the 7.5px island. Its handles
// stop at the edge of the worktop, clear of the chairs in the next column.
fn stockpot(solid: &mut SurfaceMeshData, g: &GridGeometry, column: usize, row: usize) {
    let start = solid.positions.len();
    let iron = [0.075, 0.083, 0.11];
    let enamel = [0.12, 0.34, 0.32];
    architecture_box(solid, [3., 13., 7.5, 8.5, 3., 13.], iron);
    architecture_box(solid, [2.5, 13.5, 8.5, 13., 2.5, 13.5], enamel);
    for x in [0.25, 13.5] {
        architecture_box(solid, [x, x + 2.25, 11., 12.5, 6., 10.], iron);
    }
    architecture_box(solid, [2., 14., 13., 13.8, 2., 14.], iron);
    architecture_box(solid, [3., 13., 13.8, 14.6, 3., 13.], LINEN);
    architecture_box(solid, [4., 12., 14.6, 15.1, 4., 12.], LINEN);
    architecture_box(solid, [6.5, 9.5, 15.1, 16.6, 7., 9.], WALNUT);
    place_fixture(&mut solid.positions[start..], g, column, row);
}

// Build once in source pixels. Reuse the perimeter's camera-facing cutaway
// planes for the side returns, keeping the stair mouth and door unobstructed.
fn wall(width: f32) -> SurfaceMeshData {
    let mut panel = SurfaceMeshData::default();
    for (base, top, depth, paint) in [
        (0., 2., 0., WALNUT),
        (2., 10., -0.3, OAK),
        (10., 11., 0., HONEY),
        (11., 30., -0.6, LINEN),
        (30., 31., -0.3, HONEY),
        (31., 32., 0., WALNUT),
    ] {
        architecture_box(&mut panel, [0., width, base, top, -3., depth], paint);
    }
    for i in 0..(width / 8.) as usize {
        let x = i as f32 * 8.;
        architecture_box(
            &mut panel,
            [x + 0.55, x + 7.45, 2.6, 9.4, -0.5, -0.1],
            HONEY,
        );
    }
    panel
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> bool {
    let (atlas, width, height, window) = match frame.map_id.as_ref() {
        "MnWinonaHome2F" => ("mn_echo_loft", 16, 12, 0),
        "MnWinonaHome1F" => ("mn_echo_kitchen", 20, 16, 12),
        _ => return false,
    };
    let (Ok(column), Ok(row)) = (
        usize::try_from(-frame.grid_origin.x),
        usize::try_from(-frame.grid_origin.y),
    ) else {
        return false;
    };
    if !frame
        .source_map_size_core_tiles
        .is_some_and(|size| size.x as usize == width / 2 && size.y as usize == height / 2)
        || column + width > g.width
        || row + height > g.height
        || cells.len() != g.width * g.height
    {
        return false;
    }
    // Both repainted blocks retain their own identities; the intervening
    // furniture may already have resolved to the original room's sheet.
    let has_block = |left: usize, top: usize, block| {
        (0..4).all(|y| {
            (0..4).all(|x| {
                let source = &cells[(row + top + y) * g.width + column + left + x].source;
                source.tileset_id.as_ref() == atlas
                    && source.metatile_id == block
                    && usize::from(source.subtile_column) == x
                    && usize::from(source.subtile_row) == y
            })
        })
    };
    if !has_block(window, 0, 0x40) || !has_block(width - 4, 0, 0x41) {
        return false;
    }
    let west = g.origin_x + column as f32 * g.tile_width;
    let north = g.origin_z + row as f32 * g.tile_height;
    let east = west + width as f32 * g.tile_width;
    let south = north + height as f32 * g.tile_height;
    let front = north + 2. * g.tile_height;
    let stairs = east - 2. * g.tile_width;
    let unit = g.tile_height / 8.;
    let span = (width - 2) as f32 * 8.;
    let mut rear = wall(span);
    let mut artwork = SurfaceMeshData::default();
    framed_art(
        &mut rear,
        &mut artwork,
        g,
        [column, row],
        window,
        Frame::Window,
    );
    framed_art(
        &mut rear,
        &mut artwork,
        g,
        [column, row],
        width - 4,
        Frame::Picture,
    );
    // Older sheets have a computer and a plain divider at these positions.
    if atlas == "mn_echo_loft" && has_block(4, 0, 0x50) {
        framed_art(&mut rear, &mut artwork, g, [column, row], 4, Frame::Railway);
        bed(mesh, g, column + 4, row + 2);
    }
    if atlas == "mn_echo_kitchen" && has_block(4, 4, 0x5e) {
        stockpot(&mut mesh.solid, g, column + 6, row + 4);
    }
    if atlas == "mn_echo_kitchen" {
        // A connected or older pack can resolve any of these back to
        // the player house. Never fit hardware on a partial appliance.
        for (offset, id) in [(0, 0x07), (4, 0x0f), (8, 0x11)] {
            let complete = (0..4).all(|y| {
                (0..4).all(|x| {
                    let tile = &cells[(row + y) * g.width + column + offset + x].source;
                    matches!(
                        tile.tileset_id.as_ref(),
                        "players_house" | "mn_echo_kitchen"
                    ) && tile.metatile_id == id
                        && usize::from(tile.subtile_column) == x
                        && usize::from(tile.subtile_row) == y
                })
            });
            if complete {
                joinery::kitchen(&mut rear, id);
            }
        }
    }
    let empty = SurfaceMeshData::default();
    let mut end_wall = wall(16.);
    // Right-hand return starts behind the landing. The left-hand one
    // terminates directly at the back wall.
    let mut side = wall((height - 2) as f32 * 8.);
    for surface in [&mut rear, &mut artwork, &mut end_wall, &mut side] {
        for [_, y, z] in &mut surface.positions {
            *y *= unit;
            *z *= unit;
        }
    }
    let bounds = |width| [0., width, -3. * unit, 0.];
    append_section(
        mesh,
        &rear,
        &artwork,
        bounds(span),
        Edge::North,
        front,
        west,
        stairs,
    );
    append_section(
        mesh,
        &end_wall,
        &empty,
        bounds(16.),
        Edge::North,
        north,
        stairs,
        east,
    );
    // This return is inside the room. Only use the normal line-of-sight
    // cutaway, so looking across the stairwell never hides its far wall.
    super::copy_section(
        &mut mesh.solid,
        &end_wall,
        bounds(16.),
        Edge::West,
        stairs,
        north - 3. * unit,
        front,
    );
    let side_bounds = bounds((height - 2) as f32 * 8.);
    append_section(
        mesh,
        &side,
        &empty,
        side_bounds,
        Edge::West,
        west,
        front - 3. * unit,
        south,
    );
    append_section(
        mesh,
        &side,
        &empty,
        side_bounds,
        Edge::East,
        east,
        north - 3. * unit,
        south,
    );
    for x in (0..width).step_by(2) {
        if frame
            .boundary_warps
            .iter()
            .any(|warp| warp.x == x as i32 / 2 && warp.y == height as i32 / 2 - 1)
        {
            continue;
        }
        let start = west + x as f32 * g.tile_width;
        append_section(
            mesh,
            &end_wall,
            &empty,
            bounds(16.),
            Edge::South,
            south,
            start,
            start + 2. * g.tile_width,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame, append};
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;

    #[test]
    fn winona_windows_use_the_padded_atlas_and_keep_the_stairs_open() {
        for (map, atlas, width, height, window, fixture) in [
            ("MnWinonaHome2F", "mn_echo_loft", 16, 12, 0, 0x01),
            ("MnWinonaHome2F", "mn_echo_loft", 16, 12, 0, 0x50),
            ("MnWinonaHome1F", "mn_echo_kitchen", 20, 16, 12, 0x43),
            ("MnWinonaHome1F", "mn_echo_kitchen", 20, 16, 12, 0x5e),
        ] {
            let mut frame = VisualWorldFrame {
                map_id: map.into(),
                source_map_size_core_tiles: Some(UVec2::new(width as u32 / 2, height as u32 / 2)),
                grid_origin: IVec2::splat(-4),
                boundary_warps: vec![IVec2::new(6, 7), IVec2::new(7, 7)].into(),
                ..Default::default()
            };
            let grid = GridGeometry {
                width: width + 8,
                height: height + 8,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: -32.,
                origin_z: -32.,
            };
            let fixture_row = if height == 12 { 1 } else { 2 };
            let tiles: Vec<_> = (0..grid.width * grid.height)
                .map(|i| {
                    let (x, y) = (i % grid.width, i / grid.width);
                    VisualTile {
                        column: x as u32,
                        row: y as u32,
                        texture: Default::default(),
                        priority: false,
                        animation_frames: None,
                        source: VisualTileSource {
                            tileset_id: atlas.into(),
                            metatile_id: if x / 4 == 2 && y / 4 == fixture_row {
                                fixture
                            } else if x / 4 == window / 4 + 1 {
                                0x40
                            } else {
                                0x41
                            },
                            subtile_column: (x % 4) as u8,
                            subtile_row: (y % 4) as u8,
                            tile_index: 0,
                        },
                    }
                })
                .collect();
            let cells: Vec<_> = tiles.iter().collect();
            let mut mesh = TerrainMeshData {
                footing_heights: vec![1.; cells.len()],
                ..Default::default()
            };
            assert!(append(&mut mesh, &frame, &cells, &grid));
            // Only the quilt, window and clock sample the live sheet. The
            // landscape above the bed is part of the solid north wall.
            let quilt = if fixture == 0x50 { 8 * 4 } else { 0 };
            assert_eq!(mesh.textured.positions.len(), 12 * 4 + quilt);
            assert_eq!(mesh.textured.uvs[quilt][0], grid.uv(window + 4, 4).0);
            if fixture == 0x50 {
                assert_eq!(mesh.textured.uvs[0][0], grid.uv(8, 6).0);
                assert!(mesh.textured.positions[..quilt].iter().all(|&[x, y, z]| {
                    (32.0..=64.).contains(&x) && y == 7. && (16.0..=32.).contains(&z)
                }));
            }
            let pot =
                mesh.solid.positions.iter().any(|&[x, y, z]| {
                    (48.0..64.).contains(&x) && y > 7.5 && (32.0..48.).contains(&z)
                });
            assert_eq!(pot, fixture == 0x5e);
            assert_eq!(mesh.camera_wall_textured_ranges.len(), 1);
            assert!(mesh.footing_heights.iter().all(|&v| v == 1.));
            assert!(mesh.solid.positions.iter().all(|&[x, _, z]| {
                !(x > (width - 2) as f32 * 8. && x < width as f32 * 8. && z > 0. && z < 18.)
            }));
            if height == 16 {
                assert!(
                    !mesh
                        .solid
                        .positions
                        .iter()
                        .any(|&[x, _, z]| z >= 128. && x > 96. && x < 128.)
                );
            }
            frame.map_id = "PlayersHouse2F".into();
            assert!(!append(&mut mesh, &frame, &cells, &grid));
            frame.map_id = map.into();
            frame.grid_origin.x = 1;
            assert!(!append(&mut mesh, &frame, &cells, &grid));
        }
    }
}
