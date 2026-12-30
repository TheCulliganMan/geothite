//! Airborne spray at the foot of a modeled waterfall. The field's
//! existing mist slots carry a few soft clouds and faster, heavier drops.

use bevy::math::{Quat, Vec3};
use bevy::prelude::Transform;

pub(super) fn pose(
    slot: usize,
    anchor: Vec3,
    unit: f32,
    time: f32,
    camera: Quat,
) -> (Transform, bool) {
    let seed = (slot + 1) as f32 * 2.399963;
    let mist = slot % 4 == 1;
    let speed = if mist { 0.48 } else { 1.64 };
    let cycle = time * speed * (1. + 0.23 * seed.cos()) + seed;
    let phase = cycle.fract();
    // Each splash leaves the same stream of water at a slightly different
    // angle. Restart the flight only while both ends are invisible.
    let turn = seed + cycle.floor() * 1.76;
    let drift = (0.59 * turn).cos();
    let spread = seed.sin() * 0.24 + phase * 0.46 * turn.sin();
    let forward = 0.06 + phase * (0.91 + 0.38 * drift);
    let (rise, size) = if mist {
        let fade = (std::f32::consts::PI * phase).sin();
        let size = (1.53 + 1.1 * phase) * fade;
        (0.14 + phase * 1.04, Vec3::new(size, size * 0.68, 1.))
    } else {
        let arc = 4. * phase * (1. - phase);
        let rise = (0.62 + 0.31 * drift) * arc;
        let size = (0.38 + 0.08 * seed.sin()) * (2.1 * arc).min(1.);
        (rise, Vec3::new(size, size, 1.))
    };
    let transform = Transform {
        translation: anchor + Vec3::new(spread, rise, forward) * unit,
        rotation: camera * Quat::from_rotation_z(turn.sin() * phase),
        scale: size * unit,
    };
    (transform, mist)
}
