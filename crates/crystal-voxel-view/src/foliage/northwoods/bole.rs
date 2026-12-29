//! The exposed base of a trunk. All ground contacts fit inside the plot
//! even after replacing the prototype's offset with the instance offset.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::{Canopy, Tree};
use crate::mesh::SurfaceMeshData;

impl Canopy {
    /// Torqued flutes swell out of the ground and disappear into the trunk.
    /// The trunk can move 0.32 plots on either axis, leaving less than 0.18
    /// for the exposed roots. A wider base would also shrink the instanced
    /// crown when the forest library fits its roots to the blocked square.
    pub(super) fn roots(&self, mesh: &mut SurfaceMeshData, tree: Tree, spacing: f32) {
        const SIDES: u32 = 20;
        let winter = tree.is_winter();
        let bark = match tree {
            Tree::Birch | Tree::WinterBirch | Tree::AtlasAspen | Tree::WinterAtlasAspen => Vec3::new(0.31, 0.269, 0.227),
            Tree::Willow | Tree::WinterWillow => Vec3::new(0.169, 0.111, 0.064),
            _ => Vec3::new(0.18, 0.083, 0.037),
        };
        let moss = match tree {
            _ if winter => {
                Vec3::new(0.78, 0.907, 1.)
            }
            Tree::Spruce | Tree::WhitePine => Vec3::new(0.083, 0.27, 0.137),
            _ => Vec3::new(0.191, 0.324, 0.061),
        };
        let soil = if winter {
            Vec3::new(0.353, 0.54, 0.74)
        } else {
            Vec3::new(0.061, 0.048, 0.021)
        };
        // The visible root flare scales with trunk girth. Scaling it only
        // with tree height made a narrow spruce stand on a tall pedestal.
        let collar = (spacing * 0.155).min(self.height * 0.092);
        for row in 0..3 {
            let start = mesh.positions.len() as u32;
            for i in 0..SIDES {
                let angle = self.phase + TAU * i as f32 / SIDES as f32;
                let axis = super::radial(angle + row as f32 * 0.063);
                let flank = [0., 1., 0., -1.][i as usize % 4];
                let age = 0.5 + 0.5 * (angle * 3. + self.phase).cos();
                let ridge = [1., 0.23, 0., 0.38][i as usize % 4] * (0.72 + 0.28 * age);
                let patch = (angle * 2.).sin() * 0.29 + 0.46;
                let (reach, rise, color) = match row {
                    0 => (0.102 + ridge * 0.072, 0., soil.lerp(moss, patch * 0.34)),
                    1 => (
                        0.082 + ridge * 0.043,
                        0.14 + ridge * 0.23,
                        bark.lerp(moss, if winter { 0.95 } else { patch * (1. - ridge * 0.66) }),
                    ),
                    _ => (0.054 + ridge * 0.017, 0.80 + patch * 0.32, bark),
                };
                let p = self.root + axis * (spacing * reach) + Vec3::Y * (collar * rise);
                let slope = [1.38, 0.72, 0.14][row];
                let turn = Vec3::Y.cross(axis) * flank * [0.12, 0.48, 0.13][row];
                let n = (axis + turn + Vec3::Y * slope).normalize();
                super::vertex(mesh, p, n, color * (0.71 + ridge * 0.25 + 0.08 * age));
            }
            if row > 0 {
                super::join(mesh, start - SIDES, SIDES);
            }
        }
        if !winter && self.phase.cos() > 0.15 {
            for i in 0..3 {
                let axis = super::radial(self.phase + i as f32 * 0.61);
                let base = self.root + Vec3::Y * self.height * (0.071 + 0.031 * i as f32);
                shelf(mesh, base, axis, spacing * (0.171 - 0.011 * i as f32));
            }
        }
    }

    /// Small dark lenticels interrupt the pale strips of paper bark.
    /// They are part of the trunk rings so they cannot float or z-fight.
    pub(super) fn birch_trunk(&self, mesh: &mut SurfaceMeshData, spacing: f32) {
        const SIDES: u32 = 9;
        for row in 0usize..26 {
            let start = mesh.positions.len() as u32;
            let lift = match row {
                0 => 0.,
                25 => 0.73,
                _ => 0.081 + 0.058 * ((row - 1) / 3) as f32 + [0., 0.009, 0.016][(row - 1) % 3],
            };
            let thickness = 0.087 - 0.092 * lift;
            for i in 0..SIDES {
                let angle = self.phase + TAU * i as f32 / SIDES as f32;
                let axis = super::radial(angle);
                let nick = (angle * 2. + row.div_ceil(3) as f32 * 1.29).cos();
                let height = if row == 0 { 0. } else { lift + nick * 0.009 };
                let color = if row % 3 == 2 && nick > 0.31 {
                    Vec3::new(0.085, 0.059, 0.041)
                } else {
                    Vec3::new(0.89, 0.819, 0.718) * (0.83 + 0.156 * angle.cos())
                };
                let p = self.root + axis * spacing * thickness + Vec3::Y * self.height * height;
                super::vertex(mesh, p, axis, color);
            }
            if row > 0 {
                super::join(mesh, start - SIDES, SIDES);
            }
        }
    }
}

// Bracket fungi form overlapping apricot shelves with a pale rim.
fn shelf(mesh: &mut SurfaceMeshData, base: Vec3, axis: Vec3, size: f32) {
    let side = Vec3::Y.cross(axis);
    let first = mesh.positions.len() as u32;
    let center = base + axis * size * 0.61;
    super::vertex(
        mesh,
        center - Vec3::Y * size * 0.16,
        Vec3::NEG_Y,
        Vec3::new(0.34, 0.164, 0.061),
    );
    for i in 0..8 {
        let (s, c) = (TAU * i as f32 / 8.).sin_cos();
        let edge = axis * c + side * s;
        let p = center + size * (edge * 0.39 + Vec3::Y * s * s * 0.069);
        super::vertex(mesh, p, edge, Vec3::new(0.98, 0.686, 0.289));
    }
    let top = mesh.positions.len() as u32;
    super::vertex(
        mesh,
        center + Vec3::Y * size * 0.18,
        Vec3::Y,
        Vec3::new(0.687, 0.113, 0.018),
    );
    super::caps(mesh, first, top, 8);
}
