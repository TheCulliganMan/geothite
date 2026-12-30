//! The studio travel strip has two beats. Distance drives the phase. The
//! choice of support (land, air or water) belongs to the field actor.

use std::f32::consts::TAU;

use bevy::prelude::{Mat4, Quat, Transform, Vec3};

#[cfg(not(target_arch = "wasm32"))]
use super::{Bounds, Focus, Joint};
use super::footfalls::gallop;
use super::{Boundary, Performance};
use crate::regional_species::{Gait, HopPose, PawSteps};
use crate::species_rig::SpeciesRig;

const BEATS: f32 = 2.;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn stride(gait: Gait) -> f32 {
    BEATS * crate::regional_species::walk_cycle(gait)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn clearance(gait: Gait, envelope: Bounds) -> f32 {
    match gait {
        // A long downstroke can reach below the portrait's lowest point.
        // Use a constant lift across the idle and travelling poses.
        Gait::Wing | Gait::Hover | Gait::Swim => (0.085 - envelope.0.y).max(0.14),
        _ => 0.,
    }
}

/// Keep the low points across the whole footprint, including heel, toe
/// and tail. Mirrored pigment seams at a sole need only one sample.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn contacts(positions: &[[f32; 3]], bounds: Bounds) -> Vec<usize> {
    const SIDE: usize = 24;
    let mut cells = [None; SIDE * SIDE];
    let (low, high) = bounds;
    let span = (high - low).max(Vec3::splat(0.00001));
    for (i, &point) in positions.iter().enumerate() {
        let p = (Vec3::from_array(point) - low) / span;
        if p.y > 0.14 {
            continue;
        }
        let cell = |u: f32| ((u * SIDE as f32) as usize).min(SIDE - 1);
        let index = cell(p.x) + SIDE * cell(p.z);
        if cells[index].is_none_or(|j: usize| point[1] < positions[j][1]) {
            cells[index] = Some(i);
        }
    }
    cells.into_iter().flatten().collect()
}

/// Find the control on each side of the body that actually bears weight
/// at a low point of the sculpt. A claw can be several pivots below it.
/// Central tails and the head can also touch the ground.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn paws(
    joints: &[Joint],
    focus: &Focus,
    contacts: &[usize],
    indices: &[[u16; 4]],
    weights: &[[f32; 4]],
) -> (Vec<usize>, Vec<Option<u8>>) {
    let mut paws = Vec::new();
    let mut groups = Vec::with_capacity(contacts.len());
    for &point in contacts {
        let mut strongest = 0.;
        let mut group = None;
        for (id, weight) in indices[point].into_iter().zip(weights[point]) {
            if weight < 0.25 {
                continue;
            }
            let mut joint = usize::from(id);
            while let Some(parent) = joints[joint].parent {
                if parent == focus.body {
                    let p = joints[joint].bind.translation;
                    if Some(joint) != focus.head && p.x.abs() > 0.065 && p.y < 0.26 {
                        if !paws.contains(&joint) {
                            paws.push(joint);
                        }
                        if weight > strongest {
                            strongest = weight;
                            group = Some(u8::from(p.x > 0.) + 2 * u8::from(p.z < 0.));
                        }
                    }
                    break;
                }
                joint = parent;
            }
        }
        groups.push(group);
    }
    (paws, groups)
}

/// Average a pad's low samples horizontally so pressure doesn't jump
/// between claws. Keep the height of its lowest point as the paw rolls.
#[derive(Clone, Copy, Default)]
struct Pad {
    sum: Vec3,
    count: u16,
}

impl Pad {
    fn add(&mut self, p: Vec3) {
        self.sum.x += p.x;
        self.sum.z += p.z;
        if self.count == 0 || p.y < self.sum.y {
            self.sum.y = p.y;
        }
        self.count += 1;
    }

    fn center(self, offset: f32) -> Option<Vec3> {
        let n = f32::from(self.count);
        (self.count != 0).then(|| Vec3::new(self.sum.x / n, self.sum.y - offset, self.sum.z / n))
    }
}

