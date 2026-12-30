//! Field contact follows the articulated supports. Split the limited
//! terrain slots between actors without a new mesh or material per foot.

use bevy::prelude::{Quat, Query, Transform, Vec3, With};
use crystal_render_api::VisualActorId;

use super::turn_steps::ease;
use super::{ModeledActor, ModeledActors, RegionalTravel, WorldPokemonSkin};
use crate::bicycle::Ride;
use crate::mesh::ridge_steps::Grade;
use crate::north_light::Footprint;
use crate::regional_species::{Gait, LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
use crate::species_rig::SpeciesRig;

/// A child of a banked, pitched bicycle must project straight down.
/// Positions use the inverse scale and normals use its transpose.
pub(super) fn shadow(ride: Option<Ride>, width: f32, offset: f32, size: f32) -> Transform {
    let mut pose = Transform::from_xyz(0., offset, 0.).with_scale(Vec3::splat(size));
    if let Some(ride) = ride {
        let up = ride.up();
        let stretch = Vec3::new(width, 1., 1.);
        pose.translation = up * offset / stretch;
        pose.rotation = Quat::from_rotation_arc(Vec3::Y, (up * stretch).normalize());
    }
    pose
}

/// Compact skins have a flat joint palette under the root. Carry the
/// rest point directly below each ankle through that same transform.
pub(super) fn compact(
    rig: &SpeciesRig,
    pose: &[Transform],
    gait: Gait,
) -> [Option<Vec3>; 4] {
    if !matches!(gait, Gait::Step | Gait::Hop | Gait::Bound) {
        return [None; 4];
    }
    [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND].map(|joint| {
        if joint >= LEFT_HIND && gait != Gait::Bound {
            return None;
        }
        let sole = Vec3::NEG_Y * rig.joints.get(joint)?.bind.translation.y;
        Some(pose[0].transform_point(pose.get(joint)?.transform_point(sole)))
    })
}

/// Keep contact on the loaded side. Equal heights share the pressure,
/// including the instant the second foot takes weight. In flight the
/// lower pad still rises, so the terrain light can soften the shadow.
fn pressure(a: Option<Vec3>, b: Option<Vec3>) -> Option<Vec3> {
    let (Some(a), Some(b)) = (a, b) else {
        return a.or(b);
    };
    let t = (0.5 + (a.y - b.y) / 0.13).clamp(0., 1.);
    Some(a.lerp(b, t * t * (3. - 2. * t)).with_y(a.y.min(b.y)))
}

pub(super) fn supports(gait: Gait, pads: [Option<Vec3>; 4]) -> Option<[Vec3; 2]> {
    let [left, right, hind_left, hind_right] = pads;
    match gait {
        // A trot transfers load between diagonals. Keep one patch at
        // the shoulders and one at the hips, each under its own paw.
        Gait::Bound => Some([pressure(left, right)?, pressure(hind_left, hind_right)?]),
        Gait::Step | Gait::Hop => Some([pressure(left, hind_left)?, pressure(right, hind_right)?]),
        Gait::Wing | Gait::Hover | Gait::Swim | Gait::Slide => None,
    }
}

/// Let the forelegs lead on a drop. Gather over the lip before pitching
/// forward and recover a flat stance before taking the landing load.
pub(super) fn descent(drop: f32, span: f32, phase: f32) -> f32 {
    let slope = drop.max(0.).atan2(span);
    let reach = ease((phase - 0.26) / 0.43) * ease((1. - phase) / 0.23);
    (0.38 * slope).min(0.32) * reach
}

impl WorldPokemonSkin {
    pub(super) fn align(
        &self,
        grade: Option<Grade>,
        descent: f32,
        root: &mut Transform,
    ) {
        let Some(travel) = &self.regional else { return };
        if let Some(grade) = grade {
            travel.climb(grade, root);
        } else if descent > 0. && travel.gait == Gait::Bound {
            // Rotate the whole silhouette around the trunk. During a
            // leap the paws can move with it, unlike a turn on the spot.
            let pivot = Vec3::Y * (0.43 * self.rig.neutral_bounds.1.y * root.scale.y);
            let tilt = Quat::from_rotation_x(descent);
            root.translation += root.rotation * (pivot - tilt * pivot);
            root.rotation *= tilt;
        }
    }
}

impl RegionalTravel {
    /// Keep the line through the loaded pads on the stair flight. Measure
    /// pitch over a body span so a passing claw cannot tip the entire rig.
    /// An upright walker takes less pitch than a four-legged partner.
    fn climb(&self, grade: Grade, root: &mut Transform) {
        let Some(pads) = self.feet else { return };
        let (reach, limit) = match self.gait {
            Gait::Bound => (0.26, 0.46),
            Gait::Step | Gait::Hop => (0.13, 0.16),
            _ => return,
        };
        let size = root.scale.y;
        let span = reach * size;
        let rise = grade.rise(-span) - grade.rise(span);
        let angle = rise.atan2(2. * span).clamp(-limit, limit);
        let tilt = Quat::from_rotation_x(angle);
        // Remove only the new error introduced by the slope. Preserve
        // each paw's height in its own trot, leap or in-place turn.
        let [a, b] = pads.map(|pad| {
            let original = root.rotation * (pad * size);
            let tilted = tilt * original;
            grade.rise(tilted.z) - (tilted.y - original.y)
        });
        root.rotation = tilt * root.rotation;
        root.translation.y += a.max(b).clamp(-0.09 * size, 0.14 * size);
    }
}

impl ModeledActors {
    /// A flying partner casts a directional shadow. Its trail marker
    /// has no contact with the ground beneath the wings.
    pub(crate) fn flying_partner(&self) -> Option<VisualActorId> {
        self.flight.airborne
    }

    /// Project the supports from the same pose as the rendered actor.
    pub(crate) fn footprint(
        &self,
        id: VisualActorId,
        roots: &Query<&Transform, With<ModeledActor>>,
    ) -> Option<Footprint> {
        let Some(actor) = self.instances.get(&id) else {
            let prop = self.props.get(&id)?;
            let travel = prop.skin.as_ref()?.regional.as_ref()?;
            let pair = travel.feet?;
            let root = roots.get(prop.entity).ok()?;
            let radius = if travel.gait == Gait::Bound { 0.245 } else { 0.174 };
            return Some(Footprint::Points {
                centers: pair.map(|point| root.transform_point(point)),
                radius: radius * root.scale.x,
                brace: None,
            });
        };
        let person = &actor.person;
        if actor.figure_light != Some(crate::SurfaceLight::FieldFigure)
            || person.surfing
            || person.canoe.is_some()
            || person.sitting.weight > 0.
        {
            return None;
        }
        let root = roots.get(actor.entity).ok()?;
        let shoe = |side| person.shoe(side).map(|point| root.transform_point(point));
        if let Some(ride) = person.bicycle {
            let frame = roots.get(self.props.get(&id)?.entity).ok()?;
            return Some(Footprint::Points {
                centers: ride.tires(frame),
                radius: 0.102 * frame.scale.x,
                brace: (0..2).find(|&side| ride.brace(side) > 0.).map(shoe),
            });
        }
        Some(Footprint::Shoes(std::array::from_fn(shoe)))
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::supports;
    use crate::regional_species::Gait;

    #[test]
    fn diagonal_pairs_share_pressure_and_both_rise_in_flight() {
        let stance = |lift: [f32; 4]| {
            let pads = std::array::from_fn(|i| {
                let x = if i % 2 == 0 { -0.1 } else { 0.1 };
                let z = if i < 2 { 0.2 } else { -0.2 };
                Some(Vec3::new(x, lift[i], z))
            });
            supports(Gait::Bound, pads).expect("fore and hind pair")
        };
        let [front, rear] = stance([0., 0.09, 0.09, 0.]);
        assert!(front.x < 0. && rear.x > 0.);
        assert_eq!([front.y, rear.y], [0.; 2]);
        let [front, rear] = stance([0.07; 4]);
        assert!(front.x.abs() < 1e-6 && rear.x.abs() < 1e-6);
        assert_eq!([front.y, rear.y], [0.07; 2]);
        assert!(supports(Gait::Swim, [Some(front); 4]).is_none());
    }
}
