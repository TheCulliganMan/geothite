//! A whole fern crown, its fiddlehead and any orchids share one draw mesh.
//! Only the transform and the choice of colony depend on the source plot.
use bevy::math::{Quat, Vec3};
use bevy::prelude::Transform;
use std::f32::consts::TAU;

use super::{BOTANICAL, NATIVE_SWAY_TAG, Plant, Plot, SurfaceMeshData, WOODLAND, seed};

pub(super) const COUNT: usize = 6;

pub(super) fn dress(plants: &mut Vec<Plant>, plot: Plot, base: f32, [x, z]: [i32; 2]) {
    let [w, d] = plot.cell();
    let unit = w.min(d);
    if !unit.is_finite() || unit <= 0. || seed(x, z, 381) < 0.14 {
        return;
    }
    // Tuck crowns into alternating corners away from the trunk. A tall
    // drawing can use the empty space behind the tree's foot as well.
    let [west, east, north, south] = plot.bounds;
    let u = 0.57 + seed(x, z, 382) * 0.14;
    let v = 0.56 + seed(x, z, 383) * 0.16;
    let px = if seed(x, z, 384) < 0.5 {
        u * w
    } else {
        east - west - u * w
    };
    let pz = if seed(x, z, 385) < 0.45 {
        v * d
    } else {
        south - north - v * d
    };
    let radius = (plot.clearance(px, pz) - unit * 0.025).min(unit * 0.87);
    if radius < unit * 0.4 {
        return;
    }
    let root = Vec3::new(west + px, base, north + pz);
    let overlaps = |p: &Plant| {
        p.transform.translation.distance_squared(root)
            < (0.64 * (p.transform.scale.x + radius)).powi(2)
    };
    // Preserve fallen wood, mushrooms and saplings. Replace ordinary
    // herbs at this root so we don't draw a second crown underneath it.
    if plants.iter().any(|p| p.variant >= BOTANICAL && overlaps(p)) {
        return;
    }
    plants.retain(|p| !overlaps(p));
    let colony = seed(x.div_euclid(7), z.div_euclid(7), 386);
    let bloom = seed(x, z, 387) < 0.26 + 0.58 * colony;
    let form = ((seed(x, z, 388) * 3.) as usize).min(2);
    plants.push(Plant {
        variant: WOODLAND + form + if bloom { 3 } else { 0 },
        transform: Transform {
            translation: root,
            rotation: Quat::from_rotation_y(seed(x, z, 389) * TAU),
            scale: Vec3::new(radius, radius * (1.27 + 0.30 * seed(x, z, 390)), radius),
        },
    });
}

struct Crown(SurfaceMeshData);

impl Crown {
    fn face(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Vec3) {
        let normal = (b - a).cross(c - a).normalize();
        let first = self.0.positions.len() as u32;
        for mut p in [a, b, c] {
            p.y = p.y.max(0.);
            self.0.positions.push(p.to_array());
            self.0.normals.push(normal.to_array());
            self.0.colors.push(color.extend(1.).to_array());
            self.0.uvs.push([NATIVE_SWAY_TAG, 0.075 * p.y * p.y]);
        }
        self.0.indices.extend([first, first + 1, first + 2]);
    }

    // A raised keel catches a stripe of light along the folded blade.
    fn blade(&mut self, root: Vec3, tip: Vec3, width: f32, color: Vec3) {
        let side = Vec3::Y.cross(tip - root).normalize() * width;
        let mid = root.lerp(tip, 0.45) - Vec3::Y * width * 0.48;
        self.face(root, tip, mid + side, color);
        self.face(root, mid - side, tip, color * 0.73);
    }

    fn stem(&mut self, a: Vec3, b: Vec3, width: f32) {
        let axis = (b - a).normalize();
        let u = axis.any_orthonormal_vector() * width;
        let v = axis.cross(u);
        let ring = [u, v * 0.866 - u * 0.5, -v * 0.866 - u * 0.5];
        let green = Vec3::new(0.31, 0.53, 0.055);
        for i in 0..3 {
            let (p, q) = (ring[i], ring[(i + 1) % 3]);
            self.face(a + p, a + q, b + q, green);
            self.face(a + p, b + q, b + p, green);
        }
    }

    fn frond(&mut self, dir: Vec3, length: f32, lift: f32, paint: Vec3) {
        let along = |t: f32| dir * (length * t) + Vec3::Y * (lift * t * (1.75 - t * 1.30));
        // One continuous taper along the frond. Only upright flower stalks
        // and the curled fiddlehead need a full cross section.
        let side = Vec3::Y.cross(dir);
        let mut left = -side * 0.036;
        let mut right = -left;
        for i in 0..5 {
            let t = 0.16 + i as f32 * 0.165;
            let root = along(t);
            let span = side * (0.036 - 0.019 * t);
            self.face(left, root - span, root + span, paint);
            self.face(left, root + span, right, paint);
            left = root - span;
            right = root + span;
            let reach = 0.27 - 0.16 * t;
            let color = paint * (0.59 + t * 0.64);
            for sign in [-1., 1.] {
                let tip = root
                    + (dir * 0.74 + dir.cross(Vec3::Y) * sign) * reach
                    + Vec3::Y * (0.09 - 0.095 * t);
                self.blade(root, tip, reach * 0.43, color);
            }
        }
        self.blade((left + right) * 0.5, along(1.), 0.078, paint * 1.25);
    }

