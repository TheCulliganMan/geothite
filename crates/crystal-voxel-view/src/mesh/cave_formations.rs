//! Solid wall details. Units are eight-pixel source cells, before the
//! active view's scale. The back of each fitting intersects the wall.
use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::cave_landmarks::Feature;
use super::{SurfaceMeshData, modeled_interiors};

pub(super) fn face(out: &mut SurfaceMeshData, points: [Vec3; 3], color: Vec3) {
    let [a, b, c] = points;
    let normal = (b - a).cross(c - a).normalize();
    let shade = 0.80 + 0.24 * normal.y + 0.16 * normal.z - 0.22 * normal.x;
    let first = out.positions.len() as u32;
    out.positions.extend(points.map(|p| p.to_array()));
    out.normals.extend([normal.to_array(); 3]);
    out.colors
        .extend([(shade * color).extend(1.).to_array(); 3]);
    out.uvs.extend([[0.; 2]; 3]);
    out.indices.extend([first, first + 1, first + 2]);
}

// Faceted crystal with an oblique point. The cold formations hang downward
// with the wider, cloudy end embedded in the glacier.
fn crystal(out: &mut SurfaceMeshData, base: Vec3, axis: Vec3, radius: f32, tint: Vec3) {
    let side = axis.normalize().cross(Vec3::Z).normalize();
    let across = axis.normalize().cross(side);
    let ring = |i: usize| {
        let (s, c) = (TAU * i as f32 / 6.).sin_cos();
        (side * c + across * s) * radius
    };
    for (i, strength) in [0.55, 0.83, 1.1, 0.70, 0.57, 0.97].into_iter().enumerate() {
        let a = ring(i);
        let b = ring(i + 1);
        let lower = base + a;
        let right = base + b;
        let shoulder = base + axis * 0.69;
        let upper = shoulder + a * 0.74;
        let next = shoulder + b * 0.74;
        let tone = tint * strength;
        face(out, [lower, right, next], tone * 0.82);
        face(out, [lower, next, upper], tone);
        face(
            out,
            [upper, next, base + axis],
            tone * 1.4 + Vec3::splat(0.42),
        );
        face(out, [right, lower, base], tint * 0.4);
    }
}

// A bracket fungus grows in overlapping fans. The pale growing edge and
// radial gills are visible from different elevations of the orbit camera.
fn bracket(out: &mut SurfaceMeshData, root: Vec3, size: f32, tint: Vec3) {
    let rim = |i: usize| {
        let (s, c) = (TAU * i as f32 / 20.).sin_cos();
        Vec3::new(
            c,
            s * 0.12 + if i.is_multiple_of(2) { 0.03 } else { 0. },
            s * 0.84,
        ) * size
    };
    for i in 0..10 {
        let a = root + rim(i);
        let b = root + rim(i + 1);
        let down = Vec3::Y * (0.09 * size);
        let vein = if i.is_multiple_of(2) { 0.55 } else { 0.68 };
        face(out, [root + down * 3., b, a], tint * vein);
        face(out, [a, b, b - down], tint * 1.7 + Vec3::splat(0.35));
        face(out, [a, b - down, a - down], tint * 1.7 + Vec3::splat(0.35));
        face(
            out,
            [root - down * 1.8, a - down, b - down],
            tint * (1.7 - vein),
        );
    }
}

fn lantern(out: &mut SurfaceMeshData, center: Vec3, tint: Vec3) {
    let mut part = |offset: Vec3, extent: Vec3, color: Vec3| {
        let low = center + offset - extent;
        let high = center + offset + extent;
        modeled_interiors::architecture_box(
            out,
            [low.x, high.x, low.y, high.y, low.z, high.z],
            color.to_array(),
        );
    };
    let iron = Vec3::new(0.07, 0.09, 0.145);
    let brass = Vec3::new(0.62, 0.29, 0.07);
    part(-Vec3::Z * 0.65, Vec3::new(0.34, 0.63, 0.51), iron);
    part(
        Vec3::ZERO,
        Vec3::new(0.25, 0.38, 0.22),
        tint * 2.6 + Vec3::splat(0.42),
    );
    for sign in [-1., 1.] {
        part(Vec3::Y * sign * 0.43, Vec3::new(0.36, 0.075, 0.31), brass);
        part(
            Vec3::new(sign * 0.23, 0., 0.22),
            Vec3::new(0.032, 0.39, 0.035),
            iron,
        );
    }
    part(Vec3::Y * 0.58, Vec3::new(0.46, 0.09, 0.41), iron);
    part(Vec3::Z * 0.23, Vec3::new(0.26, 0.03, 0.03), iron);
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    anchor: Vec3,
    unit: f32,
    feature: Feature,
    light: Vec3,
    seed: f32,
) -> Vec3 {
    let start = out.positions.len();
    let center = match feature {
        Feature::Calcite => {
            let base = anchor + Vec3::new(0., 0.14, 0.13);
            for (x, lean, height, radius) in [
                (-0.64, -0.56, 1.9, 0.28),
                (0.62, 0.55, 2.45, 0.32),
                (-0.18, seed - 0.56, 3.0 + seed, 0.46),
                (0.3, 0.25, 1.6, 0.24),
            ] {
                crystal(
                    out,
                    base + Vec3::X * x,
                    Vec3::new(lean, height, 0.44),
                    radius,
                    light,
                );
            }
            base + Vec3::new(0., 1.85, 0.55)
        }
        Feature::Ice => {
            for i in 0..7 {
                let phase = (seed + i as f32 * 0.41).fract();
                let root = anchor + Vec3::new(i as f32 * 0.53 - 1.59, 4.29, 0.);
                crystal(
                    out,
                    root,
                    Vec3::new(0.14 - phase * 0.3, -1.5 - phase * 2., 0.55),
                    0.24 + phase * 0.18,
                    light.lerp(Vec3::new(0.26, 0.52, 1.), phase),
                );
            }
            anchor + Vec3::new(0., 2.65, 0.34)
        }
        Feature::Fungus => {
            for (x, h, r) in [
                (-0.91, 1.45, 0.71),
                (0.85, 1.9, 0.82),
                (-0.21, 2.44, 1.05),
                (0.58, 3.06, 0.54),
                (-0.62, 3.5, 0.42),
            ] {
                bracket(out, anchor + Vec3::new(x, h + seed * 0.42, 0.06), r, light);
            }
            anchor + Vec3::new(0., 2.25, 0.62)
        }
        Feature::Lantern => {
            let bulb = anchor + Vec3::new(0., 2.67, 0.49);
            lantern(out, bulb, light);
            bulb
        }
    };
    for p in &mut out.positions[start..] {
        *p = p.map(|v| v * unit);
    }
    out.cutaway_ranges.push(start..out.positions.len());
    center
}
