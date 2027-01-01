//! Minnesota's wide orbit keeps the walking line and actual landmarks in
//! the same composition. Share its baseline across connected routes.

use bevy::math::{Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::{VoxelCameraControls, VoxelCameraPose};

/// Use a long lens for gentle perspective. Only yaw is player-controlled.
pub(super) fn walking_pose(yaw: f32, viewport: Vec2) -> VoxelCameraPose {
    const DISTANCE: f32 = 3.;
    const SPAN: f32 = 1.38;
    let mut pose = VoxelCameraControls::with_pose(1., yaw, 55.).pose(viewport);
    let offset = pose.eye - pose.target;
    pose.eye = pose.target + offset * DISTANCE;
    pose.vertical_fov_radians =
        2. * ((0.5 * pose.vertical_fov_radians).tan() * SPAN / DISTANCE).atan();
    pose.far += offset.length() * (DISTANCE - 1.);
    pose
}

/// Keep the ground footprint inside the published mesh for a complete turn.
/// Use the nearest edge in any direction so yaw alone never changes the lens.
pub(crate) fn fit_orbit(pose: &mut VoxelCameraPose, center: Vec2, half: Vec2, aspect: f32, floor: f32) {
    let pivot = Vec2::new(pose.target.x, pose.target.z);
    let radius = half.min_element();
    let offset = pose.eye - pose.target;
    let distance = offset.length();
    if radius <= 0. || distance <= 0. || aspect <= 0. || !aspect.is_finite() {
        return;
    }
    let down = offset.y / distance;
    let along = offset.x.hypot(offset.z) / distance;
    let height = pose.eye.y - floor;
    // The two upper corners reach furthest. Intersect a corner ray with
    // the lowest ground plane, measuring its radius from the orbit pivot.
    let footprint = |tan: f32| {
        let descent = down - tan * along;
        if descent <= 0. {
            return f32::INFINITY;
        }
        let depth = height / descent;
        let forward = depth * (along + tan * down) - distance * along;
        forward.hypot(depth * tan * aspect)
    };
    let mut high = (0.5 * pose.vertical_fov_radians).tan();
    // Only the size of the window can constrain the lens, never the
    // player's distance from a building or from the last loaded strip.
    if footprint(high) > radius && footprint(0.) < radius {
        let mut low = 0.;
        for _ in 0..14 {
            let mid = (low + high) * 0.5;
            if footprint(mid) <= radius {
                low = mid;
            } else {
                high = mid;
            }
        }
        high = low;
        pose.vertical_fov_radians = 2. * high.atan();
    }

    // Pan only by the actual overhang. Using the full turn radius here
    // would drag the player sideways even when looking away from an edge.
    let forward = -offset / distance;
    let right = forward.cross(pose.up).normalize_or_zero();
    let up = right.cross(forward);
    let mut min = Vec2::ZERO;
    let mut max = Vec2::ZERO;
    for x in [-aspect, aspect] {
        for y in [-1., 1.] {
            let ray = forward + (right * x + up * y) * high;
            let corner = offset + ray * (height / -ray.y);
            let ground = Vec2::new(corner.x, corner.z);
            min = min.min(ground);
            max = max.max(ground);
        }
    }
    let delta = pivot - center;
    let pan = delta.max(-half - min).min(half - max) - delta;
    let shift = Vec3::new(pan.x, 0., pan.y);
    pose.eye += shift;
    pose.target += shift;
}

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// From the north trail, the Glacier Line is taller than the distance to
// the player. Lift the eye before the bridge cuts across the walking line.
// The reverse orbit from town needs the same clearance. Work from the
// interpolated foot, keep the chosen yaw and ease out on either side.
pub(super) fn crossing(
    pose: &mut VoxelCameraPose,
    frame: &VisualWorldFrame,
    foot: Vec2,
) {
    let rail = match frame.map_id.as_ref() {
        "MnR19C00R01" => 12.75,
        "MnDetroitLakes" => 0.75,
        _ => return,
    };
    if frame.tile_size.min_element() <= 0. {
        return;
    }
    let mid = frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5;
    let local = (foot - frame.center) * Vec2::new(1., -1.) / frame.tile_size;
    let player = (mid + local) * 0.5;
    let offset = pose.eye - pose.target;
    let heading = Vec3::new(offset.x, 0., offset.z).normalize_or_zero();
    let gap = rail - player.y;
    let facing = smooth((heading.z * gap.signum() - 0.12) / 0.68);
    let approach = smooth((9.5 - gap.abs()) / 5.0);
    let width = smooth((10.0 - (player.x - 26.).abs()) / 5.);
    let lift = facing * approach * width * smooth(gap.abs() / 1.5);
    if lift <= 0. {
        return;
    }
    let pitch = offset.y.atan2(offset.x.hypot(offset.z));
    // The overhead girder stands several walking squares above the path.
    // On the last two squares the top rail must project onto the viaduct,
    // leaving both the stair nosings and the landing visible from above.
    let clearance = 83.0_f32.to_radians();
    let angle = pitch + (clearance - pitch).max(0.) * lift;
    pose.target.z += gap.signum() * frame.tile_size.y * lift;
    pose.eye = pose.target + (heading * angle.cos() + Vec3::Y * angle.sin()) * offset.length();
}

#[cfg(test)]
mod tests {
    use bevy::math::{UVec2, Vec2};
    use crystal_render_api::VisualWorldFrame;

    use super::VoxelCameraControls;

    #[test]
    fn full_turn_keeps_ground_corners_inside_the_retained_window() {
        let center = Vec2::new(12., -4.);
        let half = Vec2::splat(39.);
        for aspect in [1.6, 2.4] {
            let mut initial = None;
            for step in 0..32 {
                let mut pose = super::walking_pose(step as f32 / 4., Vec2::new(20., 18.));
                super::fit_orbit(&mut pose, center, half, aspect, -0.25);
                let fov = *initial.get_or_insert(pose.vertical_fov_radians);
                assert!((pose.vertical_fov_radians - fov).abs() < 0.0001);
                let forward = (pose.target - pose.eye).normalize();
                let right = forward.cross(pose.up).normalize();
                let up = right.cross(forward);
                for x in [-aspect, aspect] {
                    for y in [-1., 1.] {
                        let ray = forward + (x * right + y * up) * (0.5 * fov).tan();
                        let point = pose.eye + ray * ((-0.25 - pose.eye.y) / ray.y);
                        assert!((Vec2::new(point.x, point.z) - center).abs().cmple(half).all());
                    }
                }
            }
        }
    }

    fn scene(map: &str) -> VisualWorldFrame {
        VisualWorldFrame {
            map_id: map.into(),
            tile_size: Vec2::splat(8.),
            grid_size: UVec2::new(62, 118),
            viewport_size: Vec2::new(160., 144.),
            ..Default::default()
        }
    }

    #[test]
    fn wide_orbit_keeps_navigation_space_across_towns_and_connections() {
        for map in [
            "MnWinona",
            "MnRochester",
            "MnInternationalFalls",
            "MnStPaul",
            "MnGrandMarais",
            "MnR01C00R00",
        ] {
            let frame = scene(map);
            for yaw in [0., 1.4, 4., 7.5] {
                for zoom in [0., 0.75, 0.99] {
                    let controls = VoxelCameraControls::with_pose(zoom, yaw, 35.);
                    let pose = controls.world_pose(&frame, &[]);
                    let forward = (pose.target - pose.eye).normalize();
                    let up = forward.cross(pose.up).normalize().cross(forward);
                    let feet = 0.5 - up.dot(-pose.eye) / forward.dot(-pose.eye);
                    assert!((0.5..0.78).contains(&feet), "{map}, {yaw}, {zoom}: {feet}");
                    assert!(pose.eye.y > 0. && forward.y < 0.);
                }
            }
        }
    }

    #[test]
    fn outdoor_scale_survives_old_settings_and_stream_handoffs() {
        for map in ["MnRochester", "MnGrandMarais", "MnR01C00R00"] {
            let frame = scene(map);
            for yaw in [0., 1.25, 4., 7.75] {
                let baseline = super::walking_pose(yaw, frame.viewport_size);
                for (zoom, pitch) in [(0., 5.), (1., 49.), (3., 85.)] {
                    let controls = VoxelCameraControls::with_pose(zoom, yaw, pitch);
                    let pose = controls.world_pose(&frame, &[]);
                    assert_eq!(pose, baseline);
                    for offset in [-120., 0., 120.] {
                        let mut fitted = pose;
                        let center = Vec2::new(offset, 0.);
                        super::fit_orbit(&mut fitted, center, Vec2::splat(312.), 1.6, -2.);
                        assert_eq!(fitted.vertical_fov_radians, baseline.vertical_fov_radians);
                        assert!(((fitted.eye - fitted.target) - (pose.eye - pose.target)).length() < 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn other_regions_and_interiors_keep_manual_controls() {
        let mut scene = scene("MnGrandMarais");
        for (map, zoom) in [
            ("MnWinonaHome2F", 0.75),
            ("GoldenrodCity", 0.),
        ] {
            scene.map_id = map.into();
            let camera = VoxelCameraControls::with_pose(zoom, 0.3, 35.);
            assert_eq!(
                camera.world_pose(&scene, &[]),
                camera.pose(scene.viewport_size)
            );
        }
    }
}
