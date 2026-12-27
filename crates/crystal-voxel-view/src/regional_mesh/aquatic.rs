//! Models of the lakes, wetlands and fossil beds. The slender fish sweep
//! their tail to the right of the body so the fork reads from both cameras.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    HEAD, INK, LEFT, LEFT_FOOT, LEFT_HIND, Model, Point, RIGHT, RIGHT_FOOT, RIGHT_HIND, WHITE,
};

mod fish;
mod pike_authored;
mod invertebrates;
mod paddlefish_authored;
mod whitefish_authored;
mod burbot_authored;
mod jiglet_authored;
mod rondive_authored;
mod serpents;
mod riff_authored;
mod wetlands;
mod trout_authored;

const SIDES: [(i32, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_FOOT, LEFT_HIND),
    (1, RIGHT, RIGHT_FOOT, RIGHT_HIND),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    fish::sculpt(m, name)
        || invertebrates::sculpt(m, name)
        || serpents::sculpt(m, name)
        || wetlands::sculpt(m, name)
}

fn point(p: Point) -> Vec3 {
    Vec3::from_array(p.map(|n| n as f32))
}

/// A curved lower jaw rooted at the two corners of the mouth. The dark
/// inner surface rolls into a paler lip, and recesses towards each cheek.
fn mouth(
    m: &mut Model,
    color: usize,
    [y, z]: [i32; 2],
    width: i32,
    depth: i32,
    curl: i32,
) -> usize {
    let hinge = m.jaw([0, y, z - depth]);
    let [skin, ink] = [color, INK].map(|i| m.pigment(i));
    let thick = (width as f32 * 0.32).clamp(2.7, 6.);
    m.surface(hinge, "lip", [24, 24], |row, theta| {
        let (r, x) = (PI * row as f32 / 24.).sin_cos();
        let (front, up) = theta.sin_cos();
        let arc = x * x;
        let p = Vec3::new(
            x * width as f32,
            y as f32 + curl as f32 * arc + thick * (up - 0.24) * r,
            z as f32 - depth as f32 * (0.53 + arc * 0.42 - 0.53 * front * r),
        );
        let dark = ((up - 0.04) * 5.).clamp(0., 1.);
        (p, skin.lerp(ink, dark))
    });
    hinge
}

/// Wrap markings around a continuous skin. Coordinates run from tail to nose
/// along Z so the pattern follows the local contour on both flanks.
fn mantle(m: &mut Model, joint: usize, center: Point, size: Point, paint: impl Fn(Vec3) -> Vec3) {
    let origin = point(center);
    let radii = point(size);
    m.surface(joint, "mantle", [40, 32], |row, angle| {
        let (r, axial) = (PI * row as f32 / 32.).sin_cos();
        let (down, side) = angle.sin_cos();
        let local = Vec3::new(side * r, -down * r, -axial);
        (origin + local * radii, paint(local))
    });
}

/// Sweep a rounded tube along a path. The reference normal must stay
/// transverse to the tangent. The profile takes the path parameter and
/// the facing across the tube so bands can turn around it continuously.
fn sweep(
    m: &mut Model,
    joint: usize,
    normal: Vec3,
    steps: u32,
    path: impl Fn(f32) -> Vec3,
    profile: impl Fn(f32, f32) -> (f32, Vec3),
) {
    m.surface(joint, "coil", [16, steps + 4], |row, angle| {
        let t = ((row as f32 - 2.) / steps as f32).clamp(0., 1.);
        let axis = (path((t + 0.002).min(1.)) - path((t - 0.002).max(0.))).normalize();
        let across = axis.cross(normal).normalize();
        let (z, x) = angle.sin_cos();
        let (radius, paint) = profile(t, z);
        let cap = (row as f32 - 2. - t * steps as f32) * PI / 4.;
        let section = across * x + across.cross(axis) * z;
        (
            path(t) + radius * (section * cap.cos() + axis * cap.sin()),
            paint,
        )
    });
}

/// Round the joins of curved appendages such as barbels and shell lips.
fn curve(m: &mut Model, joint: usize, color: usize, radius: i32, path: &[Point]) {
    if let Some(&first) = path.first()
        && path.last() != Some(&first)
    {
        m.ball(joint, color, first, [radius; 3]);
    }
    for segment in path.windows(2) {
        m.taper(joint, color, segment[0], segment[1], radius, radius);
        m.ball(joint, color, segment[1], [radius; 3]);
    }
}

/// Pale sclera around an expressive pair of forward-looking eyes.
fn eyes(m: &mut Model, [y, z]: [i32; 2], spacing: i32, size: i32) {
    let (lid, _) = m.eye_joints(HEAD, y, size - 1);
    m.pair(lid, WHITE, [spacing, y, z], [size, size + 1, size - 1]);
    m.eyes(HEAD, [0, y, z + size - 2], spacing, size - 1);
}
