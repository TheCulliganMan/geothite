//! Physical recesses on the three authenticated canal boulders. The source
//! hull remains authoritative: all relief is inward and every face edge
//! remains bit-identical so no new bank/water seam can be introduced.
pub(super) type Face = ([[f32; 3]; 4], [f32; 4]);
const OUTER: [[f32; 2]; 8] = [
    [0., 0.],
    [0.5, 0.],
    [1., 0.],
    [1., 0.5],
    [1., 1.],
    [0.5, 1.],
    [0., 1.],
    [0., 0.5],
];
const GROOVE: [[f32; 2]; 8] = [
    [0.14, 0.14],
    [0.49, 0.09],
    [0.87, 0.16],
    [0.92, 0.48],
    [0.84, 0.85],
    [0.53, 0.92],
    [0.13, 0.84],
    [0.08, 0.54],
];
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}
fn scale(a: [f32; 3], n: f32) -> [f32; 3] {
    a.map(|v| v * n)
}
fn mix(a: [f32; 3], b: [f32; 3], f: f32) -> [f32; 3] {
    add(scale(a, 1. - f), scale(b, f))
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
fn colour(k: [f32; 3], shade: f32) -> [f32; 4] {
    [k[0] * shade, k[1] * shade, k[2] * shade, 1.]
}
pub(super) fn faces(
    p: [[f32; 3]; 4],
    n: [f32; 3],
    unit: f32,
    seed: u32,
    snow: bool,
) -> Option<Vec<Face>> {
    if unit <= 0. || !p.iter().flatten().chain(&n).all(|x| x.is_finite()) || length(n) < 0.99 {
        return None;
    }
    // Degenerate triangles and tiny pieces retain the former exact hull.
    if (0..4).any(|i| length(sub(p[i], p[(i + 1) % 4])) < unit * 0.06) {
        return None;
    }
    let at = |u: f32, v: f32| mix(mix(p[0], p[1], u), mix(p[3], p[2], u), v);
    let nx = ((length(sub(p[1], p[0])) / unit).round() as usize).clamp(1, 8);
    let ny = ((length(sub(p[3], p[0])) / unit).round() as usize).clamp(1, 8);
    let mut out = Vec::new();
    for row in 0..ny {
        for col in 0..nx {
            let seed = seed
                .wrapping_add((row as u32).wrapping_mul(149))
                .wrapping_add((col as u32).wrapping_mul(97));
            let grain = (seed % 11) as f32 * 0.016;
            let up = n[1].clamp(0., 1.);
            let clear = [0.42 + grain, 0.31 + grain, 0.18 + grain];
            let cold = [0.23 + grain, 0.29 + grain, 0.32 + grain];
            let frost = [0.76, 0.84, 0.88];
            let middle = if snow {
                mix(cold, frost, (up * 0.74).clamp(0., 0.75))
            } else {
                clear
            };
            let cap = if snow {
                mix(cold, frost, (up * 0.92 + 0.08).clamp(0., 0.98))
            } else {
                mix(clear, [0.63, 0.47, 0.28], up * 0.45)
            };
            let groove = if snow {
                [0.15, 0.20, 0.24]
            } else {
                [0.20, 0.135, 0.071]
            };
            let local = |u: f32, v: f32, h: f32| {
                sub(
                    at((col as f32 + u) / nx as f32, (row as f32 + v) / ny as f32),
                    scale(n, h * unit),
                )
            };
            // Edge nodes remain at the exact original plane, even between stones.
            let outer = OUTER.map(|[u, v]| local(u, v, 0.));
            let g = GROOVE.map(|[u, v]| local(u, v, 0.11));
            let c =
                GROOVE.map(|[u, v]| local(0.5 + (u - 0.5) * 0.66, 0.5 + (v - 0.5) * 0.66, 0.026));
            let center = local(0.5, 0.5, 0.018);
            for i in 0..8 {
                let j = (i + 1) % 8;
                out.push((
                    [outer[i], outer[j], g[j], g[i]],
                    colour(groove, 0.92 + grain),
                ));
                out.push((
                    [g[i], g[j], c[j], c[i]],
                    colour(middle, 0.83 + grain + (i % 3) as f32 * 0.045),
                ));
                out.push((
                    [c[i], c[j], center, center],
                    colour(cap, 0.96 + grain * 0.35),
                ));
            }
        }
    }
    Some(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faceted_relief_shares_edges_and_never_extends_beyond_native_slope() {
        let p = [[0., 2., 0.], [0., 5., 4.], [2., 5., 4.], [2., 2., 0.]];
        let n = [0., 0.8, -0.6];
        let a = faces(p, n, 1., 14, false).unwrap();
        let b = faces(p, n, 1., 14, true).unwrap();
        assert!(a.len() > 200);
        assert_eq!(a.len(), b.len());
        // Exact same geometry in both climates, inward or on original plane.
        let mut corners = 0;
        for ((q, _), (r, _)) in a.iter().zip(&b) {
            assert_eq!(q, r);
            for v in q {
                let dist = dot(sub(*v, p[0]), n);
                assert!(dist <= 0.0001 && dist >= -0.111);
                if p.contains(v) {
                    corners += 1;
                }
            }
        }
        assert!(corners >= 4);
        assert!(b.iter().zip(&a).any(|((_, s), (_, c))| s[2] > c[2] + 0.25));
        // A degenerate source face is rejected instead of inventing a shell.
        assert!(faces([p[0], p[1], p[2], p[2]], n, 1., 0, true).is_none());
    }
}
