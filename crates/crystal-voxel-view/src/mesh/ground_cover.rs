//! Minnesota ground cover at shoe height. Use the same cell, palette,
//! source-space seed and static shadow as the ground below the plant.
//! Only complete, level lawn and dirt faces reach this module.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{GroundFinish, GroundMaterial, Palette, face_bounds, lattice, meadow_noise};
use crate::mesh::{SurfaceMeshData, append_quad_colors};

#[path = "ground_cover/shoulders.rs"]
mod shoulders;
#[path = "ground_cover/wildflowers.rs"]
pub(super) mod wildflowers;

fn face(mesh: &mut SurfaceMeshData, points: [Vec3; 4], pigment: Vec3, light: [f32; 4]) {
    let normal = (points[2] - points[0])
        .cross(points[3] - points[1])
        .normalize_or_zero();
    append_quad_colors(
        mesh,
        points.map(|p| p.to_array()),
        normal.to_array(),
        [[0.; 2]; 4],
        light.map(|g| (pigment * g).extend(1.).to_array()),
    );
}

// A shallow, chipped pebble with its widest course at the soil. The lower
// ring sits in the ground. The crown follows a sloping fracture plane.
fn pebble(mesh: &mut SurfaceMeshData, root: Vec3, radius: f32, angle: f32, pigment: Vec3) {
    let along = Vec3::new(angle.cos(), 0., angle.sin()) * radius;
    let across = along.cross(Vec3::Y) * 0.72;
    let up = Vec3::Y * radius;
    let ring = [-along, across, along, -across * 0.83];
    let rim = ring.map(|d| root + d - up * 0.05);
    let top = [0.31, 0.43, 0.51, 0.41];
    let cap: [Vec3; 4] = std::array::from_fn(|i| {
        root + ring[i] * 0.59 + up * top[i] - along * 0.09
    });
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(mesh, [rim[i], rim[j], cap[j], cap[i]], pigment, [0.48, 0.54, 0.94, 0.98]);
    }
    face(mesh, cap, pigment, [0.94, 1.02, 1.11, 1.05]);
}

// Two facets meet along a raised midrib. Keep the outer leaves horizontal
// and curl the younger, narrower ones up from the same socket.
fn rosette(mesh: &mut SurfaceMeshData, root: Vec3, size: f32, yaw: f32, pigment: Vec3) {
    for i in 0..5 {
        let age = i as f32 * 0.25;
        let angle = yaw + i as f32 * 2.399_963;
        let axis = Vec3::new(angle.cos(), 0., angle.sin());
        let stem = axis * (size * (0.99 - age * 0.53));
        let side = axis.cross(Vec3::Y) * size * (0.23 - age * 0.11);
        let up = Vec3::Y * size;
        let ridge = root + stem * 0.51 + up * (0.44 + age * 0.28);
        let shoulder = ridge + stem * 0.07 - up * 0.14;
        let tip = root + stem + up * (0.26 + age * 0.62) + side * 0.26;
        let leaf = pigment * (0.90 + age * 0.23);
        face(mesh, [root, shoulder + side, tip, ridge], leaf, [0.42, 0.85, 1.09, 1.19]);
        face(mesh, [root, ridge, tip, shoulder - side], leaf, [0.42, 1.11, 1.04, 0.78]);
    }
}

pub(super) fn append(
    finish: &GroundFinish<'_>,
    mesh: &mut SurfaceMeshData,
    material: GroundMaterial,
    positions: [[f32; 3]; 4],
    [col, row]: [i32; 2],
    palette: Palette,
) {
    let [w, e, n, s] = face_bounds(&positions);
    let unit = (e - w).min(s - n);
    let y = positions[0][1];
    let center = [(w + e) * 0.5, y, (n + s) * 0.5];
    let verge = finish.blend.near(center, finish.geometry);
    let lawn = material == GroundMaterial::Lawn;
    let local = [col as f32 + 0.5, row as f32 + 0.5];
    let [x, z] = palette.coordinates(local);
    let [col, row] = [x.floor() as i32, z.floor() as i32];
    let snow = palette.snow_cover(local);
    let trail = palette.trail(local);
    if verge && material == GroundMaterial::Path && palette.gravel() && trail.is_some() {
        shoulders::append(finish, mesh, center, [x, z], snow);
    }
    if lawn
        && let Some(area) = trail
        && wildflowers::plant(finish, mesh, center, [x, z], area, snow)
    {
        return;
    }
    let patch = meadow_noise(x * 0.29 + 3.6, z * 0.29 - 7.);
    let growth = (0.18 + patch * 0.95 + if verge { 0.18 } else { 0. }) * (1. - snow);
    let seed = |k| lattice(col.wrapping_mul(29).wrapping_add(k), row.wrapping_mul(17));
    let plants = lawn && seed(1) < growth;
    let stone_density = if verge { 0.42 } else if lawn { 0.09 } else { 0.17 };
    let stone_density = stone_density * (1. - snow * 0.89);
    if !plants && seed(2) > stone_density {
        return;
    }
    // Keep even the largest leaf inside its source footprint. Draw a
    // second, smaller rosette or chip only in dense patches.
    let count = if seed(3) < growth * 0.67 { 2 } else { 1 };
    for i in 0..count {
        let base = 4 + 5 * i;
        let u = 0.19 + seed(base) * 0.62;
        let v = 0.19 + seed(base + 1) * 0.62;
        let root = Vec3::new(w + u * (e - w), y, n + v * (s - n));
        let [r, g, b, _] = finish.color(material, root.to_array());
        let pigment = Vec3::new(r, g, b);
        let yaw = seed(base + 2) * TAU;
        let size = unit * (0.085 + 0.085 * seed(base + 3)) * (1. - 0.30 * i as f32);
        if plants {
            let tips = Vec3::from_array(palette.pigment(GroundMaterial::Lawn, local, patch));
            let leaf = pigment.lerp(tips, 0.33) * Vec3::new(0.85, 1.13, 0.73);
            rosette(mesh, root, size, yaw, leaf);
        } else {
            let tint = Vec3::new(0.87, 0.92, 1.06) * (0.82 + seed(base + 4) * 0.46);
            pebble(mesh, root, size * 0.68, yaw, pigment * tint);
        }
    }
}
