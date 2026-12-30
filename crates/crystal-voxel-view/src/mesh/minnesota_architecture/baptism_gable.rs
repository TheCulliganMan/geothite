//! Timberwork visible from the rock ledge behind the Baptism River cabin.
//! The back of the shingled roof has a closed gable at 44.494 source
//! pixels from the door. Stay under the ridge and inside the 48px lot.

use std::f32::consts::FRAC_PI_8;

use bevy::math::{Quat, Vec2, Vec3};

use super::super::{CREAM, GOLD, Paint, SPRUCE, TIMBER};
use crate::mesh::SurfaceMeshData;
use crate::mesh::modeled_exteriors::bridge_craft_block;

pub(super) fn append(out: &mut SurfaceMeshData, anchor: Vec3, unit: Vec3) {
    // All lengths use the same southwest origin and pixel scale as the
    // dwelling. Keep the chamfers, including along the two sloping verges.
    let mut board = |a: [f32; 2], b: [f32; 2], width: f32, depth: [f32; 2], ink: Paint| {
        let at = |[x, y]: [f32; 2]| Vec2::new(x * unit.x, y * unit.y);
        let [a, b] = [at(a), at(b)];
        let span = b - a;
        let origin = anchor + ((a + b) * 0.5).extend(0.);
        let turn = Quat::from_rotation_z(span.y.atan2(span.x));
        let (w, h) = (span.length() * 0.5, width * unit.y * 0.5);
        let first = out.positions.len();
        bridge_craft_block(
            out,
            [-w, w, -h, h, -depth[1] * unit.z, -depth[0] * unit.z],
            0.11 * unit.y,
            ink,
            -1.,
            unit.y,
        );
        for i in first..out.positions.len() {
            let local = Vec3::from_array(out.positions[i]);
            out.positions[i] = (origin + turn * local).to_array();
            out.normals[i] = (turn * Vec3::from_array(out.normals[i])).to_array();
        }
    };

    for i in 0..18 {
        let x = 6.5 + i as f32 * 3.;
        let top = 56.75 - 0.816 * (x - 32.).abs();
        let tone = [0.91, 1.13, 1., 0.97, 1.08][i % 5];
        board([x, 33.72], [x, top], 2.88, [44.39, 45.09], TIMBER.map(|v| v * tone));
    }

    // Fascia, narrow paint line under the rake and the broad sill.
    let walnut = [0.146, 0.052, 0.024];
    board([4.62, 34.13], [59.38, 34.13], 1.24, [44.65, 46.06], SPRUCE);
    for end in [3.12, 60.88] {
        board([end, 33.18], [32., 56.76], 2.68, [44.78, 46.78], walnut);
        board([end, 33.51], [32., 57.09], 1.16, [46.55, 47.16], CREAM);
    }

    // A recessed octagonal louver echoes the round window on the porch.
    let center = Vec2::new(32., 44.83);
    let ring = |angle: f32, r: f32| (center + Vec2::from_angle(angle) * r).to_array();
    for row in -3..=3 {
        let dy = row as f32 * 1.31;
        let y = center.y + dy;
        let half = 4.64 - (dy.abs() - 1.97).max(0.);
        let (x0, x1) = (center.x - half, center.x + half);
        board([x0, y], [x1, y], 1.35, [45., 45.27], [0.017, 0.021, 0.033]);
        board([x0, y], [x1, y], 0.59, [45.18, 45.96], [0.12, 0.37, 0.312]);
    }
    for i in 0..8 {
        let a = i as f32 * 2. * FRAC_PI_8;
        for (r, width, depth, ink) in [
            (5.15, 1.76, [44.94, 46.24], SPRUCE),
            (5.61, 0.39, [46.13, 46.54], GOLD),
            (4.72, 0.42, [46.12, 46.43], CREAM),
        ] {
            let arc = FRAC_PI_8 + 0.029 * width;
            board(ring(a - arc, r), ring(a + arc, r), width, depth, ink);
        }
    }
}
