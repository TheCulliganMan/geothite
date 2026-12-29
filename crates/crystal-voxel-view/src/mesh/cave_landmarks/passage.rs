//! Low inlays sit on the current dust, including a newly opened shortcut.
//! They stay visible under the cave cutaway with the floor that carries them.
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_render_api::minnesota_places::lower_passage::{self, Datum, E, N, S, W};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::model_storage::{include_model, pieces};

fn drawing(map: &str, x: i32, z: i32) -> Option<(&'static str, i32)> {
    // Rotations in quarter turns, north toward west. Straight rails run
    // north/south. The two open ends of a turn face north and west.
    Some(match map {
        "MnR10CaveB1F" => match lower_passage::rails(x, z) {
            E => ("Stop", -1),
            S => ("Stop", 2),
            mask if mask == N | S => ("Line", 0),
            mask if mask == E | W => ("Line", 1),
            mask if mask == N | W => ("Curve", 0),
            mask if mask == S | W => ("Curve", 1),
            mask if mask == N | E | S => ("Junction", 0),
            _ => return None,
        },
        "MnR13CaveB1F" => {
            let turn = match lower_passage::bank(x, z) {
                N => 0,
                W => 1,
                S => 2,
                E => -1,
                _ => return None,
            };
            (if (x + z) % 2 == 0 { "Shale" } else { "Fan" }, turn)
        }
        "MnR17CaveB1F" => match lower_passage::datum(x, z)? {
            Datum::Compass => ("Azimuth", 0),
            Datum::Arrow(dir) => ("Pointer", if dir == N { 0 } else { 2 }),
            Datum::Pin => ("Pin", 0),
        },
        _ => return None,
    })
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let map = frame.map_id.as_ref();
    if !lower_passage::mapped(map) || cells.len() != g.width * g.height {
        return;
    }
    static PIECES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let Some(pieces) = PIECES.get_or_init(|| {
        pieces::read(include_model!("models/northstar_geology/tramway.glb"), 86_000)
    }) else {
        return;
    };
    for (i, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if s.subtile_column != 0 || s.subtile_row != 0 {
            continue;
        }
        let Some(tiles) = lower_passage::dust(s.metatile_id) else { continue };
        let (col, row) = (i % g.width, i / g.width);
        let x = frame.grid_origin.x + col as i32;
        let z = frame.grid_origin.y + row as i32;
        if x % 4 != 0 || z % 4 != 0 || col + 4 > g.width || row + 4 > g.height {
            continue;
        }
        let Some((name, turn)) = drawing(map, x / 4, z / 4) else { continue };
        if !tiles.iter().enumerate().all(|(k, &glyph)| {
            let sample = &cells[i + (k / 4) * g.width + k % 4].source;
            sample.tileset_id.as_ref() == "cave"
                && sample.metatile_id == s.metatile_id
                && sample.subtile_column as usize == k % 4
                && sample.subtile_row as usize == k / 4
                && sample.tile_index == glyph
        }) {
            continue;
        }
        let Some(piece) = pieces.get(name) else { continue };
        let (west, _, north, _) = g.bounds(col, row);
        let center = Vec3::new(west + 2. * g.tile_width, 0., north + 2. * g.tile_height);
        let (w, d) = if turn % 2 == 0 {
            (g.tile_width, g.tile_height)
        } else {
            (g.tile_height, g.tile_width)
        };
        let rotation = Quat::from_rotation_y(turn as f32 * FRAC_PI_2);
        piece.append_finished(out, center, Vec3::new(w, g.tile_height, d), rotation,
            |_, normal, base, _, finish| {
                (base * (0.73 + 0.38 * normal.y.max(0.)), finish)
            },
        );
    }
}
