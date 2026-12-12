//! Lakeside workshops, portage shelters and the ice harbor.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::roof::{BRASS, COPPER, CREAM, IRON, LAKE, LAMP, Paint, Roof, SNOW, TIMBER, VERMILION};

impl Roof<'_> {
    // Loft the hull between transverse stations. Bow and stern rise above
    // the center thwart. A narrow keel closes under the planked flanks.
    fn hull(&mut self, color: Paint) {
        let station = |i: usize, side: f32| {
            let t = i as f32 / 4. - 1.;
            let flare = 1. - t * t;
            let x = 2.82 * t;
            [
                Vec3::new(x * 0.81, 0.21 + 0.31 * t * t, side * 0.071),
                Vec3::new(x * 0.93, 0.43 + 0.36 * t * t, side * (0.08 + flare * 0.42)),
                Vec3::new(
                    x,
                    0.91 + 0.61 * t * t * t * t,
                    side * (0.082 + flare * 0.56),
                ),
            ]
        };
        for i in 0..8 {
            let [k, bow, rail] = station(i, 1.);
            let [n, next, top] = station(i + 1, 1.);
            let mirror = |p: Vec3| Vec3::new(p.x, p.y, -p.z);
            for (points, paint) in [([k, n, next, bow], TIMBER), ([bow, next, top, rail], color)] {
                self.face(points, paint);
                let mut back = points.map(mirror);
                back.reverse();
                self.face(back, paint);
            }
            self.face([rail, top, mirror(top), mirror(rail)], TIMBER);
            self.face([k, mirror(k), mirror(n), n], TIMBER);
            for (start, end) in [(rail, top), (mirror(rail), mirror(top))] {
                self.beam(start, end, 0.109, CREAM);
            }
        }
        for i in [0, 8] {
            let near = station(i, 1.);
            let far = station(i, -1.);
            for step in 0..2 {
                let mut panel = [near[step], far[step], far[step + 1], near[step + 1]];
                if i == 0 {
                    panel.reverse();
                }
                self.face(panel, TIMBER);
            }
        }
        for x in [-0.98, 0.98] {
            self.block([x, 0.031, 0.], [0.31, 0.91, 1.07], TIMBER);
        }
        self.block([0., 0.09, 0.], [3.52, 0.29, 0.48], IRON);
    }

    pub(super) fn canoe(&mut self) {
        self.hull(VERMILION);
        for side in [-1., 1.] {
            let at = |t: f32| Vec3::new(side * t, 1.82 + t * 0.61, -0.12 * side);
            self.beam(at(-1.64), at(1.76), 0.116, TIMBER);
            self.beam(at(1.13), at(2.11), 0.33, BRASS);
            self.beam(at(1.8), at(2.14), 0.35, COPPER);
        }
    }

    pub(super) fn sailboat(&mut self, headsail: Paint) {
        self.hull(LAKE);
        self.block([-0.44, 2.54, 0.], [0.14, 3.43, 0.14], TIMBER);
        self.block([-0.44, 4.25, 0.], [0.24, 0.31, 0.24], LAMP);
        self.block([0.92, 1.29, 0.], [2.83, 0.11, 0.13], TIMBER);
        for (span, head, color) in [(2.62, 4.11, SNOW), (-1.92, 3.69, headsail)] {
            let at = |t: f32, h: f32| {
                let x = span * t;
                let y = 1.34 + (1. - 0.94 * t) * (head - 1.34) * h;
                Vec3::new(x - 0.44, y, 0.88 * t * (1. - t))
            };
            for i in 0..4 {
                let left = i as f32 * 0.25;
                let right = left + 0.25;
                let panel = [at(left, 0.), at(right, 0.), at(right, 1.), at(left, 1.)];
                self.face(panel, color);
                self.face([panel[3], panel[2], panel[1], panel[0]], color);
            }
            self.beam(at(0., 1.), Vec3::new(span - 0.44, 1.09, 0.), 0.05, IRON);
        }
    }

    pub(super) fn walleye(&mut self) {
        // Brass fish vane cut from sheets with a raised back and forked tail.
        self.block([0., 1.07, 0.], [0.14, 3.24, 0.14], IRON);
        self.block([0., 1.11, 0.], [3.94, 0.11, 0.13], IRON);
        self.block([0., 1.11, 0.], [0.13, 0.11, 2.72], IRON);
        for (x, z) in [(-1.94, 0.), (1.94, 0.), (0., 1.33), (0., -1.33)] {
            self.block([x, 1.11, z], [0.22, 0.25, 0.22], BRASS);
        }
        self.course(0., [-0.35, 0.56], [0.55, 0.21], COPPER);
        let outline = [
            (-2.06, 2.45, 2.32, 0.045),
            (-1.24, 2.93, 1.88, 0.21),
            (-0.34, 3.04, 1.77, 0.29),
            (0.66, 2.87, 1.92, 0.23),
            (1.41, 2.52, 2.26, 0.10),
        ];
        for side in [-1., 1.] {
            for chord in outline.windows(2) {
                let section = |(x, hi, lo, r): (f32, f32, f32, f32)| {
                    [
                        Vec3::new(x, lo, 0.),
                        Vec3::new(x, 2.4, side * r),
                        Vec3::new(x, hi, 0.),
                    ]
                };
                let a = section(chord[0]);
                let b = section(chord[1]);
                for (i, paint) in [(0, BRASS), (1, COPPER)] {
                    let mut face = [a[i], b[i], b[i + 1], a[i + 1]];
                    if side < 0. {
                        face.reverse();
                    }
                    self.face(face, paint);
                }
            }
            self.block([-1.26, 2.51, side * 0.17], [0.19, 0.2, 0.11], IRON);
            let a = Vec3::new(1.34, 2.41, 0.);
            let b = Vec3::new(2.12, 2.41 + 0.53 * side, 0.);
            self.beam(a, b, 0.31, COPPER);
        }
        self.beam(
            Vec3::new(-0.54, 2.91, 0.),
            Vec3::new(0.18, 3.36, 0.),
            0.26,
            BRASS,
        );
    }

    pub(super) fn ice_star(&mut self) {
        let center = Vec3::new(0., 2.38, 0.);
        self.block([0., 0.02, 0.], [3.32, 0.88, 1.47], IRON);
        self.block([0., 0.48, 0.], [3.66, 0.16, 1.5], SNOW);
        self.block([0., 1.25, -0.16], [0.27, 2.26, 0.31], LAKE);
        self.rim(center, 1.52, 0.19, LAKE);
        for i in 0..6 {
            let (s, c) = (i as f32 * TAU / 6.).sin_cos();
            let axis = Vec3::new(s, c, 0.);
            let side = Vec3::new(c, -s, 0.);
            let hub = center + Vec3::Z * 0.11;
            self.beam(hub, hub + axis * 2.12, 0.21, SNOW);
            for direction in [-1., 1.] {
                self.beam(
                    hub + axis * 1.13,
                    hub + axis * 1.69 + side * direction * 0.47,
                    0.16,
                    SNOW,
                );
            }
        }
        self.block(center.to_array(), [0.65, 0.65, 0.49], COPPER);
        self.block([0., 2.38, 0.27], [0.39, 0.39, 0.15], LAMP);
    }

    pub(super) fn survey_beacon(&mut self) {
        self.tank(LAKE);
        for (i, paint) in [(0, SNOW), (1, VERMILION)] {
            self.course(
                0.,
                [1.71 + 0.21 * i as f32, 1.255],
                [1.92 + 0.21 * i as f32, 1.255],
                paint,
            );
        }
        self.block([0., 4.08, 0.], [0.34, 0.46, 0.34], LAMP);
    }
}
