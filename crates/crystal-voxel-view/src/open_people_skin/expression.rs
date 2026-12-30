//! Facial controls for a prepared Northstar skin. Reuse the body's existing
//! skinning pass. Each control is a translation relative to the real skull,
//! so neutral, seated, mounted and turning heads all use the same contours.

use bevy::math::{Mat4, Vec3};
use bevy::prelude::{Commands, Entity, Mesh, Query, Transform, Visibility, With};
use bevy::render::mesh::VertexAttributeValues;

use super::{FieldPresentation, ModeledActor, PersonRig, TrainerPose};
use crate::northstar_people::detail::Layer;

const RAISE: usize = 0;
const LOWER: usize = 1;
const RECESS: usize = 2;
const UPPER_LIP: usize = 3;
const LOWER_LIP: usize = 4;
const BROW: usize = 5;
const GAZE: usize = 6;
const DIRECTIONS: [Vec3; 8] = [
    Vec3::Y, Vec3::NEG_Y, Vec3::NEG_Z, Vec3::Y, Vec3::NEG_Y, Vec3::Y, Vec3::X, Vec3::X,
];

#[derive(Clone, Copy)]
struct Span {
    min: Vec3,
    max: Vec3,
    left_z: f32,
    right_z: f32,
}

impl Span {
    fn include(&mut self, p: Vec3) {
        if p.x < self.min.x {
            self.left_z = p.z;
        }
        if p.x > self.max.x {
            self.right_z = p.z;
        }
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    fn height(self) -> f32 {
        self.max.y - self.min.y
    }
}

#[derive(Clone, Copy)]
pub(super) struct Controls {
    lips: Option<(Vec3, Vec3)>,
    travel: [Vec3; DIRECTIONS.len()],
}

impl Controls {
    /// Assign the extra palette entries only after the worker has returned
    /// the standard body and the foot solver has read the original joints.
    pub(super) fn bind(mesh: &mut Mesh, rig: &PersonRig) -> Option<Self> {
        let VertexAttributeValues::Float32x2(uvs) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)? else {
            return None;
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
        let mut spans = [Span {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
            left_z: 0.,
            right_z: 0.,
        }; 3];
        let mut vertices = Vec::new();
        for (i, &uv) in uvs.iter().enumerate() {
            let Some(layer @ (Layer::Eye | Layer::Iris | Layer::Lash | Layer::Brow | Layer::Lip)) =
                Layer::at(uv)
            else {
                continue;
            };
            if ids[i][0] as usize != rig.head_joint || weights[i][0] != 1. {
                continue;
            }
            let p = Vec3::from_array(points[i]);
            let group = if layer == Layer::Lip { 2 } else { usize::from(p.x > 0.) };
            if matches!(layer, Layer::Eye | Layer::Iris | Layer::Lip) {
                spans[group].include(p);
            }
            vertices.push((i, layer, group, p));
        }
        if vertices.is_empty() {
            return None;
        }
        let unit = rig.height * 0.13;
        let head = rig.head_joint as u16;
        let joint = |control| (rig.skin_nodes.len() + control) as u16;
        let mut edits = Vec::with_capacity(vertices.len());
        for (i, layer, group, p) in vertices {
            let region = spans[group];
            if region.height() <= 0. {
                // Winks and intentionally shut eyes have no iris to cover.
                continue;
            }
            let center = region.center();
            let height = region.height();
            let width = (region.max.x - region.min.x).max(0.0001);
            let lateral = ((p.x - center.x) * 2. / width).clamp(-1., 1.);
            let arc = 1. - lateral * lateral;
            let (control, amount, depth) = match layer {
                Layer::Eye | Layer::Iris | Layer::Lash => {
                    // The upper lid travels farther than the lower. Retain
                    // the ink thickness at closure and sink the iris and
                    // highlights just inside the actual curved face.
                    let line = center.y - height * (0.06 + 0.11 * arc);
                    let ink = layer == Layer::Lash;
                    let dy = if ink {
                        line - p.y + 0.36 * (p.y - center.y - height * 0.38)
                    } else {
                        (line - p.y) * 0.98
                    };
                    let control = if dy > 0. { RAISE } else { LOWER };
                    (control, dy.abs(), if ink { 0. } else { height * 0.27 })
                }
                Layer::Lip => {
                    let upper = p.y > center.y;
                    let falloff = ((p.y - center.y).abs() / height * 2.7).min(1.);
                    let opening = width * arc * falloff * if upper { 0.028 } else { 0.072 };
                    (if upper { UPPER_LIP } else { LOWER_LIP }, opening, 0.)
                }
                Layer::Brow => (BROW, height * (0.071 + arc * 0.029), 0.),
                _ => continue,
            };
            let a = (amount / unit).clamp(0., 1.);
            let b = (depth / unit).clamp(0., 1. - a);
            // Reserve the fourth influence for the pupil, iris and painted
            // catchlights. The surrounding white and lids never slide.
            let (eye, gaze) = if layer == Layer::Iris {
                (joint(GAZE + group), (0.035 * width / unit).min(1. - a - b))
            } else {
                (0, 0.)
            };
            edits.push((
                i,
                [head, joint(control), joint(RECESS), eye],
                [1. - a - b - gaze, a, b, gaze],
            ));
        }
        if edits.is_empty() {
            return None;
        }
        if let Some(VertexAttributeValues::Uint16x4(ids)) = mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_INDEX) {
            for &(i, joints, _) in &edits {
                ids[i] = joints;
            }
        }
        if let Some(VertexAttributeValues::Float32x4(weights)) = mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_WEIGHT) {
            for (i, _, values) in edits {
                weights[i] = values;
            }
        }
        let inverse = rig.inverse_binds[rig.head_joint];
        let mut directions = DIRECTIONS;
        // Each eye sits on a different slope of the skull. Follow its own
        // chord so the pupil stays just above the curved white in profile.
        for (axis, eye) in directions[GAZE..].iter_mut().zip(spans) {
            let width = eye.max.x - eye.min.x;
            if width > 0.0001 {
                axis.z = (eye.right_z - eye.left_z) / width;
            }
        }
        // Capture the fitted lip line in skull space before the palette is
        // uploaded. Faces with no visible lips do not emit condensation.
        let mouth = spans[2];
        let lips = (mouth.max.x > mouth.min.x).then(|| (
            inverse.transform_point3(mouth.center()),
            inverse.transform_vector3(Vec3::Z),
        ));
        Some(Self {
            lips,
            travel: directions.map(|direction| inverse.transform_vector3(direction * unit)),
        })
    }

    pub(super) fn palette(self, rig: &PersonRig) -> Vec<Mat4> {
        let mut binds = rig.inverse_binds.clone();
        binds.extend([rig.inverse_binds[rig.head_joint]; DIRECTIONS.len()]);
        binds
    }

    pub(super) fn spawn(
        self,
        commands: &mut Commands,
        head: Entity,
        field: &FieldPresentation<'_>,
        glance: f32,
    ) -> Face {
        let previous = expression(field.seconds, field.trainer, field.still_face, glance);
        let joints = std::array::from_fn(|i| {
            let offset = self.travel[i] * previous[channel(i)];
            let node = commands
                .spawn((Transform::from_translation(offset), Visibility::default(), ModeledActor))
                .id();
            commands.entity(head).add_child(node);
            node
        });
        Face { controls: self, joints, previous }
    }
}

