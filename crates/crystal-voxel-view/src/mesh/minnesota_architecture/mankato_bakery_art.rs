//! Real clay-tile bakery roof and pastry-shaped hanging plaque.
//! The native 2D pie emblem stays recognizable, without a pixel decal.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
const CLAY: [f32; 3] = [0.39, 0.10, 0.067];
const DARK: [f32; 3] = [0.12, 0.038, 0.027];
pub(super) const SNOW: [f32; 3] = [0.87, 0.94, 0.98];
const GOLD: [f32; 3] = [0.74, 0.37, 0.08];
const CRUST: [f32; 3] = [0.83, 0.49, 0.18];
const FILLING: [f32; 3] = [0.34, 0.034, 0.036];
const PLUM: [f32; 3] = [0.13, 0.028, 0.041];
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
// Separate pie-shaped enamel medallion. The fluted crust surrounds actual
// woven lattice straps over a red berry filling, matching the native icon.
pub(super) fn pie(c: f32, h: f32, d: f32) -> Vec<Face> {
    use std::f32::consts::TAU;
    let mut out = Vec::new();
    let p = |r: f32, a: f32, z: f32| [c + r * a.cos(), h + r * a.sin(), z];
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let b = (i + 1) as f32 * TAU / 32.;
        for (ri, ro, z, k) in [
            (0.84, 0.96, d, PLUM),
            (0.72, 0.84, d - 0.04, GOLD),
            (0.56, 0.72, d - 0.075, CRUST),
            (0., 0.56, d - 0.086, FILLING),
        ] {
            out.push((
                [p(ro, a, z), p(ro, b, z), p(ri, b, z), p(ri, a, z)],
                if i % 2 == 0 { k } else { tint(k, 0.93) },
            ));
        }
    }
    // Lattice strips clipped exactly to the round pie interior.
    for side in [1.0f32, -1.0] {
        let angle = side * TAU / 8.;
        for lane in -2i32..=2 {
            let offset = lane as f32 * 0.177;
            let r = (0.55f32.powi(2) - offset.powi(2)).sqrt();
            let p = |x: f32, y: f32, z: f32| {
                [
                    c + x * angle.cos() - y * angle.sin(),
                    h + x * angle.sin() + y * angle.cos(),
                    z,
                ]
            };
            let z = d - 0.106 - if side < 0. { 0.016 } else { 0. };
            out.push((
                [
                    p(-r, offset - 0.045, z),
                    p(r, offset - 0.045, z),
                    p(r, offset + 0.045, z),
                    p(-r, offset + 0.045, z),
                ],
                CRUST,
            ));
        }
    }
    out
}
// Alternating fabric bands fall from a proper sloped canopy; their rounded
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
        assert_eq!(pie(4., 4.47, 0.26).len(), 138);
        assert!(
            pie(4., 4.47, 0.26)
                .iter()
                .flat_map(|(q, _)| q)
                .all(|v| v[0] > 3. && v[0] < 5. && v[1] > 3.5 && v[1] < 5.5 && v[2] > 0.1)
        );
        assert_eq!(awning().len(), 48);
        assert!(awning().iter().flat_map(|(q, _)| q).all(|v| v[0] > 0.
            && v[0] < 8.
            && v[2] >= 0.
            && v[2] < 1.
            && v[1] > 2.7
            && v[1] < 3.6));
    }
}
