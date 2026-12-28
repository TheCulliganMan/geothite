//! Stepped native pine emblem in the original field station's cream plaque.
pub(super) const PINE_ROWS: [(f32, f32); 8] = [
    (0.05, 0.16),
    (0.20, 0.16),
    (0.37, 0.16),
    (0.25, 0.16),
    (0.51, 0.16),
    (0.36, 0.16),
    (0.66, 0.16),
    (0.11, 0.19),
];
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const SLATE: [f32; 3] = [0.058, 0.13, 0.21];
pub(super) const SNOW: [f32; 3] = [0.88, 0.94, 0.98];
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    for edge in [0.34, 7.66] {
        let y = |d: f32| 3.38 + 0.94 * (1. - ((d - 4.) / 3.66).abs()).max(0.);
        let f = |l: f32, r: f32, a: f32, b: f32, lift: f32, col: [f32; 3]| {
            let mut q = [
                [l, y(a) + lift, a],
                [r, y(a) + lift, a],
                [r, y(b) + lift, b],
                [l, y(b) + lift, b],
            ];
            if edge > 4. {
                q.reverse()
            }
            (q, col)
        };
        out.push(f(0.09, 11.91, edge, 4., 0., [0.025, 0.066, 0.09]));
        for j in 0..8 {
            let a = edge + (4. - edge) * j as f32 / 8.;
            let b = edge + (4. - edge) * (j + 1) as f32 / 8.;
            for i in -1i32..20 {
                let l = (0.12 + i as f32 * 0.66 + (j % 2) as f32 * 0.33).max(0.12);
                let r = (l + 0.63).min(11.88);
                if l >= r {
                    continue;
                }
                out.push(f(
                    l,
                    r,
                    a,
                    b,
                    0.03,
                    SLATE.map(|c| c * (0.88 + 0.03 * ((i.rem_euclid(7) + j) % 7) as f32)),
                ));
            }
            if snow && j >= 1 {
                out.push(f(0.20, 11.80, a, b, 0.075, SNOW));
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pine_relief_and_roof_are_bounded() {
        let a = roof(false);
        let b = roof(true);
        assert!(a.len() > 250 && b.len() > a.len());
        for (q, _) in a.iter().chain(&b) {
            assert!(q.iter().all(|p| p[0] >= 0.
                && p[0] <= 12.
                && p[1] >= 3.38
                && p[1] < 4.45
                && p[2] >= 0.
                && p[2] <= 8.));
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        assert!(PINE_ROWS.iter().map(|p| p.1).sum::<f32>() < 1.4);
        assert!(PINE_ROWS[6].0 > PINE_ROWS[0].0);
        assert!(!a.iter().any(|(_, k)| *k == SNOW));
        assert!(b.iter().any(|(_, k)| *k == SNOW));
    }
}
