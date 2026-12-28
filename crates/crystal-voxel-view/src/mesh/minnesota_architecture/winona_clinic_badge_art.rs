//! Original Winona clinic enamel sign: white circular medallion with one
//! small red heart and a dark rim. Local 3D relief fitted on the true roof.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
const WHITE: [f32; 3] = [0.91, 0.94, 0.96];
const ICE: [f32; 3] = [0.70, 0.81, 0.91];
const RIM: [f32; 3] = [0.14, 0.028, 0.05];
const RED: [f32; 3] = [0.87, 0.026, 0.062];
pub(super) fn medallion() -> Vec<Face> {
    let mut out = Vec::new();
    let p = |r: f32, a: f32, lift: f32| [1.40 * r * a.cos(), 1.16 * r * a.sin(), lift];
    for i in 0..32 {
        let a = i as f32 * std::f32::consts::TAU / 32.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 32.;
        for (ri, ro, li, lo, k) in [
            (1., 1., 0.01, 0.11, RIM),
            (0.92, 1., 0.15, 0.11, RIM),
            (
                0.,
                0.92,
                0.153,
                0.15,
                if ((a + b) * 0.5).sin() >= -0.2 {
                    WHITE
                } else {
                    ICE
                },
            ),
        ] {
            out.push(([p(ro, a, lo), p(ro, b, lo), p(ri, b, li), p(ri, a, li)], k));
        }
    }
    // A solid red heart at the source seal's correct proportion. Two lobes
    // and the tapered point are true curved edges, not another outline.
    let outline = [
        [0., 0.47],
        [-0.22, 0.76],
        [-0.50, 0.88],
        [-0.83, 0.81],
        [-1.05, 0.59],
        [-1.14, 0.30],
        [-1.09, 0.],
        [-0.91, -0.26],
        [-0.56, -0.57],
        [0., -1.07],
        [0.56, -0.57],
        [0.91, -0.26],
        [1.09, 0.],
        [1.14, 0.30],
        [1.05, 0.59],
        [0.83, 0.81],
        [0.50, 0.88],
        [0.22, 0.76],
    ];
    let ring = |i: usize, l: f32| {
        let [x, y] = outline[i % 18];
        [x * 0.60, y * 0.60, l]
    };
    for i in 0..18 {
        out.push((
            [
                ring(i, 0.154),
                ring(i + 1, 0.154),
                ring(i + 1, 0.205),
                ring(i, 0.205),
            ],
            [0.47, 0.015, 0.042],
        ));
        out.push((
            [
                [0., 0., 0.205],
                ring(i, 0.205),
                ring(i + 1, 0.205),
                [0., 0., 0.205],
            ],
            RED,
        ));
    }
    // Small ivory gleam on the upper-left lobe, just as the LCD badge.
    out.push((
        [
            [-0.50, 0.26, 0.207],
            [-0.41, 0.25, 0.207],
            [-0.34, 0.36, 0.207],
            [-0.42, 0.39, 0.207],
        ],
        [0.98, 0.77, 0.77],
    ));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn badge_keeps_white_disc_and_one_smaller_heart_in_roof_envelope() {
        let f = medallion();
        assert_eq!(f.len(), 133);
        assert_eq!(f.iter().filter(|(_, c)| *c == RED).count(), 18);
        assert_eq!(
            f.iter().filter(|(_, c)| *c == WHITE || *c == ICE).count(),
            32
        );
        assert!(
            f.iter().flat_map(|(q, _)| q).all(|v| v[0].abs() <= 1.401
                && v[1].abs() <= 1.161
                && (0.01..=0.207).contains(&v[2]))
        );
        assert!(
            f.iter()
                .filter(|(_, k)| *k == RED)
                .flat_map(|(q, _)| q)
                .all(|v| v[0].abs() < 0.69 && v[1].abs() < 0.65)
        );
    }
}
