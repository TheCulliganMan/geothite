//! Arm placement shared by standing actors and battle poses. All effector
//! points are in the same unscaled model space as the supplied skeleton.

use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::Transform;

use crate::human_locomotion;
use crate::northstar_people::detail::Layer;
use crate::open_people::PersonRig;

const PALM: f32 = 0.123;

/// Carry each shoulder around the rib cage before the elbow and wrist
/// solve. Rigs with both arms directly on the chest have no clavicles.
pub(crate) fn shoulders(
    rig: &PersonRig,
    pose: &mut [Transform],
    arms: [[usize; 3]; 2],
    angles: [f32; 2],
) {
    let roots = arms.map(|[upper, ..]| rig.parents[upper]);
    if roots[0] == roots[1] {
        return;
    }
    for (root, angle) in roots.into_iter().zip(angles) {
        if let Some(node) = root
            && angle != 0.
        {
            human_locomotion::rotate_world(rig, pose, node, Quat::from_rotation_y(angle));
        }
    }
}

/// Open a speaking hand toward the listener. Supinate along the actual
/// forearm axis, distributing the twist through the cuff and palm.
pub(super) fn present(
    rig: &PersonRig,
    pose: &mut [Transform],
    [_, elbow, wrist]: [usize; 3],
    side: usize,
    amount: f32,
) {
    let base = human_locomotion::world(rig, pose, elbow).w_axis.truncate();
    let tip = human_locomotion::world(rig, pose, wrist).w_axis.truncate();
    let axis = (tip - base).normalize_or(Vec3::Z);
    let turn = if side == 0 { -amount } else { amount };
    human_locomotion::rotate_world(rig, pose, elbow, Quat::from_axis_angle(axis, 0.56 * turn));
    let palm = Quat::from_rotation_x(-0.18 * amount) * Quat::from_axis_angle(axis, 0.32 * turn);
    human_locomotion::rotate_world(rig, pose, wrist, palm);
}

/// Solve the two arm segments without stretching the skin. Use a lower,
/// wider elbow for a hand resting on the hip than for crossed forearms.
pub(super) fn reach(
    rig: &PersonRig,
    pose: &mut [Transform],
    chain: [usize; 3],
    side: usize,
    target: Vec3,
) {
    reach_around(rig, pose, chain, side, target, 0.);
}

fn reach_around(
    rig: &PersonRig,
    pose: &mut [Transform],
    [upper, lower, wrist]: [usize; 3],
    side: usize,
    target: Vec3,
    across: f32,
) {
    let shoulder = human_locomotion::world(rig, pose, upper).w_axis.truncate();
    let delta = target - shoulder;
    let axis = delta.normalize_or(Vec3::NEG_Y);
    let arm = pose[lower].translation.length();
    let forearm = pose[wrist].translation.length() + PALM;
    // Ease through the last tenth of the reach. A hard clamp makes the
    // elbow snap straight and reverse abruptly as the command peaks.
    let requested = delta.length().max((arm - forearm).abs() + 0.01);
    let limit = arm + forearm - 0.008;
    let window = 0.10 * limit;
    let overlap = (window - (requested - limit).abs()).max(0.);
    let distance = requested.min(limit) - overlap * overlap / (4. * window);
    let sign = if side == 0 { 1. } else { -1. };
    let outward = 0.38 + 0.30 * (sign * target.x * 4. + 0.5).clamp(0., 1.);
    let back = -0.64 + 0.43 * ((target.y - 1.7) / 0.30).clamp(0., 1.);
    // As a wrist crosses the center of the coat the elbow has to come
    // forward too. Pulling it back here sends the forearm through the belt.
    let pole = Vec3::new(sign * outward, -1., back)
        .lerp(Vec3::new(sign * 1.27, -0.83, 0.46), across);
    let elbow = elbow_offset(axis, distance, arm, forearm, pole);
    super::aim(rig, pose, upper, lower, elbow);
    super::aim(rig, pose, lower, wrist, axis * distance - elbow);
}

/// Reach a rigid handle with the wrist. The caller sets the palm rotation
/// separately, so the contact point stays on the handle as it turns.
pub(crate) fn place_wrist(
    rig: &PersonRig,
    pose: &mut [Transform],
    [upper, lower, wrist]: [usize; 3],
    target: Vec3,
    pole: Vec3,
) {
    let shoulder = human_locomotion::world(rig, pose, upper).w_axis.truncate();
    let delta = target - shoulder;
    let axis = delta.normalize_or(Vec3::NEG_Y);
    let arm = pose[lower].translation.length();
    let forearm = pose[wrist].translation.length();
    let distance = delta.length().clamp((arm - forearm).abs() + 0.001, arm + forearm);
    let elbow = elbow_offset(axis, distance, arm, forearm, pole);
    super::aim(rig, pose, upper, lower, elbow);
    super::aim(rig, pose, lower, wrist, axis * distance - elbow);
}

