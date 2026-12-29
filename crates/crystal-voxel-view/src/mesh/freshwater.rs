//! Low fishing-pier fittings and floating water lilies. The dry deck owns
//! the ironwork. The water fitter carries the entire lily with its basin.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::shore_ecology::ROOTED_WATER_UV;
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData};
use crate::minnesota;
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::ATLAS_PAINT_UV;

fn part(name: &str) -> Option<&'static pieces::Piece> {
    static PARTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    PARTS.get_or_init(|| {
        pieces::read(include_model!("models/northstar_woodlands/waterline.glb"), 60_000)
    }).as_ref()?.get(name)
}

pub(super) fn pads(mesh: &mut SurfaceMeshData, root: Vec3, unit: f32, seed: f32) {
    let Some(piece) = part(if seed > 0.56 { "Waterlily" } else { "Pads" }) else {
        return;
    };
    let angle = TAU * seed;
    let width = unit * (0.234 + 0.069 * seed) / piece.radius();
    let scale = Vec3::new(width, unit * 0.83, width);
    let anchor = root + Vec3::Y * (unit * 0.012);
    piece.append(mesh, anchor, scale, Quat::from_rotation_y(angle), |_, _, rgb, _| {
        // A negative phase moves the entire pad and blossom together.
        (rgb, [ROOTED_WATER_UV, -1. - angle])
    });
}

/// Fit once the lake has been lowered. None of the submerged wood takes
/// part in the terrain deformation, and no support height is recomputed.
pub(super) fn fit_piers(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    for (i, &claim) in mesh.authored_cells.iter().enumerate() {
        let Some(claim) = claim else { continue };
        let tile = cells[i];
        let map = frame.scenery_map_at(tile.column, tile.row);
        let (base, end, dir) = match claim {
            "northstar/shiner-fishing-pier" => (IVec2::new(68, 28), 0, -1.),
            "northstar/prairie-fishing-pier" => (IVec2::new(24, 30), 15, 1.),
            "northstar/exposed-northstar-fishing-pier" => {
                let Some(pier) = crystal_render_api::winter_scenery::fishing_pier(
                    map, &tile.source.tileset_id,
                ) else { continue };
                let (tip, sign) = pier.tip();
                (IVec2::new(tip, pier.row * 4), 0, sign as f32)
            }
            _ => continue,
        };
        let p = frame.scenery_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let deck = p - base;
        if deck.x != end && !matches!(deck.y, 0 | 3) {
            continue;
        }
        let snow = minnesota::frame_snow_cover(frame, map, p.as_vec2().to_array());
        let (w, e, n, s) = grid.bounds(i % grid.width, i / grid.width);
        let unit = (e - w).min(s - n);
        let center = Vec3::new((w + e) * 0.5, mesh.footing_heights[i], (n + s) * 0.5);
        let mut place = |name: &str, x: f32, z: f32, yaw: f32, width: f32| {
            let Some(piece) = part(name) else { return };
            let scale = Vec3::new(width, 1., 1.) * unit;
            let pivot = center + Vec3::new(x, 0., z) * unit;
            piece.append(&mut mesh.solid, pivot, scale, Quat::from_rotation_y(yaw), |v, _, color, _| {
                let shade = (1. + 1.34 * v.y / unit).clamp(0.46, 1.);
                let cap = ((v.y / unit - 0.409) * 16.).clamp(0., 1.);
                let pigment = color.lerp(Vec3::new(0.85, 0.91, 0.99), snow * 0.91 * cap);
                (pigment * shade, ATLAS_PAINT_UV)
            });
        };
        let north = deck.y == 0;
        let side = if north { -1. } else { 1. };
        let outer = north || deck.y == 3;
        let tip = deck.x == end;
        if tip {
            let trim = if outer { 0.068 } else { 0. };
            place("Fascia", dir * 0.395, -side * trim, dir * FRAC_PI_2, 1. - trim * 2.);
        }
        if outer {
            let trim = if tip { 0.068 } else { 0. };
            place("Fascia", -dir * trim, side * 0.395, if north { PI } else { 0. }, 1. - trim * 2.);
            if tip {
                let angle = if dir > 0. { 0. } else { PI };
                let shift = if dir == side { 0. } else { FRAC_PI_2 };
                place("Corner", dir * 0.367, side * 0.367, angle + shift, 1.);
            }
            if (deck.x - end).abs() % 5 == 0 {
                let turn = (p.x * 31 + p.y * 7) as f32 * 0.37;
                place("Mooring", 0.225 * dir, 0.225 * side, turn, 1.);
            }
        }
    }
}
