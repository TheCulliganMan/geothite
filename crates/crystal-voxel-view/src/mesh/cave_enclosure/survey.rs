//! The enclosing rock owns a foundation even where the script provides a
//! wheel, numbered marker or shutter. Install only over a complete drawing.
use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};
use crystal_render_api::minnesota_places::{Survey, survey};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::cave_formations::{Kit, Mount};
use crate::mesh::{GridGeometry, SurfaceMeshData, housewares, rime};

// Four independent ice lanes identify a freestanding turning pillar.
// Keep a solid stop across its full native 2x2 movement footprint.
fn ice_stop(
    out: &mut SurfaceMeshData,
    g: &GridGeometry,
    cells: &[&VisualTile],
    i: usize,
    map: &str,
) -> bool {
    let source = &cells[i].source;
    if source.tileset_id.as_ref() != "ice_path" || source.metatile_id != 0x47 {
        return false;
    }
    let (x, z) = (i % g.width, i / g.width);
    if x == 0 || z == 0 || x + 4 >= g.width || z + 4 >= g.height {
        return false;
    }
    let ice = |j: usize| {
        let tile = &cells[j].source;
        tile.metatile_id == 0x1f
            && tile.tileset_id == source.tileset_id
            && crate::mesh::new_bark::ice_path_ground_material(tile)
                == Some(crate::mesh::new_bark::GroundMaterial::Ice)
    };
    if !(0..4).all(|k| {
        ice(i + k - g.width) && ice(i + k + 4 * g.width)
            && ice(i + k * g.width - 1) && ice(i + k * g.width + 4)
    }) {
        return false;
    }
    let (ridge, light) = match map {
        "MnR17CaveB2F" => ("JadeRift", Vec3::new(0.22, 1., 0.78)),
        "MnR20CaveB1F" => ("VioletBow", Vec3::new(0.61, 0.49, 1.)),
        _ => return false,
    };
    let (w, _, n, _) = g.bounds(x, z);
    Mount {
        root: Vec3::new(w + 2. * g.tile_width, 0., n + 2. * g.tile_height),
        scale: Vec3::new(0.966 * g.tile_width, g.tile_height, 0.965 * g.tile_height),
        turn: Quat::IDENTITY,
        light,
    }.place(out, Kit::Glacier, ridge)
}

/// Called only on drawings authenticated by the enclosure.
pub(in crate::mesh) fn fixture(frame: &VisualWorldFrame, tile: &VisualTile) -> Option<Survey> {
    let s = &tile.source;
    let bank = match s.metatile_id {
        0x34 | 0x50 | 0x60 | 0x61 => "cave",
        0x48 => "ice_path",
        _ => return None,
    };
    let x = frame.grid_origin.x + tile.column as i32;
    let z = frame.grid_origin.y + tile.row as i32;
    if s.tileset_id.as_ref() != bank
        || x.rem_euclid(4) != i32::from(s.subtile_column)
        || z.rem_euclid(4) != i32::from(s.subtile_row)
    {
        return None;
    }
    survey(&frame.map_id, x.div_euclid(4), z.div_euclid(4), s.metatile_id)
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    ordered: Option<&[&VisualTile]>,
    voids: &[usize],
) -> HashSet<usize> {
    let mut fitted = HashSet::new();
    let Some(cells) = ordered else { return fitted };
    let map = frame.map_id.as_ref();
    let superior = matches!(map, "MnSuperiorIceCave1F" | "MnSuperiorIceCaveB1F");
    if !superior && !(map.starts_with("MnR") && (map.ends_with("B1F") || map.ends_with("B2F"))) {
        return fitted;
    }
    for &i in voids {
        let tile = cells[i];
        if tile.source.subtile_column != 0 || tile.source.subtile_row != 0 {
            continue;
        }
        if superior {
            if let Some(piece) = rime::ridge(map, frame.grid_origin.to_array(), tile) {
                let (w, _, n, _) = g.bounds(i % g.width, i / g.width);
                let at = Vec3::new(w + 2. * g.tile_width, 0., n + 2. * g.tile_height);
                housewares::place(out, piece, at, housewares::unit(g), Quat::IDENTITY, false);
                fitted.extend((0..16).map(|j| i + j / 4 * g.width + j % 4));
            }
            continue;
        }
        if ice_stop(out, g, cells, i, map) {
            fitted.extend((0..16).map(|j| i + j / 4 * g.width + j % 4));
            continue;
        }
        let Some(mark) = fixture(frame, tile) else { continue };
        let (w, _, n, _) = g.bounds(i % g.width, i / g.width);
        let name = match mark {
            Survey::Token => "Token",
            Survey::Six => "Six",
            Survey::Signal => "Signal",
            Survey::Latch => "Latch",
            Survey::Sluice => "Sluice",
            Survey::Gate if map == "MnR13CaveB1F" => "Spillway",
            Survey::Gate if map == "MnR17CaveB1F" => "Vault",
            Survey::Gate => "Lift",
            Survey::Cache if tile.source.tileset_id.as_ref() == "ice_path" => "Frostbox",
            Survey::Cache => "Registry",
        };
        // The lower Taconite shortcut is the only north/south passage.
        let across = mark == Survey::Gate && (frame.grid_origin.y + tile.row as i32) != 36;
        let (turn, width, depth) = if across {
            (Quat::from_rotation_y(-FRAC_PI_2), g.tile_height, g.tile_width)
        } else {
            (Quat::IDENTITY, g.tile_width, g.tile_height)
        };
        let light = match map {
            "MnR10CaveB1F" => Vec3::new(1., 0.48, 0.12),
            "MnR13CaveB1F" => Vec3::new(0.24, 1., 0.69),
            "MnR17CaveB1F" => Vec3::new(0.92, 0.63, 1.),
            _ => Vec3::new(0.47, 0.96, 1.),
        };
        let mount = Mount {
            root: Vec3::new(w + g.tile_width * 2., 0., n + g.tile_height * 2.),
            scale: Vec3::new(width, g.tile_height, depth),
            turn,
            light,
        };
        if mount.place(out, Kit::Survey, name) {
            fitted.extend((0..16).map(|j| i + j / 4 * g.width + j % 4));
        }
    }
    fitted
}
