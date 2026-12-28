//! Guide captures use a north-up, pixel-registerable orthographic map survey.
//! This resource exists only in explicit native location capture sessions.
use crate::VoxelCameraPose;
use bevy::prelude::*;
use crystal_render_api::VisualWorldFrame;

#[derive(Resource, Debug, Clone, Copy)]
pub struct GuideOverviewCapture {
    pub pixels: UVec2,
}

impl GuideOverviewCapture {
    /// Survey noon retains a little regional temperature, but reads the
    /// actual pigments from overhead rather than the cinematic grazing key.
    /// Dawn, twilight and night retain their authoritative clock.
    pub(crate) fn daylight_weight(direct_gain: f32) -> f32 {
        let t = ((direct_gain - 0.60) / 0.40).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    pub(crate) fn survey_sun(direction: Vec3, day: f32) -> Vec3 {
        // Preserve the true solar azimuth; reduce the exaggerated long
        // silhouette to a legible 65-degree survey key at full daylight.
        // Relative directions never change at dawn or under the moon.
        Vec3::new(
            direction.x * (1. - 0.42 * day),
            direction.y,
            direction.z * (1. - 0.42 * day),
        )
    }

    /// Fit the single sun cascade to the real map's vertical relief, not
    /// the empty distance from the survey camera. Projection stays intact:
    /// even unusually tall geometry outside this budget remains visible.
    pub(crate) fn shadow_depth(pose: VoxelCameraPose, tile_size: Vec2) -> (f32, f32) {
        // A generous 64 native cells above and below ground covers ordinary
        // landmarks, tree crowns, bridge supports and subterranean relief.
        let relief = (tile_size.max_element() * 64.).max(512.);
        (
            (pose.eye.y - relief).max(pose.near),
            (pose.eye.y + relief).min(pose.far),
        )
    }

    pub fn fit(self, frame: &VisualWorldFrame) -> Option<(VoxelCameraPose, Vec2)> {
        let core = frame.source_map_size_core_tiles?;
        if core.max_element() > u16::MAX as u32 {
            return None;
        }
        let source = core * 2;
        // Exactly all native source cells. Never accept a viewport or donor halo.
        if frame.grid_origin != IVec2::ZERO
            || frame.grid_size != source
            || core.min_element() == 0
            || self.pixels != core * 16
            || !frame.tile_size.is_finite()
            || frame.tile_size.min_element() <= 0.
            || !frame.center.is_finite()
        {
            return None;
        }
        let extent = source.as_vec2() * frame.tile_size;
        let target = Vec3::new(frame.center.x, 0., -frame.center.y);
        let height = extent.max_element().max(256.) + 1024.;
        Some((
            VoxelCameraPose {
                eye: target + Vec3::Y * height,
                target,
                up: Vec3::NEG_Z,
                vertical_fov_radians: 1.,
                near: 0.1,
                far: height + 4096.,
            },
            extent,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daylight_survey_preserves_azimuth_and_reduces_only_daytime_shadow_length() {
        let d = Vec3::new(-70., 289., 166.);
        assert_eq!(GuideOverviewCapture::daylight_weight(0.42), 0.);
        assert_eq!(GuideOverviewCapture::daylight_weight(1.), 1.);
        assert_eq!(GuideOverviewCapture::survey_sun(d, 0.), d);
        let n = GuideOverviewCapture::survey_sun(d, 1.);
        assert_eq!(n.y, d.y);
        assert!((n.x / n.z - d.x / d.z).abs() < 1e-5);
        assert!((n.x.hypot(n.z) / d.x.hypot(d.z) - 0.58).abs() < 1e-5);
        for i in 0..100 {
            assert!(
                GuideOverviewCapture::daylight_weight(i as f32 / 100.)
                    <= GuideOverviewCapture::daylight_weight((i + 1) as f32 / 100.)
            );
        }
    }
    #[test]
    fn complete_map_camera_preserves_extent_and_north_up() {
        for core in [UVec2::new(18, 8), UVec2::new(92, 72), UVec2::new(8, 36)] {
            let mut frame = VisualWorldFrame {
                source_map_size_core_tiles: Some(core),
                grid_size: core * 2,
                tile_size: Vec2::splat(8.),
                center: Vec2::new(14., -9.),
                ..default()
            };
            let capture = GuideOverviewCapture { pixels: core * 16 };
            let (pose, extent) = capture.fit(&frame).unwrap();
            assert_eq!(extent, core.as_vec2() * 16.);
            let (shadow_near, shadow_far) =
                GuideOverviewCapture::shadow_depth(pose, frame.tile_size);
            assert!(shadow_near > pose.near && shadow_far < pose.far);
            assert!(shadow_near <= pose.eye.y - 512. && shadow_far >= pose.eye.y + 512.);
            assert_eq!(shadow_far - shadow_near, 1024.);
            let view = pose.transform();
            let right = view.rotation * Vec3::X;
            let up = view.rotation * Vec3::Y;
            assert!(right.distance(Vec3::X) < 0.0001 && up.distance(Vec3::NEG_Z) < 0.0001);
            frame.grid_origin = IVec2::new(-4, 0);
            assert!(capture.fit(&frame).is_none());
            frame.grid_origin = IVec2::ZERO;
            frame.grid_size.x -= 1;
            assert!(capture.fit(&frame).is_none());
        }
    }
}