impl Performance {
    /// Find the moving rear pivot and a matched pair of ear hinges on
    /// four-footed figures. Static ornament, an unpaired crest and the
    /// limbs under the body keep their original controls.
    pub(crate) fn loose_controls(&self, rig: &SpeciesRig) -> (Option<usize>, Option<[usize; 2]>) {
        if self.gait != Gait::Bound {
            return (None, None);
        }
        let mut rear = -0.16;
        let mut tail = None;
        let mut ears = [None; 2];
        let mut pairs = [0; 2];
        for (i, joint) in rig.joints.iter().enumerate() {
            if !joint.name.contains("/pivot/") || self.stride.tracks[i].rotations.is_empty() {
                continue;
            }
            let p = joint.bind.translation;
            if joint.parent == Some(self.focus.body)
                && p.y > 0.26 && p.x.abs() < 0.08 && p.z < rear
            {
                rear = p.z;
                tail = Some(i);
            }
            if self.focus.head.is_some() && joint.parent == self.focus.head
                && p.y > 0.04 && p.x.abs() > 0.065 && p.z.abs() < 0.125
            {
                let side = usize::from(p.x > 0.);
                pairs[side] += 1;
                ears[side] = Some(i);
            }
        }
        let pair = match ears {
            [Some(left), Some(right)] if pairs == [1, 1] => Some([left, right]),
            _ => None,
        };
        (tail, pair)
    }

    /// Steer the chest above the supports. Re-express each paw under
    /// its new parent so banking can't drag a planted leg sideways.
    pub(crate) fn corner(
        &self,
        rig: &SpeciesRig,
        pose: &mut [Transform],
        lead: f32,
        stride: f32,
        steps: Option<PawSteps>,
    ) {
        let before = pose[self.focus.body];
        self.focus.corner(pose, lead, stride);
        let Some(steps) = steps else { return };
        if before.scale.abs().min_element() < 1e-5 {
            return;
        }
        let inverse = pose[self.focus.body].rotation.inverse();
        for &joint in &self.paws {
            let (yaw, lift) = steps.foot(self.gait, rig.joints[joint].bind.translation);
            let relative = inverse * yaw * before.rotation;
            let paw = &mut pose[joint];
            paw.translation = (relative * (before.scale * paw.translation) + inverse * lift)
                / before.scale;
            paw.rotation = (relative * paw.rotation).normalize();
        }
    }

    /// Offset the trunk under the head while leaving each planted paw
    /// where its idle or travel take put it. Use the actual parent frames
    /// so different shoulder widths and front/rear spacing stay intact.
    pub(crate) fn hop(&self, pose: &mut [Transform], action: HopPose) {
        let index = self.focus.body;
        let before = pose[index];
        let mut body = before;
        let planted = matches!(self.gait, Gait::Step | Gait::Bound | Gait::Hop)
            && !self.paws.is_empty() && before.scale.abs().min_element() > 1e-5;
        if planted {
            body.translation -= before.rotation * Vec3::Y * action.dip;
        }
        let tilt = Quat::from_rotation_x(action.pitch);
        body.rotation = (before.rotation * tilt).normalize();
        pose[index] = body;
        if let Some(head) = self.focus.head {
            let nod = Quat::from_rotation_x(action.nod);
            pose[head].rotation = (nod * pose[head].rotation).normalize();
        }
        if !planted {
            return;
        }
        let preserve = tilt.conjugate();
        for &joint in &self.paws {
            let paw = &mut pose[joint];
            let p = paw.translation;
            let (shift, pitch) = action.paw(self.gait, p.x < 0., p.z >= 0.);
            let offset = Vec3::Y * action.dip + shift;
            paw.translation = preserve * (before.scale * p + offset) / body.scale;
            let roll = Quat::from_rotation_x(pitch);
            paw.rotation = (preserve * roll * paw.rotation).normalize();
        }
    }

