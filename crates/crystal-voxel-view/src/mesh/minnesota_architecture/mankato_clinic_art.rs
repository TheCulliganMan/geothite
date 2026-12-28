//! Original Mankato clinic's enamel heart disc: large white/cyan field,
//! saturated red cutout heart, brass frame, separate lower medical cross.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const RED: [f32; 3] = [0.91, 0.075, 0.115];
pub(super) const WHITE: [f32; 3] = [0.88, 0.96, 0.97];
pub(super) const SNOW: [f32; 3] = [0.90, 0.95, 0.98];
const BLUE: [f32; 3] = [0.30, 0.67, 0.79];
const BRASS: [f32; 3] = [0.63, 0.30, 0.095];
const DARK: [f32; 3] = [0.11, 0.054, 0.058];
pub(super) fn heart(x: f32, y: f32, d: f32) -> Vec<Face> {
    let mut out = Vec::new();
    let ring = |r: f32, i: usize, z: f32| {
        let a = std::f32::consts::TAU * (i % 48) as f32 / 48.;
        [x + r * a.cos(), y + r * a.sin(), z]
    };
    for i in 0..48 {
        let j = i + 1;
        for (a, b, z0, z1, c) in [
            (1.30, 1.32, d + 0.10, d + 0.035, DARK),
            (1.32, 1.25, d + 0.035, d, BRASS),
        ] {
            out.push((
                [
                    ring(a, i, z0),
                    ring(a, j, z0),
                    ring(b, j, z1),
                    ring(b, i, z1),
                ],
                c,
            ));
        }
        out.push((
            [
                [x, y, d + 0.01],
                ring(1.25, i, d + 0.01),
                ring(1.25, j, d + 0.01),
                [x, y, d + 0.01],
            ],
            if i >= 24 { BLUE } else { WHITE },
        ));
    }
    // Distinct heart shape from the source, with lower sharp tip and two
    // rounded lobes. A raised red face sits on the actual circular plaque.
    let points = [
        [0., 0.36],
        [-0.18, 0.64],
        [-0.43, 0.70],
        [-0.69, 0.59],
        [-0.79, 0.33],
        [-0.72, 0.10],
        [-0.48, -0.17],
        [0., -0.57],
        [0.48, -0.17],
        [0.72, 0.10],
        [0.79, 0.33],
        [0.69, 0.59],
        [0.43, 0.70],
        [0.18, 0.64],
    ];
    let p = |i: usize| {
        [
            x + points[i % points.len()][0],
            y + points[i % points.len()][1],
            d - 0.045,
        ]
    };
    for i in 0..points.len() {
        out.push((
            [
                [x, y + 0.08, d - 0.045],
                p(i),
                p(i + 1),
                [x, y + 0.08, d - 0.045],
            ],
            RED,
        ));
    }
    // Single white reflected highlight preserved from the original sprite.
    out.push((
        [
            [x - 0.59, y + 0.40, d - 0.053],
            [x - 0.44, y + 0.40, d - 0.053],
            [x - 0.38, y + 0.58, d - 0.053],
            [x - 0.52, y + 0.60, d - 0.053],
        ],
        WHITE,
    ));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enamel_disc_and_heart_stay_on_the_original_cream_facade() {
        let q = heart(3.8, 4.4, 0.30);
        assert!(q.len() > 150);
        assert!(q.iter().all(|(p, _)| p.iter().all(|v| v[0] > 2.4
            && v[0] < 5.2
            && v[1] > 3.0
            && v[1] < 5.8
            && v[2] > 0.)));
        assert!(q.iter().filter(|(_, c)| *c == RED).count() == 14);
        assert!(q.iter().filter(|(_, c)| *c == BLUE).count() == 24);
        // All front-facing disc and heart triangulation is nondegenerate.
        for (q, c) in q {
            if c == RED || c == WHITE || c == BLUE {
                let a = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
                let b = [q[2][0] - q[0][0], q[2][1] - q[0][1]];
                assert!(a[0] * b[1] - a[1] * b[0] > 0.);
            }
        }
    }
}
