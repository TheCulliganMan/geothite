//! Branch structure for exposed rock, the river bottoms and bog margins.
//! All heights are fractions of the tree so prototype scaling carries the
//! branch tips and the trunk together.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::native_crown::Cluster;
use super::spray::Spray;
use super::winter::Snow;
use super::{Bough, Canopy};
use crate::mesh::SurfaceMeshData;

impl Canopy {
    /// Successive whorls turn around the leader. Each low pad forks into
    /// three distinct fans, with shorter, more upright growth at the top.
    pub(super) fn spruce(&mut self, mesh: &mut SurfaceMeshData, snow: bool) {
        let fir = Vec3::new(0.026, 0.19, 0.146).lerp(
            Vec3::new(0.085, 0.285, 0.092),
            0.47 + 0.41 * self.phase.sin(),
        );
        let snow = snow.then(|| Snow::new(self.phase));
        let fir = snow.map_or(fir, Snow::needles);
        let windward = super::radial(self.phase * 2.797);
        for tier in 0..7 {
            let age = tier as f32 / 6.;
            let spread = if snow.is_some() {
                self.width * (1.08 + 0.066 * self.phase.cos()) * (1. - 0.68 * age)
            } else {
                self.width * (1. - 0.73 * age)
            };
            let count = 7 - tier / 2;
            for i in 0..count {
                let turn = self.phase + tier as f32 * 2.4 + TAU * i as f32 / count as f32;
                let axis = super::radial(turn);
                let side = Vec3::Y.cross(axis);
                let fork = (turn * 5.17 + self.phase).sin();
                let shelter = 0.86 + 0.114 * axis.dot(windward) + 0.12 * fork;
                let lift = 0.32 + 0.57 * age + 0.023 * (turn * 3.1).sin();
                let base = self.root + Vec3::Y * self.height * lift;
                let droop = if snow.is_some() {
                    0.075 - 0.054 * age + 0.014 * fork
                } else {
                    0.139 - 0.134 * age + 0.029 * fork
                };
                let span = (axis * (0.87 * shelter) + side * (0.081 * fork)) * spread
                    - Vec3::Y * self.height * droop;
                let depth = self.height * (0.096 - age * 0.033);
                let pigment = fir * (0.77 + 0.52 * age + 0.11 * (turn * 4.).sin());
                self.detail.mark(mesh, Cluster::Spray);
                Spray {
                    width: 0.234 * spread,
                    depth,
                    pigment,
                    snow,
                }
                .append(mesh, base, base + span);
                for sign in [-1., 1.] {
                    let tip =
                        base + span * (0.84 + 0.111 * sign * fork) + side * (sign * spread * 0.29)
                            - Vec3::Y * depth * (0.32 + 0.38 * sign * fork);
                    self.detail.mark(mesh, Cluster::Lateral);
                    Spray {
                        width: 0.143 * spread,
                        depth: depth * 0.67,
                        pigment: pigment * (0.94 + sign * 0.12),
                        snow,
                    }
                    .lateral(mesh, base + span * 0.19, tip);
                }
            }
        }
        let base = self.root + Vec3::Y * self.height * 0.837;
        for i in 0..4 {
            let turn = self.phase + i as f32 * TAU / 4.;
            let tip = self.root
                + Vec3::Y * self.height * (1.007 - i as f32 * 0.019)
                + super::radial(turn) * self.width * (0.031 + i as f32 * 0.026);
            self.detail.mark(mesh, Cluster::Spray);
            Spray {
                width: self.width * 0.098,
                depth: self.width * 0.11,
                pigment: fir * 1.31,
                snow,
            }
            .append(mesh, base, tip);
        }
    }

