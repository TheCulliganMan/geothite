//! A small moored sloop in the open channel. Its hull rocks about the
//! waterline, while the reflection follows the hull in the plane of the lake.

use bevy::prelude::{Quat, Transform, Vec3};

use super::{SurfaceMeshData, append_cylinder, lake, point, sample, triangle};

const IVORY: [f32; 4] = [0.97, 0.89, 0.676, 1.];
const RED: [f32; 4] = [0.81, 0.167, 0.055, 1.];
const WOOD: [f32; 4] = [0.19, 0.087, 0.051, 1.];

pub(super) fn boat() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let hull = [
        Vec3::new(-0.68, 0.16, 0.),
        Vec3::new(-0.39, 0.13, 0.19),
        Vec3::new(0.4, 0.13, 0.18),
        Vec3::new(0.68, 0.23, 0.),
        Vec3::new(0.4, 0.13, -0.18),
        Vec3::new(-0.39, 0.13, -0.19),
    ];
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        triangle(&mut mesh, Vec3::Y * 0.125, a, b, WOOD);
        triangle(&mut mesh, Vec3::Y * -0.24, b, a, [0.052, 0.123, 0.153, 1.]);
    }
    append_cylinder(&mut mesh, Vec3::Y * 0.11, 0.019, 1.18, 5, WOOD);
    // Two-sided sailcloth with a broad curved leech, a high-cut jib and a
    // vermilion stripe to keep its silhouette legible across the blue ridges.
    for (boom, height) in [(-0.57, 1.21), (0.51, 1.02)] {
        let section = |row: u32| {
            let t = row as f32 / 6.;
            let y = 0.235 + t * (height - 0.235);
            let billow = 0.064 * (t * std::f32::consts::PI).sin();
            let mast = Vec3::new(boom * 0.079, y, 0.);
            let tip = Vec3::new(boom * (1. - 0.92 * t) + boom.signum() * billow, y, billow);
            [mast, (tip + mast) * 0.5 + Vec3::Z * (0.067 * (1. - t)), tip]
        };
        for row in 0..6 {
            let lower = section(row);
            let upper = section(row + 1);
            let tint = if (row == 4 && boom < 0.) || (row == 0 && boom > 0.) {
                RED
            } else {
                IVORY
            };
            for col in 0..2 {
                for [a, b, c] in [
                    [lower[col], lower[col + 1], upper[col]],
                    [upper[col], lower[col + 1], upper[col + 1]],
                ] {
                    triangle(&mut mesh, a, b, c, tint);
                    triangle(&mut mesh, a, c, b, tint);
                }
            }
        }
    }
    triangle(
        &mut mesh,
        Vec3::Y * 1.20,
        Vec3::Y * 1.30,
        Vec3::new(-0.28, 1.24, 0.03),
        RED,
    );
    mesh
}

fn mooring(t: f32) -> Vec3 {
    point(
        -0.82 + 1.24 * (t * 0.176).sin(),
        11.75 + 0.19 * (t * 0.53).cos(),
        0.,
    )
}

pub(super) fn pose(t: f32) -> Transform {
    let heave = (t * 2.42).sin() * 0.026;
    let heel = -0.055 + (t * 1.79).sin() * 0.062 + (t * 2.9).cos() * 0.019;
    Transform::from_translation(mooring(t) + Vec3::Y * heave).with_rotation(
        Quat::from_rotation_y(0.592 + 0.19 * (t * 0.49).cos()) * Quat::from_rotation_z(heel),
    )
}

pub(super) fn wake() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for i in 0..15 {
        let f = i as f32 / 14.;
        let x = 0.14 * (sample(i + 71) - 0.5);
        let width = (1. - f * 0.83) * (0.23 + sample(i + 75) * 0.34);
        let tint = match i {
            0..=2 => [0.039, 0.162, 0.222, 1.],
            4 | 10 => [0.532, 0.269, 0.172, 1.],
            _ => [0.52, 0.713, 0.727, 1.],
        };
        lake::facet(
            &mut mesh,
            Vec3::new(x, 0., f * 2.28),
            Vec3::X * width,
            Vec3::NEG_Z * 0.055,
            tint,
        );
    }
    mesh
}

pub(super) fn wake_pose(t: f32) -> Transform {
    Transform::from_translation(mooring(t) + Vec3::Y * 0.03)
        .with_rotation(Quat::from_rotation_y(0.592 + 0.048 * (t * 2.18).sin()))
        .with_scale(Vec3::new(
            0.96 + 0.14 * (t * 1.8).cos(),
            1.,
            1. + 0.063 * (t * 2.42).sin(),
        ))
}
