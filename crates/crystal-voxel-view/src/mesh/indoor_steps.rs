//! Short flights in rooms with private tilesets. These use the warp's one
//! movement square. The central landing stays level with the actor support.
//! Common domestic, tower and department-store meshes have their own support.
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::modeled_interiors::architecture_box;
use super::{GridGeometry, TerrainMeshData};
use crate::scenery_finish::ATLAS_PAINT_UV;

mod stairwell;

#[derive(Clone, Copy)]
enum Flight {
    Stairwell,
    Up,
    Down,
    Clinic,
}

fn flight(map: &str, bank: &str, block: u16, x: i32, y: i32) -> Option<Flight> {
    use Flight::{Clinic, Down, Stairwell, Up};

    match (bank, block, x, y) {
        (b, 0x12, 0, 7) if b.starts_with("mn_clinic_") => Some(Clinic),
        ("mn_mothlight", 0x50, 20, 8) => Some(Up),
        ("mn_mothlight_loft", 0x45, 12, 8) => Some(Down),
        ("mn_home_house_stpaulfairexhibitionhall", 0x25, 12, 8) => Some(Down),
        ("mn_home_house_icemythservicepassage", 0x25, 2, 10) => Some(Up),
        ("mn_echo_kitchen", 0x41 | 0x51, 9, 0) if map == "MnWinonaHome1F" => Some(Stairwell),
        ("mn_home_players_house_duluthhillsidehostel1f", 0x0a, 13, 2) => Some(Stairwell),
        ("mn_home_players_house_duluthhillsidehostel2f", 0x0b, 3, 2) => Some(Down),
        (b, 0x25, 12, 2) if b.starts_with("mn_home_house_duluth") && map.ends_with("1F") => {
            Some(Up)
        }
        (b, 0x25, 2, 2) if b.starts_with("mn_home_house_duluth") && map.ends_with("2F") => {
            Some(Down)
        }
        ("mn_shop_duluthmaritimecoop1f" | "mn_shop_duluthmaritimecoop2f", 0x01, 12, 2) => Some(Up),
        ("mn_shop_duluthmaritimecoop2f", 0x05, 8, 2) => Some(Down),
        (b, 0x18, 12, 0) if b.starts_with("mn_shop_") => Some(Up),
        (b, 0x01, 12, 0) if b.starts_with("mn_shop_") => Some(Down),
        ("mn_shop_stpaullowertownexchange", 0x02, 15, 0)
        | ("mn_shop_minneapolisdepartmentstore1f", 0x45, 15, 0)
        | ("mn_shop_minneapolisdepartmentstore3f", 0x46, 15, 0) => Some(Up),
        ("mn_shop_stpaullowertownexchange2f", 0x19, 15, 0)
        | ("mn_shop_minneapolisdepartmentstore2f", 0x47, 15, 0)
        | ("mn_shop_minneapolisdepartmentstore4f", 0x46, 15, 0) => Some(Down),
        _ => None,
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    if cells.len() != grid.width * grid.height {
        return;
    }
    for &pos in frame.boundary_warps.iter() {
        let local = pos * 2 - frame.grid_origin;
        let (Ok(col), Ok(row)) = (usize::try_from(local.x), usize::try_from(local.y)) else {
            continue;
        };
        if col + 1 >= grid.width || row + 1 >= grid.height {
            continue;
        }
        let index = row * grid.width + col;
        let corner = &cells[index].source;
        let Some(kind) = flight(
            &frame.map_id,
            &corner.tileset_id,
            corner.metatile_id,
            pos.x,
            pos.y,
        ) else {
            continue;
        };
        // Keep changed rooms, partial tiles and authored ramps intact.
        if !(0..4).all(|q| {
            let i = index + q / 2 * grid.width + q % 2;
            let src = &cells[i].source;
            src.tileset_id == corner.tileset_id
                && src.metatile_id == corner.metatile_id
                && usize::from(src.subtile_column) == 2 * (pos.x as usize % 2) + q % 2
                && usize::from(src.subtile_row) == 2 * (pos.y as usize % 2) + q / 2
                && mesh
                    .footing_heights
                    .get(i)
                    .is_none_or(|h| h.abs() < grid.tile_height * 0.075)
        }) {
            continue;
        }
        let (west, _, north, _) = grid.bounds(col, row);
        let (sx, sz) = (grid.tile_width / 8., grid.tile_height / 8.);
        let first = mesh.solid.positions.len();
        let mut block = |[a, b, h, c, d]: [f32; 5], paint| {
            architecture_box(
                &mut mesh.solid,
                [
                    west + a * sx,
                    west + b * sx,
                    0.,
                    h * sz,
                    north + c * sz,
                    north + d * sz,
                ],
                paint,
            );
        };
        let dark = [0.045, 0.026, 0.031];
        let oak = [0.60, 0.30, 0.11];
        let light = [0.90, 0.56, 0.23];
        if !matches!(kind, Flight::Stairwell) {
            block([0., 16., 0.22, 0., 16.], dark);
        }
        match kind {
            Flight::Stairwell => {
                // Winona's north wall follows the front of the stair tile.
                // Duluth has two extra squares of backing behind its wall.
                let wall = if pos.y == 0 { 16. } else { 0. };
                stairwell::append(mesh, grid, west, north, wall);
            }
            Flight::Up => {
                // The north wall ends at the warp. Close the open back of
                // that gap with a shallow, shadowed oak reveal.
                if pos.y <= 2 {
                    block([0., 16., 16., 0., 0.7], oak);
                    block([0.9, 15.1, 15., 0.7, 1.], dark);
                    for x in [0., 15.] {
                        block([x, x + 1., 16., 0.7, 1.4], oak);
                    }
                }
                // Three rising steps and a flush landing on the approach.
                for i in 0..4 {
                    let z = i as f32 * 2.5;
                    let h = 0.4 + (3 - i) as f32 * 1.8;
                    let edge = 2. - i as f32 * 0.5;
                    let back = if i == 0 && pos.y <= 2 { 1. } else { z };
                    block(
                        [edge, 16. - edge, h, back, z + 2.45],
                        if i == 0 { oak } else { light },
                    );
                }
                block([0.5, 15.5, 0.36, 10., 16.], oak);
            }
            Flight::Down => {
                // A dark return with a bright sill. Never cut through the
                // live floor or lower the actor at the point of transition.
                for (i, color) in [[0.19, 0.07, 0.035], oak, light].into_iter().enumerate() {
                    let z = 4. + i as f32 * 4.;
                    let edge = 3. - i as f32;
                    block([edge, 16. - edge, 0.28 + i as f32 * 0.1, z, z + 3.1], color);
                }
            }
            Flight::Clinic => {
                for i in 0..4 {
                    let x = i as f32 * 3.;
                    block(
                        [x, x + 2.9, 0.4 + (3 - i) as f32 * 1.7, 1., 15.],
                        [0.55, 0.74, 0.8],
                    );
                }
                block([12., 16., 0.32, 1., 15.], [0.30, 0.49, 0.58]);
            }
        }
        mesh.solid.uvs[first..].fill(ATLAS_PAINT_UV);
    }
}
