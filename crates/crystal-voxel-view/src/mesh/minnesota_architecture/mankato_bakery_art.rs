//! Real clay-tile bakery roof and pastry-shaped hanging plaque.
//! The native 2D pie emblem stays recognizable, without a pixel decal.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
const CLAY: [f32; 3] = [0.39, 0.10, 0.067];
const DARK: [f32; 3] = [0.12, 0.038, 0.027];
pub(super) const SNOW: [f32; 3] = [0.87, 0.94, 0.98];
const GOLD: [f32; 3] = [0.74, 0.37, 0.08];
const CRUST: [f32; 3] = [0.83, 0.49, 0.18];
const FILLING: [f32; 3] = [0.34, 0.034, 0.036];
fn tint(c: [f32; 3], n: f32) -> [f32; 3] {
    c.map(|v| v * n)
}
fn height(d: f32) -> f32 {
    3.84 + 1.82 * (1. - ((d - 4.) / 3.66).abs()).max(0.)
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    for edge in [0.34, 7.66] {
        let f = |l: f32, r: f32, a: f32, b: f32, lift: f32, c: [f32; 3]| {
            let mut q = [
                [l, height(a) + lift, a],
                [r, height(a) + lift, a],
                [r, height(b) + lift, b],
                [l, height(b) + lift, b],
            ];
            if edge > 4. {
                q.reverse();
            }
            (q, c)
        };
        out.push(f(0.13, 7.87, edge, 4., 0., DARK));
        for row in 0..7 {
            let a = edge + (4. - edge) * row as f32 / 7.;
            let b = edge + (4. - edge) * (row + 1) as f32 / 7.;
            let off = if row % 2 == 0 { 0.0 } else { 0.48 };
            for c in -1i32..9 {
                let l = (0.15 + c as f32 * 0.96 + off).max(0.15);
                let r = (0.15 + (c + 1) as f32 * 0.96 + off - 0.036).min(7.85);
                if r <= l {
                    continue;
                }
                out.push(f(
                    l,
                    r,
                    a + (b - a) * 0.035,
                    b,
                    0.032,
                    tint(
                        CLAY,
                        0.91 + ((row * 7 + c.rem_euclid(5) * 3) % 9) as f32 * 0.023,
                    ),
                ));
            }
            let lip = b - (b - a) * 0.066;
            out.push(f(0.15, 7.85, lip, b, 0.049, tint(CLAY, 0.71)));
        }
        if snow {
            for i in 0..10 {
                let l = 0.25 + i as f32 * 0.75;
                let r = l + 0.75;
                let a = edge + (4. - edge) * (0.13 + ((i * 7) % 5) as f32 * 0.009);
                let b = edge + (4. - edge) * (0.13 + (((i + 1) * 7) % 5) as f32 * 0.009);
                let mut q = [
                    [l, height(a) + 0.10, a],
                    [r, height(b) + 0.10, b],
                    [r, height(4.) + 0.10, 4.],
                    [l, height(4.) + 0.10, 4.],
                ];
                if edge > 4. {
                    q.reverse();
                }
                out.push((q, SNOW));
            }
        }
    }
    for (a, b, ya, yb) in [(3.90, 4.0, 5.65, 5.75), (4.0, 4.10, 5.75, 5.65)] {
        out.push((
            [[0.12, ya, a], [7.88, ya, a], [7.88, yb, b], [0.12, yb, b]],
            if snow { SNOW } else { tint(CLAY, 0.8) },
        ));
    }
    out
}
// Native side-view baked pie: shallow broad dish, golden curved crust, and
// two steam wisps. A faintly rounded relief reads as a real hot pie on the
// facade rather than the old face-on circular waffle/coin.
pub(super) fn pie(c: f32, h: f32, d: f32) -> Vec<Face> {
    use std::f32::consts::TAU;
    const PAN: [f32; 3] = [0.43, 0.21, 0.08];
    const STEAM: [f32; 3] = [0.94, 0.78, 0.43];
    let mut out = Vec::new();
    let point = |x: f32, y: f32, z: f32| [c + x, h + y, z];
    let front = |q: [[f32; 3]; 4], k: [f32; 3]| (q.map(|[x, y, z]| point(x, y, z)), k);
    // The lower dish is tapered and scalloped across the original horizontal
    // pastry silhouette. Layer the actual pan rim in front of the baked lid.
    for i in 0..12 {
        let l = -1. + i as f32 / 6.;
        let r = l + 1. / 6.;
        let y = |u: f32| -0.39 + 0.13 * u.abs().powi(3);
        let z = |u: f32| d - 0.10 + 0.045 * u.abs();
        out.push(front(
            [
                [l * 0.76, y(l), z(l)],
                [r * 0.76, y(r), z(r)],
                [r, -0.082, d - 0.045],
                [l, -0.082, d - 0.045],
            ],
            tint(PAN, 0.90 + ((i * 7) % 5) as f32 * 0.06),
        ));
        out.push(front(
            [
                [l * 0.76, y(l), z(l)],
                [r * 0.76, y(r), z(r)],
                [r * 0.75, y(r) + 0.052, z(r) - 0.006],
                [l * 0.75, y(l) + 0.052, z(l) - 0.006],
            ],
            GOLD,
        ));
    }
    // Flattened oval top crust, rounded continuously in shallow depth.
    let ring =
        |r: f32, a: f32, depth: f32| point(1.04 * r * a.cos(), 0.105 + 0.30 * r * a.sin(), depth);
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let b = (i + 1) as f32 * TAU / 32.;
        for (ri, ro, zi, zo, k) in [
            (0.82, 1., d - 0.082, d - 0.047, GOLD),
            (0.58, 0.82, d - 0.11, d - 0.082, CRUST),
            (0., 0.58, d - 0.128, d - 0.11, [0.89, 0.57, 0.23]),
        ] {
            out.push((
                [
                    ring(ro, a, zo),
                    ring(ro, b, zo),
                    ring(ri, b, zi),
                    ring(ri, a, zi),
                ],
                tint(k, 0.94 + (i % 4) as f32 * 0.025),
            ));
        }
    }
    // Bright raised pie lip across the front bowl, fluted but never a grid.
    for i in 0..16 {
        let x = -1. + i as f32 / 8.;
        let r = x + 0.125;
        let top = |u: f32| 0.015 + 0.024 * u.abs();
        let lower = |u: f32| -0.078 + 0.055 * u.abs();
        out.push(front(
            [
                [x, lower(x), d - 0.147],
                [r, lower(r), d - 0.147],
                [r, top(r), d - 0.153],
                [x, top(x), d - 0.153],
            ],
            if i % 2 == 0 {
                [0.88, 0.56, 0.18]
            } else {
                CRUST
            },
        ));
    }
    // Three short baked vents on the dome, varied and shallow rather than a
    // dense waffle lattice. The two original steaming curls remain separate.
    for x in [-0.49, -0.02, 0.45] {
        out.push(front(
            [
                [x - 0.11, 0.13, d - 0.142],
                [x - 0.02, 0.12, d - 0.142],
                [x + 0.13, 0.29, d - 0.143],
                [x + 0.05, 0.29, d - 0.143],
            ],
            FILLING,
        ));
    }
    let steam = |x: f32| {
        [
            [x, 0.44],
            [x + 0.035, 0.50],
            [x - 0.022, 0.58],
            [x - 0.045, 0.65],
            [x + 0.025, 0.74],
        ]
    };
    for x in [-0.32, 0.29] {
        for w in steam(x).windows(2) {
            let [[a, b], [e, f]] = [w[0], w[1]];
            out.push(front(
                [
                    [a - 0.028, b, d - 0.12],
                    [a + 0.028, b, d - 0.12],
                    [e + 0.023, f, d - 0.12],
                    [e - 0.023, f, d - 0.12],
                ],
                STEAM,
            ));
        }
    }
    out
} // Alternating fabric bands fall from a proper sloped canopy; their rounded
// valance is articulated by three short facets, not a solid block.
pub(super) fn awning() -> Vec<Face> {
    let red = [0.48, 0.040, 0.06];
    let ivory = [0.88, 0.82, 0.64];
    let mut out = Vec::new();
    for i in 0..12 {
        let l = 0.24 + i as f32 * (7.52 / 12.);
        let r = l + 7.52 / 12.;
        let c = if i % 2 == 0 { red } else { ivory };
        out.push((
            [
                [l, 3.11, 0.08],
                [r, 3.11, 0.08],
                [r, 3.55, 0.92],
                [l, 3.55, 0.92],
            ],
            c,
        ));
        for j in 0..3 {
            let a = l + (r - l) * j as f32 / 3.;
            let b = l + (r - l) * (j + 1) as f32 / 3.;
            let bottom = if j == 1 { 2.79 } else { 2.87 };
            out.push((
                [
                    [a, bottom, 0.065],
                    [b, bottom, 0.065],
                    [b, 3.11, 0.065],
                    [a, 3.11, 0.065],
                ],
                tint(c, 0.88),
            ));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clay_roof_pie_and_awning_are_true_geometry() {
        let clear = roof(false);
        let snow = roof(true);
        assert!(clear.len() > 100 && snow.len() > clear.len());
        for (q, _) in clear.iter().chain(&snow) {
            assert!(q.iter().all(|v| v[0] >= 0.
                && v[0] <= 8.
                && v[2] >= 0.
                && v[2] <= 8.
                && v[1] > 3.8
                && v[1] < 5.9));
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        assert_eq!(pie(4., 4.47, 0.26).len(), 147);
        assert!(
            pie(4., 4.47, 0.26)
                .iter()
                .flat_map(|(q, _)| q)
                .all(|v| v[0] > 2.9 && v[0] < 5.1 && v[1] > 4.0 && v[1] < 5.3 && v[2] > 0.1)
        );
        assert_eq!(awning().len(), 48);
        assert!(awning().iter().flat_map(|(q, _)| q).all(|v| v[0] > 0.
            && v[0] < 8.
            && v[2] >= 0.
            && v[2] < 1.
            && v[1] > 2.7
            && v[1] < 3.6));
    }
    #[test]
    fn native_steaming_pie_has_wide_side_silhouette_and_no_reversed_front() {
        let p = pie(4., 4.47, 0.26);
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for (q, _) in &p {
            let signed = (0..4)
                .map(|i| q[i][0] * q[(i + 1) % 4][1] - q[(i + 1) % 4][0] * q[i][1])
                .sum::<f32>();
            assert!(signed > 0.);
            for v in q {
                for i in 0..2 {
                    lo[i] = lo[i].min(v[i]);
                    hi[i] = hi[i].max(v[i]);
                }
            }
        }
        assert!(hi[0] - lo[0] > 1.70 * (hi[1] - lo[1]));
        let steam = p
            .iter()
            .filter(|(q, _)| q.iter().all(|v| v[1] > 4.88))
            .count();
        assert_eq!(steam, 8);
    }
}
