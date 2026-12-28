//! Native player-home's asymmetric red roof and cream sunburst gable.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const RED: [f32; 3] = [0.59, 0.105, 0.085];
pub(super) const SNOW: [f32; 3] = [0.88, 0.94, 0.97];
pub(super) const CREAM: [f32; 3] = [0.84, 0.70, 0.47];
pub(super) const GOLD: [f32; 3] = [0.93, 0.64, 0.23];
pub(super) const ROOFS: [(f32, f32, f32, f32, f32, f32); 2] = [
    (0.12, 5.08, 0.18, 7.76, 3.25, 5.12),
    (4.88, 7.88, 0.66, 7.76, 3.08, 4.25),
];
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    for (l, r, a, b, eave, ridge) in ROOFS {
        let mid = (l + r) * 0.5;
        let h = |x: f32| ridge - (ridge - eave) * ((x - mid) / (r - mid)).abs();
        for (s, t) in [(l, mid), (mid, r)] {
            for i in 0..8 {
                let x0 = s + (t - s) * i as f32 / 8.;
                let x1 = s + (t - s) * (i + 1) as f32 / 8.;
                for j in 0..12 {
                    let d0 = a + (b - a) * j as f32 / 12.;
                    let d1 = a + (b - a) * (j + 1) as f32 / 12.;
                    let panel = |lift: f32| {
                        [
                            [x0, h(x0) + lift, d0],
                            [x1, h(x1) + lift, d0],
                            [x1, h(x1) + lift, d1],
                            [x0, h(x0) + lift, d1],
                        ]
                    };
                    let tint = 0.82 + 0.035 * ((j * 3 + i * 5) % 9) as f32;
                    out.push((panel(0.), RED.map(|v| v * tint)));
                    if snow {
                        out.push((panel(0.055), SNOW));
                    }
                }
            }
        }
    }
    out
}
pub(super) fn star(center: [f32; 2], depth: f32) -> Vec<Face> {
    let mut out = Vec::new();
    for i in 0..16 {
        let xy = |j: i32| {
            let theta = j as f32 * std::f32::consts::TAU / 16.;
            let r = if j % 2 == 0 { 0.60 } else { 0.31 };
            [
                center[0] + r * theta.cos(),
                center[1] + r * theta.sin(),
                depth,
            ]
        };
        out.push((
            [[center[0], center[1], depth], xy(i), xy(i + 1), xy(i + 1)],
            GOLD,
        ));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuous_live_roof_and_distinct_crest() {
        let clear = roof(false);
        let snow = roof(true);
        assert_eq!(clear.len(), 384);
        assert_eq!(snow.len(), 768);
        for (i, (q, k)) in clear.iter().enumerate() {
            let (base, _) = snow[i * 2];
            let (cap, c) = snow[i * 2 + 1];
            assert_eq!(*q, base);
            assert_eq!(c, SNOW);
            assert_ne!(*k, SNOW);
            for p in 0..4 {
                assert!(q[p][0] > 0. && q[p][0] < 8. && q[p][2] > 0. && q[p][2] < 8.);
                assert_eq!(cap[p][0], q[p][0]);
                assert_eq!(cap[p][2], q[p][2]);
                assert!((cap[p][1] - q[p][1] - 0.055).abs() < 1e-5);
            }
            assert!((q[1][0] - q[0][0]) * (q[2][2] - q[0][2]) > 0.);
        }
        let s = star([2.6, 3.99], 0.35);
        assert_eq!(s.len(), 16);
        assert!(s.iter().all(|(q, _)| {
            q.iter()
                .all(|p| p[0] > 1.9 && p[0] < 3.3 && p[1] > 3.3 && p[1] < 4.7)
        }));
    }
}
