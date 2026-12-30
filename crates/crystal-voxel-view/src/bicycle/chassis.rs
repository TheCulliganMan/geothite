//! Fixed and articulated parts of the field bicycle, in rider units.
//! Wheel meshes are centered on their axles. The fork, brake levers,
//! grips and lamp turn about the same headset as the rider's hands.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{CRANK, FRONT_AXLE, HEADSET, REAR_AXLE, TIRE_RADIUS, WHEEL_HEIGHT, tube};
use crate::mesh::SurfaceMeshData;

type Paint = [f32; 4];

const RUBBER: Paint = [0.021, 0.029, 0.044, 1.];
const INK: Paint = [0.034, 0.059, 0.089, 1.];
const STEEL: Paint = [0.47, 0.56, 0.63, 1.];
const RIM: Paint = [0.70, 0.79, 0.83, 1.];
const HONEY: Paint = [0.98, 0.45, 0.058, 1.];
const IVORY: Paint = [1., 0.89, 0.62, 1.];
const TAIL: Paint = [0.94, 0.03, 0.014, 1.];

fn ring(m: &mut SurfaceMeshData, center: Vec3, radius: f32, wire: f32, color: Paint) {
    const SIDES: u32 = 48;
    const CROSS: u32 = 10;
    let base = m.positions.len() as u32;
    for i in 0..SIDES {
        let a = i as f32 / SIDES as f32 * TAU;
        let radial = Vec3::new(0., a.cos(), a.sin());
        for j in 0..CROSS {
            let b = j as f32 / CROSS as f32 * TAU;
            let normal = radial * b.cos() + Vec3::X * b.sin();
            let p = center + radial * radius + normal * wire;
            m.positions.push(p.to_array());
            m.normals.push(normal.to_array());
            m.colors.push(color);
            m.uvs.push([0., 0.]);
            let a = base + i * CROSS + j;
            let b = base + ((i + 1) % SIDES) * CROSS + j;
            let c = base + ((i + 1) % SIDES) * CROSS + (j + 1) % CROSS;
            let d = base + i * CROSS + (j + 1) % CROSS;
            m.indices.extend([a, b, c, a, c, d]);
        }
    }
}

fn hub(m: &mut SurfaceMeshData, center: Vec3, half: f32, radius: f32, color: Paint) {
    let end = Vec3::X * half;
    tube(m, center - end, center + end, radius, color);
}

pub(super) fn wheel() -> SurfaceMeshData {
    let mut m = SurfaceMeshData::default();
    ring(&mut m, Vec3::ZERO, WHEEL_HEIGHT - TIRE_RADIUS, TIRE_RADIUS, RUBBER);
    ring(&mut m, Vec3::ZERO, 0.181, 0.009, STEEL);
    hub(&mut m, Vec3::ZERO, 0.052, 0.017, INK);
    hub(&mut m, Vec3::ZERO, 0.057, 0.010, RIM);
    for side in [-1., 1.] {
        let x = Vec3::X * side;
        ring(&mut m, x * 0.018, 0.19, 0.0036, IVORY);
        tube(&mut m, x * 0.018, x * 0.026, 0.025, STEEL);
    }
    let radial = |angle: f32| Vec3::new(0., angle.cos(), angle.sin());
    for i in 0..12 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let angle = i as f32 * TAU / 12.;
        let start = Vec3::X * side * 0.022 + radial(angle + side * 0.79) * 0.02;
        tube(&mut m, start, radial(angle) * 0.179, 0.0027, STEEL);
    }
    // The asymmetric amber reflector and valve show the direction of
    // rotation even when successive spoke patterns line up on screen.
    tube(&mut m, Vec3::Y * 0.172, Vec3::Y * 0.147, 0.005, INK);
    for i in 0..4 {
        let a = 1.06 + i as f32 * 0.104;
        tube(&mut m, radial(a) * 0.141, radial(a + 0.104) * 0.141, 0.009, HONEY);
    }
    m
}