pub(super) struct Face {
    controls: Controls,
    pub(super) joints: [Entity; DIRECTIONS.len()],
    previous: [f32; 4],
}

fn channel(joint: usize) -> usize {
    match joint {
        UPPER_LIP | LOWER_LIP => 1,
        BROW => 2,
        GAZE.. => 3,
        _ => 0,
    }
}

fn expression(seconds: f32, trainer: Option<TrainerPose>, still: bool, glance: f32) -> [f32; 4] {
    if still {
        return [0.; 4];
    }
    let closed = blink(seconds);
    let (mouth, brow) = trainer.map_or((0., 0.), TrainerPose::expression);
    let focus = trainer.map_or(0., TrainerPose::gaze);
    let gaze = (focus + glance * (1. - focus.abs())) * (1. - closed);
    [closed, mouth, brow, gaze]
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn blink(seconds: f32) -> f32 {
    // Fast closure, a short hold and a slower release. The field clock
    // already includes a different start phase for every placed actor.
    let t = seconds.rem_euclid(18.7);
    for start in [2.83, 6.44, 11.97, 12.33, 16.45] {
        let age = t - start;
        if (0.0..0.205).contains(&age) {
            return ease(age / 0.068) * (1. - ease((age - 0.087) / 0.118));
        }
    }
    0.
}

impl Face {
    pub(super) fn lips(&self) -> Option<(Vec3, Vec3)> {
        self.controls.lips
    }

    pub(super) fn sample(
        &mut self,
        seconds: f32,
        trainer: Option<TrainerPose>,
        still: bool,
        glance: f32,
        transforms: &mut Query<&mut Transform, With<ModeledActor>>,
    ) {
        let values = expression(seconds, trainer, still, glance);
        if self.previous == values {
            return;
        }
        let mut ready = true;
        for (i, &node) in self.joints.iter().enumerate() {
            let channel = channel(i);
            if self.previous[channel] == values[channel] {
                continue;
            }
            if let Ok(mut pose) = transforms.get_mut(node) {
                pose.translation = self.controls.travel[i] * values[channel];
            } else {
                ready = false;
            }
        }
        if ready {
            self.previous = values;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TrainerPose, expression};

    #[test]
    fn a_blink_closes_over_the_iris_and_still_faces_ignore_turns() {
        let mut pose = TrainerPose::default();
        pose.lead = 0.45;
        let open = expression(2.8, Some(pose), false, 0.);
        assert!(open[3] > 0.);
        assert!(expression(2.8, Some(pose), false, 0.7)[3] > open[3]);
        assert_eq!(expression(2.905, Some(pose), false, 0.7), [1., 0., 0., 0.]);
        assert_eq!(expression(3.1, Some(pose), false, 0.), open);
        assert_eq!(expression(2.905, Some(pose), true, 0.7), [0.; 4]);
    }
}
