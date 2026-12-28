//! Authored low-poly farm tractor, directly preserving the native plot axes.
//! Local coordinates are rearward distance, height, and lateral offset.
type P = [f32; 3];
type C = [f32; 4];
pub(super) type Face = ([P; 4], C);
const RUBBER: C = [0.055, 0.065, 0.090, 1.];
const TREAD: C = [0.09, 0.11, 0.15, 1.];
const IRON: C = [0.19, 0.23, 0.27, 1.];
const GOLD: C = [0.93, 0.65, 0.29, 1.];
const SNOW: C = [0.92, 0.96, 0.98, 1.];
const GLASS: C = [0.15, 0.43, 0.51, 1.];
const WOOD: C = [0.47, 0.29, 0.16, 1.];
const LAMP: C = [1.0, 0.92, 0.69, 1.];
fn tint(c: C, k: f32) -> C {
    [c[0] * k, c[1] * k, c[2] * k, c[3]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
struct Model {
    faces: Vec<Face>,
}
impl Model {
    fn face(&mut self, mut p: [P; 4], c: C, outward: P) {
        // Native world points use x=-rearward, so reverse once after
        // determining local outward winding.
        let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let n = if dot(n, n) < 1e-10 {
            cross(sub(p[2], p[0]), sub(p[3], p[0]))
        } else {
            n
        };
        if dot(n, outward) > 0. {
            p.reverse();
        }
        self.faces.push((p, c));
    }
    fn prism(&mut self, b: [f32; 6], c: C) {
        let [a, d, l, h, n, s] = b;
        let p = [
            [a, l, n],
            [d, l, n],
            [d, l, s],
            [a, l, s],
            [a, h, n],
            [d, h, n],
            [d, h, s],
            [a, h, s],
        ];
        for (ids, normal, k) in [
            ([0, 1, 2, 3], [0., -1., 0.], 0.86),
            ([4, 5, 6, 7], [0., 1., 0.], 1.05),
            ([0, 4, 5, 1], [0., 0., -1.], 0.89),
            ([3, 7, 6, 2], [0., 0., 1.], 1.),
            ([0, 3, 7, 4], [-1., 0., 0.], 0.93),
            ([1, 2, 6, 5], [1., 0., 0.], 0.83),
        ] {
            self.face(ids.map(|i| p[i]), tint(c, k), normal);
        }
    }
    // Octagonal, bevel-corner hood/roof profiles rather than cuboid bodies.
    // Cross-sections preserve the same max halfwidth and source plot envelope.
    fn shell(&mut self, sections: &[(f32, f32, f32, f32, f32)], c: C, winter: bool) {
        let ring = |(a, bottom, top, w, bevel): (f32, f32, f32, f32, f32)| {
            [
                [a, bottom, -w + bevel],
                [a, bottom, w - bevel],
                [a, bottom + bevel, w],
                [a, top - bevel, w],
                [a, top, w - bevel],
                [a, top, -w + bevel],
                [a, top - bevel, -w],
                [a, bottom + bevel, -w],
            ]
        };
        let outward = [
            [0., -1., 0.],
            [0., -1., 1.],
            [0., 0., 1.],
            [0., 1., 1.],
            [0., 1., 0.],
            [0., 1., -1.],
            [0., 0., -1.],
            [0., -1., -1.],
        ];
        for pair in sections.windows(2) {
            let a = ring(pair[0]);
            let b = ring(pair[1]);
            for j in 0..8 {
                let k = (j + 1) % 8;
                self.face(
                    [a[j], a[k], b[k], b[j]],
                    tint(c, if (3..=5).contains(&j) { 1.06 } else { 0.90 }),
                    outward[j],
                );
                if winter && (3..=5).contains(&j) {
                    let snow = |mut p: P| {
                        p[1] += 0.042;
                        p
                    };
                    self.face(
                        [snow(a[j]), snow(a[k]), snow(b[k]), snow(b[j])],
                        SNOW,
                        outward[j],
                    );
                }
            }
        }
        for (s, normal) in [
            (sections[0], [-1., 0., 0.]),
            (*sections.last().unwrap(), [1., 0., 0.]),
        ] {
            let p = ring(s);
            let center = [s.0, (s.1 + s.2) * 0.5, 0.];
            for j in 0..8 {
                self.face([center, p[j], p[(j + 1) % 8], center], tint(c, 0.9), normal);
            }
        }
    }
    fn wheel_ring(&mut self, a: f32, y: f32, z: f32, side: f32, rings: &[(f32, f32, C)], n: usize) {
        for pair in rings.windows(2) {
            let (r0, d0, c) = pair[0];
            let (r1, d1, _) = pair[1];
            for i in 0..n {
                let alpha = std::f32::consts::TAU * i as f32 / n as f32;
                let beta = std::f32::consts::TAU * (i + 1) as f32 / n as f32;
                let p = |r: f32, d: f32, t: f32| [a + r * t.cos(), y + r * t.sin(), z + side * d];
                let out = [
                    ((alpha + beta) * 0.5).cos() * (d1 - d0).abs(),
                    ((alpha + beta) * 0.5).sin() * (d1 - d0).abs(),
                    side * (r0 - r1).abs(),
                ];
                self.face(
                    [
                        p(r0, d0, alpha),
                        p(r0, d0, beta),
                        p(r1, d1, beta),
                        p(r1, d1, alpha),
                    ],
                    c,
                    out,
                );
            }
        }
    }
    fn wheel(&mut self, a: f32, r: f32, side: f32) {
        let z = side * 1.34;
        let tire = [
            (r * 0.70, -0.42, RUBBER),
            (r * 0.94, -0.32, RUBBER),
            (r, -0.20, RUBBER),
            (r, 0.20, RUBBER),
            (r * 0.94, 0.35, RUBBER),
            (r * 0.73, 0.44, RUBBER),
            (r * 0.54, 0.44, IRON),
            (r * 0.54, 0.46, GOLD),
            (r * 0.44, 0.47, tint(GOLD, 1.12)),
            (r * 0.32, 0.49, tint(GOLD, 0.94)),
            (0., 0.49, GOLD),
        ];
        self.wheel_ring(a, r, z, side, &tire, 24);
        // Distinct paired agricultural chevrons; tyres have an actual broad
        // shoulder and recessed metal dish rather than dark spherical discs.
        for i in 0..24 {
            let theta = std::f32::consts::TAU * i as f32 / 24.;
            for (d0, d1, skew) in [(-0.30, -0.015, 0.09), (0.015, 0.30, -0.09)] {
                let p =
                    |d: f32, t: f32, rad: f32| [a + rad * t.cos(), r + rad * t.sin(), z + side * d];
                let angle = theta + skew;
                self.face(
                    [
                        p(d0, angle - 0.045, r * 1.018),
                        p(d0, angle + 0.045, r * 1.018),
                        p(d1, theta + 0.045, r * 1.023),
                        p(d1, theta - 0.045, r * 1.023),
                    ],
                    TREAD,
                    [theta.cos(), theta.sin(), 0.],
                );
            }
        }
        self.wheel_ring(
            a,
            r,
            z,
            side,
            &[
                (r * 0.18, 0.50, IRON),
                (r * 0.14, 0.57, tint(IRON, 1.22)),
                (0., 0.57, IRON),
            ],
            12,
        );
        for i in 0..6 {
            let t = std::f32::consts::TAU * i as f32 / 6.;
            let d = r * 0.26;
            let aa = a + d * t.cos();
            let yy = r + d * t.sin();
            let zz = z + side * 0.50;
            self.prism(
                [
                    aa - 0.04,
                    aa + 0.04,
                    yy - 0.04,
                    yy + 0.04,
                    zz - 0.025,
                    zz + 0.025,
                ],
                IRON,
            );
        }
    }
    fn fender(&mut self, enamel: C, side: f32, winter: bool) {
        let a = 4.44;
        let y = 1.17;
        let r = 1.29;
        let z = side * 1.35;
        for i in 0..12 {
            let t = 0.17 + (std::f32::consts::PI - 0.34) * i as f32 / 12.;
            let q = 0.17 + (std::f32::consts::PI - 0.34) * (i + 1) as f32 / 12.;
            let p = |angle: f32, rad: f32, l: f32| {
                [a + rad * angle.cos(), y + rad * angle.sin(), z + l]
            };
            self.face(
                [p(t, r, -0.51), p(q, r, -0.51), p(q, r, 0.51), p(t, r, 0.51)],
                enamel,
                [t.cos(), t.sin(), 0.],
            );
            for l in [-0.51, 0.51] {
                self.face(
                    [p(t, r, l), p(q, r, l), p(q, r - 0.10, l), p(t, r - 0.10, l)],
                    tint(enamel, 0.80),
                    [0., 0., l.signum()],
                );
            }
            if winter && i > 1 && i < 10 {
                self.face(
                    [
                        p(t, r + 0.045, -0.45),
                        p(q, r + 0.045, -0.45),
                        p(q, r + 0.045, 0.45),
                        p(t, r + 0.045, 0.45),
                    ],
                    SNOW,
                    [t.cos(), t.sin(), 0.],
                );
            }
        }
    }
}
pub(super) fn faces(green: bool, winter: bool) -> Vec<Face> {
    let enamel = if green {
        [0.23, 0.48, 0.19, 1.]
    } else {
        [0.74, 0.13, 0.15, 1.]
    };
    let mut m = Model { faces: Vec::new() };
    m.prism([0.45, 5.75, 0.69, 1.07, -0.89, 0.89], IRON);
    m.shell(
        &[
            (0.59, 1.10, 1.95, 0.72, 0.15),
            (0.82, 1.10, 2.13, 0.89, 0.18),
            (2.72, 1.10, 2.22, 0.92, 0.18),
            (2.96, 1.10, 2.18, 0.87, 0.15),
        ],
        enamel,
        winter,
    );
    // Shadowed nose grille, six raised louvers, two inset ivory headlamps.
    m.prism([0.43, 0.59, 1.26, 1.84, -0.66, 0.66], IRON);
    for i in 0..6 {
        let y = 1.31 + i as f32 * 0.08;
        m.prism(
            [0.40, 0.45, y, y + 0.032, -0.56, 0.56],
            [0.45, 0.49, 0.52, 1.],
        );
    }
    for side in [-1., 1.] {
        let z = side * 0.65;
        m.prism([0.39, 0.63, 1.81, 2.01, z - 0.13, z + 0.13], IRON);
        m.prism([0.36, 0.41, 1.84, 1.98, z - 0.105, z + 0.105], LAMP);
        // The real 2D livery has a cream stripe and dark side cooling slots.
        let w = side * 0.915;
        m.prism([0.90, 2.76, 1.92, 2.025, w - 0.018, w + 0.018], GOLD);
        for i in 0..5 {
            let a = 0.96 + i as f32 * 0.18;
            m.prism(
                [a, a + 0.076, 1.40, 1.77, w - 0.02, w + 0.02],
                tint(IRON, 0.78),
            );
        }
        let foot = side * 1.06;
        for k in 0..2 {
            let y = 0.63 + k as f32 * 0.25;
            m.prism([2.83, 3.33, y, y + 0.10, foot - 0.24, foot + 0.24], IRON);
            for i in 0..3 {
                let a = 2.91 + i as f32 * 0.13;
                m.prism(
                    [a, a + 0.038, y + 0.10, y + 0.119, foot - 0.21, foot + 0.21],
                    tint(IRON, 1.24),
                );
            }
        }
        // Cab pillar divisions and glass slopes give a genuine two-pane door,
        // slender framing, silver handles, diagonal reflection and small lamps.
        let z = side * 0.99;
        m.prism([3.03, 4.99, 1.92, 3.45, z - 0.027, z + 0.027], IRON);
        for (a, b) in [(3.13, 3.86), (3.99, 4.89)] {
            m.prism([a, b, 2.16, 3.34, z - 0.043, z + 0.043], GLASS);
            m.face(
                [
                    [a + 0.05, 2.33, z + side * 0.05],
                    [a + 0.16, 2.33, z + side * 0.05],
                    [b - 0.05, 3.24, z + side * 0.05],
                    [b - 0.12, 3.27, z + side * 0.05],
                ],
                [0.39, 0.67, 0.71, 1.],
                [0., 0., side],
            );
        }
        m.prism([3.88, 3.97, 2.07, 3.45, z - 0.07, z + 0.07], enamel);
        m.prism([3.1, 4.95, 1.97, 2.11, z - 0.045, z + 0.045], enamel);
        m.prism([3.20, 3.37, 2.12, 2.19, z - 0.08, z + 0.08], IRON);
        m.prism([4.74, 4.99, 1.87, 2.03, z - 0.13, z + 0.13], GOLD);
        m.fender(enamel, side, winter);
        m.wheel(1.36, 0.76, side);
        m.wheel(4.44, 1.17, side);
    }
    // A real dark cockpit with front/rear glazing and structural roof pillars.
    m.prism([3.03, 5.02, 1.08, 1.97, -0.99, 0.99], tint(enamel, 0.78));
    m.prism([3.01, 5.02, 2.10, 3.42, -0.87, 0.87], GLASS);
    for a in [2.98, 4.91] {
        for z in [-1.00, 0.86] {
            m.prism([a, a + 0.14, 1.99, 3.55, z, z + 0.14], enamel);
        }
    }
    m.shell(
        &[
            (2.82, 3.49, 3.70, 1.10, 0.075),
            (2.98, 3.49, 3.77, 1.16, 0.09),
            (5.05, 3.49, 3.77, 1.16, 0.09),
            (5.22, 3.49, 3.70, 1.10, 0.075),
        ],
        enamel,
        winter,
    );
    m.prism([1.54, 1.73, 2.14, 3.07, 0.62, 0.81], IRON);
    m.prism([1.48, 1.79, 3.04, 3.14, 0.57, 0.86], tint(IRON, 0.85));
    if green {
        // Native second prop has a timber farm cart. Preserve it, but give its
        // sideboards real separations, iron underframe and treaded wheels.
        m.prism([5.7, 7.0, 0.67, 0.87, -0.15, 0.15], IRON);
        m.prism([6.85, 11.35, 0.85, 1.08, -1.64, 1.64], WOOD);
        for side in [-1., 1.] {
            let z = side * 1.55;
            for j in 0..3 {
                let y = 1.08 + j as f32 * 0.25;
                m.prism(
                    [6.85, 11.35, y, y + 0.224, z - 0.11, z + 0.11],
                    tint(WOOD, 1. - j as f32 * 0.055),
                );
            }
            for a in [6.95, 8.42, 9.87, 11.15] {
                m.prism(
                    [a, a + 0.13, 0.97, 1.89, z - 0.15, z + 0.15],
                    tint(WOOD, 0.74),
                );
            }
            if winter {
                m.prism([6.85, 11.35, 1.82, 1.91, z - 0.11, z + 0.11], SNOW);
            }
            // Wheel exact old cart axle remains, separate smaller profile.
            m.wheel_ring(
                9.33,
                0.71,
                side * 1.60,
                side,
                &[
                    (0.52, -0.32, RUBBER),
                    (0.71, -0.19, RUBBER),
                    (0.71, 0.19, RUBBER),
                    (0.53, 0.31, RUBBER),
                    (0.39, 0.31, IRON),
                    (0.39, 0.33, GOLD),
                    (0., 0.34, GOLD),
                ],
                20,
            );
        }
        for a in [6.85, 11.12] {
            for j in 0..3 {
                let y = 1.08 + j as f32 * 0.25;
                m.prism([a, a + 0.23, y, y + 0.224, -1.44, 1.44], WOOD);
            }
        }
    }
    m.faces
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_tractor_keeps_plot_and_real_winter_geometry() {
        for green in [false, true] {
            let dry = faces(green, false);
            let snow = faces(green, true);
            assert!(dry.len() > 900);
            assert!(snow.len() > dry.len());
            assert!(dry.iter().all(|(p, _)| p.iter().all(|q| q[0] >= 0.35
                && q[0] <= if green { 11.36 } else { 5.76 }
                && q[1] >= -0.04
                && q[1] <= 3.80
                && q[2].abs() <= 1.94)));
            assert!(
                snow.iter()
                    .all(|(p, _)| p.iter().flatten().all(|x| x.is_finite()))
            );
            assert!(snow.iter().filter(|(_, c)| *c == SNOW).count() > 30);
            assert!(dry.iter().any(|(_, c)| *c == LAMP));
            assert!(dry.iter().filter(|(_, c)| *c == TREAD).count() == 192);
            assert!(dry.iter().any(|(_, c)| *c == GLASS));
        }
    }
}