    /// A high, wind-bent crown with open sky between the horizontal sprays.
    pub(super) fn white_pine(&mut self, mesh: &mut SurfaceMeshData, snow: bool) {
        let bark = Vec3::new(0.242, 0.109, 0.052);
        let lee = super::radial(self.phase) * self.width;
        let rise = self.height * 0.93;
        let upright = self.root + Vec3::Y * rise;
        let drift = lee * 0.137;
        let top = upright + drift;
        let bend = self.root.lerp(top, 0.46);
        // A tilted cylinder cuts through the soil on one side and floats on
        // the other. Shear upright rings so the entire flare sits on the plot.
        let first = mesh.positions.len();
        super::branch(mesh, self.root, upright, self.width * 0.098, bark);
        let slope = drift / rise;
        for (point, normal) in mesh.positions[first..]
            .iter_mut()
            .zip(&mut mesh.normals[first..])
        {
            let p = Vec3::from_array(*point);
            *point = (p + slope * (p.y - self.root.y)).to_array();
            // Inverse transpose of the same shear.
            let n = Vec3::from_array(*normal);
            *normal = (n - Vec3::Y * n.dot(slope)).normalize().to_array();
        }
        let needles = Vec3::new(0.048, 0.239, 0.194).lerp(
            Vec3::new(0.141, 0.353, 0.165),
            self.phase.cos() * 0.46 + 0.5,
        );
        let snow = snow.then(|| Snow::new(self.phase));
        let needles = snow.map_or(needles, Snow::needles);
        for i in 0..11 {
            let age = i as f32 / 10.;
            let turn = self.phase + i as f32 * 2.40;
            let axis = super::radial(turn);
            let along = Vec3::Y.cross(axis);
            let bend_angle = (turn * 3.16 + self.phase).cos();
            let span = self.width * (1. - 0.31 * age) * (1. + 0.12 * bend_angle);
            let base = bend.lerp(top, age * 0.80);
            let joint =
                base + axis * (span * 0.397) + Vec3::Y * self.height * (0.043 + 0.029 * bend_angle);
            super::branch(mesh, base, joint, span * 0.036, bark);
            let pigment = needles * (0.79 + 0.33 * age);
            Bough {
                center: joint,
                radius: Vec3::new(span * 0.322, self.height * 0.052, span * 0.322),
                tilt: -axis * 0.205,
                phase: turn,
                pigment,
            }
            .append(mesh, snow);
            for side in [-2., -1., 0., 1., 2.] {
                let tip = joint
                    + axis * span * (0.519 - side * side * 0.089)
                    + along * span * side * 0.213
                    + Vec3::Y * self.height * (0.022 + 0.043 * (turn + side).sin());
                self.detail.mark(mesh, Cluster::Spray);
                Spray {
                    width: span * 0.164,
                    depth: self.height * 0.058,
                    pigment: pigment * (1.04 + side * 0.067),
                    snow,
                }
                .append(mesh, joint.lerp(base, 0.30), tip);
            }
        }
        // Several weathered leaders make an uneven table rather than a
        // rounded cap. The tallest point leans out over the sheltered side.
        let joint = bend.lerp(top, 0.87);
        for i in 0..8 {
            let turn = self.phase + i as f32 * 2.4;
            let direction = super::radial(turn);
            let rank = i as f32 / 7.;
            let tip = top
                + direction * self.width * (0.097 + 0.37 * rank)
                + Vec3::Y * self.height * (0.087 - 0.096 * rank);
            self.detail.mark(mesh, Cluster::Spray);
            Spray {
                width: self.width * (0.134 + 0.045 * rank),
                depth: self.height * 0.057,
                pigment: needles * (1.32 - 0.38 * rank),
                snow,
            }
            .append(mesh, joint, tip);
        }
    }

