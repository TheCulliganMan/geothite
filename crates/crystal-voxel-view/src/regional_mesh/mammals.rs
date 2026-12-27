//! Mammals of the prairie, river banks and northern forests.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{HEAD, INK, LEFT_FOOT, LEFT_HIND, Model, Point, RIGHT_FOOT, RIGHT_HIND, WHITE};

mod burrows;
mod herds;
mod deer_authored;
mod starters;
mod woods;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    starters::sculpt(m, name)
        || herds::sculpt(m, name)
        || woods::sculpt(m, name)
        || burrows::sculpt(m, name)
}

// Front and rear paws follow the same side of the spine.
const LEGS: [(i32, usize, usize); 2] = [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)];

#[derive(Clone, Copy)]
enum Skull {
    Pouched,
    Lynx,
    Canine,
    Bear,
    Horned,
    Burrower,
}

/// A continuous brow, cheek and nape. Fit the temples between the existing
/// ears and pull back under the muzzle, leaving the front eye plane fixed.
fn head(m: &mut Model, shape: Skull, color: usize, center: Point, radii: Point) {
    let [origin, size] = [center, radii].map(|p| Vec3::from_array(p.map(|n| n as f32)));
    let fur = m.pigment(color);
    let [cheek, brow, taper, locks] = match shape {
        Skull::Pouched => [0.19, 0.04, 0.07, 0.025],
        Skull::Lynx => [0.16, 0.03, 0.16, 0.12],
        Skull::Canine => [0.09, 0.02, 0.21, 0.14],
        Skull::Bear => [0.13, 0.08, 0.04, 0.052],
        Skull::Horned => [0.04, 0.15, 0.17, 0.082],
        Skull::Burrower => [0.12, 0.06, 0.11, 0.04],
    };
    m.surface(HEAD, "cheek", [40, 26], |row, angle| {
        let (y, span) = (PI * (row as f32 / 26. - 0.5)).sin_cos();
        let (z, x) = angle.sin_cos();
        let jowl = (1. - (y + 0.32).powi(2) * 6.).max(0.).powi(2);
        let temple = (1. - (y - 0.42).powi(2) * 4.).max(0.);
        let mass = cheek * jowl + brow * temple - taper * y.min(0.).powi(2);
        let side = x.abs().powi(4);
        let comb = (0.5 + 0.5 * (19. * y + 3. * z).cos()).powi(2);
        let tufts = side * (1. - y * y) * (0.6 - y).clamp(0., 1.) * comb;
        let width = 1. + mass * x.abs() + locks * tufts;
        let curl = (1. + z) * 0.5;
        let p = Vec3::new(
            span * x * width,
            y - 0.46 * locks * tufts,
            span * z - 0.36 * mass * (1. - curl) - locks * tufts,
        );
        let shade = 0.12 * side * (1. - comb) * (1. - y.abs()) + 0.13 * y.min(0.).powi(2);
        let gloss = 0.05 * (0.5 * y + 0.5).powi(4) * (1. - side);
        (origin + size * p, (fur * (1. - shade)).lerp(Vec3::X, gloss))
    });
}

/// A continuous shoulder, knee or hock, and ankle. Rear legs flex back
/// at the hock, then sweep forward to a deeper thigh. The foot keeps the
/// original contact point and the skin still blends into the torso.
fn leg(
    m: &mut Model,
    joint: usize,
    coat: usize,
    top: Point,
    ankle: Point,
    [upper, lower]: [i32; 2],
) {
    let hip = Vec3::from_array(top.map(|i| i as f32));
    let pad = Vec3::from_array(ankle.map(|i| i as f32));
    let hind = matches!(joint, LEFT_HIND | RIGHT_HIND);
    let length = hip.y - pad.y;
    let pigment = m.pigment(coat);
    m.surface(joint, "leg", [16, 16], |i, angle| {
        let u = i as f32 / 16.;
        let t = ((u - 0.08) / 0.74).clamp(0., 1.);
        let (forward, x) = angle.sin_cos();
        let bend = (PI * t).sin().powi(2);
        let knee = (PI * 2. * t).sin();
        let gait = if hind { 0.14 } else { -0.055 };
        let mut center = pad.lerp(hip, t);
        center.z -= gait * length * knee;
        // The shoulder rolls into the flank over a quarter sphere.
        let cap = ((u - 0.8) * 5.).clamp(0., 1.);
        center.y += length * (u - 0.5) * 0.14 + upper as f32 * cap;
        let muscle = (PI * ((t - 0.28) / 0.9).clamp(0., 1.))
            .sin()
            .max(0.)
            .powi(2);
        let span = (10. * u).min(1.) * (1. - cap * cap).sqrt();
        let size = (lower as f32
            + (upper - lower) as f32 * t
            + upper as f32 * (0.2 * muscle - 0.10 * bend))
            * span;
        let p = center
            + Vec3::new(
                x,
                0.,
                forward * (1. + if hind { 0.34 } else { 0.1 } * muscle),
            ) * size;
        let inside = (-hip.x.signum() * x).max(0.);
        (p, pigment * (1. - 0.16 * inside * span))
    });
}

/// Three rounded digits overlap the pad, all on the same ankle.
fn paw(m: &mut Model, joint: usize, coat: usize, toes: usize, [x, z]: [i32; 2], width: i32) {
    let h = width * 2 / 3;
    m.ball(joint, coat, [x, h, z], [width, h, width + 2]);
    for digit in [-1, 0, 1] {
        m.ball(
            joint,
            toes,
            [
                x + digit * (width * 3 / 5),
                h * 2 / 3,
                z + width - digit * digit * 2,
            ],
            [width * 2 / 5, h * 2 / 3, width * 3 / 5],
        );
    }
}

