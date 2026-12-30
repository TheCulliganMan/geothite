//! Short, broken foam lines on the water. The hull wake and the smaller
//! disturbance left by the blade have independent lifetimes and positions.

use std::f32::consts::PI;

use bevy::prelude::{Vec2, Vec3};

use super::{Paint, quad};
use crate::mesh::SurfaceMeshData;

const WHITE: Paint = [0.86, 0.986, 1., 0.86];
const MIST: Paint = [0.43, 0.88, 0.96, 0.55];
const WASH: Paint = [0.22, 0.71, 0.83, 0.34];

fn ribbon(mesh: &mut SurfaceMeshData, points: [(f32, f32); 3], width: f32, tint: Paint) {
    let [a, b, c] = points.map(Vec2::from);
    let edge = |i: usize| {
        let t = i as f32 / 10.;
        let p = a.lerp(b, t);
        let q = b.lerp(c, t);
        let center = p.lerp(q, t);
        let radius = width * (PI * t).sin().max(0.034);
        let n = (q - p).normalize().perp() * radius;
        [center - n, center + n].map(|v| Vec3::new(v.x, 0., v.y))
    };
    let mut prev = edge(0);
    for i in 1..=10 {
        let next = edge(i);
        quad(mesh, [prev[0], prev[1], next[1], next[0]], tint);
        prev = next;
    }
}

pub(crate) fn wake() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for s in [-1., 1.] {
        let mut arc = |points: [(f32, f32); 3], width, tint| {
            ribbon(&mut mesh, points.map(|(x, z)| (x * s, z)), width, tint);
        };
        arc([(0.01, 1.04), (0.28, 0.83), (0.44, -0.06)], 0.056, WASH);
        arc([(0.02, 1.07), (0.23, 0.9), (0.36, 0.34)], 0.021, WHITE);
        arc([(0.18, 0.92), (0.29, 0.77), (0.33, 0.60)], 0.010, MIST);
        arc([(0.32, 0.54), (0.45, 0.15), (0.48, -0.3)], 0.013, MIST);
        arc([(0.38, 0.06), (0.39, -0.24), (0.51, -0.58)], 0.009, WHITE);
        arc([(0.32, -0.33), (0.35, -0.75), (0.24, -1.09)], 0.036, WASH);
        arc([(0.31, -0.49), (0.30, -0.83), (0.16, -1.12)], 0.015, MIST);
        arc([(0.23, -0.66), (0.18, -0.96), (0.05, -1.08)], 0.018, WHITE);
        arc([(0.06, -1.06), (0.24, -1.15), (0.39, -1.40)], 0.014, MIST);
        arc([(0.04, -1.15), (0.14, -1.20), (0.18, -1.33)], 0.009, WHITE);
    }
    mesh
}

pub(crate) fn eddy() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    ribbon(&mut mesh, [(-0.11, 0.03), (-0.02, -0.22), (0.12, -0.03)], 0.047, WASH);
    ribbon(&mut mesh, [(-0.09, 0.04), (-0.01, -0.14), (0.11, 0.02)], 0.022, WHITE);
    ribbon(&mut mesh, [(0.08, 0.07), (0.21, -0.02), (0.09, -0.18)], 0.013, MIST);
    ribbon(&mut mesh, [(-0.09, -0.09), (-0.04, -0.21), (0.055, -0.16)], 0.011, WHITE);
    ribbon(&mut mesh, [(-0.08, 0.095), (0.03, 0.156), (0.1, 0.065)], 0.009, MIST);
    mesh
}
