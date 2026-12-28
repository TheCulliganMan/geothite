//! Low eroded bedded sandstone walls, not new navigable platforms. Heights
//! stay below the historical 1.34-source-cell retaining course envelope.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const SNOW: [f32; 3] = [0.88, 0.94, 0.97];
const COLORS: [[f32; 3]; 5] = [
    [0.37, 0.22, 0.14],
    [0.51, 0.32, 0.205],
    [0.63, 0.43, 0.265],
    [0.68, 0.48, 0.315],
    [0.76, 0.56, 0.38],
];
const N: usize = 24;
fn ring(i: usize, length: f32, y: f32, inset: f32, layer: usize) -> [f32; 3] {
    let side = i / 6;
    let f = (i % 6) as f32 / 6.;
    let w = 4.;
    let ripple = 0.035 * ((i * 7 + layer * 3) % 5) as f32;
    let (x, z) = match side {
        0 => (inset + ripple, inset + f * (length - 2. * inset)),
        1 => (inset + f * (w - 2. * inset), length - inset - ripple),
        2 => (
            w - inset - ripple,
            length - inset - f * (length - 2. * inset),
        ),
        _ => (w - inset - f * (w - 2. * inset), inset + ripple),
    };
    let h = y + if y > 0. {
        (x * 1.6 + z * 0.7).sin() * 0.025
    } else {
        0.
    };
    [x, h, z]
}
fn normal_y(q: [[f32; 3]; 4]) -> f32 {
    let a = std::array::from_fn::<_, 3, _>(|i| q[1][i] - q[0][i]);
    let b = std::array::from_fn::<_, 3, _>(|i| q[2][i] - q[0][i]);
    let c = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    c[1] / c.iter().map(|v| v * v).sum::<f32>().sqrt()
}
pub(super) fn walls(length: f32, snow: bool) -> Vec<Face> {
    let sections = [
        (0., 0.035),
        (0.28, 0.06),
        (0.31, 0.13),
        (0.58, 0.12),
        (0.61, 0.20),
        (0.87, 0.19),
        (0.91, 0.27),
        (1.16, 0.25),
        (1.25, 0.37),
    ];
    let mut out = Vec::new();
    for k in 0..sections.len() - 1 {
        let (a, r) = sections[k];
        let (b, s) = sections[k + 1];
        for i in 0..N {
            let j = (i + 1) % N;
            let q = [
                ring(i, length, a, r, k),
                ring(j, length, a, r, k),
                ring(j, length, b, s, k + 1),
                ring(i, length, b, s, k + 1),
            ];
            let mut col = COLORS[(k / 2).min(4)];
            let tint = 0.94 + 0.024 * ((i * 13 + k * 7) % 5) as f32;
            col = col.map(|v| v * tint);
            if k % 2 == 1 {
                col = col.map(|v| v * 0.67);
            }
            out.push((q, col));
            if snow && normal_y(q) > 0.48 {
                out.push((q.map(|[x, y, z]| [x, y + 0.035, z]), SNOW));
            }
        }
    }
    for i in 0..N {
        let j = (i + 1) % N;
        let center = [2., 1.25, length * 0.5];
        let a = ring(i, length, 1.25, 0.37, 8);
        let b = ring(j, length, 1.25, 0.37, 8);
        let q = [center, a, b, b];
        out.push((q, COLORS[4]));
        if snow {
            out.push((q.map(|[x, y, z]| [x, y + 0.035, z]), SNOW));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connected_sediment_courses_keep_old_height_snow_only_upward() {
        for l in [4., 8.] {
            let a = walls(l, false);
            let b = walls(l, true);
            assert_eq!(a.len(), 216);
            assert!(b.len() > a.len());
            for (q, col) in b {
                assert!(q.iter().all(|p| p[0] >= 0.
                    && p[0] <= 4.
                    && p[2] >= 0.
                    && p[2] <= l
                    && p[1] >= 0.
                    && p[1] <= 1.34));
                let n = normal_y(q);
                assert!(n.is_finite());
                if col == SNOW {
                    assert!(n > 0.48);
                }
            }
        }
    }
}
