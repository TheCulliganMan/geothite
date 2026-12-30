//! Timing for four supporting legs in a Minnesota studio take.
//! The take contains two strides. Its ends ease to the portrait, including
//! a planted paw where the first stride crosses its highest point. Use the
//! complete middle stride for the legs and retain the full take elsewhere.

use bevy::prelude::{Mat4, Transform, Vec3};

use super::Performance;
#[cfg(not(target_arch = "wasm32"))]
use super::{Joint, Take};
use crate::species_rig::SpeciesRig;

/// Left fore, right fore, left hind, right hind. A bent leg can include
/// several skin controls attached directly to the trunk.
#[derive(Clone, Debug)]
pub(super) struct Footfalls {
    pub(super) legs: Vec<Option<u8>>,
    apex: [f32; 4],
    // Each entry is a direct child of the trunk. A paw inherits the full
    // correction, while the top of the same leg stays at its shoulder.
    roots: Vec<(usize, u8, f32)>,
}

fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Match the change in contact timing to the change in stride frequency.
pub(super) fn gallop(speed: f32) -> f32 {
    ease((speed - 8.) / 5.)
}

impl Footfalls {
    /// Associate each paw with its own children and nearby flexible leg
    /// sections. Only retime a take with four distinct, lifting supports.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn from_skin(
        joints: &[Joint],
        body: usize,
        paws: &[usize],
        stride: &Take,
        positions: &[[f32; 3]],
        indices: &[[u16; 4]],
        weights: &[[f32; 4]],
    ) -> Option<Self> {
        let mut legs = vec![None; joints.len()];
        let mut anchors = [None; 4];
        let mut roots = Vec::new();
        for &paw in paws {
            let p = joints[paw].bind.translation;
            let group = u8::from(p.x > 0.) + 2 * u8::from(p.z < 0.);
            let point = joints[paw].inverse_bind.inverse().w_axis.truncate();
            anchors[usize::from(group)] = Some(point);
            legs[paw] = Some(group);
            roots.push((paw, group, 1.));
        }
        let [Some(a), Some(b), Some(c), Some(d)] = anchors else { return None };
        let anchors = [a, b, c, d];
        let mut lift = [0.; 4];
        let mut apex = [0.; 4];
        for (i, joint) in joints.iter().enumerate() {
            if let Some(parent) = joint.parent {
                legs[i] = legs[i].or(legs[parent]);
            }
            let Some(group) = legs[i].map(usize::from) else { continue };
            let keys = &stride.tracks[i].positions;
            if keys.is_empty() {
                continue;
            }
            let low = keys[8..24].iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
            for (frame, p) in keys[8..24].iter().enumerate() {
                if p.y - low > lift[group] {
                    lift[group] = p.y - low;
                    apex[group] = frame as f32 / 16.;
                }
            }
        }
        if lift.iter().any(|&h| h < 0.035) {
            return None;
        }
        // A paw and its upper leg may have different parents. Assign
        // independent flex controls by their weighted patch on the sculpt,
        // never by the control order of a particular model.
        let mut patches = vec![(Vec3::ZERO, 0.); joints.len()];
        for ((&position, ids), amounts) in positions.iter().zip(indices).zip(weights) {
            for (&id, &weight) in ids.iter().zip(amounts) {
                if weight > 0. {
                    let (sum, mass) = &mut patches[usize::from(id)];
                    *sum += Vec3::from_array(position) * weight;
                    *mass += weight;
                }
            }
        }
        for (i, (sum, mass)) in patches.into_iter().enumerate() {
            if mass == 0.
                || joints[i].parent != Some(body)
                || !joints[i].name.contains("/flex/")
                || legs[i].is_some()
            {
                continue;
            }
            let p = sum / mass;
            if p.y > 0.39 || p.x.abs() < 0.035 {
                continue;
            }
            let mut nearest = 0.23_f32.powi(2);
            for (group, &anchor) in anchors.iter().enumerate() {
                let distance = (anchor - p).with_y(0.).length_squared();
                if distance < nearest && anchor.x * p.x > 0. {
                    nearest = distance;
                    legs[i] = Some(group as u8);
                }
            }
            if let Some(group) = legs[i] {
                let height = p.y - anchors[usize::from(group)].y;
                let reach = ((0.32 - height) / 0.26).clamp(0., 1.);
                roots.push((i, group, reach));
            }
        }
        Some(Self { legs, apex, roots })
    }

    /// The middle step runs from frame 8 to 24. Keep the original diagonal
    /// trot at ordinary trail speed. Vary the timing around each paw's own
    /// peak so a change of pace never starts a second clock.
    pub(super) fn phases(&self, cycle: f32, speed: f32) -> [f32; 4] {
        // The controller covers a square in eight ticks on foot and four
        // at a run. Slow analog travel spreads the diagonals into four
        // contacts. At a run the forefeet and hindfeet land in succession.
        let walk = 1. - ease((speed - 2.) / 4.);
        let gallop = gallop(speed);
        std::array::from_fn(|i| {
            let end = if i < 2 { 1. } else { -1. };
            let side = if i % 2 == 0 { 1. } else { -1. };
            let shift = 0.125 * end * walk + 0.15 * side * gallop;
            let apex = self.apex[i];
            let x = (cycle * 2. + shift - apex).rem_euclid(1.) - 0.5;
            // Slow down through suspension at a gallop and shorten it at
            // a walk. Both sides meet at stance with the same velocity.
            let warp = (0.65 * gallop - 0.24 * walk) * (4. * x * x - 1.);
            (apex + x * (1. + warp)).rem_euclid(1.)
        })
    }
}

impl Performance {
    /// Only fitted four-footed figures have independent lower leg controls.
    pub(crate) fn has_footfalls(&self) -> bool {
        self.footfalls.is_some()
    }

    /// Translate the leg under its moving parent. Reuse the matrix that
    /// located the pad, including all nonuniform stretches in the take.
    pub(crate) fn anchor(
        &self,
        rig: &SpeciesRig,
        pose: &mut [Transform],
        matrices: &[Mat4],
        pads: &mut [Option<Vec3>; 4],
        shifts: [Vec3; 4],
    ) {
        let Some(feet) = &self.footfalls else { return };
        if shifts == [Vec3::ZERO; 4] {
            return;
        }
        let body = self.focus.body;
        if matrices[body].determinant().abs() < 1e-6 {
            return;
        }
        let inverse = rig.joints[body].inverse_bind * matrices[body].inverse();
        let local = shifts.map(|v| inverse.transform_vector3(v));
        for &(joint, leg, reach) in &feet.roots {
            pose[joint].translation += local[usize::from(leg)] * reach;
        }
        for (pad, shift) in pads.iter_mut().zip(shifts) {
            if let Some(center) = pad {
                *center += shift;
            }
        }
    }
}
