//! Tapered, curved volumes used for hair, brows, hat piping and ornamental details.
pub(super) use super::super::surface::pigment;
use super::{Figure, H, Vec3, v};
use std::f32::consts::TAU;

pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |s: u32| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        ((x + (y - x) * t).round().clamp(0., 255.) as u32) << s
    };
    channel(16) | channel(8) | channel(0)
}

pub(super) fn vertex(m: &mut Figure, p: Vec3, n: Vec3, color: [f32; 4]) {
    m.positions.push(p.to_array());
    m.normals.push(n.to_array());
    m.colors.push(color);
    m.joints.push([H, 0, 0, 0]);
    m.weights.push([1., 0., 0., 0.]);
}

// Cross sections follow the curve's tangent. The transported frame keeps a
// lock flat against the temple even where its tangent reaches the camera.
pub(super) fn sweep(
    m: &mut Figure,
    c: u32,
    path: [Vec3; 3],
    radii: [f32; 3],
    depth: f32,
    front: Vec3,
) {
    let [a, b, end] = path;
    let start = m.positions.len() as u32;
    let sections = if radii[1] > 0.055 { 9 } else { 6 };
    let steps = if radii[1] > 0.055 { 8 } else { 6 };
    let mut z = front;
    let hair = depth < 0.95;
    let light = mix(c, 0xffebd7, if hair { 0.33 } else { 0. });
    let shadow = mix(c, 0x170f2e, if hair { 0.44 } else { 0. });
    for j in 0..=steps {
        let t = j as f32 / steps as f32;
        let u = 1. - t;
        let p = a * (u * u) + b * (2. * u * t) + end * (t * t);
        let axis = ((b - a) * u + (end - b) * t).normalize_or(Vec3::Y);
        let x = axis.cross(z).normalize_or(axis.any_orthonormal_vector());
        z = x.cross(axis).normalize();
        let [from, mid, to] = radii;
        let radius = from * u * u + mid * 2. * u * t + to * t * t;
        for i in 0..sections {
            let (s, k) = (TAU * i as f32 / sections as f32).sin_cos();
            let position = p + radius * (s * x + z * (depth * k));
            let end_normal = if j == 0 {
                -0.45
            } else if j == steps {
                0.75
            } else {
                0.
            };
            let normal = (x * s + z * (k / depth) + axis * end_normal).normalize();
            let color = if hair {
                // A satin band travels across the curvature of a lock.
                // Fade it into the shadow at the root and the tapered tip.
                let face = k.max(0.);
                let band = (1. - ((t - 0.46 - 0.092 * s) * 4.7).powi(2)).max(0.);
                let value = (0.48 + 0.45 * k - 0.18 * s - 0.32 * u.powi(3)).clamp(0., 1.);
                let sheen = 0.63 * face.powi(3) * band * band;
                mix(mix(shadow, c, value), light, sheen)
            } else {
                c
            };
            vertex(m, position, normal, pigment(color));
            if j < steps {
                let lo = start + j * sections;
                let a = lo + i;
                let b = lo + (i + 1) % sections;
                m.indices
                    .extend([a, b, a + sections, b, b + sections, a + sections]);
            }
        }
    }
    let finish = start + steps * sections;
    for i in 1..sections - 1 {
        m.indices.extend([
            start,
            start + i + 1,
            start + i,
            finish,
            finish + i,
            finish + i + 1,
        ]);
    }
}
pub(super) fn arc(m: &mut Figure, c: u32, points: [Vec3; 3], r: f32) {
    sweep(m, c, points, [r, r, r], 1., Vec3::Z);
}
// The flattened crest has a short bevel, a broad light-facing plane and
// a dark narrow return along its leading edge. The reflected band is
// painted on the crest itself so it follows the curl through a full turn.
pub(super) fn lock(m: &mut Figure, c: u32, points: [Vec3; 3], width: f32) {
    const PROFILE: [[f32; 3]; 14] = [
        // width, depth, light
        [0., 1., 0.99],
        [0.32, 0.89, 0.85],
        [0.65, 0.68, 0.68],
        [0.908, 0.34, 0.34],
        [1., 0., 0.04],
        [0.86, -0.35, 0.32],
        [0.53, -0.69, 0.46],
        [-0.09, -0.83, 0.55],
        [-0.69, -0.57, 0.46],
        [-1., -0.03, 0.13],
        [-0.92, 0.31, 0.45],
        [-0.70, 0.65, 0.82],
        [-0.49, 0.83, 0.96],
        [-0.20, 0.93, 0.89],
    ];
    const N: u32 = PROFILE.len() as u32;
    let [a, b, end] = points;
    let mut z = if a.z < -0.09 && end.z < -0.35 {
        -Vec3::Z
    } else {
        Vec3::Z
    };
    let first = m.positions.len() as u32;
    let steps = if width < 0.108 { 6 } else { 8 };
    let dark = mix(c, 0x100f25, 0.71);
    let light = mix(
        c,
        if c & 255 > c >> 16 {
            0xb5d8ff
        } else {
            0xffdfa8
        },
        0.49,
    );
    let backwards = end.z < a.z && end.y > a.y;
    let span = (b - a).length() + (end - b).length();
    for j in 0..=steps {
        let t = j as f32 / steps as f32;
        let u = 1. - t;
        let p = a * u * u + 2. * b * t * u + end * t * t;
        let axis = ((b - a) * u + (end - b) * t).normalize_or(Vec3::Y);
        let x = axis.cross(z).normalize_or(axis.any_orthonormal_vector());
        z = x.cross(axis).normalize();
        // The roots merge with the skull. The silhouette thins into a
        // point before the tip and bends opposite the root's direction.
        let r = width * (0.54 * u * u + 3.12 * t * u + 0.014 * t * t);
        let taper = (width * (3.12 * t - 1.04) / span.max(0.1)).clamp(-0.6, 0.85);
        let depth = if backwards { 0.72 } else { 0.58 };
        for (i, [s, k, base]) in PROFILE.iter().copied().enumerate() {
            let q = p + r * (x * s + z * (k * depth));
            let n = (x * s + z * (k / depth) + axis * taper).normalize();
            let tone = (base - 0.19 * (2. * t - 0.94).powi(2)).clamp(0., 1.);
            let color = mix(dark, c, tone);
            // Stagger the reflected band and split it into a large fleck
            // and a sliver. Both highlights narrow into each lock.
            let band = if end.x < 0. { 3 } else { 4 };
            let shine = match (i, j) {
                (12, j) if j == band => 0.91,
                (11 | 13, j) if j == band => 0.36,
                (12, j) if j == band + 1 => 0.24,
                (1, j) if j == band + 1 => 0.53,
                (0, j) if j == band + 1 => 0.19,
                _ => 0.,
            };
            let glint = if width < 0.108 || span < 0.32 {
                shine * 0.32
            } else {
                shine
            };
            vertex(m, q, n, pigment(mix(color, light, glint)));
            if j < steps {
                let lo = first + j * N;
                let a = lo + i as u32;
                let b = lo + (i as u32 + 1) % N;
                m.indices.extend([a, b, a + N, b, b + N, a + N]);
            }
        }
    }
    let last = first + steps * N;
    for i in 1..N - 1 {
        m.indices.extend([
            first,
            first + i + 1,
            first + i,
            last,
            last + i,
            last + i + 1,
        ]);
    }
}
pub(super) fn side(s: f32, xyz: [[f32; 3]; 3]) -> [Vec3; 3] {
    xyz.map(|[x, y, z]| v(s * x, y, z))
}
