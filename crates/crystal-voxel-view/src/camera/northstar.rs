//! Minnesota's wide orbit keeps the walking line and actual landmarks in
//! the same composition. Share its baseline across connected routes.

use bevy::math::{Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::{VoxelCameraControls, VoxelCameraPose};

/// A longer lens keeps foreground roofs from looming into the walking line.
/// Leave room for a streaming handoff without changing scale on every step.
pub(super) fn walking_lens(pose: &mut VoxelCameraPose) {
    let offset = pose.eye - pose.target;
    let distance = offset.length();
    let heading = Vec3::new(offset.x, 0., offset.z).normalize_or_zero();
    let pitch = 52_f32.to_radians();
    let scale = 2.15;
    let span = 1.16;
    pose.eye = pose.target + (heading * pitch.cos() + Vec3::Y * pitch.sin()) * distance * scale;
    pose.vertical_fov_radians = 2. * ((0.5 * pose.vertical_fov_radians).tan() * span / scale).atan();
    pose.far += distance * (scale - 1.);
}

/// Keep the ground footprint inside the published mesh for a complete turn.
/// Use the nearest edge in any direction so yaw alone never changes the lens.
pub(crate) fn fit_orbit(pose: &mut VoxelCameraPose, center: Vec2, half: Vec2, aspect: f32, floor: f32) {
    let pivot = Vec2::new(pose.target.x, pose.target.z);
    let available = (half - (pivot - center).abs()).min_element();
    let mut radius = available;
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
    // At the trailing edge of a late handoff, spend a few cells of framing
    // slack before narrowing the lens. Shift eye and target together in world
    // space so rotating in place cannot pump the zoom.
    let reach = footprint(high);
    if reach > available && reach.is_finite() {
        let limit = (half - Vec2::splat(reach)).max(Vec2::ZERO);
        let delta = pivot - center;
        let pan = (delta.clamp(-limit, limit) - delta).clamp_length_max(distance * high * 0.38);
        let shift = Vec3::new(pan.x, 0., pan.y);
        pose.eye += shift;
        pose.target += shift;
        radius = (half - (delta + pan).abs()).min_element();
    }
    if reach <= radius || footprint(0.) > radius {
        return;
    }
    let mut low = 0.;
    for _ in 0..14 {
        let mid = (low + high) * 0.5;
        if footprint(mid) <= radius {
            low = mid;
        } else {
            high = mid;
        }
    }
    pose.vertical_fov_radians = 2. * low.max(0.01).atan();
}

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Distance from the waterfront in walking squares. Use the interpolated
// foot so turning, rebuilding the grid and crossing tiles cannot snap focus.
fn waterfront(frame: &VisualWorldFrame, foot: Vec2) -> f32 {
    let center = match frame.map_id.as_ref() {
        "MnGrandMarais" => Vec2::new(15.5, 29.5),
        "MnDuluth" => Vec2::new(119.5, 87.5),
        _ => return 0.,
    };
    let mid = frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5;
    let local = (foot - frame.center) * Vec2::new(1., -1.) / frame.tile_size;
    let distance = center.distance((mid + local) * 0.5);
    smooth((12. - distance) / 9.)
}

// From the north trail, the Glacier Line is taller than the distance to
// the player. Lift the eye before the bridge cuts across the walking line.
// The reverse orbit from town needs the same clearance. Work from the
// interpolated foot, keep the chosen yaw and ease out on either side.
pub(super) fn crossing(
    pose: &mut VoxelCameraPose,
    controls: VoxelCameraControls,
    frame: &VisualWorldFrame,
    foot: Vec2,
) -> f32 {
    let rail = match frame.map_id.as_ref() {
        "MnR19C00R01" => 12.75,
        "MnDetroitLakes" => 0.75,
        _ => return 0.,
    };
    if frame.tile_size.min_element() <= 0. {
        return 0.;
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
    let manual = smooth((controls.pitch_degrees - 5.) / 18.);
    let lift = facing * approach * width * manual;
    if lift <= 0. {
        return 0.;
    }
    let pitch = offset.y.atan2(offset.x.hypot(offset.z));
    // The overhead girder stands several walking squares above the path.
    // On the last two squares the top rail must project onto the viaduct,
    // leaving both the stair nosings and the landing visible from above.
    let clearance = 83.0_f32.to_radians();
    let angle = pitch + (clearance - pitch).max(0.) * lift;
    // In exploration view, frame both landings. At the near zooms keep
    // the player centered and lift just enough to clear the truss.
    let wide = smooth((1. - controls.zoom_step) / 0.25);
    let crossing = wide * lift;
    let lead = lift + 6.35 * crossing;
    pose.target.z += gap.signum() * frame.tile_size.y * lead;
    let distance = offset.length() * (1. + 0.33 * crossing);
    pose.eye = pose.target + (heading * angle.cos() + Vec3::Y * angle.sin()) * distance;
    crossing
}

// Return the aim offset as a fraction of the eye-to-pivot distance.
// Keep the walking line in the lower-middle image, not at the bottom of
// a sky-heavy vista. The native zoom remains the actual framing scale.
pub(super) fn orbit(
    pose: &mut VoxelCameraPose,
    controls: VoxelCameraControls,
    frame: &VisualWorldFrame,
    foot: Vec2,
) -> f32 {
    if controls.zoom_step >= 1.
        || !crate::minnesota::outdoors(&frame.map_id)
        || frame.tile_size.min_element() <= 0.
    {
        return 0.;
    }
    let pitch = controls.pitch_degrees;
    let wide = smooth((1. - controls.zoom_step) / 0.40);
    let harbor = waterfront(frame, foot);
    // Explicit level and overhead views remain honest. The previous wide
    // rig stacked a ~10-degree tilt, 53% pullback and 16% upward aim near
    // harbors. This shrank the trainer even at an unchanged zoom setting,
    // leaving a broad empty skyline rather than useful neighboring streets.
    let level = smooth((pitch - 5.) / 30.) * smooth((80. - pitch) / 30.);
    let offset = pose.eye - pose.target;
    let azimuth = Vec3::new(offset.x, 0., offset.z).normalize_or_zero();
    let angle = (pitch - wide * level * (1.5 + 1.8 * harbor)).to_radians();
    // Only an actual harbor site needs modest extra room to show its tall
    // bridge or lighthouse. Ordinary paths honor the requested distance.
    let distance = offset.length() * (1. + wide * level * 0.12 * harbor);
    pose.eye = pose.target + (azimuth * angle.cos() + Vec3::Y * angle.sin()) * distance;
    // Aim just above the character's mid-torso, retaining nearby pavement
    // and foreground obstacles rather than filling the upper frame with sky.
    wide * level * (0.050 + 0.025 * harbor)
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, UVec2, Vec2};
    use crystal_render_api::VisualWorldFrame;

    use super::{VoxelCameraControls, waterfront};

    #[test]
    fn full_turn_keeps_ground_corners_inside_the_retained_window() {
        let center = Vec2::new(12., -4.);
        let half = Vec2::splat(39.);
        for aspect in [1.6, 2.4] {
            let mut initial = None;
            for step in 0..32 {
                let controls = VoxelCameraControls::with_pose(1., step as f32 / 4., 49.);
                let mut pose = controls.pose(Vec2::new(20., 18.));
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
    fn premium_exploration_frames_trainer_and_local_path_without_a_second_zoom() {
        use bevy::math::Vec3;
        let project=|pose:super::VoxelCameraPose, p:Vec3| {
            let forward=(pose.target-pose.eye).normalize();
            let right=forward.cross(pose.up).normalize();
            let up=right.cross(forward);
            let d=p-pose.eye;
            let tangent=(pose.vertical_fov_radians*0.5).tan();
            0.5-up.dot(d)/(2.0*forward.dot(d)*tangent)
        };
        for map in ["MnRochester","MnRainyRiverIcefields","MnStateFairgrounds","MnR01C00R00"] {
            let frame=scene(map);
            for yaw in [0.0,1.25,4.0,7.75] {
                for zoom in [0.0,0.75] {
                    let controls=VoxelCameraControls::with_pose(zoom,yaw,35.0);
                    let plain=controls.pose(frame.viewport_size);
                    let composed=controls.world_pose(&frame,&[]);
                    let expected=(plain.eye-plain.target).length();
                    // The native view scale should not be stretched on an
                    // ordinary road merely because the user moves between maps.
                    assert!(((composed.eye-plain.target).length()-expected).abs()<0.01);
                    let feet=project(composed,Vec3::ZERO);
                    let head=project(composed,Vec3::Y*16.0);
                    assert!((0.52..0.69).contains(&feet),"{map} {zoom}: {feet}");
                    assert!(feet-head>0.055 && head>0.30,"{map} {zoom}: {head}..{feet}");
                    let horizontal=Vec3::new(composed.eye.x,0.0,composed.eye.z).normalize();
                    // Two movement tiles ahead and behind the trainer stay
                    // within the playable frame at each cardinal/diagonal yaw.
                    for p in [horizontal*32.0,-horizontal*32.0] {
                        assert!((0.08..0.93).contains(&project(composed,p)),"{map} {zoom}");
                    }
                    let forward=(composed.target-composed.eye).normalize();
                    assert!(-forward.y>0.44,"look down into the world, not a broad sky band");
                }
            }
        }
    }

    #[test]
    fn inspection_extremes_and_harbor_distance_are_bounded() {
        let frame=scene("MnGrandMarais");
        for pitch in [5.0,80.0,85.0] {
            let controls=VoxelCameraControls::with_pose(0.0,0.0,pitch);
            let raw=controls.pose(frame.viewport_size);
            let actual=controls.world_pose(&frame,&[]);
            assert!((actual.eye-raw.eye).length()<0.001);
            assert!((actual.target-raw.target).length()<0.001);
        }
        let controls=VoxelCameraControls::with_pose(0.0,0.0,35.0);
        let raw=controls.pose(frame.viewport_size);
        let actual=controls.world_pose(&frame,&[]);
        assert!((actual.eye-raw.target).length() <= (raw.eye-raw.target).length()*1.121);
    }

    #[test]
    fn harbor_uses_world_foot_and_only_the_wide_outdoor_orbit() {
        let mut scene = scene("MnGrandMarais");
        assert_eq!(waterfront(&scene, Vec2::ZERO), 1.);
        scene.grid_origin += IVec2::new(18, -26);
        scene.center += Vec2::new(144., 208.);
        assert_eq!(waterfront(&scene, Vec2::ZERO), 1.);
        assert_eq!(waterfront(&scene, Vec2::new(240., 0.)), 0.);
        for (map, zoom) in [
            ("MnGrandMarais", 1.),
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
