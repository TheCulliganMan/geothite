//! Native Seed House annex: green cedar roof and a second, physically
//! distinct glass lean-to with visible mullions and growing trays.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const GREEN: [f32; 3] = [0.038, 0.205, 0.12];
pub(super) const COPPER: [f32; 3] = [0.058, 0.35, 0.31];
pub(super) const SNOW: [f32; 3] = [0.88, 0.94, 0.98];
const DARK: [f32; 3] = [0.022, 0.074, 0.046];
const GLASS: [f32; 3] = [0.045, 0.29, 0.32];
fn h(x: f32) -> f32 {
    3.73 + 1.91 * (1. - ((x - 2.44) / 2.31).abs()).max(0.)
}
pub(super) fn main_roof(snow: bool) -> Vec<Face> {
    let mut o = Vec::new();
    for edge in [0.13, 4.75] {
        let f = |a: f32, b: f32, d: f32, e: f32, t: f32, k: [f32; 3]| {
            let mut q = [
                [a, h(a) + t, d],
                [b, h(b) + t, d],
                [b, h(b) + t, e],
                [a, h(a) + t, e],
            ];
            if edge > 2.44 {
                q.reverse();
            }
            (q, k)
        };
        o.push(f(edge, 2.44, 0.37, 7.78, 0., DARK));
        for row in 0..6 {
            let a = edge + (2.44 - edge) * row as f32 / 6.;
            let b = edge + (2.44 - edge) * (row + 1) as f32 / 6.;
            for i in 0..9 {
                let d = 0.39 + i as f32 * 0.82;
                let e = (d + 0.79).min(7.76);
                let c = GREEN.map(|v| v * (0.86 + ((row * 5 + i * 7) % 11) as f32 * 0.027));
                o.push(f(a + (b - a) * 0.03, b, d, e, 0.032, c));
            }
        }
        if snow {
            o.push(f(edge + (2.44 - edge) * 0.13, 2.44, 0.49, 7.67, 0.10, SNOW));
        }
    }
    o
}
pub(super) fn annex_roof(snow: bool) -> Vec<Face> {
    let mut o = Vec::new();
    let height = |x: f32| 4.61 - (x - 4.43) * 0.45;
    for col in 0..4 {
        let a = 4.43 + col as f32 * 0.82;
        let b = a + 0.82;
        for row in 0..7 {
            let d = 0.62 + row as f32 * 0.91;
            let e = d + 0.87;
            let c = GLASS.map(|v| v * (0.86 + ((col * 5 + row * 7) % 7) as f32 * 0.048));
            o.push((
                [
                    [a + 0.04, height(a + 0.04), d + 0.035],
                    [b - 0.04, height(b - 0.04), d + 0.035],
                    [b - 0.04, height(b - 0.04), e - 0.035],
                    [a + 0.04, height(a + 0.04), e - 0.035],
                ],
                c,
            ));
            // Narrow reflection facets stay on the pane; copper seams are modeled
            // separately and remain exposed under their actual little snow caps.
            let x0 = a + 0.13;
            let x1 = a + 0.19;
            o.push((
                [
                    [x0, height(x0) + 0.008, d + 0.08],
                    [x1, height(x1) + 0.008, d + 0.08],
                    [x1, height(x1) + 0.008, e - 0.09],
                    [x0, height(x0) + 0.008, e - 0.09],
                ],
                [0.14, 0.50, 0.48],
            ));
        }
    }
    for i in 0..5 {
        let a = 4.43 + i as f32 * 0.82 - 0.033;
        let b = a + 0.066;
        o.push((
            [
                [a, height(a) + 0.05, 0.53],
                [b, height(b) + 0.05, 0.53],
                [b, height(b) + 0.05, 7.25],
                [a, height(a) + 0.05, 7.25],
            ],
            COPPER,
        ));
        if snow {
            o.push((
                [
                    [a - 0.014, height(a) + 0.11, 0.57],
                    [b + 0.014, height(b) + 0.11, 0.57],
                    [b + 0.014, height(b) + 0.11, 7.21],
                    [a - 0.014, height(a) + 0.11, 7.21],
                ],
                SNOW,
            ));
        }
    }
    for i in 0..8 {
        let d = 0.56 + i as f32 * 0.94;
        o.push((
            [
                [4.40, height(4.40) + 0.052, d],
                [7.74, height(7.74) + 0.052, d],
                [7.74, height(7.74) + 0.052, d + 0.065],
                [4.40, height(4.40) + 0.052, d + 0.065],
            ],
            COPPER,
        ));
        if snow {
            o.push((
                [
                    [4.42, height(4.42) + 0.11, d],
                    [7.72, height(7.72) + 0.11, d],
                    [7.72, height(7.72) + 0.11, d + 0.074],
                    [4.42, height(4.42) + 0.11, d + 0.074],
                ],
                SNOW,
            ));
        }
    }
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_distinct_roof_planes_keep_exact_bounds_and_glazing_in_winter() {
        let a = main_roof(false);
        let b = main_roof(true);
        let c = annex_roof(false);
        let d = annex_roof(true);
        assert!(b.len() > a.len() && d.len() > c.len() && c.len() > 50);
        for (q, _) in a.iter().chain(&b).chain(&c).chain(&d) {
            assert!(q.iter().all(|v| v[0] >= 0.
                && v[0] <= 8.
                && v[2] >= 0.
                && v[2] <= 8.
                && v[1] >= 3.0
                && v[1] < 5.9));
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        // All original glass panels remain in the snowy annex; only actual
        // copper frame caps add geometry, so the house still reads nursery.
        assert!(
            c.iter()
                .filter(|(_, k)| k[2] > 0.20 && k[2] < 0.60)
                .all(|f| d.contains(f))
        );
        assert!(d.iter().any(|(_, k)| *k == SNOW) && !c.iter().any(|(_, k)| *k == SNOW));
    }
}
