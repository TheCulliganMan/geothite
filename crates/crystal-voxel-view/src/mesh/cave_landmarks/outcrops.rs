//! Broken courses at exposed cliff feet. The root spans one complete
//! 32-pixel rock drawing, the tips stop short of the first walking center.
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{Chamber, GridGeometry, TerrainMeshData, cave_reliefs, new_bark};
use crate::mesh::cave_formations::{Kit, Mount};
use crate::profile::CellShape;

fn rock(map: &str) -> Option<&'static str> {
    match map {
        "MnR01Cave1F" | "MnDriftlessLampGallery" => Some("Dolomite"),
        "MnR03Cave1F" | "MnR13Cave1F" | "MnR13CaveB1F" | "MnInnerBasin" => Some("Mudstone"),
        "MnR12Cave1F" | "MnR20Cave1F" => Some("Gneiss"),
        "MnR17Cave1F" | "MnR17CaveB1F" => Some("Granite"),
        "MnR05RockCut" | "MnR09Cave1F" | "MnR10CaveB1F" => Some("Taconite"),
        _ => None,
    }
}

fn floor(tile: &VisualTile) -> bool {
    let s = &tile.source;
    matches!(s.tileset_id.as_ref(), "cave" | "dark_cave")
        && (matches!(s.metatile_id, 0x6f..=0x71) ||
            (s.metatile_id == 0x09 && matches!(crate::cave::cave_shape(s), Some(CellShape::Flat))))
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    room: &Chamber,
) {
    let map = frame.map_id.as_ref();
    let Some(name) = rock(map) else {
        return;
    };
    if cells.len() != g.width * g.height {
        return;
    }
    let unit = g.tile_height;
    let wall = Some("cave:exterior-rock");
    for (index, tile) in cells.iter().enumerate() {
        if tile.source.subtile_column != 0 || tile.source.subtile_row != 0
            || mesh.authored_cells[index] != wall
        {
            continue;
        }
        let (x, z) = (index % g.width, index / g.width);
        if x + 4 > g.width || z + 4 > g.height
            || !(0..16).all(|j| mesh.authored_cells[index + j / 4 * g.width + j % 4] == wall)
        {
            continue;
        }
        let u = frame.grid_origin.x + x as i32;
        let v = frame.grid_origin.y + z as i32;
        let joint = (u.div_euclid(2) + 1, v.div_euclid(2) + 2);
        if room.sites.contains(&joint) || cave_reliefs::occupied(map, joint) {
            continue;
        }
        let (west, _, north, _) = g.bounds(x, z);
        let center = Vec3::new(west + g.tile_width * 2., 0., north + unit * 2.);
        for (side, yaw) in [0., FRAC_PI_2, -FRAC_PI_2, PI].into_iter().enumerate() {
            let sample = |j| match side {
                0 if z + 4 < g.height => Some(index + 4 * g.width + j),
                1 if x + 4 < g.width => Some(index + j * g.width + 4),
                2 if x > 0 => Some(index + j * g.width - 1),
                3 if z > 0 => Some(index + j - g.width),
                _ => None,
            };
            let seed = new_bark::lattice(u * 17 + side as i32, v * 31 + 13);
            if seed < 0.39 || !(0..4).all(|j| sample(j).is_some_and(|i| floor(cells[i]))) {
                continue;
            }
            let turn = Quat::from_rotation_y(yaw);
            let (run, depth) = if matches!(side, 1 | 2) {
                (unit, g.tile_width)
            } else {
                (g.tile_width, unit)
            };
            Mount {
                root: center + turn * Vec3::Z * (2.06 * depth),
                scale: Vec3::new(run * (0.73 + 0.22 * seed), unit * (0.54 + 0.53 * seed), depth),
                turn,
                light: room.bedrock.lerp(room.dust, 0.36),
            }
            .place(&mut mesh.solid, Kit::Karst, name);
            break;
        }
    }
}
