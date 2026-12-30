//! Playback of the four Minnesota studio takes. Authoring time stays in
//! the model, battle time comes from the cue, and travel follows distance.

use std::ops::Range;

use bevy::prelude::{Quat, Transform, Vec3};

use super::{Clip, Joint};
use crate::regional_species::Gait;

#[cfg(not(target_arch = "wasm32"))]
#[path = "studio_skin/read.rs"]
mod read;

#[path = "studio_skin/contour.rs"]
mod contour;

#[cfg(not(target_arch = "wasm32"))]
#[path = "studio_skin/curvature.rs"]
mod curvature;

#[path = "studio_skin/curves.rs"]
mod curves;

#[path = "studio_skin/locomotion.rs"]
mod locomotion;

#[path = "studio_skin/footfalls.rs"]
mod footfalls;

use curves::Boundary;

#[cfg(not(target_arch = "wasm32"))]
pub(super) use read::figure;

type Bounds = (Vec3, Vec3);

#[derive(Clone, Debug, Default)]
struct Track {
    positions: Vec<Vec3>,
    rotations: Vec<Quat>,
    scales: Vec<Vec3>,
}

#[derive(Clone, Debug)]
struct Take {
    last: usize,
    tracks: Vec<Track>,
}

/// Independent local pivots. A single-piece figure can lean toward a
/// visitor, but only a sculpt with a neck can turn its head separately.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Focus {
    body: usize,
    head: Option<usize>,
    pub(crate) height: f32,
}

impl Focus {
    pub(crate) fn greet(&self, pose: &mut [Transform], rotation: Quat, listen: f32) {
        let glance = rotation * Quat::from_rotation_x(-0.035 * listen);
        let (joint, turn) = match self.head {
            Some(head) => (head, glance),
            None => (self.body, Quat::IDENTITY.slerp(glance, 0.29)),
        };
        pose[joint].rotation = (turn * pose[joint].rotation).normalize();
    }

    /// Tilt around the animated body pivot and steady a separate neck.
    pub(crate) fn bank(&self, pose: &mut [Transform], chest: Quat, level: Quat) {
        pose[self.body].rotation = (chest * pose[self.body].rotation).normalize();
        if let Some(head) = self.head {
            pose[head].rotation = (level * pose[head].rotation).normalize();
        }
    }

    fn corner(&self, pose: &mut [Transform], lead: f32, stride: f32) {
        let bank = -lead * stride * 0.12;
        let chest = Quat::from_rotation_y(lead * 0.17) * Quat::from_rotation_z(bank);
        let turn = Quat::from_rotation_y(lead * 0.43) * Quat::from_rotation_z(-bank * 0.7);
        self.bank(pose, chest, turn);
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Performance {
    cues: [Take; 3],
    stride: Take,
    footfalls: Option<footfalls::Footfalls>,
    gait: Gait,
    paws: Vec<usize>,
    /// Fore/hind and left/right ownership for each low skin sample.
    contact_groups: Vec<Option<u8>>,
    pub(crate) focus: Focus,
    /// Front and reverse portrait rotations in radians, each [yaw, pitch].
    pub(crate) portrait: [[f32; 2]; 2],
    pub(super) idle: Bounds,
    pub(super) regions: Vec<Bounds>,
    pub(super) moving: Bounds,
    pub(crate) spray: Option<[usize; 6]>,
    ink_widths: Vec<u16>,
    supports: Vec<Range<usize>>,
}

impl Performance {
    /// Whether the authored trunk or an attached shell carries the rider.
    pub(crate) fn carries(&self, vertex: usize) -> bool {
        self.supports.iter().any(|part| part.contains(&vertex))
    }

    pub(super) fn cue(&self, clip: Clip, phase: f32, joints: &[Joint], pose: &mut [Transform]) {
        let boundary = match clip {
            Clip::Idle => Boundary::Loop,
            Clip::Attack | Clip::Hit => Boundary::Rest,
        };
        self.cues[clip.index()].sample(phase, boundary, 1., joints, pose);
    }
}

/// Transfer the two authored chromatic inks in perceptual space. White
/// glints and black linework keep their own tone. Always start with the
/// immutable sculpture, even when repainting an existing GPU upload.
pub(super) fn repaint(
    base: &[[f32; 4]],
    normal: [[u8; 3]; 4],
    appearance: [[u8; 3]; 4],
    colors: &mut [[f32; 4]],
) {
    if normal == appearance {
        colors.copy_from_slice(base);
        return;
    }
    let pigment = |rgb: [u8; 3]| {
        Vec3::from_array(rgb.map(|v| crate::pokemon_appearance::linear(v).sqrt()))
    };
    let [_, light, dark, _] = normal.map(pigment);
    let [_, new_light, new_dark, _] = appearance.map(pigment);
    let axis = light - dark;
    let length = axis.length_squared().max(0.0001);
    for (&original, out) in base.iter().zip(colors) {
        let [r, g, b, a] = original;
        let paint = Vec3::new(r.sqrt(), g.sqrt(), b.sqrt());
        let t = ((paint - dark).dot(axis) / length).clamp(0., 1.);
        let from = dark.lerp(light, t);
        let to = new_dark.lerp(new_light, t);
        let ink = ((paint.max_element() - 0.075) * 4.2).clamp(0., 1.);
        let white = ((1. - paint.min_element()) * 4.5).clamp(0., 1.);
        let affinity = 1. / (1. + 1.25 * paint.distance_squared(from));
        let lifted = (to + 0.65 * (paint - from)).clamp(Vec3::ZERO, Vec3::ONE);
        let result = paint.lerp(lifted, ink * white * affinity);
        *out = (result * result).extend(a).to_array();
    }
}