    fn slipper(&mut self, base: Vec3, facing: Vec3, size: f32) {
        let up = Vec3::Y * size;
        let side = Vec3::Y.cross(facing) * size;
        let front = facing * size;
        let neck = base + up * 1.23 + front * 0.09;
        self.stem(base, neck, size * 0.035);
        for i in 0..3 {
            let root = base.lerp(neck, 0.15 + 0.17 * i as f32);
            let spread = if i == 1 { -0.34 } else { 0.29 };
            self.blade(
                root,
                root + side * spread + up * 0.38 + front * 0.16,
                0.13 * size,
                Vec3::new(0.22, 0.54, 0.042),
            );
        }
        let ivory = Vec3::new(1., 0.94, 0.81);
        self.blade(neck, neck + up * 0.32 - front * 0.12, 0.17 * size, ivory);
        for sign in [-1., 1.] {
            self.blade(
                neck,
                neck + side * sign * 0.38 + up * 0.10 + front * 0.10,
                0.115 * size,
                ivory,
            );
        }
        // A hollow pink pouch with a flared lip and a dark throat.
        let center = neck + front * 0.17;
        let ring = |i: usize| {
            let (s, c) = (TAU * (i % 8) as f32 / 8.).sin_cos();
            side * c * 0.19 + front * s * 0.155
        };
        for i in 0..8 {
            let (p, q) = (ring(i), ring(i + 1));
            let (a, b) = (center + p - up * 0.10, center + q - up * 0.10);
            let (c, d) = (center + p * 0.77 + up * 0.06, center + q * 0.77 + up * 0.06);
            let rose = Vec3::new(1., 0.068, 0.38);
            self.face(a, b, center - up * 0.26, rose * 0.71);
            self.face(a, c, d, rose);
            self.face(a, d, b, rose.lerp(ivory, 0.22));
            self.face(c, center - up * 0.05, d, Vec3::new(0.56, 0.018, 0.10));
        }
    }
}

pub(super) fn prototype(index: usize) -> SurfaceMeshData {
    let mut crown = Crown(SurfaceMeshData::default());
    let form = index % 3;
    let paint = [
        Vec3::new(0.13, 0.48, 0.065),
        Vec3::new(0.32, 0.59, 0.046),
        Vec3::new(0.056, 0.40, 0.15),
    ][form];
    for i in 0..8 {
        let angle = i as f32 * 2.4 + form as f32 * 0.21;
        let dir = Vec3::new(angle.cos(), 0., angle.sin());
        let height = seed(i, form as i32, 394);
        crown.frond(dir, 0.98 - 0.27 * height, 0.70 + 0.71 * height, paint);
    }
    let mut tip = Vec3::X * 0.09;
    for i in 0..=9 {
        let angle = i as f32 * 0.62;
        let radius = 0.15 - i as f32 * 0.012;
        let next = Vec3::new(0.24 - radius * angle.cos(), 0.82 + radius * angle.sin(), 0.);
        crown.stem(tip, next, 0.026);
        tip = next;
    }
    if index >= 3 {
        crown.slipper(-Vec3::X * 0.22, Vec3::Z, 1.08);
        if form != 0 {
            crown.slipper(Vec3::X * 0.28, Vec3::X, 0.81);
        }
    }
    crown.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foliage::{GroveFamily, Tree};

    #[test]
    fn cluster_geometry_has_a_bounded_cost_and_anchored_roots() {
        for form in 0..COUNT {
            let mesh = prototype(form);
            assert!(mesh.indices.len() <= 420 * 3);
            for (position, uv) in mesh.positions.iter().zip(&mesh.uvs) {
                assert!(position[1] > 0. || uv[1] == 0.);
            }
        }
    }

    #[test]
    fn repeated_forest_plots_reuse_six_forms_without_crossing_the_path() {
        let plot = Plot::isolated([0., 16., 0., 16.]);
        let mut counts = [0; COUNT];
        for x in -12..12 {
            for z in -12..12 {
                let site = [2 * x, 2 * z];
                let plants = |tree| {
                    let family = GroveFamily::Minnesota { tree, kanto: false };
                    super::super::ground_plants(plot, 3., site, family, crate::understory::Density::Sparse)
                };
                let clear = plants(Tree::AtlasSpruce);
                assert_eq!(clear, plants(Tree::AtlasSpruce));
                let mut crowns = clear.iter().filter(|p| p.variant >= WOODLAND);
                if let Some(plant) = crowns.next() {
                    assert!(crowns.next().is_none());
                    counts[plant.variant - WOODLAND] += 1;
                    let root = plant.transform.translation;
                    assert_eq!(root.y, 3.);
                    assert!(plot.clearance(root.x, root.z) >= plant.transform.scale.x);
                }
                assert!(
                    plants(Tree::SnowAtlasSpruce)
                        .iter()
                        .all(|p| p.variant < WOODLAND)
                );
            }
        }
        assert!(counts.iter().all(|&n| n > 1));
    }
}