    /// Long leaf curtains start under the umbrella and stop well above
    /// the approach side of the tree plot.
    pub(super) fn willow(&mut self, mesh: &mut SurfaceMeshData) {
        let bark = Vec3::new(0.232, 0.152, 0.091);
        let leaves = Vec3::new(0.191, 0.377, 0.076);
        let crown = self.root + Vec3::Y * self.height * 0.819;
        super::branch(mesh, self.root, crown, self.width * 0.116, bark);
        Bough {
            center: crown,
            radius: Vec3::new(self.width * 0.442, self.height * 0.198, self.width * 0.442),
            tilt: Vec3::ZERO,
            phase: self.phase,
            pigment: leaves,
        }
        .append(mesh, None);
        for i in 0..9 {
            let turn = self.phase + TAU * i as f32 / 9.;
            let axis = super::radial(turn);
            let rise = 0.709 + 0.061 * (turn * 3.).cos();
            let base = self.root + Vec3::Y * (self.height * 0.36);
            let fork = self.root + Vec3::Y * (self.height * rise) + axis * (self.width * 0.416);
            super::branch(mesh, base, fork, self.width * 0.059, bark);
            Bough {
                center: fork,
                radius: Vec3::new(self.width * 0.317, self.height * 0.176, self.width * 0.317),
                tilt: axis * 0.25,
                phase: turn,
                pigment: leaves * (1. + 0.127 * turn.sin()),
            }
            .append(mesh, None);
            for fringe in 0..4 {
                let angle = turn + (fringe as f32 - 1.5) * 0.49;
                let outward = super::radial(angle);
                let length = 0.239 + 0.148 * (0.5 + 0.5 * (angle * 7.3).sin());
                let start = fork + outward * self.width * 0.108;
                let base = fork + outward * self.width * 0.278;
                let tip = base - Vec3::Y * self.height * length;
                let pigment = Vec3::new(0.283, 0.472, 0.065) * (1. + angle.cos() * 0.17);
                self.detail.mark(mesh, Cluster::Spray);
                Spray {
                    width: self.width * 0.154,
                    depth: self.width * 0.128,
                    pigment,
                    snow: None,
                }
                .append(mesh, start, tip);
                let sweep = Vec3::Y.cross(outward) * (0.128 * self.width * angle.sin());
                self.detail.mark(mesh, Cluster::Spray);
                Spray {
                    width: self.width * 0.092,
                    depth: self.width * 0.075,
                    pigment: pigment * 1.23,
                    snow: None,
                }
                .append(
                    mesh,
                    start.lerp(tip, 0.13),
                    tip + sweep + outward * self.width * 0.103 - Vec3::Y * self.height * 0.054,
                );
            }
        }
    }

    /// Fine, separated sprays of copper-gold needles on an upright leader.
    pub(super) fn tamarack(&mut self, mesh: &mut SurfaceMeshData) {
        let bark = Vec3::new(0.261, 0.144, 0.074);
        let top = self.root + Vec3::Y * (self.height * 0.929);
        super::branch(mesh, self.root, top, self.width * 0.091, bark);
        let ochre = Vec3::new(0.465, 0.315, 0.029).lerp(
            Vec3::new(0.761, 0.463, 0.028),
            self.phase.sin() * 0.45 + 0.5,
        );
        for i in 0..23 {
            let age = i as f32 / 22.;
            let turn = self.phase + 2.40 * i as f32;
            let axis = super::radial(turn);
            let radius = self.width * (0.615 - 0.38 * age);
            let from = self.root + Vec3::Y * self.height * (0.257 + age * 0.585);
            let to = from + axis * (radius * 0.79) + Vec3::Y * self.height * 0.052;
            super::branch(mesh, from, to, self.width * 0.021, bark);
            let pigment = ochre * (0.69 + 0.28 * age);
            self.detail.mark(mesh, Cluster::Bud);
            Bough {
                center: from.lerp(to, 0.48),
                radius: Vec3::new(radius * 0.32, self.height * 0.071, radius * 0.32),
                tilt: -axis * 0.49,
                phase: turn,
                pigment,
            }
            .append(mesh, None);
            for side in [-1., 0., 1.] {
                let tip = to
                    + axis * radius * (0.43 - side * side * 0.15)
                    + Vec3::Y.cross(axis) * radius * side * 0.287
                    + Vec3::Y * self.height * (0.061 + 0.018 * (turn + side).cos());
                self.detail.mark(mesh, Cluster::Spray);
                Spray {
                    width: radius * 0.196,
                    depth: self.height * 0.044,
                    pigment: pigment * (1.16 + side * 0.14),
                    snow: None,
                }
                .append(mesh, from.lerp(to, 0.34), tip);
            }
        }
        Bough {
            center: top,
            radius: Vec3::new(self.width * 0.132, self.height * 0.108, self.width * 0.132),
            tilt: Vec3::ZERO,
            phase: self.phase,
            pigment: ochre * 1.18,
        }
        .append(mesh, None);
    }
}
