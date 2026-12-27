//! Small solid geometry in the coordinate system of a building ridge.
//! Heights start at the peak and positive Z faces the entrance.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::Vec3;

use super::super::{SurfaceMeshData, append_solid_quad, modeled_interiors};

pub(super) type Paint = [f32; 3];
pub(super) const CREAM: Paint = [0.91, 0.79, 0.55];
pub(super) const SNOW: Paint = [0.87, 0.92, 0.96];
pub(super) const BRASS: Paint = [0.97, 0.51, 0.065];
pub(super) const VERMILION: Paint = [0.74, 0.12, 0.054];
pub(super) const COPPER: Paint = [0.065, 0.38, 0.33];
pub(super) const LAKE: Paint = [0.04, 0.28, 0.52];
pub(super) const TIMBER: Paint = [0.26, 0.108, 0.052];
pub(super) const IRON: Paint = [0.056, 0.093, 0.13];
pub(super) const LAMP: Paint = [1., 0.76, 0.19];

pub(super) struct Roof<'a> {
    pub(super) mesh: &'a mut SurfaceMeshData,
    pub(super) ridge: Vec3,
    pub(super) unit: f32,
}

impl Roof<'_> {
    pub(super) fn block(&mut self, center: [f32; 3], size: [f32; 3], paint: Paint) {
        let mid = self.ridge + Vec3::from_array(center) * self.unit;
        let half = Vec3::from_array(size) * self.unit * 0.5;
        let a = mid - half;
        let b = mid + half;
        let first = self.mesh.positions.len();
        modeled_interiors::architecture_box(self.mesh, [a.x, b.x, a.y, b.y, a.z, b.z], paint);
        if paint == LAMP {
            let glass = first..self.mesh.positions.len();
            crate::city_lights::mark_window(self.mesh, glass, first, false);
        }
    }

    pub(super) fn face(&mut self, points: [Vec3; 4], paint: Paint) {
        let [a, b, c, _] = points;
        let normal = (b - a).cross(c - a).normalize();
        append_solid_quad(
            self.mesh,
            points.map(|p| (self.ridge + p * self.unit).to_array()),
            normal.to_array(),
            [paint[0], paint[1], paint[2], 1.],
        );
    }

    // Give angled spars a square section and closed ends. Choose a reference
    // axis away from the direction of the spar, including for horizontal axles.
    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, width: f32, paint: Paint) {
        let t = (b - a).normalize();
        let axis = if t.z.abs() < 0.9 { Vec3::Z } else { Vec3::Y };
        let u = axis.cross(t).normalize() * (0.5 * width);
        let v = t.cross(u);
        let offsets = [-u - v, u - v, u + v, v - u];
        for i in 0..4 {
            let p = offsets[i];
            let q = offsets[(i + 1) % 4];
            self.face([a + p, a + q, b + q, b + p], paint);
        }
        let mut near = offsets.map(|offset| a + offset);
        near.reverse();
        self.face(near, paint);
        self.face(offsets.map(|offset| b + offset), paint);
    }

    // A solid rim seen face-on from the street. Thickness along the axle
    // matters when the camera looks down into the open wheel.
    pub(super) fn rim(&mut self, center: Vec3, radius: f32, thickness: f32, paint: Paint) {
        let arc = |index: usize| {
            let (s, c) = (TAU * (index % 24) as f32 / 24.).sin_cos();
            let ray = Vec3::new(c, s, 0.);
            let outer = center + ray * radius;
            let inner = outer - ray * thickness;
            let dz = Vec3::Z * thickness * 0.54;
            [outer + dz, inner + dz, inner - dz, outer - dz]
        };
        for i in 0..24 {
            let a = arc(i);
            let b = arc(i + 1);
            for j in 0..4 {
                let k = (j + 1) % 4;
                self.face([a[j], b[j], b[k], a[k]], paint);
            }
        }
    }

    // A course of a turned roof or lantern, built from its radial profile.
    pub(super) fn course(&mut self, x: f32, low: [f32; 2], high: [f32; 2], paint: Paint) {
        let start = self.mesh.positions.len();
        let point = |[height, radius]: [f32; 2], i: usize| {
            let (s, c) = (TAU * (i % 12) as f32 / 12.).sin_cos();
            Vec3::new(x + radius * s, height, radius * c)
        };
        for i in 0..12 {
            self.face(
                [
                    point(low, i),
                    point(low, i + 1),
                    point(high, i + 1),
                    point(high, i),
                ],
                paint,
            );
        }
        if paint == LAMP {
            for i in start..self.mesh.uvs.len() {
                let [nx, _, nz] = self.mesh.normals[i];
                let pane = nx.abs().max(nz.abs()) > 0.9;
                self.mesh.uvs[i] = [
                    start as f32 / 16_777_216.,
                    crate::city_lights::UV_BASE + if pane { 0. } else { 0.25 },
                ];
            }
        }
    }

    pub(super) fn dome(&mut self) {
        self.course(0., [-1.3, 1.65], [0.5, 1.65], CREAM);
        self.course(0., [0.5, 1.7], [1.36, 1.7], IRON);
        for i in 0..16 {
            let (s, c) = (TAU * i as f32 / 16.).sin_cos();
            self.block([s * 1.68, 0.95, c * 1.68], [0.23, 1., 0.23], SNOW);
        }
        for (a, b, paint) in [
            ([1.34, 1.7], [1.34, 1.96], CREAM),
            ([1.34, 1.96], [1.55, 1.96], CREAM),
            ([1.55, 1.96], [1.68, 1.72], BRASS),
            ([1.68, 1.72], [2.38, 1.56], SNOW),
            ([2.38, 1.56], [2.98, 1.13], SNOW),
            ([2.98, 1.13], [3.37, 0.48], SNOW),
            ([3.37, 0.48], [3.90, 0.44], COPPER),
            ([3.9, 0.54], [4.45, 0.06], BRASS),
        ] {
            self.course(0., a, b, paint);
        }
        // Set the lantern on the column drum and add the eight raised ribs.
        self.course(0., [3.47, 0.46], [3.83, 0.46], LAMP);
        for i in 0..8 {
            let (s, c) = (FRAC_PI_4 * i as f32).sin_cos();
            let point = |r: f32, h: f32| Vec3::new(r * s, h, r * c);
            let arc = [
                point(1.74, 1.62),
                point(1.58, 2.39),
                point(1.15, 3.),
                point(0.49, 3.4),
            ];
            for edge in arc.windows(2) {
                self.beam(edge[0], edge[1], 0.106, CREAM);
            }
            self.beam(point(0.46, 3.4), point(0.46, 3.94), 0.087, COPPER);
        }
        self.block([0., 4.5, 0.], [0.14, 0.36, 0.14], BRASS);
    }

    pub(super) fn beacon(&mut self, stripe: Paint) {
        for (a, b, paint) in [
            ([-1., 1.26], [1., 1.1], SNOW),
            ([1., 1.1], [1.6, 1.05], stripe),
            ([1.6, 1.05], [2.45, 0.98], SNOW),
            ([2.45, 0.98], [2.69, 1.35], IRON),
            ([2.69, 1.35], [2.84, 1.35], stripe),
            ([2.84, 1.35], [2.86, 0.83], IRON),
            ([2.86, 0.83], [4.12, 0.83], LAMP),
            ([4.12, 0.83], [4.12, 1.14], IRON),
            ([4.12, 1.14], [4.29, 1.14], IRON),
            ([4.29, 1.14], [5.02, 0.09], stripe),
        ] {
            self.course(0., a, b, paint);
        }
        for i in 0..8 {
            let (s, c) = (i as f32 * FRAC_PI_4).sin_cos();
            self.block([0.82 * s, 3.5, 0.82 * c], [0.105, 1.31, 0.105], IRON);
        }
        // The gallery rail projects beyond the glass, with a post at each
        // joint, so the roof lantern reads clearly against the sky.
        for i in 0..12 {
            let point = |j: usize, h: f32| {
                let (s, c) = (TAU * (j % 12) as f32 / 12.).sin_cos();
                Vec3::new(1.27 * s, h, 1.27 * c)
            };
            self.beam(point(i, 2.8), point(i, 3.32), 0.067, IRON);
            self.beam(point(i, 3.31), point(i + 1, 3.31), 0.078, IRON);
        }
        self.block([0., 5.06, 0.], [0.2, 0.46, 0.2], BRASS);
        self.block([0., 0.4, 1.15], [0.34, 0.52, 0.16], IRON);
    }

    pub(super) fn clock(&mut self, casing: Paint, cap: Paint) {
        self.block([0., 0.68, 0.], [1.94, 2.65, 1.36], casing);
        for side in [-1., 1.] {
            self.block([0., 1.07, side * 0.71], [1.50, 1.50, 0.16], CREAM);
            self.block([0., 1.32, side * 0.81], [0.12, 0.59, 0.1], IRON);
            self.block([side * 0.17, 1.06, side * 0.81], [0.45, 0.12, 0.1], IRON);
            self.block([side * 0.88, 0.68, 0.], [0.14, 2.62, 1.49], BRASS);
        }
        self.block([0., 2.05, 0.], [2.37, 0.21, 1.92], IRON);
        self.course(0., [2.15, 1.14], [3.17, 0.15], cap);
        self.block([0., 3.23, 0.], [0.23, 0.55, 0.23], BRASS);
    }

    pub(super) fn silos(&mut self) {
        for x in [-3.8, -1.9, 0., 1.9, 3.8] {
            self.course(x, [-1.25, 0.91], [2.03, 0.91], CREAM);
            self.course(x, [1.5, 0.93], [1.69, 0.93], VERMILION);
            self.course(x, [2.03, 0.96], [2.56, 0.16], COPPER);
        }
        self.block([0., 2.65, 0.], [8.37, 0.47, 0.85], TIMBER);
        self.block([0., 2.91, 0.], [8.56, 0.13, 1.08], IRON);
        // The elevator has an enclosed conveyor and a glazed headhouse.
        self.block([-1.87, 3.81, 0.], [1.08, 1.85, 1.07], VERMILION);
        self.block([-1.87, 4.8, 0.], [1.36, 0.2, 1.4], IRON);
        self.block([-1.87, 4.29, 0.53], [0.78, 0.39, 0.14], LAMP);
        self.beam(
            Vec3::new(-1.56, 4.25, 0.),
            Vec3::new(3.24, 2.82, 0.),
            0.36,
            IRON,
        );
        for (x, h) in [(-0.6, 4.), (0.59, 3.65), (1.78, 3.3)] {
            self.block([x, (h + 2.9) * 0.5, 0.], [0.14, h - 2.9, 0.14], VERMILION);
        }
        self.block([-1.87, 3.04, 0.], [1.15, 1.31, 1.18], VERMILION);
        self.block([-1.87, 3.77, 0.], [1.43, 0.23, 1.49], IRON);
        self.block([-1.87, 3.38, 0.57], [0.7, 0.3, 0.1], LAMP);
    }

    pub(super) fn tank(&mut self, paint: Paint) {
        for x in [-0.72, 0.72] {
            for z in [-0.72, 0.72] {
                self.block([x, 0.23, z], [0.17, 2.16, 0.17], IRON);
            }
        }
        for side in [-0.72, 0.72] {
            for sign in [-1., 1.] {
                self.beam(
                    Vec3::new(0.72 * sign, -0.3, side),
                    Vec3::new(-0.72 * sign, 1.28, side),
                    0.09,
                    IRON,
                );
            }
        }
        self.block([0., 1.23, 0.], [2.57, 0.19, 2.57], IRON);
        self.course(0., [1.32, 1.24], [2.99, 1.24], paint);
        for h in [1.46, 2.68] {
            self.course(0., [h, 1.26], [h + 0.12, 1.26], CREAM);
        }
        self.course(0., [2.99, 1.39], [3.81, 0.10], IRON);
        self.block([0., 3.83, 0.], [0.26, 0.21, 0.26], BRASS);
    }

    pub(super) fn windmill(&mut self) {
        self.course(0., [-1., 1.04], [2.76, 0.64], CREAM);
        self.course(0., [2.76, 0.83], [3.39, 0.08], VERMILION);
        self.block([0., 3.38, 0.], [0.18, 0.24, 0.18], IRON);
        for i in 0..4 {
            let (s, c) = (0.59 + i as f32 * FRAC_PI_4 * 2.).sin_cos();
            let center = Vec3::new(0., 2.46, 0.99);
            let arm = Vec3::new(c, s, 0.);
            let across = Vec3::new(-s, c, 0.);
            for (start, end, width, paint) in [
                (0., 0.75, 0.1, TIMBER),
                (0.75, 2.03, 0.26, SNOW),
                (2.03, 2.28, 0.26, VERMILION),
            ] {
                let a = center + arm * start;
                let b = center + arm * end;
                let quad = [
                    a - across * width,
                    b - across * width,
                    b + across * width,
                    a + across * width,
                ];
                self.face(quad, paint);
                self.face([quad[3], quad[2], quad[1], quad[0]], paint);
            }
        }
        self.block([0., 2.46, 0.86], [0.46, 0.46, 0.56], BRASS);
    }

    pub(super) fn pennant(&mut self, x: f32, height: f32, paint: Paint) {
        self.block([x, height * 0.48, 0.], [0.105, height + 0.55, 0.105], IRON);
        self.block([x, height + 0.22, 0.], [0.22, 0.24, 0.22], BRASS);
        let cloth = self.mesh.positions.len();
        let mut left = Vec3::new(x, height, 0.);
        for (length, drop, fold, width, color) in [
            (0.42, 0.15, 0.12, 0.76, CREAM),
            (1.24, 0.10, 0.29, 0.46, paint),
            (2., 0.39, -0.04, 0.035, paint),
        ] {
            let right = Vec3::new(x + length, height - drop, fold);
            let a = left
                - Vec3::Y
                    * (if length < 1. {
                        0.96
                    } else if length < 1.5 {
                        0.76
                    } else {
                        0.46
                    });
            let b = right - Vec3::Y * width;
            self.face([left, a, b, right], color);
            self.face([right, b, a, left], color);
            left = right;
        }
        // Only the cloth bends. The pole, attachment edge and tip cap
        // remain fixed. Use the existing map-registered wind role shared
        // by all forward/shadow passes (and the reduced-motion preference).
        let root = self.ridge.x + x * self.unit;
        for (p, uv) in self.mesh.positions[cloth..]
            .iter()
            .zip(&mut self.mesh.uvs[cloth..])
        {
            let flex = ((p[0] - root) / (2. * self.unit)).clamp(0., 1.);
            *uv = [crate::north_light::CROWN_UV, flex * flex * 0.24];
        }
    }

    pub(super) fn lift_bridge(&mut self) {
        for x in [-2.35, 2.35] {
            for dx in [-0.43, 0.43] {
                self.block([x + dx, 1.34, 0.], [0.19, 4.4, 0.62], IRON);
            }
            for y in [0.35, 1.38, 2.41, 3.44] {
                self.block([x, y, 0.], [1.18, 0.17, 0.68], COPPER);
            }
            self.block([x, 3.74, 0.], [0.31, 0.44, 0.34], LAMP);
        }
        for x in [-2.35, 2.35] {
            for step in 0..3 {
                let low = 0.35 + step as f32 * 1.03;
                let offset = if step == 1 { 0.43 } else { -0.43 };
                self.beam(
                    Vec3::new(x + offset, low, 0.),
                    Vec3::new(x - offset, low + 1.03, 0.),
                    0.14,
                    COPPER,
                );
            }
        }
        self.block([0., 0.72, 0.], [3.98, 0.19, 0.61], IRON);
        for x in [-1.73, 1.73] {
            self.block([x, 1.56, 0.], [0.095, 1.73, 0.12], TIMBER);
        }
        self.block([0., 0.84, 0.], [3.82, 0.09, 0.57], BRASS);
        for h in [2.45, 3.4] {
            self.block([0., h, 0.], [3.84, 0.20, 0.40], IRON);
        }
        for i in 0..6 {
            let x = -1.91 + i as f32 * 0.637;
            let [a, b] = if i % 2 == 0 { [2.45, 3.4] } else { [3.4, 2.45] };
            let p = Vec3::new(x, a, 0.);
            let q = Vec3::new(x + 0.637, b, 0.);
            self.beam(p, q, 0.147, COPPER);
        }
    }

    pub(super) fn hearth(&mut self) {
        self.block([3.7, 0.48, -0.54], [0.84, 2.24, 0.87], TIMBER);
        self.block([3.7, 1.58, -0.54], [1.06, 0.23, 1.1], SNOW);
        self.block([3.7, 1.78, -0.54], [0.43, 0.25, 0.44], IRON);
    }
}
