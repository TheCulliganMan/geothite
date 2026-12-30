//! Minnesota ground cover at shoe height. Use the same cell, palette,
//! source-space seed and static shadow as the ground below the plant.
//! Only complete, level lawn and dirt faces reach this module.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{GroundFinish, GroundMaterial, Palette, face_bounds, lattice, meadow_noise};
use crate::mesh::{SurfaceMeshData, append_quad_colors};

#[path = "ground_cover/shoulders.rs"]
mod shoulders;
pub(in crate::mesh) use shoulders::straw;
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

// A worn edge catches the light along an irregular oval. Share each sample
// across adjacent faces so the little stones don't flash like pyramids.
fn stone_rim(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    radius: f32,
    angle: f32,
    pigment: Vec3,
) -> u32 {
    let base = u32::try_from(mesh.positions.len()).expect("terrain vertex index fits u32");
    let (s, c) = angle.sin_cos();
    let axis = Vec3::new(c, 0., s);
    let side = axis.cross(Vec3::Y);
    let breadth = 0.72 + 0.11 * s;
    for [x, z] in [
        [0.99, 0.08], [0.41, -0.90], [-0.56, -0.77],
        [-0.94, -0.04], [-0.46, 0.92], [0.54, 0.82],
    ] {
        let p = root + (axis * x + side * (z * breadth)) * radius;
        let normal = (axis * x + side * (z / breadth) + Vec3::Y * 0.51).normalize();
        mesh.positions.push(p.to_array());
        mesh.normals.push(normal.to_array());
        mesh.colors.push((pigment * (0.68 + 0.05 * x)).extend(1.).to_array());
        mesh.uvs.push([0.; 2]);
    }
    base
}

// A sloping crown and six shared edge normals keep both the path grit
// and the woodland scatter rounded when the camera drops to shoe height.
pub(in crate::mesh) fn pebble(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    radius: f32,
    angle: f32,
    pigment: Vec3,
) {
    let base = stone_rim(mesh, root, radius, angle, pigment);
    let wear = (angle * 3.7).sin();
    let width = 0.54 + 0.067 * wear;
    let lift = 0.91 - 0.18 * wear;
    for (i, height) in [0.39, 0.34, 0.26].into_iter().enumerate() {
        let height = height * lift;
        let a = base + 2 * i as u32;
        let b = a + 1;
        let c = base + (2 * i as u32 + 2) % 6;
        let cap = base + 6 + i as u32;
        let next = base + 6 + (i as u32 + 1) % 3;
        let outward = Vec3::from_array(mesh.normals[a as usize]).with_y(0.);
        let p = root + radius * (outward * width + Vec3::Y * height);
        mesh.positions.push(p.to_array());
        mesh.normals.push((Vec3::Y + outward * 0.36).normalize().to_array());
        mesh.colors.push((pigment * (0.96 + 0.36 * height)).extend(1.).to_array());
        mesh.uvs.push([0.; 2]);
        mesh.indices.extend([a, b, cap, b, next, cap, b, c, next]);
    }
    mesh.indices.extend([base + 6, base + 7, base + 8]);
}

// The long and diagonal gravel patches on the survey trail occupy four
// different 8px drawings. Bed their chips in the same path as the margins.
pub(super) fn survey_gravel(
    finish: &GroundFinish<'_>,
    mesh: &mut SurfaceMeshData,
    positions: [[f32; 3]; 4],
    tile: u16,
) {
    let chips: &[[f32; 4]] = match tile {
        0xd8 => &[[0.32, 0.49, 0.17, 0.37], [0.72, 0.57, 0.24, -0.45]],
        0xd9 => &[[0.28, 0.37, 0.26, -0.57], [0.72, 0.79, 0.14, 0.39]],
        0xda => &[[0.47, 0.53, 0.31, 0.76], [0.76, 0.42, 0.13, 0.2]],
        0xdb => &[[0.59, 0.42, 0.17, 0.12], [0.28, 0.76, 0.11, -0.42]],
        _ => return,
    };
    let [west, east, north, south] = face_bounds(&positions);
    let size = (east - west).min(south - north);
    for &[x, z, radius, yaw] in chips {
        let point = Vec3::new(
            west + (east - west) * x,
            positions[0][1],
            north + (south - north) * z,
        );
        let [r, g, b, _] = finish.color(GroundMaterial::Path, point.to_array());
        let tint = Vec3::new(0.84 * r, 0.92 * g, 1.12 * b);
        pebble(mesh, point, radius * size, yaw, tint);
    }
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
    if material == GroundMaterial::Path && let Some(beach) = palette.beach(local) {
        beach.scatter(finish, mesh, positions, [col, row], snow);
        return;
    }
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
    let stone_density = if verge { 0.42 } else if lawn { 0.09 } else { 0.14 };
    let stone_density = stone_density * (0.92 + 1.22 * patch);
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