pub(crate) fn mesh(female: bool) -> SurfaceMeshData {
    let mut m = SurfaceMeshData::default();
    let paint = if female { [0.014, 0.46, 0.42, 1.] } else { [0.79, 0.048, 0.045, 1.] };
    let seat = Vec3::new(0., 0.445, -0.12);
    let rear = Vec3::new(0., WHEEL_HEIGHT, REAR_AXLE);
    tube(&mut m, seat, CRANK, 0.022, paint);
    tube(&mut m, CRANK, HEADSET, 0.026, paint);
    // A swept top tube leaves room for the rising knee.
    let bend = Vec3::new(0., 0.376, 0.093);
    let head = HEADSET - Vec3::Y * 0.019;
    tube(&mut m, seat, bend, 0.016, paint);
    tube(&mut m, bend, head, 0.016, paint);
    tube(&mut m, HEADSET - Vec3::Y * 0.046, HEADSET + Vec3::Y * 0.021, 0.032, paint);
    for (start, end, color) in [(0.49, 0.70, IVORY), (0.72, 0.76, HONEY)] {
        tube(&mut m, CRANK.lerp(HEADSET, start), CRANK.lerp(HEADSET, end), 0.0268, color);
    }
    for side in [-1., 1.] {
        let stay = rear + Vec3::X * (side * 0.041);
        tube(&mut m, stay, seat + Vec3::X * (side * 0.021), 0.011, paint);
        tube(&mut m, stay, CRANK + Vec3::X * (side * 0.036), 0.014, paint);
    }
    // Chain and rear cog sit inside the crank, outside the right stay.
    let drive = Vec3::X * 0.058;
    ring(&mut m, rear + drive, 0.028, 0.005, STEEL);
    for side in [-1., 1.] {
        let a = rear + drive + Vec3::Y * (side * 0.029);
        let b = CRANK + drive + Vec3::Y * (side * 0.061);
        tube(&mut m, a, b, 0.005, INK);
    }
    hub(&mut m, CRANK, 0.071, 0.028, INK);
    let post = super::SADDLE;
    tube(&mut m, seat, post, 0.016, STEEL);
    tube(&mut m, seat, seat + Vec3::Y * 0.017, 0.027, INK);
    for (z, width, radius) in [(-0.04, 0.07, 0.031), (0., 0.062, 0.032), (0.04, 0.038, 0.025)] {
        hub(&mut m, post + Vec3::Z * z, width, radius, RUBBER);
    }
    tube(&mut m, seat, seat - Vec3::Z * 0.043, 0.022, INK);
    tube(&mut m, seat - Vec3::Z * 0.04, seat - Vec3::Z * 0.055, 0.019, TAIL);
    m
}

pub(super) fn fork() -> SurfaceMeshData {
    let mut m = SurfaceMeshData::default();
    let axle = Vec3::new(0., WHEEL_HEIGHT, FRONT_AXLE);
    let crown = HEADSET - Vec3::Y * 0.068;
    let bar = super::BAR;
    tube(&mut m, HEADSET, crown, 0.021, STEEL);
    hub(&mut m, crown, 0.046, 0.019, INK);
    tube(&mut m, HEADSET, bar, 0.018, STEEL);
    hub(&mut m, bar, 0.245, 0.014, STEEL);
    hub(&mut m, bar, 0.032, 0.022, INK);
    for side in [-1., 1.] {
        let x = Vec3::X * side;
        let foot = axle + x * 0.042;
        let top = crown + x * 0.042;
        tube(&mut m, foot, top, 0.012, STEEL);
        tube(&mut m, foot, foot.lerp(top, 0.67), 0.018, INK);
        tube(&mut m, foot.lerp(top, 0.62), foot.lerp(top, 0.67), 0.0186, HONEY);
        tube(&mut m, bar + x * 0.19, bar + x * 0.27, 0.023, RUBBER);
        tube(&mut m, bar + x * 0.268, bar + x * 0.275, 0.020, HONEY);
        let lever = bar + x * 0.163;
        let pivot = lever + Vec3::new(0., -0.021, 0.036);
        tube(&mut m, lever, pivot, 0.008, INK);
        tube(&mut m, pivot, pivot + x * 0.059 - Vec3::Y * 0.018, 0.005, STEEL);
        let cable = Vec3::new(side * 0.111, 0.59, 0.407);
        tube(&mut m, pivot, cable, 0.004, INK);
        tube(&mut m, cable, crown + x * 0.021, 0.004, INK);
    }
    let lamp = HEADSET + Vec3::Y * 0.032;
    tube(&mut m, lamp, lamp + Vec3::Z * 0.061, 0.037, INK);
    tube(&mut m, lamp + Vec3::Z * 0.06, lamp + Vec3::Z * 0.072, 0.031, IVORY);
    for point in &mut m.positions {
        *point = (Vec3::from_array(*point) - HEADSET).to_array();
    }
    m
}

pub(super) fn crank() -> SurfaceMeshData {
    let mut m = SurfaceMeshData::default();
    let gear = Vec3::X * 0.058;
    ring(&mut m, gear, 0.055, 0.008, INK);
    ring(&mut m, gear + Vec3::X * 0.004, 0.05, 0.004, STEEL);
    for i in 0..4 {
        let a = i as f32 * 0.25 * TAU;
        tube(&mut m, gear, gear + Vec3::new(0., a.sin(), a.cos()) * 0.05, 0.007, STEEL);
    }
    for side in [-1., 1.] {
        let pivot = Vec3::X * side * 0.075;
        let arm = pivot + Vec3::Z * side * super::THROW;
        tube(&mut m, pivot, arm, 0.011, STEEL);
        tube(&mut m, arm, arm + Vec3::X * side * 0.035, 0.011, STEEL);
    }
    m
}

pub(super) fn pedal() -> SurfaceMeshData {
    let mut m = SurfaceMeshData::default();
    hub(&mut m, Vec3::ZERO, 0.030, 0.016, RUBBER);
    hub(&mut m, Vec3::Z * 0.022, 0.030, 0.010, INK);
    hub(&mut m, Vec3::NEG_Z * 0.022, 0.030, 0.010, INK);
    m
}