/// White eye rims and an angled brow make the larger beasts look forward.
fn glare(m: &mut Model, [x, y, z]: Point, size: i32, brow: usize) {
    let (lid, _) = m.eye_joints(HEAD, y, size - 2);
    for s in [-1, 1] {
        m.tilt(
            lid,
            WHITE,
            [s * x, y, z],
            [size + 1, size - 1, size - 2],
            [0, 0, s * 24],
        );
        m.eye(HEAD, [s * (x - 1), y, z + size - 2], size - 2);
        m.brow(
            [s * x, y + size - 2, z + 1],
            brow,
            [size + 3, 3, size - 2],
            s * 25,
        );
    }
}

fn nose(m: &mut Model, [y, z]: [i32; 2], width: i32) {
    // A triangular leather with a broad top and a rounded lower point.
    let black = m.pigment(INK);
    let r = width as f32;
    m.surface(HEAD, "nose", [16, 10], |i, a| {
        let t = i as f32 / 10.;
        let (up, rim) = (PI * (t - 0.5)).sin_cos();
        let (front, x) = a.sin_cos();
        let w = (0.92 + 0.34 * up) * rim;
        let point = Vec3::new(x * w, 0.7 * up, 0.68 * rim * front + 0.08 * up) * r
            + Vec3::new(0., y as f32, z as f32);
        (point, black)
    });
    m.ball(
        HEAD,
        WHITE,
        [-width / 3, y + 1, z + width * 2 / 3],
        [2, 1, 1],
    );
}

// A lock of fur or a quill with a continuous swept silhouette. Choose the
// width axis across the plane of the bend so it never flips along the arc.
fn plume(
    m: &mut Model,
    joint: usize,
    colors: [usize; 2],
    path: [Point; 4],
    radii: [i32; 2],
    axis: Vec3,
) {
    let [start, a, b, end] = path.map(|p| Vec3::from_array(p.map(|v| v as f32)));
    let [base, tip] = colors.map(|i| m.pigment(i));
    let [w, d] = radii.map(|v| v as f32);
    m.surface(joint, "plume", [16, 16], |row, angle| {
        let t = row as f32 / 16.;
        let mid = a.lerp(b, t);
        let lo = start.lerp(a, t).lerp(mid, t);
        let hi = mid.lerp(b.lerp(end, t), t);
        let tangent = (hi - lo).normalize();
        let normal = axis.cross(tangent).normalize();
        let across = tangent.cross(normal);
        let (z, x) = angle.sin_cos();
        let radius = (PI * t).sin().max(0.).powf(0.69) * (1.18 - 0.50 * t);
        let ridge = (1. - x.abs() * 3.).max(0.);
        let p = lo.lerp(hi, t) + radius * (across * x * w + normal * z * d * (0.94 + 0.15 * ridge));
        let mask = ((t - 0.46) * 6. + ridge * 0.38).clamp(0., 1.);
        (p, base.lerp(tip, mask) * (0.91 + 0.09 * ridge))
    });
}

/// Paint a continuous coat in local coordinates so markings stay on the
/// skin through twists and do not protrude beyond the curved silhouette.
fn coat(m: &mut Model, joint: usize, center: Point, radii: Point, pattern: impl Fn(Vec3) -> Vec3) {
    let [origin, scale] = [center, radii].map(|p| Vec3::from_array(p.map(|v| v as f32)));
    m.surface(joint, "coat", [48, 28], |i, a| {
        let (r, h) = (PI * i as f32 / 28.).sin_cos();
        let (z, x) = a.sin_cos();
        let p = Vec3::new(r * x, -h, r * z);
        // On deer and moose, taper the jaw behind the long muzzle. Leave
        // the blaze in the same coordinates as the original painted hide.
        let mut shape = p;
        if joint == HEAD {
            shape.x *= 1. + 0.20 * p.y * (1. - p.y);
            shape.z += 0.16 * p.y.min(0.).powi(2) - 0.08 * p.y.max(0.).powi(2);
        }
        (origin + shape * scale, pattern(p))
    });
}

// The chin swings from the back of the muzzle. A curved lip stays
// recessed under the nose at rest and descends when the jaw opens.
fn chin(m: &mut Model, color: usize, [y, z]: [i32; 2], w: i32) {
    let jaw = m.jaw([0, y, z - w]);
    m.ball(jaw, color, [0, y - 2, z - w + 1], [w, w / 2 + 1, w]);
    let lip = m.pigment(INK);
    m.surface(jaw, "lip", [10, 14], |i, a| {
        let t = i as f32 / 14.;
        let x = 2. * t - 1.;
        let (front, across) = a.sin_cos();
        let r = (1. - x * x).sqrt();
        let p = Vec3::new(
            x * w as f32,
            y as f32 + 3.5 * x * x - 1.15 * across * r,
            z as f32 - 0.65 - 4. * x * x + 2.35 * front * r,
        );
        (p, lip)
    });
    m.ball(jaw, color, [0, y - 2, z - 2], [w - 2, 2, 3]);
}

// Whiskers fan out from a shared cheek pad. Their tips sweep back
// towards the ears and the lower row grazes the curve of the jaw.
fn whiskers(m: &mut Model, color: usize, [x, y, z]: Point, length: i32) {
    for s in [-1, 1] {
        for row in [-1, 1] {
            let start = [s * x, y + row, z];
            let end = [s * (x + length), y + row * (2 + length / 5), z - 6];
            m.taper(HEAD, color, start, end, 1, 0);
        }
    }
}
