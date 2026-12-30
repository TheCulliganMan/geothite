//! Secondary motion on fitted field outfits. The straps stay on the coat and
//! hair ties stay on the skull. Only explicitly marked pieces move.

use bevy::math::{Mat4, Quat, Vec2, Vec3};
use bevy::prelude::{Commands, Entity, Mesh, Transform, Visibility};
use bevy::render::mesh::VertexAttributeValues;

use super::{ModeledActor, PersonRig, TrainerPose};
use crate::northstar_people::detail::Layer;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Pack,
    Hair,
}

#[derive(Clone, Copy)]
pub(super) struct Anchor {
    part: Part,
    pub(super) parent: usize,
    pivot: Vec3,
    pitch: Vec3,
    roll: Vec3,
}

impl Anchor {
    pub(super) fn bind(
        mesh: &mut Mesh,
        rig: &PersonRig,
        palette: &mut Option<Vec<Mat4>>,
    ) -> [Option<Self>; 2] {
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
            return [None; 2];
        };
        let mut pack = Vec::new();
        let mut hair = Vec::new();
        for (i, &uv) in uvs.iter().enumerate() {
            match Layer::at(uv) {
                Some(Layer::Pack) => pack.push(i),
                Some(Layer::TiedHair) => hair.push(i),
                _ => {}
            }
        }
        [(Part::Pack, pack), (Part::Hair, hair)].map(|(part, vertices)| {
            let joint = palette.as_ref().map_or(rig.skin_nodes.len(), Vec::len);
            let anchor = Self::attach(mesh, rig, u16::try_from(joint).ok()?, part, vertices)?;
            palette.get_or_insert_with(|| rig.inverse_binds.clone())
                .push(rig.inverse_binds[anchor.parent]);
            Some(anchor)
        })
    }

    /// Check the entire piece before moving any vertices onto its own joint.
    fn attach(
        mesh: &mut Mesh,
        rig: &PersonRig,
        joint: u16,
        part: Part,
        vertices: Vec<usize>,
    ) -> Option<Self> {
        if vertices.is_empty() {
            return None;
        }
        let parent = match part {
            Part::Pack => rig.chest_joint,
            Part::Hair => rig.head_joint,
        };
        let VertexAttributeValues::Float32x3(points) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
            return None;
        };
        let VertexAttributeValues::Uint16x4(ids) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)? else {
            return None;
        };
        let VertexAttributeValues::Float32x4(weights) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)? else {
            return None;
        };
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for &i in &vertices {
            if ids[i][0] as usize != parent || weights[i][0] != 1. {
                return None;
            }
            let p = Vec3::from_array(points[i]);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        // Locate the yoke or knot in fitted +Z forward space, then convert
        // it and the swing axes through the imported parent's inverse bind.
        let bind = rig.inverse_binds[parent];
        let pivot = match part {
            Part::Pack => Vec3::new(0.5, 0.86, 0.82),
            Part::Hair => Vec3::new(0.5, 0.82, 0.65),
        };
        let anchor = Self {
            part,
            parent,
            pivot: bind.transform_point3(lo + (hi - lo) * pivot),
            pitch: bind.transform_vector3(Vec3::X).try_normalize()?,
            roll: bind.transform_vector3(Vec3::Z).try_normalize()?,
        };
        let influence = |i: &usize| {
            // A continuous falloff keeps the knot fixed, and keeps all
            // overlapping strands of a braid together through a turn.
            let drop = (hi.y - points[*i][1]) / (hi.y - lo.y).max(0.001);
            let t = ((drop - 0.21) / 0.71).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let bends = (part == Part::Hair).then(|| vertices.iter().map(influence).collect::<Vec<_>>());
        let VertexAttributeValues::Uint16x4(ids) = mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_INDEX)? else {
            return None;
        };
        if let Some(bends) = bends {
            for &i in &vertices {
                ids[i][1] = joint;
            }
            let VertexAttributeValues::Float32x4(weights) = mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_WEIGHT)? else {
                return None;
            };
            for (i, t) in vertices.into_iter().zip(bends) {
                weights[i] = [1. - t, t, 0., 0.];
            }
        } else {
            for i in vertices {
                ids[i][0] = joint;
            }
        }
        Some(anchor)
    }

    pub(super) fn spawn(self, commands: &mut Commands, parent: Entity) -> Attachment {
        let joint = commands
            .spawn((Transform::IDENTITY, Visibility::default(), ModeledActor))
            .id();
        commands.entity(parent).add_child(joint);
        Attachment { anchor: self, joint }
    }

    fn deflect(self, pitch: f32, roll: f32) -> Transform {
        let rotation = Quat::from_axis_angle(self.roll, roll) * Quat::from_axis_angle(self.pitch, pitch);
        Transform::from_translation(self.pivot - rotation * self.pivot).with_rotation(rotation)
    }
}

pub(super) struct Attachment {
    pub(super) anchor: Anchor,
    pub(super) joint: Entity,
}

