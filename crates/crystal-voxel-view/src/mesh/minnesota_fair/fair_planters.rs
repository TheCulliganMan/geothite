//! Shaped Fair flower urns and hand-formed petals, not colored box stacks.
//! Only the right two source columns of native 85 are blocked; the left
//! half always remains exactly the original public walk.
use super::{CEDAR, CREAM, IRON, Lot, Paint, append_solid_quad};
use bevy::prelude::Vec3;
use std::f32::consts::TAU;

const LEAF: Paint = [0.12, 0.36, 0.045];
const LEAF_RIM: Paint = [0.28, 0.52, 0.095];
const MOSS: Paint = [0.07, 0.21, 0.065];

fn color_mix(a: Paint, b: Paint, t: f32) -> Paint {
    std::array::from_fn(|k| a[k] * (1. - t) + b[k] * t)
}
fn radial(theta: f32) -> Vec3 {
    Vec3::new(theta.cos(), 0., theta.sin())
}

impl Lot<'_> {
    fn plant_face(&mut self, points: [Vec3; 4], color: Paint) {
        let [a, b, c, _] = points;
        let normal = (b - a).cross(c - a).normalize();
        let root = Vec3::new(self.x, 0., self.z);
        append_solid_quad(
            self.surface,
            points.map(|p| (root + p * self.unit).to_array()),
            normal.to_array(),
            [color[0], color[1], color[2], 1.],
        );
    }

    fn flower_petals(&mut self, center: Vec3, r: f32, n: usize, angle: f32, ink: Paint) {
        for i in 0..n {
            let t = angle + TAU * i as f32 / n as f32;
            let dir = radial(t);
            let side = radial(t + TAU * 0.25);
            let a = center + dir * r * 0.12;
            let b = center + dir * r * 0.60 + side * r * 0.23 + Vec3::Y * r * 0.16;
            let c = center + dir * r + Vec3::Y * r * 0.28;
            let d = center + dir * r * 0.60 - side * r * 0.23 + Vec3::Y * r * 0.16;
            let fold = center + dir * r * 0.61 + Vec3::Y * r * 0.035;
            // Two folded facets per petal, both sides visible from any orbit.
            for (q, tone) in [
                ([a, b, c, fold], ink),
                ([a, fold, c, d], color_mix(ink, CREAM, 0.20)),
            ] {
                self.plant_face(q, tone);
                self.plant_face([q[3], q[2], q[1], q[0]], tone);
            }
        }
        // Raised, rounded seed disk in a small ring of facets.
        for i in 0..10 {
            let a = radial(TAU * i as f32 / 10.);
            let b = radial(TAU * (i + 1) as f32 / 10.);
            self.plant_face(
                [
                    center + a * r * 0.23,
                    center + b * r * 0.23,
                    center + b * r * 0.10 + Vec3::Y * r * 0.12,
                    center + a * r * 0.10 + Vec3::Y * r * 0.12,
                ],
                [0.87, 0.56, 0.065],
            );
        }
    }

    pub(super) fn planter(&mut self, snowy: bool) {
        // Cast iron feet, a recessed cedar casket, fine slats and beveled
        // cream rim. Its narrow authentic footprint leaves the left half open.
        for z in [0.43, 3.57] {
            self.block([3., 0.08, z], [1.29, 0.16, 0.37], IRON);
        }
        self.block([3., 0.32, 2.], [1.47, 0.49, 3.57], CEDAR);
        self.block([3., 0.19, 2.], [1.56, 0.12, 3.69], IRON);
        for z in [0.40, 0.80, 1.20, 1.60, 2.00, 2.40, 2.80, 3.20, 3.60] {
            for x in [2.277, 3.723] {
                self.block([x, 0.36, z], [0.038, 0.36, 0.035], [0.32, 0.12, 0.04]);
            }
        }
        for x in [2.28, 3.72] {
            self.block([x, 0.60, 2.], [0.13, 0.12, 3.75], CREAM);
        }
        for z in [0.19, 3.81] {
            self.block([3., 0.60, z], [1.56, 0.12, 0.13], CREAM);
        }
        self.block(
            [3., 0.58, 2.],
            [1.28, 0.075, 3.46],
            if snowy {
                [0.87, 0.93, 0.97]
            } else {
                [0.19, 0.10, 0.045]
            },
        );
        if snowy {
            for i in 0..5 {
                let z = 0.54 + i as f32 * 0.73;
                let x = if i % 2 == 0 { 2.78 } else { 3.22 };
                let top = 0.94 + 0.06 * (i % 3) as f32;
                self.block(
                    [x, (0.64 + top) * 0.5, z],
                    [0.045, top - 0.64, 0.045],
                    [0.38, 0.25, 0.17],
                );
                self.block(
                    [x, top + 0.02, z],
                    [0.092, 0.087, 0.085],
                    [0.47, 0.30, 0.16],
                );
            }
            return;
        }
        for i in 0..10 {
            let x = if i % 2 == 0 { 2.73 } else { 3.27 };
            let z = 0.44 + 0.346 * i as f32;
            let top = 1.06 + 0.09 * ((i * 7) % 4) as f32;
            let root = Vec3::new(x, 0.63, z);
            self.block([x, (top + 0.63) * 0.5, z], [0.053, top - 0.63, 0.053], LEAF);
            // Three gently curved multi-facet leaves lifted out of the soil.
            for j in 0..3 {
                let theta = i as f32 * 1.77 + j as f32 * TAU / 3.;
                let dr = radial(theta);
                let n = radial(theta + TAU * 0.25);
                let a = root + Vec3::Y * (0.13 + 0.03 * j as f32);
                let b = a + dr * 0.16 + n * 0.095 + Vec3::Y * 0.13;
                let c = a + dr * 0.25 + Vec3::Y * 0.25;
                let d = a + dr * 0.13 - n * 0.095 + Vec3::Y * 0.11;
                let fold = a + dr * 0.12 + Vec3::Y * 0.16;
                for (q, t) in [([a, b, c, fold], LEAF_RIM), ([a, fold, c, d], MOSS)] {
                    self.plant_face(q, t);
                    self.plant_face([q[3], q[2], q[1], q[0]], t);
                }
            }
            let center = Vec3::new(x, top, z);
            self.flower_petals(
                center,
                0.20 + 0.027 * (i % 3) as f32,
                if i % 3 == 0 { 5 } else { 7 },
                i as f32 * 0.64,
                if i % 3 == 0 {
                    [0.82, 0.055, 0.035]
                } else if i % 3 == 1 {
                    [0.97, 0.46, 0.025]
                } else {
                    [0.94, 0.82, 0.62]
                },
            );
        }
    }
}