    pub(in crate::species_rig) fn cycles_per_second(&self, ground_speed: f32) -> f32 {
        let beats = match self.gait {
            Gait::Hop => 2.3,
            Gait::Wing => 3.2,
            Gait::Swim | Gait::Slide => 2.4,
            Gait::Hover => 1.8,
            Gait::Bound if self.has_footfalls() => 2.8 + 0.7 * gallop(ground_speed),
            Gait::Step | Gait::Bound => 2.8,
        };
        beats / BEATS
    }

    pub(in crate::species_rig) fn travel(
        &self,
        rig: &SpeciesRig,
        phase: f32,
        weight: f32,
        speed: Option<f32>,
        pose: &mut [Transform],
    ) {
        if weight > 0. {
            let t = weight.min(1.);
            self.stride.sample_pose(
                (phase / TAU).rem_euclid(1.),
                Boundary::Loop,
                t * t * (3. - 2. * t),
                &rig.joints,
                pose,
                self.footfalls.as_ref().zip(speed),
            );
        }
    }

    /// Resolve contact after turns and attention have moved the shoulders.
    /// Keep the aerial part of a hop or bound. Crawlers stay on the ground.
    /// Return the fore and hind pairs in actor space, left then right.
    pub(crate) fn land(
        &self,
        rig: &SpeciesRig,
        pose: &mut [Transform],
        matrices: &mut [Mat4],
    ) -> [Option<Vec3>; 4] {
        if rig.ground_vertices.is_empty() {
            return [None; 4];
        }
        rig.skin_matrices_into(pose, matrices)
            .expect("field actor owns one matrix per joint");
        let mut floor = f32::INFINITY;
        let mut pads = [Pad::default(); 4];
        for (&i, &group) in rig.ground_vertices.iter().zip(&self.contact_groups) {
            let point = rig.skin_point(i, matrices);
            floor = floor.min(point.y);
            if let Some(group) = group {
                pads[usize::from(group)].add(point);
            }
        }
        let offset = match self.gait {
            Gait::Slide => floor,
            Gait::Step => floor.min(0.025),
            _ => floor.min(0.),
        };
        let offset = offset.clamp(-0.18, 0.18);
        pose[0].translation.y -= offset;
        pads.map(|pad| pad.center(offset))
    }

    pub(in crate::species_rig) fn swim(
        &self,
        rig: &SpeciesRig,
        seconds: f32,
        phase: f32,
        weight: f32,
        pose: &mut [Transform],
    ) {
        let weight = weight.clamp(0., 1.);
        let fish = self.gait == Gait::Swim;
        self.travel(rig, phase, if fish { weight } else { weight * 0.70 }, None, pose);
        // Keep paddling limbs active but take the lift out of land strides.
        // Follow the actual balance chain, including rigs with no neck.
        if !fish {
            let mut joint = self.focus.body;
            while joint != 0 {
                let bind = rig.joints[joint].bind;
                let part = &mut pose[joint];
                part.translation.y += (bind.translation.y - part.translation.y) * 0.8 * weight;
                part.rotation = part.rotation.slerp(bind.rotation, 0.55 * weight).normalize();
                joint = rig.joints[joint].parent.unwrap_or(0);
            }
        }
        let stroke = phase * BEATS;
        let pull = stroke.sin() * weight;
        let recovery = stroke.cos() * weight;
        // Fish already drive their own tail wave. Frogs kick both feet
        // together, while waterfowl and paddlers alternate sides.
        let (pitch, yaw, roll) = match rig.species.name() {
            "chorip" | "choirbog" | "mudnip" | "bankmaw" => (0.082 * pull, 0., 0.),
            "tugget" | "lakernaut" => (0.018 * pull, 0., 0.014 * recovery),
            _ if fish => (0.012 * pull, 0.028 * pull, 0.019 * recovery),
            _ => (0.032 * recovery, 0.065 * pull, 0.056 * recovery),
        };
        pose[0].rotation = Quat::from_rotation_y(yaw)
            * Quat::from_rotation_x(pitch)
            * Quat::from_rotation_z(roll);
        // Two complete swells per two-second idle, including its wrap.
        pose[0].translation.y += 0.012 * (seconds * TAU).sin() + 0.01 * pull;
    }
}
