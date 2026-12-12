//! Veined foliage with a rolled edge and a continuous raised midrib.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{DARK, INK, LIGHT, Model, WHITE};

/// A tapered branch with a raised knuckle and longitudinal striations.
/// Sweep in depth so a flexed digit still seats in the palm at its base.
pub(super) fn branch(
    m: &mut Model,
    joint: usize,
    color: usize,
    from: [i32; 3],
    to: [i32; 3],
    [base, end, arch]: [i32; 3],
) {
    let a = Vec3::from_array(from.map(|x| x as f32));
    let b = Vec3::from_array(to.map(|x| x as f32));
    let d = b - a;
    let across = Vec3::new(d.y, -d.x, 0.).normalize();
    let bark = m.pigment(color);
    let seam = m.pigment(if color == DARK { LIGHT } else { DARK });
    m.surface(joint, "branch", [16, 16], |row, angle| {
        let t = row as f32 / 16.;
        let (f, x) = angle.sin_cos();
        let span = (PI * t).sin().max(0.);
        let ridge = (4. * angle + 2. * t).sin();
        let knot = (1. - 6. * (t - 0.56).abs()).max(0.);
        let radius = (base as f32 + (end - base) as f32 * t)
            * (4. * span).min(1.).sqrt()
            * (1. + 0.14 * knot + 0.08 * ridge);
        let p = a.lerp(b, t) + across * (radius * x) + Vec3::Z * (arch as f32 * span + f * radius);
        (
            p,
            bark.lerp(seam, 0.23 * (0.5 + 0.5 * ridge).powi(4) + 0.16 * knot),
        )
    });
}

/// Taper a curved mouth into the face at either end. The lower edge
/// follows the jaw joint during calls and battle expressions.
pub(super) fn mouth(m: &mut Model, [y, z]: [i32; 2], [width, drop]: [f32; 2]) {
    let lip = m.jaw([0, y, z - 3]);
    let ink = m.pigment(INK);
    m.surface(lip, "mouth", [12, 14], |row, a| {
        let t = row as f32 / 14.;
        let (front, across) = a.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.6);
        let p = Vec3::new(
            width * (2. * t - 1.),
            y as f32 - span * (drop + 1.45 * across) + 0.85 * t,
            z as f32 - 2. + span * (2.6 + 1.85 * front),
        );
        (p, ink)
    });
}

/// Sweep sections across the blade perpendicular to its axis. The tip can
/// curl toward either camera, and the midrib travels on both surfaces.
pub(super) fn blade(
    m: &mut Model,
    joint: usize,
    color: usize,
    from: [i32; 3],
    to: [i32; 3],
    [width, depth, curl]: [i32; 3],
) {
    let a = Vec3::from_array(from.map(|x| x as f32));
    let b = Vec3::from_array(to.map(|x| x as f32));
    let d = b - a;
    let across = Vec3::new(d.y, -d.x, 0.).normalize();
    let base = m.pigment(color);
    let vein = m.pigment(if color == DARK { LIGHT } else { WHITE });
    m.surface(joint, "blade", [24, 16], |row, angle| {
        let t = row as f32 / 16.;
        let (front, side) = angle.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.76);
        let rib = (1. - side.abs() * 5.).max(0.);
        let flute = (9. * side - 2. * t).cos();
        let z = curl as f32
            + depth as f32 * (front * (1. + 0.17 * rib) + 0.55 * side.abs() - 0.11 * flute);
        let point = a.lerp(b, t) + span * (across * width as f32 * side + Vec3::Z * z);
        let veins = (1. - 9. * (t - 0.35 * side.abs() - 0.25).rem_euclid(0.31)).max(0.);
        (point, base.lerp(vein, span * (0.47 * rib + 0.12 * veins)))
    });
}
