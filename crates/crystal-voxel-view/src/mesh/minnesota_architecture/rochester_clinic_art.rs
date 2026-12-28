//! Rochester's compact red clinic roof, physical enamel medallion and pulse
//! trace. Exact stock Modern geography is retained; no replacement clinic lot.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const RED: [f32; 3] = [0.68, 0.115, 0.12];
pub(super) const RED_DARK: [f32; 3] = [0.34, 0.055, 0.07];
pub(super) const RED_HIGH: [f32; 3] = [0.86, 0.27, 0.17];
pub(super) const CREAM: [f32; 3] = [0.95, 0.80, 0.51];
pub(super) const GOLD: [f32; 3] = [0.75, 0.43, 0.13];
pub(super) const WHITE: [f32; 3] = [0.96, 0.96, 0.89];
pub(super) const CYAN: [f32; 3] = [0.48, 0.75, 0.84];
pub(super) const SNOW: [f32; 3] = [0.90, 0.95, 0.98];
const DARK: [f32; 3] = [0.058, 0.075, 0.13];
const BLOCKS: [[u16; 2]; 2] = [[0x90, 0x91], [0x94, 0x95]];
const GLYPHS: [[u16; 16]; 4] = [
    [
        132, 133, 139, 140, 133, 133, 141, 142, 133, 133, 143, 107, 133, 133, 144, 109,
    ],
    [
        145, 139, 133, 134, 146, 147, 133, 133, 121, 148, 133, 133, 123, 149, 133, 133,
    ],
    [
        98, 98, 110, 111, 99, 99, 112, 113, 100, 100, 114, 115, 101, 101, 116, 117,
    ],
    [98, 98, 98, 98, 99, 99, 99, 99, 8, 9, 7, 28, 23, 23, 2, 22],
];
pub(super) fn source(x: usize, y: usize) -> (u16, u16) {
    (
        BLOCKS[y / 4][x / 4],
        GLYPHS[y / 4 * 2 + x / 4][y % 4 * 4 + x % 4],
    )
}
fn rect(l: f32, r: f32, b: f32, t: f32, d: f32, c: [f32; 3]) -> Face {
    ([[l, b, d], [r, b, d], [r, t, d], [l, t, d]], c)
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut o = vec![];
    let p = |t: f32, z: f32| {
        let a = std::f32::consts::PI * t;
        [0.22 + 7.56 * t, 3.40 + 1.73 * a.sin().max(0.).sqrt(), z]
    };
    // Rounded low roof spans west-east like the native red sheet. A single
    // arch curve and 12 panels remain exactly the same in both seasons.
    for i in 0..16 {
        let a = i as f32 / 16.;
        let b = (i + 1) as f32 / 16.;
        for j in 0..8 {
            let n = 0.53 + j as f32 * 6.94 / 8.;
            let s = 0.53 + (j + 1) as f32 * 6.94 / 8.;
            let q = [p(a, n), p(b, n), p(b, s), p(a, s)];
            o.push((q, if (i + j) % 4 == 0 { RED_HIGH } else { RED }));
            if snow {
                let mut cap = q;
                for v in &mut cap {
                    v[1] += 0.075;
                }
                o.push((cap, SNOW));
            }
        }
    }
    // The rounded red front and back are real roof end walls; only the upper
    // exposed roof receives snow, not the crest or painted ECG sign.
    for d in [0.53, 7.47] {
        for i in 0..16 {
            let a = i as f32 / 16.;
            let b = (i + 1) as f32 / 16.;
            let l = p(a, d);
            let r = p(b, d);
            let mut q = [[l[0], 3.36, d], [r[0], 3.36, d], r, l];
            if d > 4. {
                q.reverse();
            }
            o.push((q, RED));
        }
    }
    o
}
pub(super) fn emblem() -> Vec<Face> {
    let mut o = vec![];
    let (x, y, d) = (4., 3.88, 0.27);
    let ring = |r: f32, i: usize, z: f32| {
        let a = std::f32::consts::TAU * (i % 40) as f32 / 40.;
        [x + r * a.cos(), y + r * a.sin(), z]
    };
    for i in 0..40 {
        let j = i + 1;
        o.push((
            [
                ring(1.24, i, d + 0.18),
                ring(1.24, j, d + 0.18),
                ring(1.24, j, d + 0.04),
                ring(1.24, i, d + 0.04),
            ],
            DARK,
        ));
        o.push((
            [
                ring(1.24, i, d + 0.04),
                ring(1.24, j, d + 0.04),
                ring(1.12, j, d),
                ring(1.12, i, d),
            ],
            CYAN,
        ));
        o.push((
            [[x, y, d], ring(1.12, i, d), ring(1.12, j, d), [x, y, d]],
            if i >= 20 { CYAN } else { WHITE },
        ));
    }
    // Clean original red enamel heart, point to bottom and rounded lobes.
    let h = [
        [-0.68, 0.31],
        [-0.46, 0.55],
        [-0.20, 0.55],
        [0., 0.36],
        [0.20, 0.55],
        [0.46, 0.55],
        [0.68, 0.31],
        [0.68, 0.04],
        [0., -0.62],
        [-0.68, 0.04],
    ];
    for i in 0..h.len() {
        let a = h[i];
        let b = h[(i + 1) % h.len()];
        o.push((
            [
                [x, y + 0.05, d - 0.06],
                [x + b[0], y + b[1], d - 0.06],
                [x + a[0], y + a[1], d - 0.06],
                [x, y + 0.05, d - 0.06],
            ],
            RED,
        ));
    }
    o.push(rect(
        x - 0.37,
        x - 0.20,
        y + 0.27,
        y + 0.36,
        d - 0.08,
        WHITE,
    ));
    // Small true metal pulse line, both sides of the badge. Thin cream band
    // bends around the five points and stays on the red fascia, behind crest.
    let pulse = |x: f32| {
        [
            (x, 4.25),
            (x + 0.42, 4.25),
            (x + 0.57, 4.46),
            (x + 0.72, 3.98),
            (x + 0.86, 4.66),
            (x + 1.01, 4.25),
            (x + 1.79, 4.25),
        ]
    };
    for x in [0.68, 5.53] {
        for p in pulse(x).windows(2) {
            let (a, b) = (p[0], p[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let norm = dx.hypot(dy);
            let (u, v) = (-dy / norm * 0.034, dx / norm * 0.034);
            o.push((
                [
                    [a.0 - u, a.1 - v, 0.49],
                    [b.0 - u, b.1 - v, 0.49],
                    [b.0 + u, b.1 + v, 0.49],
                    [a.0 + u, a.1 + v, 0.49],
                ],
                CREAM,
            ));
        }
    }
    o
}
pub(super) fn canopy(snow: bool) -> Vec<Face> {
    let mut out = vec![];
    for i in 0..5 {
        let l = 1.80 + i as f32 * 0.48;
        let r = l + 0.48;
        let c = if i == 2 {
            RED_DARK
        } else if i % 2 == 0 {
            RED
        } else {
            WHITE
        };
        out.push((
            [
                [l, 2.71, 0.16],
                [r, 2.71, 0.16],
                [r, 3.03, 0.88],
                [l, 3.03, 0.88],
            ],
            c,
        ));
        out.push(rect(l, r, 2.59, 2.71, 0.13, c));
        if snow {
            out.push((
                [
                    [l, 2.78, 0.18],
                    [r, 2.78, 0.18],
                    [r, 3.11, 0.88],
                    [l, 3.11, 0.88],
                ],
                SNOW,
            ));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_roof_medallion_trace_and_snow_are_exact_bounded() {
        assert_eq!(source(2, 6), (0x94, 114));
        assert_eq!(source(3, 7), (0x94, 117));
        let a = roof(false);
        let b = roof(true);
        assert_eq!(b.len() - a.len(), 128);
        assert!(emblem().len() > 140);
        for (q, _) in b.into_iter().chain(emblem()).chain(canopy(true)) {
            assert!(q.iter().all(|p| p.iter().all(|v| v.is_finite())
                && p[0] >= 0.
                && p[0] <= 8.
                && p[1] > 2.5
                && p[1] < 5.4
                && p[2] > 0.
                && p[2] < 8.));
            let a = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]];
            assert!(
                (a[0] * b[1] - a[1] * b[0]).abs()
                    + (a[1] * b[2] - a[2] * b[1]).abs()
                    + (a[2] * b[0] - a[0] * b[2]).abs()
                    > 0.000001
            );
        }
    }
}
