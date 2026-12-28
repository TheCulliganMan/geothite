//! Tilted granite ledges, joint faces and talus on the Staples cut.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{SurfaceMeshData, face};
use crate::mesh::atlas_art;

// A tilted bedding plane crosses the whole stack. Paired tight corners
// produce a split in the cliff, with the receding wall in deep shade.
const OUTLINE: [(f32, f32); 12] = [
    (0., 0.94),
    (0.11, 1.07),
    (0.14, 0.81),
    (0.18, 1.01),
    (0.30, 0.96),
    (0.41, 1.08),
    (0.54, 0.93),
    (0.59, 0.74),
    (0.63, 1.04),
    (0.75, 0.94),
    (0.81, 1.05),
    (0.93, 0.92),
];

/// The front of the cut must stay behind the lining at rail height.
/// A chamfer joins that back wall to both exposed shoulders.
fn behind_lining(mut p: Vec3) -> Vec3 {
    if p.x.abs() < 3.5 {
        p.z = p.z.min(-2.56 + (p.x.abs() - 2.4).max(0.) * 1.7);
    }
    p
}

pub(super) fn bluff(out: &mut SurfaceMeshData, x: f32, z: f32, height: f32, width: f32,snow:bool) {
    let phase = x * 3.7 + z * 0.87;
    let lean = width * 0.17 * phase.sin();
    let center = Vec3::new(x + lean, height, z - 0.26);
    let rim = OUTLINE.map(|(turn, radius)| {
        let (s, c) = (turn * TAU + phase).sin_cos();
        let tilt = (c * 0.66 + s * 0.36) * phase.cos();
        Vec3::new(c * radius, tilt + (radius - 0.97) * 1.44, s * radius)
    });
    let split = 0.49 + phase.cos() * 0.14;
    let courses = [
        // Height, breadth, offset along the bedding plane.
        (-1., 1.29, -0.10),
        (height * 0.20, 1.09, -0.32),
        (height * split - 0.44, 0.98, 0.14),
        (height * split - 0.14, 0.90, 0.26),
        (height * split + 0.11, 1.02, 0.33),
        (height * 0.81, 0.86, 0.78),
        (height - 0.39, 0.73, 0.88),
        (height, 0.55, 1.),
    ];
    let mut previous = [Vec3::ZERO; OUTLINE.len()];
    for (level, (y, radius, drift)) in courses.into_iter().enumerate() {
        let ring = rim.map(|p| {
            // Carry the same rise through the entire stack. Varying this
            // with the overhang can invert the thin lower seams.
            let lift = p.y * 0.70 + p.x * 0.30;
            let reach = width * (radius + 0.054 * p.y * drift);
            behind_lining(Vec3::new(
                x + p.x * reach + lean * drift,
                y + lift,
                z + p.z * reach - 0.26 * drift,
            ))
        });
        if level > 0 {
            for i in 0..ring.len() {
                let j = (i + 1) % ring.len();
                let grain = (i + (x.abs() * 3.) as usize) % 5;
                let exposed = [
                    0.91, 0.62, 1.06, 0.81, 1.12, 0.87, 0.55, 1.02, 0.92, 0.78, 1.08, 0.84,
                ][i];
                let stone = match level {
                    7 if snow=>[0.66,0.76,0.82],
                    3 if snow&&grain<3=>[0.45,0.51,0.49],
                    1 => [0.13, 0.16, 0.155],
                    2 if grain == 0 => [0.20, 0.24, 0.21],
                    3 if grain < 3 => [0.25, 0.31, 0.155],
                    3 => [0.42, 0.34, 0.26],
                    4 => [0.078, 0.08, 0.093],
                    6 if grain < 2 => [0.43, 0.35, 0.275],
                    7 if grain < 4 => [0.13, 0.245, 0.12],
                    _ => [
                        [0.32, 0.26, 0.235],
                        [0.23, 0.24, 0.255],
                        [0.31, 0.30, 0.28],
                        [0.36, 0.32, 0.29],
                        [0.27, 0.255, 0.24],
                    ][grain],
                };
                face(
                    out,
                    [previous[i], ring[i], ring[j], previous[j]],
                    stone,
                    exposed,
                );
                if level + 1 == courses.len() {
                    face(
                        out,
                        [center, ring[j], ring[i], center],
                        if snow{[0.84,0.91,0.95]}else{[0.18, 0.34, 0.13]},
                        exposed,
                    );
                }
            }
        }
        previous = ring;
    }
    // Roots sit on cap edges, including the oblique view from the train.
    let size = (width * 0.34).min(1.87);
    let foliage=out.positions.len();
    atlas_art::append(out, "spruce", center.to_array(), [size; 3], x);
    if width >= 4. {
        let root = center.lerp(previous[3], 0.74);
        atlas_art::append(out, "cedar", root.to_array(), [size * 0.7; 3], z);
    }
    if snow {for i in foliage..out.positions.len() {
        let ink=out.colors[i];let ny=out.normals[i][1];
        if ink[1]>ink[0]*1.18&&ink[1]>ink[2]*1.12&&ny>0.22 {
            let a=(ny*0.83).clamp(0.,0.83);
            for k in 0..3 {out.colors[i][k]=ink[k]*(1.-a)+[0.79,0.88,0.93][k]*a;}
        }
    }}
}

// Broken slabs descend to the forest on either side of the portal. Keep
// their upper faces canted so the foot of the cut catches the low sun.
pub(super) fn scree(out: &mut SurfaceMeshData, high: f32,snow:bool) {
    for side in [-1., 1.] {
        for (x, z, height, width) in [
            (5.1, -0.5, 5.4, 1.47),
            (6.55, 0.33, 3.37, 1.62),
            (8.69, 0.85, 2.52, 1.93),
            (10.4, 1.46, 1.26, 1.33),
            (12.27, -0.41, 3.23, 1.95),
        ] {
            let h = height + side * high * 0.5;
            let corners = [
                (-1., 0.),
                (-0.44, 0.94),
                (0.67, 0.8),
                (1., -0.15),
                (0.26, -1.),
            ];
            let foot =
                corners.map(|(u, v)| Vec3::new((x + u * width) * side, -0.82, z + v * width));
            let top = corners.map(|(u, v)| {
                Vec3::new(
                    (x + u * width * 0.62) * side,
                    h - u * 0.48 - v * 0.38,
                    z - 0.71 + v * width * 0.84,
                )
            });
            for i in 0..5 {
                let j = (i + 1) % 5;
                let mut panel = [foot[i], foot[j], top[j], top[i]];
                if side < 0. {
                    panel.reverse();
                }
                face(
                    out,
                    panel,
                    [0.265, 0.24, 0.22],
                    [0.69, 0.97, 0.86, 0.76, 0.53][i],
                );
            }
            for i in 1..4 {
                let mut cap = [top[0], top[i], top[i + 1], top[0]];
                if side < 0. {
                    cap.swap(1, 2);
                }
                face(out, cap, if snow{[0.72,0.81,0.86]}else{[0.31, 0.32, 0.23]}, 1.);
            }
        }
    }
}
