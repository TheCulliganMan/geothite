//! Facial controls for a prepared Northstar skin. Reuse the body's existing
//! skinning pass. Each control is a translation relative to the real skull,
//! so neutral, seated, mounted and turning heads all use the same contours.

use bevy::math::{Mat4, Vec3};
use bevy::prelude::{Commands, Entity, Mesh, Query, Transform, Visibility, With};
use bevy::render::mesh::VertexAttributeValues;

use super::{FieldPresentation, ModeledActor, PersonRig, TrainerPose};
use crate::northstar_people::detail::Layer;

// Paired controls are ordered from negative to positive X in bind space.
const RAISE: usize = 0;
const LOWER: usize = 2;
const RECESS: usize = 4;
const BROW: usize = 6;
const GAZE: usize = 8;
const ROUND: usize = 10;
const UPPER_LIP: usize = 12;
const LOWER_LIP: usize = 13;
const DIRECTIONS: [Vec3; 14] = [
    // The moving lower margins also draw a little toward the nose.
    Vec3::new(0.084, 1., 0.075),
    Vec3::new(-0.084, 1., 0.075),
    Vec3::new(0., -1., 0.061),
    Vec3::new(0., -1., 0.061),
    Vec3::NEG_Z,
    Vec3::NEG_Z,
    Vec3::new(0., 1., -0.13),
    Vec3::new(0., 1., -0.13),
    Vec3::X,
    Vec3::X,
    Vec3::new(1., 0., 0.27),
    Vec3::new(-1., 0., 0.27),
    Vec3::new(0., 1., 0.32),
    Vec3::new(0., -1., -0.24),
];
type Weights = [f32; DIRECTIONS.len()];

/// Low and high edges of the fitted eye white at each sampled X. Eyebrows,
/// lashes and catchlights have their own widths and tessellation.
#[derive(Default)]
struct Aperture {
    columns: Vec<Vec3>,
}

impl Aperture {
    fn record(&mut self, p: Vec3) {
        if let Some(column) = self.columns.last_mut().filter(|column| column.x == p.x) {
            column.y = column.y.min(p.y);
            column.z = column.z.max(p.y);
        } else {
            self.columns.push(Vec3::new(p.x, p.y, p.y));
        }
    }

    // Interpolate between the two nearest contour samples.
    fn edges(&self, x: f32) -> (f32, f32) {
        let last = self.columns.len() - 1;
        let i = self.columns.partition_point(|p| p.x < x).clamp(1, last);
        let a = self.columns[i - 1];
        let b = self.columns[i];
        let t = ((x - a.x) / (b.x - a.x).max(1e-6)).clamp(0., 1.);
        let point = a.lerp(b, t);
        (point.y, point.z)
    }

    fn travel(&self, layer: Layer, x: f32, row: f32) -> f32 {
        // The outer lash turns upward just before the corner. Continue
        // moving the wing with its root past the edge of the eye white.
        let x = if layer == Layer::Lash {
            let left = self.columns[0].x;
            let right = self.columns[self.columns.len() - 1].x;
            let inset = 0.068 * (right - left);
            if x > 0. { x.min(right - inset) } else { x.max(left + inset) }
        } else {
            x
        };
        let (lo, hi) = self.edges(x);
        let gap = (hi - lo).max(0.);
        // Most closure comes from above. Both edges meet on one curve
        // derived from the authored tilt, including on a narrow eye.
        let up = gap * 0.275;
        let down = up - gap;
        match layer {
            Layer::LowerLid => (up + 0.001) * row,
            Layer::UpperLid => (down - 0.001) * (1. - row),
            Layer::Waterline => up,
            _ => down,
        }
    }
}

