//! The opening between the major limbs and the profile of the crown make
//! the four broadleaf families recognizable from above and from street level.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::native_crown::Cluster;
use super::spray::Spray;
use super::{Bough, Canopy, Tree};
use crate::mesh::SurfaceMeshData;

impl Canopy {
    pub(super) fn broadleaf(&mut self, mesh: &mut SurfaceMeshData, tree: Tree, bark: Vec3) {
        let green = match tree {
            Tree::Oak => Vec3::new(0.26, 0.366, 0.052),
            Tree::Birch => Vec3::new(0.235, 0.447, 0.108),
            Tree::Crabapple => Vec3::new(0.127, 0.313, 0.101),
            _ => Vec3::new(0.079, 0.365, 0.112),
        };
        for i in 0..10 {
            let turn = self.phase + i as f32 * 2.4;
            let t = i as f32 / 9.;
            let direction = super::radial(turn);
            let anchor = self.root + Vec3::Y * self.height * (0.239 + t * 0.34);
            // Old oaks spread wide on a level scaffold. Birch foliage
            // climbs a much taller, narrower leader with hints of sky.
            let (reach, lift, width, height) = match tree {
                Tree::Oak => (0.465 * (1. - t * t * t), 0.557 + t * 0.287, 0.371, 0.154),
                Tree::Birch => (0.303 * (1. - t * t), 0.421 + t * 0.419, 0.293, 0.163),
                Tree::Crabapple => (0.37 * (1. - t * t), 0.481 + t * 0.345, 0.347, 0.174),
                _ => (
                    0.409 * (1. - t * t),
                    0.464 + t * 0.388,
                    0.369 - t * 0.104,
                    0.171,
                ),
            };
            let center = self.root
                + Vec3::Y * self.height * (lift + 0.026 * (turn * 3.).cos())
                + direction * self.width * reach;
            super::branch(mesh, anchor, center, self.width * 0.044, bark);
            let pigment = green * (0.721 + t * 0.41 + 0.109 * turn.cos());
            let radius = Vec3::new(width * self.width, height * self.height, width * self.width);
            Bough {
                center,
                radius,
                tilt: direction * 0.19,
                phase: turn,
                pigment,
            }
            .append(mesh, None);
            for bud in 0..3 {
                let angle = turn + bud as f32 * TAU / 3.;
                let axis = super::radial(angle);
                let tip =
                    center + (axis * 0.68 + Vec3::Y * (0.38 + (angle * 4.).sin() * 0.24)) * radius;
                let flowering = tree == Tree::Crabapple && (bud + i) % 3 != 0;
                let leaf = if flowering {
                    Vec3::new(0.956, 0.21, 0.32)
                        .lerp(Vec3::new(0.987, 0.63, 0.62), 0.45 + 0.43 * angle.sin())
                } else {
                    pigment * (1. + 0.18 * angle.sin())
                };
                self.detail.mark(mesh, Cluster::Bud);
                Bough {
                    center: tip,
                    radius: radius * 0.539,
                    tilt: axis * 0.16,
                    phase: angle,
                    pigment: leaf,
                }
                .append(mesh, None);
                if flowering {
                    self.detail.mark(mesh, Cluster::Blossom);
                    blossom(mesh, tip, radius, angle);
                } else {
                    for sign in [-1., 1.] {
                        let reach = super::radial(angle + sign * 0.431) * 0.817;
                        let rise = if tree == Tree::Birch { -0.34 } else { 0.23 };
                        let end = tip + (reach + Vec3::Y * (rise + sign * 0.19)) * radius;
                        self.detail.mark(mesh, Cluster::Spray);
                        Spray {
                            width: radius.x * (31.8 / 100.0),
                            depth: radius.y * 0.307,
                            pigment: leaf * (1.045 + sign * 0.11),
                            snow: None,
                        }
                        .append(mesh, tip.lerp(center, 0.34), end);
                    }
                }
            }
        }
    }
}

// Five scalloped petals curve around a raised pollen disk. The back of
// the flower sinks into the bud even on the outside of a leaning bough.
fn blossom(mesh: &mut SurfaceMeshData, bud: Vec3, radius: Vec3, angle: f32) {
    const SIDES: u32 = 15;
    let normal = (super::radial(angle) + Vec3::Y * 1.29).normalize();
    let side = Vec3::Y.cross(normal).normalize();
    let across = normal.cross(side);
    let center = bud + normal * radius * 0.51;
    let size = radius.x * (0.382 + 0.055 * angle.sin());
    let blush = Vec3::new(0.879, 0.153, 0.234);
    let first = mesh.positions.len() as u32;
    super::vertex(mesh, bud, -normal, blush);
    for ring in 0..2 {
        for i in 0..SIDES {
            let (s, c) = (TAU * i as f32 / SIDES as f32).sin_cos();
            let outward = side * c + across * s;
            let (span, lift, color) = if ring == 1 {
                (0.286, 0.148, Vec3::new(1., 0.505, 0.034))
            } else if i.is_multiple_of(3) {
                (0.453, 0.041, blush)
            } else {
                (1., 0.314, Vec3::new(1., 0.871, 0.784))
            };
            let p = center + (outward * span + normal * lift) * size;
            super::vertex(mesh, p, (normal + outward * 0.29).normalize(), color);
        }
    }
    super::join(mesh, first + 1, SIDES);
    let top = mesh.positions.len() as u32;
    super::vertex(
        mesh,
        center + normal * (size * 0.357),
        normal,
        Vec3::new(1., 0.822, 0.112),
    );
    super::caps(mesh, first, top, SIDES);
}
