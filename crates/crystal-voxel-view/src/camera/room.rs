//! Frame the open side of a Minnesota interior at walking distance. The
//! bounds live in map space, independent of the streaming grid and its crop.

use bevy::math::{Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::{VoxelCameraControls, VoxelCameraPose};
use crate::footing::visual_point_to_voxel;

fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

// Signed distance left over at the two opposing frustum planes. A negative
// margin means the room already continues offscreen on that side. When both
// margins are visible, share the spare space between them.
fn balance(low: f32, high: f32, limit: f32) -> f32 {
    let slack = low.max(0.) - high.max(0.);
    limit * (slack * 0.62 / limit).tanh()
}

pub(super) fn compose(
    pose: &mut VoxelCameraPose,
    controls: VoxelCameraControls,
    frame: &VisualWorldFrame,
    foot: Vec3,
) {
    let (Some(size), Some(tile)) = (frame.source_map_size_core_tiles, frame.tiles.first()) else {
        return;
    };
    if !frame.map_id.starts_with("Mn")
        || !crate::interior::has_room_perimeter(&frame.map_id, &tile.source.tileset_id)
        || size.min_element() == 0
        || !frame.tile_size.is_finite()
        || frame.tile_size.min_element() <= 0.
    {
        return;
    }
    // Keep explicit wide, inspection, overhead and eye-level lenses intact.
    let weight = ease(controls.zoom_step / 0.65)
        * ease((2.75 - controls.zoom_step) / 1.5)
        * ease((controls.pitch_degrees - 10.) / 22.)
        * ease((82. - controls.pitch_degrees) / 26.);
    if weight == 0. {
        return;
    }
    let forward = (pose.target - pose.eye).normalize_or_zero();
    let right = forward.cross(pose.up).normalize_or_zero();
    let up = right.cross(forward);
    let depth = (foot - pose.eye).dot(forward);
    if !depth.is_finite() || depth <= pose.near || up.length_squared() < 0.5 {
        return;
    }
    let middle = frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5;
    let start = frame.center - middle * frame.tile_size * Vec2::new(1., -1.);
    let span = size.as_vec2() * frame.tile_size * 2.;
    let corner = visual_point_to_voxel(start, foot.y);
    let compact = ease((14. - size.min_element() as f32) / 7.);
    let tangent = (pose.vertical_fov_radians * 0.5).tan() * (1. - weight * compact * 0.16);
    pose.vertical_fov_radians = 2. * tangent.atan();

    // Measure in eye space before division by depth. Large rooms may have
    // corners behind the eye, so projecting those vertices would flip sides.
    let mut low = Vec2::splat(f32::INFINITY);
    let mut high = low;
    for x in [0., span.x] {
        for z in [0., span.y] {
            for y in [0., frame.tile_size.y * 3.5] {
                let offset = corner + Vec3::new(x, y, z) - pose.eye;
                let point = Vec2::new(offset.dot(right), offset.dot(up));
                let extent = Vec2::new(1.15, 0.89) * tangent * offset.dot(forward);
                low = low.min(extent + point);
                high = high.min(extent - point);
            }
        }
    }
    let full = depth * tangent * 2.;
    let anchor = (foot - pose.eye).dot(up);
    let pan = balance(low.x, high.x, full * 0.18);
    let lift = balance(low.y, high.y, full * 0.16)
        .clamp(anchor - full * 0.06, anchor + full * 0.205);
    let shift = (right * pan + up * lift) * weight;
    pose.eye += shift;
    pose.target += shift;
}
