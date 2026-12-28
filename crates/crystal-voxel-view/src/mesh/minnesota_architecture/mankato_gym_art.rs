//! Authentic Mankato civic arena's bronze championship cup. All coordinates
//! fit the native 12x8 plot and use the original stepped gold silhouette.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const DARK: [f32; 3] = [0.16, 0.073, 0.047];
pub(super) const GOLD: [f32; 3] = [0.89, 0.54, 0.12];
const BRASS: [f32; 3] = [0.46, 0.21, 0.046];
const IVORY: [f32; 3] = [0.97, 0.77, 0.37];
pub(super) const SNOW: [f32; 3] = [0.90, 0.946, 0.98];
pub(super) fn trophy(x: f32, y: f32, d: f32) -> Vec<Face> {
    let mut o = Vec::new();
    let ring = |r: f32, i: usize, z: f32| {
        let a = std::f32::consts::TAU * (i % 40) as f32 / 40.;
        [x + r * a.cos(), y + r * a.sin(), z]
    };
    for i in 0..40 {
        let j = i + 1;
        for (r0, r1, z0, z1, c) in [
            (1.10, 1.12, d + 0.11, d + 0.025, BRASS),
            (1.12, 1.025, d + 0.025, d, GOLD),
            (1.025, 0.95, d, d + 0.035, BRASS),
        ] {
            o.push((
                [
                    ring(r0, i, z0),
                    ring(r0, j, z0),
                    ring(r1, j, z1),
                    ring(r1, i, z1),
                ],
                c,
            ));
        }
        o.push((
            [
                [x, y, d + 0.036],
                ring(0.95, i, d + 0.036),
                ring(0.95, j, d + 0.036),
                [x, y, d + 0.036],
            ],
            DARK,
        ));
    }
    // Raised inset relief: cup rim, tapered bowl, stem and stepped base.
    // Handles are open loops, matching the original trophy silhouette.
    let q = |l: f32, r: f32, b: f32, t: f32, c| {
        (
            [
                [x + l, y + b, d - 0.035],
                [x + r, y + b, d - 0.035],
                [x + r, y + t, d - 0.035],
                [x + l, y + t, d - 0.035],
            ],
            c,
        )
    };
    o.push(q(-0.42, 0.42, 0.35, 0.47, IVORY));
    o.push((
        [
            [x - 0.20, y - 0.03, d - 0.035],
            [x + 0.20, y - 0.03, d - 0.035],
            [x + 0.40, y + 0.36, d - 0.035],
            [x - 0.40, y + 0.36, d - 0.035],
        ],
        GOLD,
    ));
    o.push(q(-0.085, 0.085, -0.37, -0.015, GOLD));
    o.push(q(-0.24, 0.24, -0.43, -0.32, GOLD));
    o.push(q(-0.33, 0.33, -0.50, -0.43, IVORY));
    for sign in [-1., 1.] {
        let lo = if sign < 0. { -0.65 } else { 0.39 };
        let hi = if sign < 0. { -0.39 } else { 0.65 };
        o.push(q(lo, hi, 0.23, 0.35, GOLD));
        o.push(q(
            if sign < 0. { lo } else { hi - 0.09 },
            if sign < 0. { lo + 0.09 } else { hi },
            0.02,
            0.24,
            GOLD,
        ));
        o.push(q(lo, hi, -0.03, 0.065, GOLD));
    }
    o
}
pub(super) fn roof_steps() -> [[f32; 6]; 3] {
    // x left/right, bottom/top, front/back. Open roof ledges on
    // each lower tier remain below the next tier.
    [
        [0.24, 11.76, 3.60, 3.90, 0.24, 7.76],
        [1.38, 10.62, 4.70, 4.96, 0.56, 7.44],
        [2.87, 9.13, 5.91, 6.15, 1.44, 6.65],
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_trophy_relief_and_roof_steps_fit_the_lot() {
        let faces = trophy(6., 4.65, 0.26);
        assert!(faces.len() > 160);
        for (q, _) in faces.iter().skip(160) {
            let a = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
            let b = [q[2][0] - q[0][0], q[2][1] - q[0][1]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        assert!(faces.iter().all(|(q, _)| q.iter().all(|v| v[0] >= 4.8
            && v[0] <= 7.2
            && v[1] > 3.5
            && v[1] < 5.8
            && v[2] > 0.)));
        for [l, r, b, t, a, e] in roof_steps() {
            assert!(
                l >= 0. && l < r && r <= 12. && b < t && t < 6.3 && a >= 0. && a < e && e <= 8.
            );
        }
        assert!(roof_steps()[0][0] < roof_steps()[1][0] && roof_steps()[1][0] < roof_steps()[2][0]);
    }
}
