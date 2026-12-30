//! Fit an already posed stance to a rendered stair flight. Keep the actor
//! root and the contact phase independent of terrain and camera movement.

use bevy::prelude::{Mat4, Quat, Transform, Vec3};

use super::{HumanLocomotion, REFERENCE_HEIGHT, world};
use crate::mesh::ridge_steps::Grade;
use crate::open_people::PersonRig;

/// Project rig-space positions onto the flight in the current body frame.
/// Lateral stance width can differ from the height scale on an adapted rig.
#[derive(Clone, Copy)]
pub(crate) struct Stairs {
    grade: Grade,
    south: Vec3,
    unit: f32,
}

impl Stairs {
    pub(crate) fn new(grade: Grade, yaw: f32, scale: Vec3) -> Self {
        Self {
            grade,
            south: (Quat::from_rotation_y(-yaw) * Vec3::Z) * scale,
            unit: scale.y,
        }
    }

    fn rise(self, position: Vec3) -> f32 {
        self.grade.rise(position.dot(self.south)) / self.unit
    }
}

impl HumanLocomotion {
    /// Preserve heel roll, toe-out and the airborne arc. Let the knee take
    /// the uphill step, lowering the pelvis only to reach a lower support.
    pub(crate) fn fit_stairs(&self, rig: &PersonRig, pose: &mut [Transform], stairs: Stairs) {
        let units = rig.height / REFERENCE_HEIGHT;
        let mut changed = false;
        let feet = std::array::from_fn(|side| {
            let leg = self.legs[side];
            let sole = &self.support.0[side];
            let (_, rotation, ankle) = world(rig, pose, leg.foot).to_scale_rotation_translation();
            let bearing = rotation * leg.rotation.inverse();
            let [heel, toe] = [sole.heel, sole.toe].map(|p| bearing * p);
            let rear = stairs.rise(ankle + heel);
            let front = stairs.rise(ankle + toe);
            if rear.abs().max(front.abs()) < 0.0001 * units {
                return (ankle, rotation);
            }

            // Blend out the slope through swing. A raised tread may still
            // lift a passing toe, but the downhill foot never dives early.
            let floor = leg.ankle.y + sole.min.y;
            let clearance = (ankle.y + sole.minimum_height(bearing) - floor).max(0.);
            let t = ((clearance / units - 0.01) / 0.115).clamp(0., 1.);
            let loaded = 1. - t * t * (3. - 2. * t);
            let forward = (bearing * Vec3::Z).with_y(0.).normalize_or(Vec3::Z);
            let length = (toe - heel).dot(forward).max(0.06 * units);
            let pitch = (rear - front).atan2(length).clamp(-0.34, 0.34) * loaded;
            let tilt = Quat::from_axis_angle(Vec3::Y.cross(forward), pitch);
            let low = heel.y.min(toe.y);
            let step = (rear + low - (tilt * heel).y).max(front + low - (tilt * toe).y);
            let shift = loaded * step + (1. - loaded) * (step - clearance).max(0.);
            let shift = shift.clamp(-0.17 * units, 0.25 * units);
            changed |= shift.abs() > 0.0001 * units || pitch.abs() > 0.0001;
            (ankle + Vec3::Y * shift, (tilt * rotation).normalize())
        });
        if !changed {
            return;
        }

        let hips = rig.skin_nodes[rig.hips_joint];
        let (_, rotation, origin) = world(rig, pose, hips).to_scale_rotation_translation();
        let bind = world(rig, &rig.nodes, hips).to_scale_rotation_translation().1;
        let fitted = self.fit_hips_to_feet(
            origin,
            rotation * bind.inverse(),
            feet.map(|(ankle, _)| ankle),
            0.999,
            0.002 * units,
        );
        let drop = (origin.y - fitted.y).clamp(0., 0.17 * units);
        let parent = rig.parents[hips].map(|p| world(rig, pose, p)).unwrap_or(Mat4::IDENTITY);
        pose[hips].translation -= parent.inverse().transform_vector3(Vec3::Y * drop);
        self.plant_idle(rig, &feet, pose);
    }
}
