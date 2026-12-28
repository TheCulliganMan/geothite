pub(super) type Face = [[f32; 3]; 4];
pub(super) fn rim(m: f32, w: f32) -> [[f32; 4]; 4] {
    [
        [m, 8. - m, m, m + w],
        [m, 8. - m, 8. - m - w, 8. - m],
        [m, m + w, m + w, 8. - m - w],
        [8. - m - w, 8. - m, m + w, 8. - m - w],
    ]
}
pub(super) fn arch(x: f32, y: f32, r: f32, d: f32) -> Vec<Face> {
    (0..20)
        .map(|i| {
            let a = std::f32::consts::PI * i as f32 / 20.;
            let b = std::f32::consts::PI * (i + 1) as f32 / 20.;
            let p = |r: f32, t: f32| [x + r * t.cos(), y + r * t.sin(), d];
            [p(r + 0.12, a), p(r + 0.12, b), p(r, b), p(r, a)]
        })
        .collect()
}
pub(super) fn fan(x: f32, y: f32, r: f32, d: f32) -> Vec<Face> {
    (0..20)
        .map(|i| {
            let a = std::f32::consts::PI * i as f32 / 20.;
            let b = std::f32::consts::PI * (i + 1) as f32 / 20.;
            let p = |t: f32| [x + r * t.cos(), y + r * t.sin(), d];
            [[x, y, d], p(a), p(b), [x, y, d]]
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuous_arches_and_clear_roof_interior() {
        for (x, y, r) in [
            (3., 2.14, 0.8),
            (1.47, 4.88, 0.51),
            (3.98, 4.88, 0.51),
            (6.43, 4.88, 0.51),
        ] {
            let p = arch(x, y, r, 0.4);
            assert_eq!(p.len(), 20);
            for (i, q) in p.iter().enumerate() {
                assert!(q.iter().all(|v| v[0] >= 0.
                    && v[0] <= 8.
                    && v[1] >= y - 0.0001
                    && v[1] <= y + r + 0.12 + 0.0001));
                let a = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
                let b = [q[2][0] - q[0][0], q[2][1] - q[0][1]];
                assert!(a[0] * b[1] - a[1] * b[0] > 0.);
                if i + 1 < p.len() {
                    assert_eq!(q[1], p[i + 1][0]);
                    assert_eq!(q[2], p[i + 1][3]);
                }
            }
            for q in fan(x, y, r, 0.4) {
                let a = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
                let b = [q[2][0] - q[0][0], q[2][1] - q[0][1]];
                assert!(a[0] * b[1] - a[1] * b[0] > 0.);
            }
        }
        for [l, r, a, b] in rim(0.09, 0.33) {
            assert!(l < r && a < b);
            assert!(!(l < 4. && r > 4. && a < 4. && b > 4.));
        }
    }
}
