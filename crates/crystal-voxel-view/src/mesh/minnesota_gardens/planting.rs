//! Faceted flower cups and frosted shrubs, rooted in the source plot.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{GOLD, LEAF, Paint, radial};
use crate::mesh::{SurfaceMeshData, append_quad_colors};
use crate::scenery_finish::ATLAS_PAINT_UV;

const SNOW: Paint = [0.84, 0.917, 0.99, 1.];
const NEEDLE: Paint = [0.042, 0.23, 0.186, 1.];
const BERRY: Paint = [0.887, 0.037, 0.024, 1.];

fn shade([r, g, b, _]: Paint, gain: f32) -> Paint {
    [r * gain, g * gain, b * gain, 1.]
}

struct Plant<'a> {
    mesh: &'a mut SurfaceMeshData,
    root: Vec3,
    scale: Vec3,
}

impl Plant<'_> {
    fn face(&mut self, points: [Vec3; 4], colors: [Paint; 4]) {
        let p = points.map(|point| self.root + self.scale * point);
        let normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize();
        append_quad_colors(
            self.mesh,
            p.map(|v| v.to_array()),
            normal.to_array(),
            [ATLAS_PAINT_UV; 4],
            colors,
        );
    }

    // Two facets fold over a raised central vein. Stagger the longer,
    // flatter outer leaves with shorter leaves nestling against the stems.
    fn leaves(&mut self, angle: f32, winter: bool) {
        for i in 0_usize..6 {
            let axis = radial(angle + TAU * i as f32 / 6.);
            let outer = i.is_multiple_of(2);
            let (length, rise) = if outer {
                (0.426, 0.209)
            } else {
                (0.354, 0.432)
            };
            let tip = axis * length + Vec3::Y * rise;
            let middle = tip * 0.56 + Vec3::Y * 0.087;
            let width = Vec3::Y.cross(axis) * 0.136;
            let ridge = middle + Vec3::Y * 0.067;
            let leaf = if winter {
                NEEDLE
            } else if outer {
                [0.043, 0.315, 0.067, 1.]
            } else {
                [0.17, 0.48, 0.054, 1.]
            };
            let edge = if winter { SNOW } else { shade(leaf, 1.38) };
            let midrib = if winter && outer {
                shade(SNOW, 0.86)
            } else {
                leaf
            };
            self.face(
                [middle - width, tip, ridge, Vec3::ZERO],
                [leaf, edge, midrib, shade(leaf, 0.39)],
            );
            self.face(
                [middle + width, Vec3::ZERO, ridge, tip],
                [shade(leaf, 0.66), shade(leaf, 0.33), midrib, edge],
            );
        }
    }

    fn stem(&mut self, top: Vec3, axis: Vec3, color: Paint) {
        let cross = Vec3::Y.cross(axis);
        let ring = [
            axis * 0.026,
            -axis * 0.013 - cross * 0.0225,
            -axis * 0.013 + cross * 0.0225,
        ];
        for i in 0..3 {
            let a = ring[i];
            let b = ring[(i + 1) % 3];
            self.face(
                [a, top + a * 0.78, top + b * 0.78, b],
                [shade(color, 0.48), color, color, shade(color, 0.48)],
            );
        }
    }

    fn cup<const N: usize>(&mut self, head: Vec3, turn: f32, color: Paint) {
        let heart = if color == GOLD {
            [0.31, 0.067, 0.014, 1.]
        } else {
            GOLD
        };
        // Each pair of rim points forms one lobe. Both surfaces share
        // that scalloped lip so the flowers read from above and in profile.
        let axis = radial(turn);
        let ring: [[Vec3; 2]; N] = std::array::from_fn(|i| {
            let direction = radial(turn + TAU * i as f32 / N as f32);
            let (r, rise) = if i.is_multiple_of(2) {
                (0.144, 0.133)
            } else {
                (0.207, 0.221)
            };
            let tilt = 0.027 * direction.dot(axis);
            [
                head + direction * 0.029,
                head + direction * r + Vec3::Y * (rise + tilt),
            ]
        });
        let center = head + Vec3::Y * 0.108;
        let base = shade(color, 0.38);
        let rim = shade(color, 0.84);
        for i in 0..N {
            let [a, b] = ring[i];
            let [d, c] = ring[(i + 1) % N];
            self.face([a, b, c, d], [base, color, rim, base]);
            if i.is_multiple_of(2) {
                self.face(
                    [center, ring[(i + 2) % N][1], c, b],
                    [heart, rim, color, rim],
                );
            }
        }
    }

    // A compact cluster of red fruit capped by a small patch of snow.
    fn fruit(&mut self, base: Vec3, radius: f32) {
        let ring = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
        let middle = ring.map(|v| base + (v + Vec3::Y) * radius);
        let upper = ring.map(|v| base + (v * 0.64 + Vec3::Y * 1.84) * radius);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let a = base + ring[i] * (radius * 0.27);
            let b = base + ring[j] * (radius * 0.27);
            self.face(
                [a, middle[i], middle[j], b],
                [shade(BERRY, 0.31), BERRY, BERRY, shade(BERRY, 0.31)],
            );
            self.face(
                [middle[i], upper[i], upper[j], middle[j]],
                [BERRY, BERRY, shade(BERRY, 0.87), BERRY],
            );
        }
        let [a, b, c, d] = upper;
        self.face([a, d, c, b], [SNOW; 4]);
    }
}

