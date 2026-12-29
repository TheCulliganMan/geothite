//! The rigid grip, crank, sprung section and cork come from the same
//! drawing. Only the free braid, water rings and strike mark are procedural.

use std::f32::consts::TAU;

use bevy::prelude::{Quat, Vec3};

use super::stroke::AXLE;
use super::{Placement, Rod};
use crate::bicycle::tube;
use crate::mesh::SurfaceMeshData;
use crate::model_storage::pieces;

const GUIDE: Vec3 = Vec3::new(0., 0.745, 0.02025);

/// Integrate the direction along the neutral axis of the blank. A quadratic
/// change in angle keeps the ferrule rigid, with most flex near the eye.
/// Roll each cross-section with its own tangent so even the last guide
/// keeps its round outline as the tip curves toward the water.
fn spring(point: Vec3, flex: f32) -> (Vec3, Quat) {
    let u = point.y / GUIDE.y;
    let angle = flex * u * u;
    let a = angle * angle;
    let forward = 1. + a * (-0.1 + a * (1. / 216. - a / 9360.));
    let down = angle * (1. / 3. + a * (-1. / 42. + a * (1. / 1320. - a / 75600.)));
    let rotation = Quat::from_rotation_x(angle);
    let center = Vec3::new(0., 0.146 + point.y * forward, point.y * down);
    (center + rotation * Vec3::new(point.x, 0., point.z), rotation)
}

fn enamel(_: Vec3, _: Vec3, base: Vec3, emission: Vec3) -> (Vec3, [f32; 2]) {
    (base + emission * 0.41, [0.; 2])
}

pub(super) fn model(kit: &pieces::Collection, place: Placement) -> Option<SurfaceMeshData> {
    let pose = place.pose;
    let (rod, tip) = match pose.rod {
        Rod::Cane => ("Cane", "CaneTip"),
        Rod::Glass => ("Glass", "GlassTip"),
        Rod::Lacquer => ("Lacquer", "LacquerTip"),
    };
    let mut mesh = SurfaceMeshData::default();
    let scale = Vec3::splat(0.01);
    kit.get(rod)?.append(&mut mesh, pose.grip, scale, pose.angle, enamel);
    if pose.rod != Rod::Cane {
        kit.get("Crank")?.append(
            &mut mesh, pose.grip + pose.angle * AXLE, scale, pose.angle * pose.crank, enamel,
        );
    }
    let start = mesh.positions.len();
    kit.get(tip)?.append(&mut mesh, Vec3::ZERO, scale, Quat::IDENTITY, enamel);
    for (p, n) in mesh.positions[start..].iter_mut().zip(&mut mesh.normals[start..]) {
        let (point, tangent) = spring(Vec3::from_array(*p), pose.flex);
        *p = (pose.grip + pose.angle * point).to_array();
        *n = (pose.angle * tangent * Vec3::from_array(*n)).to_array();
    }
    let eye = pose.grip + pose.angle * spring(GUIDE, pose.flex).0;
    let water = place.water + Vec3::Y * if place.through_ice { 0.009 } else { 0.006 };
    let drift = if place.through_ice { 0.014 } else { 0.04 };
    let landing = water + Vec3::X * pose.twitch * drift - Vec3::Y * pose.dip;
    let flight = pose.flight;
    let cork = (eye - Vec3::Y * 0.228).lerp(landing, flight)
        + Vec3::new(0.311, 0.784, 0.566) * flight * (1. - flight);
    let angle = Quat::from_rotation_z(0.17 * pose.twitch)
        * Quat::from_rotation_x(-0.69 * (flight * std::f32::consts::PI).sin());
    kit.get("Float")?.append(&mut mesh, cork, scale, angle, enamel);
    let knot = cork + angle * Vec3::Y * 0.1023;
    let slack = (1. - pose.flex).max(0.) * 0.073 * flight;
    let mut previous = eye;
    for i in 1..=10 {
        let t = i as f32 / 10.;
        let p = eye.lerp(knot, t) + Vec3::new(0.31, -1., 0.1) * (4. * slack * t * (1. - t));
        if previous.distance_squared(p) > 1e-9 {
            tube(&mut mesh, previous, p, 0.0048, [0.72, 0.97, 1.13, 1.]);
        }
        previous = p;
    }
    if let Some(t) = pose.wash {
        let extent = if pose.aboard { 0.095 } else if place.through_ice { 0.15 } else { 0.294 };
        wash(&mut mesh, water, t, extent);
    }
    if place.alert {
        strike(&mut mesh, if pose.aboard { 0.95 } else { 1.36 });
    }
    Some(mesh)
}

fn wash(mesh: &mut SurfaceMeshData, origin: Vec3, time: f32, extent: f32) {
    let center = origin + Vec3::Y * 0.009;
    let rays = |i: usize| {
        let angle = TAU * i as f32 / 36.;
        Vec3::new(angle.cos(), 0., angle.sin())
    };
    for (delay, shift) in [(0., 0), (0.24, 7)] {
        let t = time - delay;
        if !(0.0..0.97).contains(&t) {
            continue;
        }
        let radius = 0.048 + (extent - 0.048) * t.sqrt();
        let width = 0.011 * (1. - t);
        for i in 0..36 {
            if (i + shift) % 13 < 2 {
                continue;
            }
            let a = rays(i);
            let b = rays(i + 1);
            let base = mesh.positions.len() as u32;
            for (axis, r) in [(a, radius), (b, radius), (a, radius + width), (b, radius + width)] {
                mesh.positions.push((center + axis * r).to_array());
                mesh.normals.push(Vec3::Y.to_array());
                mesh.uvs.push([0.; 2]);
                mesh.colors.push(if axis.z > -0.35 {
                    [0.72, 1.14, 1.29, 1.]
                } else {
                    [0.06, 0.46, 0.59, 1.]
                });
            }
            mesh.indices.extend([base, base + 1, base + 2, base + 1, base + 3, base + 2]);
        }
    }
    if time < 0.54 {
        let t = time / 0.54;
        for (i, lift) in [(2, 0.112), (13, 0.071), (18, 0.12), (29, 0.087)] {
            let up = 4. * t * (1. - t);
            let point = center + rays(i) * (0.038 + extent * t * 0.53) + Vec3::Y * lift * up;
            let v = (Vec3::Y * (1. - 2. * t) + rays(i) * 0.48).normalize();
            tube(mesh, point, point + v * 0.023, 0.011, [0.62, 1., 1.22, 1.]);
        }
    }
}

// Circular sections keep the exclamation readable at every camera yaw.
fn strike(mesh: &mut SurfaceMeshData, height: f32) {
    let ink = [0.2, 0.057, 0.026, 1.];
    let sun = [1.71, 0.75, 0.053, 1.];
    let p = Vec3::new(0., height, 0.);
    for (from, to, r, color) in [
        (0., 0.017, 0.041, ink),
        (0.017, 0.074, 0.046, sun),
        (0.121, 0.137, 0.034, ink),
        (0.137, 0.216, 0.036, sun),
        (0.216, 0.341, 0.052, sun),
        (0.341, 0.361, 0.051, [2.1, 1.57, 0.51, 1.]),
    ] {
        tube(mesh, p + Vec3::Y * from, p + Vec3::Y * to, r, color);
    }
}
