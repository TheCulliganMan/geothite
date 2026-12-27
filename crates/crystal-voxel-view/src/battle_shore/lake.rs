//! Shallow turquoise at the shoal, dark submerged forest against the far
//! bank. Fixed pigments and moving facets share one horizontal waterline.

use std::f32::consts::TAU;

use bevy::prelude::{Transform, Vec3};

use super::{BACK, RIGHT, SurfaceMeshData, point, sample, triangle};

// The distant water must cover the full fallback camera frustum, not end
// at the small playable shore. This is render-only; all support geometry
// and original waterline/shoal distances stay unchanged.
pub(super) const HORIZON_RADIUS: f32 = 144.;

pub(super) fn water(mesh: &mut SurfaceMeshData) {
    const SECTORS: u32 = 64;
    let start = mesh.positions.len() as u32;
    // Use shared vertices across rings for a continuous depth gradient.
    let bands = [
        (4.65, 0., [0.24, 0.52, 0.51]),
        (5.62, 0.17, [0.11, 0.45, 0.47]),
        (6.46, 0.52, [0.052, 0.31, 0.36]),
        (7.77, 0.88, [0.035, 0.21, 0.31]),
        (10.3, 0.98, [0.048, 0.27, 0.39]),
        (12.1, 1.43, [0.083, 0.34, 0.43]),
        (16.2, 1.44, [0.025, 0.207, 0.31]),
        (23.8, 0., [0.043, 0.301, 0.384]),
        // Open water continues behind and around both headlands. Quiet
        // depth pigments give the atmosphere room to reach the actual sky
        // before camera clipping, never exposing the old diagonal void.
        (39., 0., [0.077, 0.33, 0.41]),
        (76., 0., [0.14, 0.40, 0.49]),
        (HORIZON_RADIUS, 0., [0.14, 0.40, 0.49]),
    ];
    for (row, (radius, width, rgb)) in bands.into_iter().enumerate() {
        let cursor = start + row as u32 * SECTORS;
        for i in 0..SECTORS {
            let theta = i as f32 * TAU / SECTORS as f32;
            let (s, c) = theta.sin_cos();
            let r = radius + width * (0.7 * (theta * 6.).sin() + 0.3 * sample(i));
            let shade = if row < 8 {
                0.9 + 0.15 * sample(cursor + i + 17)
            } else {
                1.
            };
            let [r0, g, b] = rgb.map(|component| component * shade);
            mesh.positions.push(point(c * r, s * r, -0.004).to_array());
            mesh.normals.push(Vec3::Y.to_array());
            mesh.colors.push([r0, g, b, 1.]);
            mesh.uvs.push([0.; 2]);
            if row > 0 {
                let a = cursor + i;
                let b = cursor + (i + 1) % SECTORS;
                mesh.indices
                    .extend([a - SECTORS, a, b, a - SECTORS, b, b - SECTORS]);
            }
        }
    }
    // Broken wave crests catch against the platform. The opening between
    // adjacent strokes keeps the foam separate from the compass markings.
    for i in 0..68 {
        let theta = i as f32 * TAU / 68.;
        let (s, c) = theta.sin_cos();
        let r = super::super::diorama::beach_limit(theta) + 0.14 + 0.16 * sample(340 + i);
        facet(
            mesh,
            point(c * r, s * r, 0.004),
            (BACK * c - RIGHT * s) * (0.08 + 0.18 * sample(i)),
            -(RIGHT * c + BACK * s) * 0.034,
            [0.46, 0.63, 0.65, 1.],
        );
    }
}

pub(super) fn facet(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    half: Vec3,
    width: Vec3,
    color: [f32; 4],
) {
    triangle(mesh, center - half, center + half, center + width, color);
    triangle(
        mesh,
        center + half,
        center - half,
        center - width * 0.76,
        color,
    );
}

pub(super) fn glints(layer: u32) -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let color = match layer {
        0 => [0.027, 0.218, 0.309, 1.],
        1 => [0.185, 0.56, 0.648, 1.],
        _ => [0.696, 0.91, 0.946, 1.],
    };
    for i in 0..[164, 134, 61][layer as usize] {
        let seed = (i + 1) * 51 + layer * 517;
        let x = (sample(seed) - 0.5) * 26.;
        let d = sample(seed + 1) * 21.5 - 6.75;
        if x.hypot(d) < (super::super::diorama::beach_limit(d.atan2(x)) + 0.70).max(6.42)
            || (x.abs() > 7. && d > 9.)
        {
            continue;
        }
        let swell = 0.5 + 0.5 * (x * 0.8 + d * 3.17).cos();
        let width = 0.029 + 0.018 * sample(seed + 2);
        let length =
            (0.109 + 0.24 * sample(seed + 3) + 0.085 * swell) * (1.0 - 0.17 * layer as f32);
        let center = point(x, d, 0.009 + layer as f32 * 0.005);
        let along = RIGHT + BACK * (0.14 * (d + x).sin());
        facet(&mut mesh, center, along * length, BACK * width, color);
        if layer == 2 && i % 3 == 0 {
            facet(
                &mut mesh,
                center + BACK * 0.09 + RIGHT * 0.06,
                RIGHT * length * 0.43,
                BACK * width * 0.61,
                color,
            );
        }
    }
    mesh
}

pub(super) fn drift(layer: u32, t: f32) -> Transform {
    let (speed, span, phase) = match layer {
        0 => (0.91, 0.24, 0.),
        1 => (1.31, 0.19, 1.72),
        _ => (1.93, 0.145, 4.22),
    };
    let angle: f32 = t * speed + phase;
    Transform::from_translation(point(
        span * angle.sin() + 0.052 * (0.47 * t + phase).sin(),
        0.096 * (angle * 1.29).cos(),
        0.,
    ))
}

/// Localized streaks under the rotating lens. The moving root orients these
/// into camera-right space and contracts their width as the lantern turns.
pub(super) fn beacon_path() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for i in 0..21 {
        let d = i as f32 * 0.155 - 1.55;
        let offset = (sample(81 + i) - 0.5) * 0.37 - d * 0.21;
        let width = (0.09 + 0.31 * sample(213 + i)) * (1. - 0.36 * d.abs());
        let tint = if i % 3 == 0 {
            [0.981, 0.783, 0.39, 1.]
        } else {
            [0.571, 0.403, 0.16, 1.]
        };
        facet(
            &mut mesh,
            Vec3::new(offset, 0., -d),
            Vec3::X * width,
            Vec3::NEG_Z * (0.025 + 0.035 * sample(317 + i)),
            tint,
        );
    }
    mesh
}