fn elbow_offset(axis: Vec3, distance: f32, arm: f32, forearm: f32, pole: Vec3) -> Vec3 {
    let along = (arm * arm - forearm * forearm + distance * distance) / (2. * distance);
    let bend = (arm * arm - along * along).max(0.).sqrt();
    let radial = pole
        .reject_from_normalized(axis)
        .normalize_or(axis.any_orthonormal_vector());
    axis * along + radial * bend
}

/// A place to rest the palm in bind space. The attachment follows the
/// original skin weights, so a breath or shoulder turn carries the hand.
#[derive(Clone, Copy)]
pub(crate) struct Target {
    contact: Vec3,
    joints: [u16; 2],
    blend: f32,
    roll: f32,
    curl: f32,
}

pub(crate) fn straps(mesh: &Mesh) -> [Option<Target>; 2] {
    let (
        Some(VertexAttributeValues::Float32x2(uvs)),
        Some(VertexAttributeValues::Float32x3(points)),
        Some(VertexAttributeValues::Uint16x4(joints)),
        Some(VertexAttributeValues::Float32x4(weights)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT),
    ) else {
        return [None; 2];
    };
    let mut bounds = [(Vec3::INFINITY, Vec3::NEG_INFINITY, None); 2];
    for (i, &uv) in uvs.iter().enumerate() {
        if Layer::at(uv) == Some(Layer::Keeper) {
            let p = Vec3::from_array(points[i]);
            let (lo, hi, row) = &mut bounds[usize::from(p.x < 0.)];
            *lo = lo.min(p);
            *hi = hi.max(p);
            *row = Some(i);
        }
    }
    bounds.map(|(lo, hi, row)| {
        let i = row?;
        let [a, b, ..] = joints[i];
        let center = (lo + hi) * 0.5;
        // Leave the star above the left keeper visible. On the other
        // strap a higher grip lets the elbow hang lower than the hand.
        let height = if center.x < 0. { 0.167 } else { 0.033 };
        Some(Target {
            contact: center + Vec3::new(center.x.signum() * 0.026, height, 0.065),
            joints: [a, b],
            blend: weights[i][1],
            roll: -0.32,
            curl: 0.72,
        })
    })
}

impl Target {
    pub(super) fn on(joint: usize, contact: Vec3, roll: f32, curl: f32) -> Self {
        Self {
            contact,
            joints: [joint as u16; 2],
            blend: 0.,
            roll,
            curl,
        }
    }

    /// Take up the slack with the hand already on the strap. Slide
    /// along the webbing in the coat's frame so a turn carries the grip.
    pub(super) fn slide(self, pull: f32) -> Self {
        Self {
            contact: self.contact + Vec3::new(self.contact.x.signum() * 0.008, 0.082, 0.022) * pull,
            curl: self.curl + 0.16 * pull,
            roll: self.roll - 0.09 * pull,
            ..self
        }
    }

    /// Move around the jacket on the approach, close the fingers last.
    pub(super) fn place(
        self,
        rig: &PersonRig,
        pose: &mut [Transform],
        chain: [usize; 3],
        side: usize,
        amount: f32,
    ) -> f32 {
        let sign = if side == 0 { 1. } else { -1. };
        let anchor = |j: u16| {
            let j = usize::from(j);
            let frame = human_locomotion::world(rig, pose, rig.skin_nodes[j]) * rig.inverse_binds[j];
            frame.transform_point3(self.contact)
        };
        let mut goal = anchor(self.joints[0]);
        if self.blend > 0. {
            goal = goal.lerp(anchor(self.joints[1]), self.blend);
        }
        let [upper, lower, wrist] = chain;
        let elbow = human_locomotion::world(rig, pose, lower).w_axis.truncate();
        let hand = human_locomotion::world(rig, pose, wrist).w_axis.truncate();
        let palm = hand + PALM * (hand - elbow).normalize_or_zero();
        // Travel around the jacket on a curved path before the fingers
        // close. Blend the elbow plane in during the first part of the arc.
        let arc = if self.contact.z < 0. {
            Vec3::new(0.159 * sign, 0., -0.204)
        } else {
            Vec3::new(0.082 * sign, 0., 0.29)
        };
        let path = arc * (4. * amount * (1. - amount));
        let target = palm.lerp(goal, amount) + path;
        let rest = [pose[upper].rotation, pose[lower].rotation];
        let inward = ((0.091 - sign * self.contact.x) / 0.19).clamp(0., 1.);
        let across = if self.contact.z > 0. { inward * amount } else { 0. };
        reach_around(rig, pose, chain, side, target, across);
        let t = (amount / 0.33).min(1.);
        for (node, initial) in [upper, lower].into_iter().zip(rest) {
            pose[node].rotation = initial.slerp(pose[node].rotation, t * t * (3. - 2. * t));
        }
        human_locomotion::rotate_world(
            rig,
            pose,
            wrist,
            Quat::from_rotation_y(self.roll * sign * amount),
        );
        let curl = ((amount - 0.66) / 0.32).clamp(0., 1.);
        self.curl * curl * curl * (3. - 2. * curl)
    }
}
