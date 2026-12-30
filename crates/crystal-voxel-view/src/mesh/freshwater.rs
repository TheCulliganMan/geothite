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

fn fishing_gear(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/shiner-skiff.glb"), 50_000)
    }).as_ref()?.get(name)
}

/// The skiff moves with the mooring system. Keep its keel below the local
/// water plane and its open seats clear of the pier.
pub(crate) fn skiff() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    if let Some(piece) = fishing_gear("Skiff") {
        piece.append(&mut mesh, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, |_, _, color, _| {
            (color, [0.; 2])
        });
    }
    mesh
}

// Source square (35,15) carries the clamp. The float is in the same
// (33,18) patch used by the classic drawing. Neither owns a movement cell.
fn cast(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    heights: &[f32],
    i: usize,
    center: Vec3,
) {
    let (x, z) = (i % grid.width, i / grid.width);
    if x < 3 || z + 6 >= grid.height {
        return;
    }
    let j = (z + 6) * grid.width + x - 3;
    let tile = cells[j];
    let map = frame.source_map_at(tile.column, tile.row);
    let at = frame.source_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32);
    if map != "MnR15C00R00" || at != IVec2::new(67, 37)
        || !crate::cave_water::live_outdoor_water(tile, map)
    {
        return;
    }
    let (Some(rod), Some(cork), Some(thread)) = (
        fishing_gear("Tackle"), fishing_gear("Float"), fishing_gear("Thread"),
    ) else {
        return;
    };
    let (w, _, n, _) = grid.bounds(x - 3, z + 6);
    let surface = heights[j] + crate::profile::CellShape::Water.surface_height(grid.tile_height);
    let unit = grid.tile_height.min(grid.tile_width) / 8.;
    let clamp = center + Vec3::new(3.2, 0., 2.24) * unit;
    let float = Vec3::new(w, surface, n);
    let pigment = |_, _, color, _| (color, ATLAS_PAINT_UV);
    rod.append(out, clamp, Vec3::splat(unit), Quat::IDENTITY, pigment);
    cork.append(out, float, Vec3::splat(unit), Quat::IDENTITY, pigment);
    let tip = clamp + Vec3::new(-20.45, 20., 23.) * unit;
    let strand = float + Vec3::Y * (2.1 * unit) - tip;
    thread.append(
        out, tip, Vec3::new(unit, strand.length(), unit),
        Quat::from_rotation_arc(Vec3::Y, strand.normalize()), pigment,
    );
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
        let (base, end, dir, grade) = match claim {
            "northstar/shiner-fishing-pier" => (IVec2::new(68, 28), 0, -1., 0.),
            "northstar/prairie-fishing-pier" => (IVec2::new(24, 30), 15, 1., 0.),
            "northstar/exposed-northstar-fishing-pier" => {
                let Some(pier) = crystal_render_api::winter_scenery::fishing_pier(
                    map, &tile.source.tileset_id,
                ) else { continue };
                let (tip, sign) = pier.tip();
                let grade = super::north_exposed_piers::gangway_grade(frame, grid, tile);
                (IVec2::new(tip, pier.row * 4), 0, sign as f32, grade)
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
        if claim == "northstar/shiner-fishing-pier" && p == IVec2::new(70, 31) && snow < 0.5 {
            cast(&mut mesh.solid, frame, cells, grid, &mesh.footing_heights, i, center);
        }
        let mut place = |name: &str, x: f32, z: f32, yaw: f32, width: f32| {
            let Some(piece) = part(name) else { return };
            let scale = Vec3::new(width, 1., 1.) * unit;
            let first = mesh.solid.positions.len();
            let pivot = center + Vec3::new(x, grade * x, z) * unit;
            piece.append(&mut mesh.solid, pivot, scale, Quat::from_rotation_y(yaw), |v, _, color, _| {
                let shade = (1. + 1.34 * v.y / unit).clamp(0.46, 1.);
                let cap = ((v.y / unit - 0.409) * 16.).clamp(0., 1.);
                let pigment = color.lerp(Vec3::new(0.85, 0.91, 0.99), snow * 0.91 * cap);
                (pigment * shade, ATLAS_PAINT_UV)
            });
            // Fascia follows the ramp continuously across plank joints.
            // A bollard is seated at its own foot and remains upright.
            if grade.abs() > 0.0001 && name == "Fascia" {
                let surface = &mut mesh.solid;
                for i in first..surface.positions.len() {
                    let p = &mut surface.positions[i];
                    p[1] += grade * (p[0] - pivot.x);
                    let mut n = Vec3::from_array(surface.normals[i]);
                    n.x -= grade * n.y;
                    surface.normals[i] = n.normalize_or_zero().to_array();
                }
            }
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
