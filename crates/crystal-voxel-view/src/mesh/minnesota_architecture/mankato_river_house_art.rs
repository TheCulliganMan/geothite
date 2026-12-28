//! Navy slate shingles and genuine projecting shed dormer on the original
//! Mankato riverside bungalow. All geometry uses the native 8x8 lot.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const BLUE: [f32; 3] = [0.043, 0.14, 0.255];
const DARK: [f32; 3] = [0.022, 0.061, 0.105];
pub(super) const SNOW: [f32; 3] = [0.87, 0.933, 0.98];
fn tint(c: [f32; 3], n: f32) -> [f32; 3] {
    c.map(|v| v * n)
}
pub(super) fn y(d: f32) -> f32 {
    3.86 + 1.82 * (1. - ((d - 4.) / 3.60).abs()).max(0.)
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    for edge in [0.4, 7.60] {
        let f = |l: f32, r: f32, a: f32, b: f32, lift: f32, k: [f32; 3]| {
            let mut q = [
                [l, y(a) + lift, a],
                [r, y(a) + lift, a],
                [r, y(b) + lift, b],
                [l, y(b) + lift, b],
            ];
            if edge > 4. {
                q.reverse();
            }
            (q, k)
        };
        out.push(f(0.10, 7.90, edge, 4., 0., DARK));
        for row in 0..8 {
            let a = edge + (4. - edge) * row as f32 / 8.;
            let b = edge + (4. - edge) * (row + 1) as f32 / 8.;
            let off = if row % 2 == 0 { 0.0 } else { 0.37 };
            for k in -1i32..11 {
                let l = (0.13 + k as f32 * 0.75 + off).max(0.13);
                let r = (0.13 + (k + 1) as f32 * 0.75 + off - 0.035).min(7.87);
                if l >= r {
                    continue;
                }
                out.push(f(
                    l,
                    r,
                    a + (b - a) * 0.032,
                    b,
                    0.028,
                    tint(
                        BLUE,
                        0.88 + ((row * 7 + k.rem_euclid(7) * 3) % 9) as f32 * 0.028,
                    ),
                ));
            }
            let lip = b - (b - a) * 0.052;
            out.push(f(0.13, 7.87, lip, b, 0.048, tint(BLUE, 0.78)));
        }
        if snow {
            for i in 0..10 {
                let l = 0.22 + i as f32 * 0.756;
                let r = l + 0.756;
                let a = edge + (4. - edge) * (0.14 + ((i * 7) % 5) as f32 * 0.008);
                let b = edge + (4. - edge) * (0.14 + (((i + 1) * 7) % 5) as f32 * 0.008);
                let mut q = [
                    [l, y(a) + 0.11, a],
                    [r, y(b) + 0.11, b],
                    [r, y(4.) + 0.11, 4.],
                    [l, y(4.) + 0.11, 4.],
                ];
                if edge > 4. {
                    q.reverse();
                }
                out.push((q, SNOW));
            }
        }
    }
    for (a, b, ya, yb) in [(3.90, 4.0, 5.67, 5.78), (4.0, 4.10, 5.78, 5.67)] {
        out.push((
            [[0.10, ya, a], [7.90, ya, a], [7.90, yb, b], [0.10, yb, b]],
            if snow { SNOW } else { DARK },
        ));
    }
    // A true shed dormer rises above (not pasted onto) the front roof,
    // keeps its own slope toward the main ridge and collects actual snow.
    for i in 0..5 {
        let a = 2.19 + i as f32 * 0.42;
        let b = a + 0.42;
        let col = tint(BLUE, 0.91 + ((i * 7) % 5) as f32 * 0.035);
        out.push((
            [
                [a, 4.84, 1.07],
                [b - 0.025, 4.84, 1.07],
                [b - 0.025, 5.58, 3.14],
                [a, 5.58, 3.14],
            ],
            col,
        ));
    }
    if snow {
        out.push((
            [
                [2.26, 4.97, 1.20],
                [4.22, 4.97, 1.20],
                [4.22, 5.68, 3.1],
                [2.26, 5.68, 3.1],
            ],
            SNOW,
        ));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navy_roof_and_shed_dormer_are_both_volume_and_live_snow() {
        let a = roof(false);
        let b = roof(true);
        assert!(a.len() > 150 && b.len() > a.len());
        for (q, _) in a.iter().chain(&b) {
            assert!(q.iter().all(|v| v[0] >= 0.
                && v[0] <= 8.
                && v[2] >= 0.
                && v[2] <= 8.
                && v[1] > 3.8
                && v[1] < 6.0));
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        assert!(a.iter().any(|(q, _)| q.iter().all(|v| v[0] >= 2.19
            && v[0] <= 4.30
            && v[2] >= 1.07
            && v[2] <= 3.14
            && v[1] > y(v[2]) + 0.19)));
        assert!(!a.iter().any(|(_, c)| c[2] > 0.75));
        assert!(b.iter().any(|(_, c)| *c == SNOW));
    }
}
