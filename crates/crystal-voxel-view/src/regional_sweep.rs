//! Conservative camera bounds for a joint over all three regional clips.
//! Each axis gets its own limit. A horizontal tail sweep cannot add height.

use bevy::prelude::Vec3;

use crate::species_rig::SpeciesClip;

#[derive(Clone, Copy)]
pub(super) struct Sweep {
    cosine: Vec3,
    sine: Vec3,
    low: Vec3,
    high: Vec3,
}

fn transverse_squared(v: Vec3) -> Vec3 {
    let s = v * v;
    Vec3::new(s.y + s.z, s.z + s.x, s.x + s.y)
}

impl Sweep {
    pub(super) fn from_clips(clips: &[SpeciesClip], joint: usize) -> Self {
        let mut low = Vec3::ZERO;
        let mut high = Vec3::ZERO;
        let mut tangent_squared = Vec3::ZERO;
        for clip in clips {
            for &offset in &clip.offsets[joint] {
                low = low.min(offset);
                high = high.max(offset);
            }
            for &q in &clip.rotations[joint] {
                // For axis X the tangent of half its deflection is
                // hypot(y,z)/hypot(w,x), bounded by hypot(y,z)/w.
                // The spline uses nonnegative weights and every w is
                // positive, so this bound survives blending and normalization.
                debug_assert!(q.w > 0.);
                let ratio = transverse_squared(q.xyz()) / (q.w * q.w);
                tangent_squared = tangent_squared.max(ratio);
            }
        }
        let denominator = Vec3::ONE + tangent_squared;
        Self {
            cosine: (Vec3::ONE - tangent_squared) / denominator,
            sine: 2. * tangent_squared.sqrt() / denominator,
            low,
            high,
        }
    }

    /// Componentwise displacement from the bind pose for a pivot-relative point.
    pub(super) fn displacement(self, point: Vec3) -> (Vec3, Vec3) {
        let radius = Vec3::splat(point.length());
        let side = transverse_squared(point).sqrt() * self.sine;
        // Rotate the projection axis towards the point. If it can reach
        // the point's direction the maximum is the full radius. Otherwise
        // the nearest direction lies on the edge of the allowed cone.
        let maximum = |p: Vec3| {
            Vec3::select(
                p.cmpge(radius * self.cosine),
                radius,
                p * self.cosine + side,
            )
        };
        (
            self.low - maximum(-point) - point,
            self.high + maximum(point) - point,
        )
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Quat, Vec3};

    use super::Sweep;
    use crate::regional_species::tests::fixture;
    use crate::species_rig::Clip;

    #[test]
    fn a_horizontal_wag_reserves_no_vertical_camera_space() {
        let mut rig = fixture("pouchid");
        let track = &mut rig.clips[0];
        track.offsets[0].fill(Vec3::ZERO);
        track.rotations[0].fill(Quat::from_rotation_y(0.7));
        let sweep = Sweep::from_clips(std::slice::from_ref(track), 0);
        let (low, high) = sweep.displacement(Vec3::Z);
        assert_eq!((low.y, high.y), (0., 0.));
        assert!(low.x < -0.64 && high.x > 0.64);
        assert!(low.z < -0.23 && high.z.abs() < 1e-5);
    }

    #[test]
    fn normalized_spline_stays_in_the_projected_bounds_between_keys() {
        for name in ["kettlurk", "pouchid", "hushbat", "reverloon", "barbelisk"] {
            let rig = fixture(name);
            for cue in Clip::ALL {
                let clip = rig.clip(cue);
                for (index, keys) in clip.rotations.iter().enumerate() {
                    let sweep = Sweep::from_clips(std::slice::from_ref(clip), index);
                    for (q, t) in keys.windows(4).zip(clip.offsets[index].windows(4)) {
                        // Halfway along a uniform cubic span the coefficients
                        // are [1, 23, 23, 1] / 48.
                        let rotation = (q[0] + (q[1] + q[2]) * 23. + q[3]).normalize();
                        let offset = (t[0] + (t[1] + t[2]) * 23. + t[3]) / 48.;
                        for point in [Vec3::X, -Vec3::Y, Vec3::Z, Vec3::new(-0.5, 0.7, 0.2)] {
                            let (low, high) = sweep.displacement(point);
                            let delta = rotation * point - point + offset;
                            let tolerance = Vec3::splat(1e-5);
                            assert!(
                                delta.cmpge(low - tolerance).all()
                                    && delta.cmple(high + tolerance).all(),
                                "{name} {cue:?} joint {index} left its sweep"
                            );
                        }
                    }
                }
            }
        }
    }
}
