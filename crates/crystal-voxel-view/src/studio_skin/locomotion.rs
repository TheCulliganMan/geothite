//! The studio travel strip has two beats. Distance drives the phase. The
//! choice of support (land, air or water) belongs to the field actor.

use std::f32::consts::TAU;

#[cfg(not(target_arch = "wasm32"))]
use bevy::prelude::Vec3;
use bevy::prelude::{Mat4, Quat, Transform};

#[cfg(not(target_arch = "wasm32"))]
use super::Bounds;
use super::{Boundary, Performance};
use crate::regional_species::Gait;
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

impl Performance {
    pub(in crate::species_rig) fn cycles_per_second(&self) -> f32 {
        let beats = match self.gait {
            Gait::Hop => 2.3,
            Gait::Wing => 3.2,
            Gait::Swim | Gait::Slide => 2.4,
            Gait::Hover => 1.8,
            Gait::Step | Gait::Bound => 2.8,
        };
        beats / BEATS
    }

    pub(in crate::species_rig) fn travel(
        &self,
        rig: &SpeciesRig,
        phase: f32,
        weight: f32,
        pose: &mut [Transform],
    ) {
        if weight > 0. {
            let t = weight.min(1.);
            self.stride.sample(
                (phase / TAU).rem_euclid(1.),
                Boundary::Loop,
                t * t * (3. - 2. * t),
                &rig.joints,
                pose,
            );
        }
    }

    /// Resolve contact after turns and attention have moved the shoulders.
    /// Keep the aerial part of a hop or bound. Crawlers stay on the ground.
    pub(crate) fn land(&self, rig: &SpeciesRig, pose: &mut [Transform], matrices: &mut [Mat4]) {
        if rig.ground_vertices.is_empty() {
            return;
        }
        rig.skin_matrices_into(pose, matrices)
            .expect("field actor owns one matrix per joint");
        let floor = rig
            .ground_vertices
            .iter()
            .map(|&i| rig.skin_point(i, matrices).y)
            .fold(f32::INFINITY, f32::min);
        let offset = match self.gait {
            Gait::Slide => floor,
            Gait::Step => floor.min(0.025),
            _ => floor.min(0.),
        };
        pose[0].translation.y -= offset.clamp(-0.18, 0.18);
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
        self.travel(rig, phase, if fish { weight } else { weight * 0.70 }, pose);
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
