//! Original compact spruce and cedar windbreaks for verified source pine
//! plots. Joined closed needle whorls give a dense deep silhouette rather
//! than tall dangling curtain cards. Summer and snow share exact geometry.
use super::{Canopy, branch, caps, join, radial, vertex};
use crate::mesh::SurfaceMeshData;
use bevy::prelude::Vec3;
use std::f32::consts::TAU;
impl Canopy {
    pub(super) fn dense_screen(&mut self, mesh: &mut SurfaceMeshData, cedar: bool, snow: bool) {
        let h = self.height;
        let w = self.width;
        let root = self.root;
        let bark = if cedar {
            Vec3::new(0.205, 0.119, 0.071)
        } else {
            Vec3::new(0.178, 0.092, 0.046)
        };
        branch(mesh, root, root + Vec3::Y * h * 0.96, w * 0.057, bark);
        // Broad low crown (starting around 18% height), with shorter,
        // separately layered limbs. Cedar has narrower but fuller upper fans.
        let tiers: &[(f32, f32, f32)] = if cedar {
            &[
                (0.19, 0.45, 0.25),
                (0.31, 0.46, 0.24),
                (0.44, 0.41, 0.24),
                (0.57, 0.34, 0.23),
                (0.70, 0.27, 0.20),
                (0.82, 0.17, 0.18),
            ]
        } else {
            &[
                (0.18, 0.51, 0.25),
                (0.29, 0.50, 0.26),
                (0.41, 0.45, 0.25),
                (0.52, 0.39, 0.25),
                (0.64, 0.31, 0.23),
                (0.75, 0.21, 0.22),
                (0.86, 0.12, 0.14),
            ]
        };
        for (k, &(level, rise_radius, rise)) in tiers.iter().enumerate() {
            let radius = w * rise_radius;
            let base = root + Vec3::Y * h * level;
            let turn = self.phase + k as f32 * 0.79;
            let foliage = if cedar {
                Vec3::new(0.074, 0.268, 0.125)
            } else {
                Vec3::new(0.035, 0.205, 0.112)
            };
            let green = foliage * (0.90 + 0.055 * k as f32);
            // Eight short structural branches hold each soft scalloped tier.
            // All tips remain inside the exact blocked source plot.
            for j in 0..6 {
                let a = turn + j as f32 * TAU / 6.;
                let axis = radial(a);
                let tip = base + axis * radius * 0.76 + Vec3::Y * h * rise * 0.07;
                branch(
                    mesh,
                    base + Vec3::Y * h * rise * 0.16,
                    tip,
                    w * 0.014,
                    bark * 0.79,
                );
            }
            const SIDES: u32 = 16;
            let first = mesh.positions.len() as u32;
            vertex(mesh, base - Vec3::Y * h * 0.025, Vec3::NEG_Y, green * 0.62);
            // Low and upper shoulders overlap the next tier without the
            // perfect horizontal discs of a cone stack. Longer even lobes
            // make genuine lateral bough ends at varied oblique heights.
            for (j, (rr, yy, ny)) in [
                (0.22, -0.012, -0.48),
                (1.0, 0.035, -0.08),
                (0.83, 0.10, 0.70),
                (0.30, rise * 0.78, 1.40),
            ]
            .into_iter()
            .enumerate()
            {
                let start = mesh.positions.len() as u32;
                for i in 0..SIDES {
                    let a = turn + i as f32 * TAU / SIDES as f32;
                    let axis = radial(a);
                    let lobe = if i % 2 == 0 { 1.0 } else { 0.87 };
                    let irregular = 0.91 + 0.07 * (a * 3.0 + turn).sin() + 0.035 * (a * 7.0).cos();
                    let droop = if j == 1 {
                        (a * 3.0 + turn).cos() * 0.017 - if cedar { 0.0 } else { 0.018 }
                    } else {
                        (a * 2.0 + turn).sin() * 0.008
                    };
                    let p =
                        base + axis * (radius * rr * lobe * irregular) + Vec3::Y * h * (yy + droop);
                    let normal = (axis + Vec3::Y * ny).normalize();
                    let pigment = green * (0.80 + 0.22 * j as f32 + 0.10 * (a * 3.0 + turn).sin());
                    let frost = if snow && ny > 0.2 {
                        (0.64 + 0.27 * (a * 4.0 + turn).sin().powi(2)) * (ny * 0.75).clamp(0., 1.)
                    } else {
                        0.
                    };
                    let paint = pigment.lerp(Vec3::new(0.81, 0.91, 0.98), frost);
                    vertex(mesh, p, normal, paint);
                }
                if j > 0 {
                    join(mesh, start - SIDES, SIDES);
                }
            }
            let last = mesh.positions.len() as u32;
            let top_y = (level + rise).min(1.0);
            let top_color = if snow {
                Vec3::new(0.85, 0.94, 1.0)
            } else {
                green * 1.16
            };
            vertex(mesh, root + Vec3::Y * h * top_y, Vec3::Y, top_color);
            caps(mesh, first, last, SIDES);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::foliage::{GroveFamily, Tree};
    #[test]
    fn source_screen_geometry_dense_low_snow_and_plain_share_anchors() {
        let mut dry = SurfaceMeshData::default();
        let mut snow = SurfaceMeshData::default();
        // Compare the actual new crown model rather than a seasonal
        // understory/root shelf which intentionally may change at ground.
        let canopy = || Canopy {
            root: Vec3::ZERO,
            width: 2.,
            height: 3.4,
            phase: 0.5,
            detail: Default::default(),
        };
        canopy().dense_screen(&mut dry, false, false);
        canopy().dense_screen(&mut snow, false, true);
        assert_eq!(dry.positions, snow.positions);
        assert_eq!(dry.indices, snow.indices);
        assert_ne!(dry.colors, snow.colors);
        let max = dry.positions.iter().map(|p| p[1]).fold(0.0_f32, f32::max);
        assert!(max < 4.4 && max > 2.5);
        assert!(
            dry.positions
                .iter()
                .filter(|p| p[1] > max * 0.2 && p[1] < max * 0.45)
                .map(|p| p[0].abs())
                .fold(0.0_f32, f32::max)
                > 0.65
        );
        assert!(dry.positions.len() < 3000);
        assert_eq!(
            GroveFamily::from_code(
                GroveFamily::Minnesota {
                    tree: Tree::ScreenSpruce,
                    kanto: false
                }
                .code()
            ),
            Some(GroveFamily::Minnesota {
                tree: Tree::ScreenSpruce,
                kanto: false
            })
        );
    }
}
