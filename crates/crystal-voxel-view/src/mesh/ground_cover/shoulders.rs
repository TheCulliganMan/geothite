//! Rolled edges of a footpath. A path face owns each strip, even when a
//! gust has laid the grass down on the dirt or piled snow over the cut.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::super::ground_blend::GroundBlend;
use super::{GroundFinish, GroundMaterial, SurfaceMeshData, face, lattice, meadow_noise, pebble};

fn drift(mesh: &mut SurfaceMeshData, base: Vec3, bank: Vec3, along: Vec3, color: Vec3) {
    // The high point is slightly back from the path. The thin lip extends
    // over the hollow and the opposite slope disappears into the lawn.
    let up = Vec3::Y * bank.length() * 0.28;
    let peak = base + up + bank * 0.20;
    let ring = |i: usize| {
        let (s, c) = (i as f32 * (TAU / 8.)).sin_cos();
        let radius = bank * c - along * (s * (0.94 + 0.06 * c));
        [
            base + radius - up * 0.05,
            peak + radius * 0.61 - up * (0.37 - 0.16 * c),
            peak + radius * 0.22 - up * (0.05 - 0.04 * s),
        ]
    };
    let rim = std::array::from_fn::<_, 8, _>(ring);
    for i in 0..8 {
        let [a, b, c] = rim[i];
        let [d, e, f] = rim[(i + 1) % 8];
        let frost = color * Vec3::new(0.87, 0.93, 1.03);
        face(mesh, [a, d, e, b], frost, [0.80, 0.80, 0.97, 0.97]);
        face(mesh, [b, e, f, c], color, [0.93, 0.93, 1.07, 1.07]);
        face(mesh, [c, f, peak, peak], color, [1.07, 1.07, 1.10, 1.10]);
    }
}

pub(in crate::mesh) fn straw(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    bank: Vec3,
    reach: f32,
    color: Vec3,
) {
    let side = bank.cross(Vec3::Y);
    for i in 0..6 {
        let u = i as f32 / 5.;
        let spread = (2. * u - 1.) * reach;
        let height = reach * (0.58 + 1.22 * (u * 3.13).sin());
        let foot = root + side * spread * 0.23;
        let tip = foot + Vec3::Y * height + side * spread
            - bank * reach * (0.86 + (i % 3) as f32 * 0.31);
        let knee = foot.lerp(tip, 0.46) + Vec3::Y * (0.28 * reach);
        let width = (side * 0.15 + bank * (u - 0.5) * 0.32) * reach;
        let first = mesh.positions.len();
        let tint = color * (0.85 + 0.26 * u);
        face(mesh, [foot - width, knee - width, knee + width, foot + width], tint, [0.51, 0.95, 0.88, 0.51]);
        face(mesh, [knee - width, tip, tip, knee + width], tint, [0.95, 1.38, 1.38, 0.88]);
        for (uv, p) in mesh.uvs[first..].iter_mut().zip(&mesh.positions[first..]) {
            *uv = [crate::understory::NATIVE_SWAY_TAG, (p[1] - root.y).max(0.) * 0.16];
        }
    }
}

pub(super) fn append(
    finish: &GroundFinish<'_>,
    mesh: &mut SurfaceMeshData,
    center: [f32; 3],
    [x, z]: [f32; 2],
    snow: f32,
) {
    let grid = finish.geometry;
    let unit = grid.tile_width.min(grid.tile_height);
    let center = Vec3::from_array(center);
    let (dx, dz) = (grid.tile_width * 0.5, grid.tile_height * 0.5);
    let bounds = [center.x - dx, center.x + dx, center.z - dz, center.z + dz];
    let sides = finish.blend.trail_sides(bounds, grid);
    for (i, eligible) in sides.into_iter().enumerate() {
        if !eligible {
            continue;
        }
        let bank = [-Vec3::X, Vec3::X, -Vec3::Z, Vec3::Z][i];
        let tangent = bank.cross(Vec3::Y);
        let sample = |salt| lattice(x.floor() as i32 * 29 + salt, z.floor() as i32 * 11 + i as i32);
        let u = (sample(0) - 0.5) * 0.44;
        let edge = bank * 0.5 + tangent * u;
        let patch = meadow_noise(x * 0.19 - 37., z * 0.32 + 19.);
        if sample(1) > 0.62 + patch * 1.31 {
            continue;
        }
        let [recess, _, _] = GroundBlend::wear([x + edge.x, z + edge.z]);
        let [wear, _, grit] = GroundBlend::wear([
            x + edge.x + bank.x * recess,
            z + edge.z + bank.z * recess,
        ]);
        let border = center + edge * Vec3::new(dx * 2., 0., dz * 2.);
        let root = border + bank * (unit * (wear + 0.093).clamp(-0.22, 0.48));
        let [r, g, b, _] = finish.color(GroundMaterial::Lawn, root.to_array());
        let color = Vec3::new(r, g, b);
        if sample(2) < snow {
            let scale = unit * (0.25 + 0.14 * sample(3));
            let breadth = unit * (0.47 - u.abs());
            drift(mesh, root, bank * scale, tangent * breadth, color);
        } else if grit < 0.13 {
            let dry = Vec3::new(1.06, 1.12, 0.66);
            let green = Vec3::new(0.68, 1.06, 0.82);
            let pigment = color * green.lerp(dry, (patch + 0.5).clamp(0., 1.));
            straw(mesh, root, bank, unit * (0.083 + sample(3) * 0.086), pigment);
        } else {
            let radius = unit * (0.054 + sample(3) * 0.075);
            for j in 0..3 {
                let pivot = root - bank * unit * (0.09 + sample(4 + j) * 0.17)
                    + tangent * radius * (j - 1) as f32 * 1.35;
                let tint = Vec3::new(0.91, 0.78, 0.73) * (0.81 + sample(7 + j) * 0.39);
                let size = if j == 1 { radius } else { radius * 0.49 };
                pebble(mesh, pivot, size, sample(10 + j) * TAU, color * tint);
            }
        }
    }
}