/// A painted contour is emitted in vertical columns, each from bottom to
/// top. Use the local edges even where a smile or a lid curves upward.
/// The same fitted X is shared by every row in a column.
fn contour_row(points: &[[f32; 3]], index: usize) -> f32 {
    let [x, y, _] = points[index];
    let mut bottom = index;
    let mut top = index;
    while bottom > 0 && points[bottom - 1][0] == x {
        bottom -= 1;
    }
    while top + 1 < points.len() && points[top + 1][0] == x {
        top += 1;
    }
    let low = points[bottom][1];
    (y - low) / (points[top][1] - low).max(0.00001)
}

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
        let mut eyes = [Aperture::default(), Aperture::default()];
        let mut vertices = Vec::new();
        for (i, &uv) in uvs.iter().enumerate() {
            let Some(layer) = Layer::at(uv) else {
                continue;
            };
            if ids[i][0] as usize != rig.head_joint || weights[i][0] != 1. {
                continue;
            }
            let p = Vec3::from_array(points[i]);
            let group = match layer {
                Layer::Lip | Layer::Teeth | Layer::LowerLip | Layer::Tongue | Layer::Skin => 2,
                Layer::Eye | Layer::Iris | Layer::Lash | Layer::Brow | Layer::Waterline
                | Layer::UpperLid | Layer::LowerLid => usize::from(p.x > 0.),
                _ => continue,
            };
            if layer == Layer::Eye {
                eyes[group].record(p);
            }
            if matches!(layer, Layer::Eye | Layer::Lip) {
                spans[group].include(p);
            }
            vertices.push((i, layer, group, p));
        }
        if vertices.is_empty() {
            return None;
        }
        for eye in &mut eyes {
            eye.columns.sort_by(|a, b| a.x.total_cmp(&b.x));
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
            let (control, amount) = match layer {
                Layer::Eye | Layer::Iris => {
                    // Keep the circular iris and its highlights intact as
                    // the lids pass. Hide the white only at full closure.
                    (RECESS + group, (height * 0.31).max(0.030))
                }
                Layer::UpperLid | Layer::LowerLid | Layer::Lash | Layer::Waterline => {
                    if eyes[group].columns.len() < 2 {
                        continue;
                    }
                    let dy = eyes[group].travel(layer, p.x, contour_row(points, i));
                    let control = if dy > 0. { RAISE } else { LOWER };
                    (control + group, dy.abs())
                }
                Layer::Lip | Layer::Teeth | Layer::LowerLip | Layer::Tongue => {
                    // Keep the teeth together. Let the jaw carry the tongue
                    // and leave both corners of the expression anchored.
                    let row = match layer {
                        Layer::Teeth => 1.,
                        Layer::LowerLip => 0.05,
                        Layer::Tongue => {
                            let curve = (1. - (lateral / 0.66).powi(2)).max(0.);
                            0.07 + 0.27 * curve * contour_row(points, i)
                        }
                        _ => contour_row(points, i),
                    };
                    let drop = 0.15 - 0.054 * ease((height / width - 0.22) / 0.24);
                    let dy = (row * (drop + 0.035) - drop) * width * arc;
                    let control = if dy > 0. { UPPER_LIP } else { LOWER_LIP };
                    (control, dy.abs())
                }
                Layer::Skin => {
                    // Carry the chin with the lower lip. Fade the motion
                    // into the jaw hinge, leaving the ears and neck still.
                    let chin = ease((center.y - p.y) / (width * 0.61));
                    let front = 1. - ease(((center.z - p.z) / width - 0.31) / 0.90);
                    let drop = 0.074 * width * chin * front;
                    if drop == 0. {
                        continue;
                    }
                    (LOWER_LIP, drop)
                }
                Layer::Brow => {
                    let inner = if group == 0 { lateral } else { -lateral };
                    (BROW + group, height * (0.065 + 0.068 * arc + 0.029 * inner))
                }
                _ => continue,
            };
            let a = (amount / unit).clamp(0., 1.);
            let (second, share) = match layer {
                Layer::Iris => (joint(GAZE + group), 0.061 * width / unit),
                Layer::Lip | Layer::LowerLip | Layer::Tongue | Layer::Teeth => (
                    joint(ROUND + usize::from(p.x > center.x)),
                    0.115 * width * lateral.abs() / unit,
                ),
                _ => (0, 0.),
            };
            let b = share.min(1. - a);
            edits.push((
                i,
                [head, joint(control), second, 0],
                [1. - a - b, a, b, 0.],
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
        for (axis, eye) in directions[GAZE..GAZE + 2].iter_mut().zip(spans) {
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
            let offset = self.travel[i] * previous[i];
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
    previous: Weights,
}

fn expression(seconds: f32, trainer: Option<TrainerPose>, still: bool, glance: f32) -> Weights {
    let mut weights = [0.; DIRECTIONS.len()];
    if still {
        return weights;
    }
    let face = trainer.map(TrainerPose::expression).unwrap_or_default();
    let focus = trainer.map_or(0., TrainerPose::gaze);
    let gaze = focus + glance * (1. - focus.abs());
    weights[UPPER_LIP] = face.jaw;
    weights[LOWER_LIP] = face.jaw;
    let age = blink_age(seconds, trainer.and_then(|p| p.turn_age));
    for side in 0..2 {
        // The leading eye closes a few milliseconds earlier. Both lids
        // finish closing before either begins to release.
        let closed = blink(age - side as f32 * 0.006);
        weights[RAISE + side] = closed;
        weights[LOWER + side] = closed;
        weights[RECESS + side] = ease((closed - 0.93) / 0.07);
        let accent = if side == 0 { face.accent } else { -face.accent };
        weights[BROW + side] = face.brow * (1. + accent) - 0.13 * closed;
        weights[GAZE + side] = gaze * (1. - closed);
        weights[ROUND + side] = face.rounding;
    }
    weights
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn blink_age(seconds: f32, turn: Option<f32>) -> f32 {
    // The field clock includes the actor's start phase. Preserve a blink
    // already in progress and skip the next scheduled one if too close.
    let elapsed = |clock: f32| {
        let t = clock.rem_euclid(18.7);
        // Lengthen the quiet singles. The paired blinks are quicker,
        // with a distinct release before the second downstroke.
        let (start, duration) = [(16.45, 1.21), (12.33, 0.91), (11.97, 0.81), (6.44, 1.29), (2.83, 1.)]
            .into_iter()
            .find(|&(start, _)| start <= t)
            .unwrap_or((16.45 - 18.7, 1.21));
        (t - start, duration)
    };
    let (age, duration) = elapsed(seconds);
    if let Some(turn) = turn
        && turn - age < 0.90
        && elapsed(seconds - turn).0 > 0.72
    {
        return turn - 0.085;
    }
    age / duration
}

fn blink(age: f32) -> f32 {
    // Release fastest just after contact. The last part eases into the
    // resting expression more gradually than the downstroke.
    let t = ((age - 0.087) / 0.168).clamp(0., 1.);
    ease(age / 0.068) * (1. - t).powi(3) * (1. + 3. * t)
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
            let weight = values[i];
            if self.previous[i] == weight {
                continue;
            }
            if let Ok(mut pose) = transforms.get_mut(node) {
                pose.translation = self.controls.travel[i] * weight;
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
    use super::{
        Aperture, DIRECTIONS, GAZE, LOWER, Layer, RECESS, TrainerPose, Vec3, blink, blink_age,
        contour_row, expression,
    };

    #[test]
    fn curved_lip_rows_follow_their_own_corners() {
        let points = [
            [-0.1, 0.375, 0.],
            [-0.1, 0.5, 0.],
            [0., 0., 0.],
            [0., 0.125, 0.],
            [0., 0.25, 0.],
            [0.1, 0.5, 0.],
            [0.1, 0.625, 0.],
        ];
        for (i, expected) in [0., 1., 0., 0.5, 1., 0., 1.].into_iter().enumerate() {
            assert_eq!(contour_row(&points, i), expected);
        }
    }

    #[test]
    fn turn_blink_follows_gaze_and_respects_an_existing_blink() {
        assert_eq!(blink(blink_age(0.05, Some(0.05))), 0.);
        assert_eq!(blink(blink_age(0.16, Some(0.16))), 1.);
        assert_eq!(blink(blink_age(2.905, Some(0.02))), 1.);
        assert_eq!(blink(blink_age(3.045, Some(0.16))), 0.);
        assert_eq!(blink(blink_age(2.905, Some(0.55))), 0.);
    }

    #[test]
    fn eyelids_sweep_over_the_iris_and_meet_on_the_same_contour() {
        let mut eye = Aperture::default();
        for p in [
            Vec3::new(0., 0., 0.),
            Vec3::new(0., 0.3, 0.),
            Vec3::new(1., 0.1, 0.),
            Vec3::new(1., 0.2, 0.),
        ] {
            eye.record(p);
        }
        let (lo, hi) = eye.edges(0.5);
        let lower = lo + eye.travel(Layer::Waterline, 0.5, 1.);
        let upper = hi + eye.travel(Layer::Lash, 0.5, 0.);
        assert!((lower - upper).abs() < 1e-6);
        assert_eq!(eye.travel(Layer::UpperLid, 0.5, 1.), 0.);
        assert_eq!(eye.travel(Layer::LowerLid, 0.5, 0.), 0.);
        let half = expression(2.864, None, false, 0.);
        assert!(half[LOWER] > half[LOWER + 1]);
        assert_eq!(half[RECESS], 0.);
    }

    #[test]
    fn a_blink_closes_over_the_iris_and_still_faces_ignore_turns() {
        let mut pose = TrainerPose::default();
        pose.lead = 0.45;
        let open = expression(2.8, Some(pose), false, 0.);
        assert!(open[GAZE] > 0.);
        assert!(expression(2.8, Some(pose), false, 0.7)[GAZE] > open[GAZE]);
        let closed = expression(2.905, Some(pose), false, 0.7);
        for side in 0..2 {
            assert_eq!(closed[LOWER + side], 1.);
            assert_eq!(closed[RECESS + side], 1.);
            assert_eq!(closed[GAZE + side], 0.);
        }
        assert_eq!(expression(3.1, Some(pose), false, 0.), open);
        assert_eq!(expression(2.905, Some(pose), true, 0.7), [0.; DIRECTIONS.len()]);
    }
}