/// A single low crown on the turf side of a path. The broad, folded
/// leaves survive the first frost. Stems are shorter than the garden
/// plots so the small flowers stay below a walking actor's knees.
pub(super) fn groundcover(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    scale: Vec3,
    turn: f32,
    flower: Option<Paint>,
    frost: bool,
) {
    let mut plant = Plant { mesh, root, scale };
    plant.leaves(turn, frost);
    let Some(color) = flower else { return };
    let axis = radial(turn + 0.87);
    let head = axis * 0.154 + Vec3::Y * 0.47;
    plant.stem(head, axis, LEAF);
    plant.cup::<10>(head, turn, color);
}

/// Three heads within a 0.43-unit radius. The animated model uses five
/// lobes per bloom, with three on the smaller street-border plants.
pub(super) fn flowers<const N: usize>(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    scale: Vec3,
    turn: f32,
    colors: [Paint; 3],
) {
    let mut plant = Plant { mesh, root, scale };
    plant.leaves(turn, false);
    for (i, color) in colors.into_iter().enumerate() {
        let angle = turn + TAU * i as f32 / 3.;
        let axis = radial(angle);
        let head = axis * 0.208 + Vec3::Y * [0.426, 0.609, 0.738][i];
        plant.stem(head, axis, LEAF);
        plant.cup::<N>(head, angle, color);
    }
}

pub(super) fn winterberry(mesh: &mut SurfaceMeshData, root: Vec3, scale: Vec3, turn: f32) {
    let mut plant = Plant { mesh, root, scale };
    plant.leaves(turn, true);
    for i in 0..3 {
        let axis = radial(turn + TAU * i as f32 / 3.);
        let top = axis * 0.229 + Vec3::Y * [0.53, 0.74, 0.405][i];
        plant.stem(top, axis, [0.374, 0.114, 0.033, 1.]);
        plant.fruit(top, 0.107);
        plant.fruit(top * 0.87 - axis * 0.062, 0.079);
    }
}

// The authentic prairie flower stamp in snow is a resting perennial cast
// through pale snow, not an unrelated evergreen bush or bright red berry.
// Reuse the source root and sway identity, but model short dry leaves and
// seed cases above the snow rather than inventing new fruit.
pub(super) fn dormant_prairie(mesh: &mut SurfaceMeshData, root: Vec3, scale: Vec3, turn: f32) {
    const STRAW: Paint = [0.47, 0.39, 0.28, 1.];
    const PALE: Paint = [0.71, 0.65, 0.51, 1.];
    const HUSK: Paint = [0.29, 0.25, 0.19, 1.];
    let mut p = Plant { mesh, root, scale };
    for i in 0..5 {
        let axis = radial(turn + TAU * i as f32 / 5.);
        let reach = 0.23 + 0.03 * (i % 3) as f32;
        let tip = axis * reach + Vec3::Y * (0.14 + 0.04 * (i % 2) as f32);
        let mid = tip * 0.55 + Vec3::Y * 0.08;
        let across = Vec3::Y.cross(axis) * 0.065;
        p.face(
            [Vec3::ZERO, mid - across, tip, mid + across],
            [HUSK, STRAW, PALE, STRAW],
        );
    }
    for i in 0..3 {
        let axis = radial(turn + TAU * i as f32 / 3.);
        let top = axis * 0.12 + Vec3::Y * [0.22, 0.30, 0.19][i];
        p.stem(top, axis, STRAW);
        let across = Vec3::Y.cross(axis) * 0.041;
        let edge = axis * 0.06 + Vec3::Y * 0.06;
        p.face(
            [top - edge, top - across, top + edge, top + across],
            [HUSK, STRAW, PALE, STRAW],
        );
    }
}