impl Attachment {
    pub(super) fn deflect(&self, (pack, hair): (Vec2, Vec2)) -> Transform {
        let swing = match self.anchor.part {
            Part::Pack => pack,
            Part::Hair => hair,
        };
        self.anchor.deflect(swing.x, swing.y)
    }

    /// One lateral swing per stride and a short rearward lift after each
    /// footfall. The existing gait envelope also settles the load at rest.
    pub(super) fn pose(
        &self,
        trainer: Option<TrainerPose>,
        phase: f32,
        run: f32,
        weight: f32,
    ) -> Transform {
        let Some(trainer) = trainer else {
            return Transform::IDENTITY;
        };
        if trainer.is_battle() {
            return self.deflect(trainer.follow_through());
        }
        let (pack, hair) = trainer.follow_through();
        let swing = match self.anchor.part {
            Part::Pack => pack,
            Part::Hair => hair,
        };
        if weight <= 0. && swing == Vec2::ZERO {
            return Transform::IDENTITY;
        }
        let lag = phase - match self.anchor.part {
            Part::Pack => 0.48,
            Part::Hair => 0.72 + 0.57 * run,
        };
        let spring = 0.5 - 0.5 * (2. * lag).cos();
        // A positive yaw moves the back of the head toward -X. Loose ends
        // trail toward +X about the tie, then settle around the stride arc.
        let (pitch, roll) = match self.anchor.part {
            Part::Pack => (
                weight * (0.017 + 0.040 * run) * spring,
                -weight * (0.025 + 0.026 * run) * lag.sin(),
            ),
            Part::Hair => (
                weight * (0.012 + 0.051 * run + (0.091 + 0.126 * run) * spring),
                -weight * (0.071 + 0.082 * run) * lag.sin(),
            ),
        };
        self.anchor.deflect(pitch + swing.x, roll + swing.y)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::f32::consts::TAU;

    use bevy::prelude::{Entity, Mesh, Transform};
    use bevy::render::mesh::VertexAttributeValues;

    use super::Attachment;
    use crate::new_bark_actors::trainer_motion::TrainerPose;
    use crate::northstar_people::{Model, detail::Layer};
    use crate::open_people_skin::SkinDetails;

    #[test]
    fn starter_preserves_both_attachments_after_face_binding() {
        let rig = crate::open_people::get("human-female").expect("supplied female rig");
        let model = Model::find("mn_player_f").expect("authored trainer");
        let (mut mesh, _) = model.mesh(rig);
        let (details, palette) = SkinDetails::bind(&mut mesh, rig);
        let palette = palette.expect("articulated trainer");
        let [Some(pack), Some(hair)] = details.anchors else {
            panic!("starter carries a pack and wears a ponytail");
        };
        let first = details.face.expect("articulated face").palette(rig).len();
        assert!(details.straps.iter().all(Option::is_some));
        let bends = details.bends.as_ref().expect("articulated limbs");
        assert_eq!(bends.helper_count(), 6);
        assert_eq!(palette.len(), first + 2 + bends.helper_count());
        assert!(palette[first + 2..].iter().all(|&bind| bind == bevy::math::Mat4::IDENTITY));
        assert_eq!(palette[first], rig.inverse_binds[rig.chest_joint]);
        assert_eq!(palette[first + 1], rig.inverse_binds[rig.head_joint]);
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
            panic!("trainer finish chart");
        };
        let Some(VertexAttributeValues::Uint16x4(ids)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX) else {
            panic!("trainer joints");
        };
        let Some(VertexAttributeValues::Float32x4(weights)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT) else {
            panic!("trainer weights");
        };
        let mut fixed = false;
        let mut free = false;
        for (i, &uv) in uv.iter().enumerate() {
            match Layer::at(uv) {
                Some(Layer::Pack) => assert_eq!(ids[i][0] as usize, first),
                Some(Layer::TiedHair) => {
                    assert_eq!(ids[i][0] as usize, rig.head_joint);
                    assert_eq!(ids[i][1] as usize, first + 1);
                    assert!((weights[i][0] + weights[i][1] - 1.).abs() < 1e-6);
                    fixed |= weights[i][1] == 0.;
                    free |= weights[i][1] == 1.;
                }
                _ => {}
            }
        }
        assert!(fixed && free);
        for anchor in [pack, hair] {
            let piece = Attachment { anchor, joint: Entity::PLACEHOLDER };
            let trainer = Some(TrainerPose::default());
            assert_eq!(piece.pose(trainer, 1., 0., 0.), Transform::IDENTITY);
            assert_eq!(piece.pose(None, 1., 1., 1.), Transform::IDENTITY);
            let start = piece.pose(trainer, 0., 1., 1.);
            let end = piece.pose(trainer, TAU, 1., 1.);
            assert!(start.translation.abs_diff_eq(end.translation, 1e-5));
            assert!(start.rotation.abs_diff_eq(end.rotation, 1e-5));
            assert!(start.transform_point(anchor.pivot).abs_diff_eq(anchor.pivot, 1e-5));
        }
    }
}
