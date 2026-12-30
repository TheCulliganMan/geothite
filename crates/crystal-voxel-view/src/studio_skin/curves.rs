//! Interpolate the studio keys in local space. The travel loop begins at
//! Blender frame 49, which can be quite different from the portrait pose.

use bevy::prelude::{Quat, Transform, Vec3};

use super::footfalls::Footfalls;
use super::{Joint, Take};

#[derive(Clone, Copy)]
pub(super) enum Boundary {
    Loop,
    Rest,
}

#[derive(Clone, Copy)]
struct Span {
    indices: [usize; 4],
    t: f32,
}

impl Span {
    fn new(phase: f32, last: usize, boundary: Boundary) -> Self {
        let frame = phase.clamp(0., 1.) * last as f32;
        let i = (frame as usize).min(last - 1);
        let indices = match boundary {
            // Use the first sample as the closing key. Wrap both neighbours
            // too, so the seam has the same tangent from either direction.
            Boundary::Loop => [(i + last - 1) % last, i, (i + 1) % last, (i + 2) % last],
            Boundary::Rest => [i.saturating_sub(1), i, i + 1, (i + 2).min(last)],
        };
        Self { indices, t: frame - i as f32 }
    }

    fn vector(&self, keys: &[Vec3], rest: Vec3) -> Vec3 {
        if keys.is_empty() {
            return rest;
        }
        let [a, b, c, d] = self.indices.map(|i| keys[i]);
        Vec3::new(
            self.component(a.x, b.x, c.x, d.x),
            self.component(a.y, b.y, c.y, d.y),
            self.component(a.z, b.z, c.z, d.z),
        )
    }

    // Monotone cubic Hermite interpolation. A held foot or a fully shut
    // eyelid needs a zero tangent, even next to a fast lift or a blink.
    fn component(&self, a: f32, b: f32, c: f32, d: f32) -> f32 {
        let tangent = |x: f32, y: f32| {
            if x * y > 0. { 2. * x * y / (x + y) } else { 0. }
        };
        let t = self.t;
        let u = 1. - t;
        let change = c - b;
        let m0 = tangent(b - a, change);
        let m1 = tangent(change, d - c);
        b + change * t * t * (3. - 2. * t) + t * u * (u * m0 - t * m1)
    }

    fn rotation(&self, keys: &[Quat], rest: Quat) -> Quat {
        if keys.is_empty() {
            return rest;
        }
        let [a, b, c, d] = self.indices.map(|i| keys[i]);
        // Align each neighbour with its predecessor. A wheel may rotate
        // a full turn over the loop, ending on the opposite quaternion.
        let near = |q: Quat, pivot: Quat| if q.dot(pivot) < 0. { -q } else { q };
        let a = near(a, b);
        let c = near(c, b);
        let d = near(d, c);
        Quat::from_xyzw(
            self.component(a.x, b.x, c.x, d.x),
            self.component(a.y, b.y, c.y, d.y),
            self.component(a.z, b.z, c.z, d.z),
            self.component(a.w, b.w, c.w, d.w),
        )
        .normalize()
    }
}

impl Take {
    pub(super) fn sample(
        &self,
        phase: f32,
        boundary: Boundary,
        blend: f32,
        joints: &[Joint],
        pose: &mut [Transform],
    ) {
        self.sample_pose(phase, boundary, blend, joints, pose, None);
    }

    /// Retimed legs share the same parent space and idle blend as the
    /// rest of the take. Four spans cover the entire articulated skin.
    pub(super) fn sample_pose(
        &self,
        phase: f32,
        boundary: Boundary,
        blend: f32,
        joints: &[Joint],
        pose: &mut [Transform],
        steps: Option<(&Footfalls, f32)>,
    ) {
        let span = Span::new(phase, self.last, boundary);
        let legs = steps.map(|(feet, speed)| {
            let spans = feet.phases(phase, speed).map(|time| {
                let mut step = Span::new(time, 16, Boundary::Loop);
                step.indices = step.indices.map(|frame| frame + 8);
                step
            });
            (&feet.legs, spans)
        });
        let channels = pose.iter_mut().zip(joints).zip(&self.tracks);
        for (i, ((out, joint), track)) in channels.enumerate() {
            let span = legs
                .as_ref()
                .and_then(|(groups, spans)| groups[i].map(|group| spans[usize::from(group)]))
                .unwrap_or(span);
            let bind = joint.bind;
            let mut local = Transform {
                translation: span.vector(&track.positions, bind.translation),
                rotation: span.rotation(&track.rotations, bind.rotation),
                scale: span.vector(&track.scales, bind.scale),
            };
            if blend < 1. {
                local.translation = out.translation.lerp(local.translation, blend);
                local.rotation = out.rotation.slerp(local.rotation, blend).normalize();
                local.scale = out.scale.lerp(local.scale, blend);
            }
            *out = local;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Boundary, Span};
    use bevy::prelude::{Quat, Vec3};

    #[test]
    fn travel_crosses_its_own_seam_with_a_continuous_tangent() {
        let keys = [Vec3::ZERO, Vec3::X, Vec3::ZERO, Vec3::NEG_X, Vec3::Y];
        let sample = |t| Span::new(t, 4, Boundary::Loop).vector(&keys, Vec3::ZERO);
        assert_eq!(sample(1.), sample(0.));
        let before = sample(0.) - sample(0.999);
        let after = sample(0.001) - sample(0.);
        assert!(before.x > 0. && before.abs_diff_eq(after, 0.00001));
        let end = Span::new(1., 4, Boundary::Rest);
        assert_eq!(end.vector(&keys, Vec3::ZERO), Vec3::Y);
    }

    #[test]
    fn a_closed_lid_holds_and_opposite_quaternion_signs_take_the_short_arc() {
        let span = Span::new(0.5, 3, Boundary::Rest);
        let scales = [Vec3::ONE, Vec3::X, Vec3::X, Vec3::ONE];
        assert_eq!(span.vector(&scales, Vec3::ONE), Vec3::X);
        let turn = Quat::from_rotation_y(0.4);
        let rotation = span.rotation(&[Quat::IDENTITY, turn, -turn, Quat::IDENTITY], turn);
        assert!(rotation.abs_diff_eq(turn, 0.00001));
    }
}
