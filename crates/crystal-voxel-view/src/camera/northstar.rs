//! Minnesota's wide orbit frames the street above the walking line. Share
//! the baseline across connected routes, with extra room near tall harbors.

use bevy::math::{Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::{VoxelCameraControls, VoxelCameraPose};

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

// Return the aim offset as a fraction of the eye-to-pivot distance. The
// perspective rig has a unit-height gate at that distance. A maximum of
// 0.18 leaves at least a quarter frame below the trainer's feet.
pub(super) fn orbit(
    pose: &mut VoxelCameraPose,
    controls: VoxelCameraControls,
    frame: &VisualWorldFrame,
    foot: Vec2,
) -> f32 {
    if controls.first_person
        || controls.zoom_step >= 1.
        || !crate::minnesota::outdoors(&frame.map_id)
        || frame.tile_size.min_element() <= 0.
    {
        return 0.;
    }
    let pitch = controls.pitch_degrees;
    let wide = smooth((1. - controls.zoom_step) / 0.40);
    let harbor = waterfront(frame, foot);
    // Preserve level and overhead inspection. A lower orbit reveals
    // window awnings, roof pitch and the far shore over the trainer.
    let level = smooth((pitch - 5.) / 30.) * smooth((80. - pitch) / 30.);
    let offset = pose.eye - pose.target;
    let azimuth = Vec3::new(offset.x, 0., offset.z).normalize_or_zero();
    let angle = (pitch - wide * level * (5.5 + 5. * harbor)).to_radians();
    let distance = offset.length() * (1. + wide * (0.055 + 0.48 * harbor));
    pose.eye = pose.target + (azimuth * angle.cos() + Vec3::Y * angle.sin()) * distance;
    let lift = (wide * (0.11 + 0.10 * harbor)).min(0.16);
    lift * smooth((80. - pitch) / 30.) * smooth((pitch - 4.) / 17.)
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, UVec2, Vec2};
    use crystal_render_api::VisualWorldFrame;

    use super::{VoxelCameraControls, waterfront};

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
                    let controls = VoxelCameraControls::with_pose(zoom, yaw, 35., false);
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
    fn harbor_uses_world_foot_and_only_the_wide_outdoor_orbit() {
        let mut scene = scene("MnGrandMarais");
        assert_eq!(waterfront(&scene, Vec2::ZERO), 1.);
        scene.grid_origin += IVec2::new(18, -26);
        scene.center += Vec2::new(144., 208.);
        assert_eq!(waterfront(&scene, Vec2::ZERO), 1.);
        assert_eq!(waterfront(&scene, Vec2::new(240., 0.)), 0.);
        for (map, zoom, first) in [
            ("MnGrandMarais", 1., false),
            ("MnWinona", 0.75, true),
            ("MnWinonaHome2F", 0.75, false),
            ("GoldenrodCity", 0., false),
        ] {
            scene.map_id = map.into();
            let camera = VoxelCameraControls::with_pose(zoom, 0.3, 35., first);
            assert_eq!(
                camera.world_pose(&scene, &[]),
                camera.pose(scene.viewport_size)
            );
        }
    }
}
