//! Dimensional red canoe loft sign and patinated copper roof. Native
//! 8x8 glyph units; the suspended hull is above, not in, the entry.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
const DARK: [f32; 3] = [0.048, 0.135, 0.12];
const COPPER: [f32; 3] = [0.055, 0.35, 0.29];
const SNOW: [f32; 3] = [0.87, 0.93, 0.97];
const RED: [f32; 3] = [0.58, 0.095, 0.085];
const RED_DARK: [f32; 3] = [0.20, 0.035, 0.045];
const CEDAR: [f32; 3] = [0.62, 0.29, 0.09];
const CREAM: [f32; 3] = [0.75, 0.55, 0.30];
fn tint(c: [f32; 3], s: f32) -> [f32; 3] {
    c.map(|v| v * s)
}
fn y(x: f32) -> f32 {
    3.82 + 2.15 * (1. - (x - 4.).abs() / 3.85).max(0.)
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut o = Vec::new();
    for side in [0.15, 7.85] {
        let ridge = 4.;
        let f = |x0: f32, x1: f32, d0: f32, d1: f32, t: f32, c: [f32; 3]| {
            let mut q = [
                [x0, y(x0) + t, d0],
                [x1, y(x1) + t, d0],
                [x1, y(x1) + t, d1],
                [x0, y(x0) + t, d1],
            ];
            if side > ridge {
                q.reverse();
            }
            (q, c)
        };
        o.push(f(side, ridge, 0.28, 7.82, 0., DARK));
        for i in 0..8 {
            let x0 = side + (ridge - side) * i as f32 / 8.;
            let x1 = side + (ridge - side) * (i + 1) as f32 / 8.;
            for k in 0..6 {
                let d0 = 0.30 + k as f32 * 1.25;
                let d1 = (d0 + 1.21).min(7.80);
                o.push(f(
                    x0 + (x1 - x0) * 0.028,
                    x1,
                    d0,
                    d1,
                    0.03,
                    tint(COPPER, 0.85 + ((i * 5 + k * 7) % 11) as f32 * 0.031),
                ));
            }
            let near = x1 - (x1 - x0) * 0.065;
            o.push(f(near, x1, 0.29, 7.81, 0.055, tint(DARK, 1.23)));
        }
        if snow {
            for j in 0..10 {
                let a = 0.35 + j as f32 * 0.74;
                let b = a + 0.74;
                let x0 = side + (ridge - side) * (0.12 + ((j * 7) % 5) as f32 * 0.012);
                let x1 = side + (ridge - side) * (0.12 + (((j + 1) * 7) % 5) as f32 * 0.012);
                let mut q = [
                    [x0, y(x0) + 0.11, a],
                    [ridge, y(ridge) + 0.11, a],
                    [ridge, y(ridge) + 0.11, b],
                    [x1, y(x1) + 0.11, b],
                ];
                if side > ridge {
                    q.reverse();
                }
                o.push((q, SNOW));
            }
        }
    }
    o
}
// A genuine shallow canoe hull with tapering three-dimensional stations,
// open dark interior, bent gunwales and separate cedar seats.
pub(super) fn canoe() -> Vec<Face> {
    let mut o = Vec::new();
    let station = |i: i32| {
        let t = (i as f32 - 6.) / 6.;
        let x = 4. + t * 2.8;
        let fullness = (1. - t * t).sqrt();
        let rise = t.abs().powf(2.9) * 0.38;
        (
            x,
            4.02 + rise,
            0.48 * fullness + 0.045,
            0.32 * fullness + 0.035,
        )
    };
    for i in 0..12 {
        let (x0, lo0, h0, w0) = station(i);
        let (x1, lo1, h1, w1) = station(i + 1);
        let d = 0.48;
        // Sheer and bottom follow the curved hull, not a box on the facade.
        for side in [-1., 1.] {
            let mut outer = [
                [x0, lo0, d + side * w0 * 0.38],
                [x1, lo1, d + side * w1 * 0.38],
                [x1, lo1 + h1, d + side * w1],
                [x0, lo0 + h0, d + side * w0],
            ];
            if side > 0. {
                outer.reverse();
            }
            o.push((outer, if side < 0. { RED } else { tint(RED, 0.76) }));
            let mut inner = [
                [x0, lo0 + 0.075, d + side * w0 * 0.27],
                [x0, lo0 + h0 - 0.008, d + side * (w0 - 0.022)],
                [x1, lo1 + h1 - 0.008, d + side * (w1 - 0.022)],
                [x1, lo1 + 0.075, d + side * w1 * 0.27],
            ];
            if side > 0. {
                inner.reverse();
            }
            o.push((inner, RED_DARK));
            let mut rim = [
                [x0, lo0 + h0, d + side * (w0 - 0.025)],
                [x1, lo1 + h1, d + side * (w1 - 0.025)],
                [x1, lo1 + h1 + 0.015, d + side * w1],
                [x0, lo0 + h0 + 0.015, d + side * w0],
            ];
            if side < 0. {
                rim.reverse();
            }
            o.push((rim, CREAM));
        }
        o.push((
            [
                [x0, lo0 + 0.07, d - w0 * 0.28],
                [x1, lo1 + 0.07, d - w1 * 0.28],
                [x1, lo1 + 0.07, d + w1 * 0.28],
                [x0, lo0 + 0.07, d + w0 * 0.28],
            ],
            RED_DARK,
        ));
    }
    for i in [4, 8] {
        let (x, lo, h, w) = station(i);
        o.push((
            [
                [x - 0.12, lo + h - 0.09, 0.48 - w + 0.03],
                [x + 0.12, lo + h - 0.09, 0.48 - w + 0.03],
                [x + 0.12, lo + h - 0.09, 0.48 + w - 0.03],
                [x - 0.12, lo + h - 0.09, 0.48 + w - 0.03],
            ],
            CEDAR,
        ));
    }
    o
}
// Crossed ash paddles remain genuine flat-sided objects mounted behind the
// canoe. Each has volume and a shaped blade widening into its rounded tip.
pub(super) fn paddles() -> Vec<Face> {
    let mut out = Vec::new();
    for side in [-1.0f32, 1.0] {
        let d = 0.82 + 0.035 * side;
        let p = |t: f32, w: f32, z: f32| {
            [
                4. + side * (t - 0.5) * 2.6 + w * 0.67,
                4.15 + t * 1.86 - w * side * 0.70,
                z,
            ]
        };
        for (a, b, wa, wb) in [
            (0., 0.63, 0.045, 0.045),
            (0.63, 0.75, 0.045, 0.19),
            (0.75, 0.93, 0.19, 0.18),
            (0.93, 1., 0.18, 0.045),
        ] {
            let mut front = [
                p(a, -wa, d - 0.025),
                p(b, -wb, d - 0.025),
                p(b, wb, d - 0.025),
                p(a, wa, d - 0.025),
            ];
            // Both paddles wag in opposing directions but front always faces south.
            let ax = front[1][0] - front[0][0];
            let ay = front[1][1] - front[0][1];
            let bx = front[2][0] - front[0][0];
            let by = front[2][1] - front[0][1];
            if ax * by - ay * bx < 0. {
                front.reverse();
            }
            out.push((front, CREAM));
            for s in [-1., 1.] {
                out.push((
                    [
                        p(a, s * wa, d - 0.025),
                        p(b, s * wb, d - 0.025),
                        p(b, s * wb, d + 0.025),
                        p(a, s * wa, d + 0.025),
                    ],
                    CEDAR,
                ));
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_eight_glyph_plot_has_ridged_copper_and_a_hollow_canoe() {
        let clear = roof(false);
        let snow = roof(true);
        assert!(clear.len() > 100 && snow.len() > clear.len());
        for (q, _) in clear.iter().chain(&snow) {
            assert!(q.iter().all(|v| v[0] >= 0.
                && v[0] <= 8.
                && v[2] >= 0.
                && v[2] <= 8.
                && v[1] >= 3.8
                && v[1] < 6.2));
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        let hull = canoe();
        assert_eq!(hull.len(), 86);
        assert!(hull.iter().flat_map(|(q, _)| q).all(|v| v[0] > 1.1
            && v[0] < 6.9
            && v[1] > 4.
            && v[1] < 5.1
            && v[2] > 0.1
            && v[2] < 1.));
        assert!(hull.iter().any(|(_, c)| *c == RED_DARK) && hull.iter().any(|(_, c)| *c == CREAM));
        assert_eq!(paddles().len(), 24);
        assert!(paddles().iter().flat_map(|(q, _)| q).all(|v| v[0] > 2.5
            && v[0] < 5.5
            && v[1] > 4.0
            && v[1] < 6.1
            && v[2] > 0.70
            && v[2] < 0.90));
    }
}
