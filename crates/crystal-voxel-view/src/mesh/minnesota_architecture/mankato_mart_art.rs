//! Original market's rounded golden bag crest and two-color scalloped
//! textile canopy, fitted inside the authenticated eight-cell storefront.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const BLUE: [f32; 3] = [0.055, 0.24, 0.49];
pub(super) const SKY: [f32; 3] = [0.21, 0.54, 0.78];
pub(super) const CREAM: [f32; 3] = [0.97, 0.78, 0.38];
pub(super) const SNOW: [f32; 3] = [0.90, 0.946, 0.98];
const DARK: [f32; 3] = [0.065, 0.095, 0.22];
const BRASS: [f32; 3] = [0.74, 0.39, 0.09];
pub(super) fn crest(x: f32, y: f32, d: f32) -> Vec<Face> {
    let mut out = Vec::new();
    let ring = |r: f32, i: usize, z: f32| {
        let a = std::f32::consts::TAU * (i % 40) as f32 / 40.;
        [x + r * a.cos(), y + r * a.sin(), z]
    };
    for i in 0..40 {
        let j = i + 1;
        out.push((
            [
                ring(1.08, i, d + 0.10),
                ring(1.08, j, d + 0.10),
                ring(1.08, j, d + 0.025),
                ring(1.08, i, d + 0.025),
            ],
            BRASS,
        ));
        out.push((
            [
                ring(1.08, i, d + 0.025),
                ring(1.08, j, d + 0.025),
                ring(0.97, j, d),
                ring(0.97, i, d),
            ],
            CREAM,
        ));
        out.push((
            [
                [x, y, d + 0.004],
                ring(0.97, i, d + 0.004),
                ring(0.97, j, d + 0.004),
                [x, y, d + 0.004],
            ],
            CREAM,
        ));
    }
    let rect = |l: f32, r: f32, b: f32, t: f32, c| {
        (
            [
                [x + l, y + b, d - 0.04],
                [x + r, y + b, d - 0.04],
                [x + r, y + t, d - 0.04],
                [x + l, y + t, d - 0.04],
            ],
            c,
        )
    };
    // Tapered dark blue bag and open handle, pale square button: actual
    // source icon rather than an unrelated retail sign.
    out.push((
        [
            [x - 0.41, y - 0.44, d - 0.04],
            [x + 0.41, y - 0.44, d - 0.04],
            [x + 0.29, y + 0.25, d - 0.04],
            [x - 0.29, y + 0.25, d - 0.04],
        ],
        DARK,
    ));
    out.push(rect(-0.20, -0.12, 0.20, 0.48, DARK));
    out.push(rect(0.12, 0.20, 0.20, 0.48, DARK));
    out.push(rect(-0.20, 0.20, 0.40, 0.50, DARK));
    out.push(rect(-0.12, 0.12, -0.02, 0.08, CREAM));
    out
}
pub(super) fn canopy(snow: bool) -> Vec<Face> {
    let mut o = Vec::new();
    // Alternating source awning widths; each hem has a physical scalloped
    // profile, not a texture cut with a giant flat stripe.
    for i in 0..10 {
        let l = 0.23 + i as f32 * 0.754;
        let r = l + 0.754;
        let col = if i % 2 == 0 { SKY } else { CREAM };
        o.push((
            [
                [l, 2.89, 0.16],
                [r, 2.89, 0.16],
                [r, 3.31, 1.03],
                [l, 3.31, 1.03],
            ],
            col,
        ));
        for j in 0..4 {
            let a = l + (r - l) * j as f32 / 4.;
            let b = l + (r - l) * (j + 1) as f32 / 4.;
            let edge = |t: f32| 2.63 - 0.12 * (std::f32::consts::PI * t).sin();
            o.push((
                [
                    [a, edge(j as f32 / 4.), 0.13],
                    [b, edge((j + 1) as f32 / 4.), 0.13],
                    [b, 2.89, 0.13],
                    [a, 2.89, 0.13],
                ],
                col,
            ));
        }
        if snow {
            o.push((
                [
                    [l + 0.015, 3.02, 0.34],
                    [r - 0.015, 3.02, 0.34],
                    [r - 0.015, 3.39, 1.00],
                    [l + 0.015, 3.39, 1.00],
                ],
                SNOW,
            ));
        }
    }
    o
}
// Native Mart signature cobalt roof enamel; the cream shopping medallion
// and brass edging are not the roof material. Separate pigments avoid the
// old mustard-yellow rectangle in a high-angle native camera.
pub(super) const COBALT: [f32; 3] = [0.043, 0.145, 0.43];
pub(super) const COBALT_EDGE: [f32; 3] = [0.028, 0.090, 0.26];
const SKY_RIM: [f32; 3] = [0.11, 0.30, 0.60];
pub(super) const ROOF_PLATES: [[f32; 5]; 2] = [
    [0.24, 7.76, 0.46, 7.63, 5.04],
    [3.10, 4.90, 0.78, 2.13, 5.69],
];
pub(super) fn roof_panels(plate: [f32; 5]) -> Vec<Face> {
    let [l, r, a, e, y] = plate;
    let [l, r, a, e] = [l + 0.045, r - 0.045, a + 0.045, e - 0.045];
    let mut out = vec![];
    let cols = ((r - l) * 1.6).ceil() as usize;
    let q = |l: f32, r: f32, a: f32, e: f32, k| {
        (
            [
                [l, y + 0.003, a],
                [r, y + 0.003, a],
                [r, y + 0.003, e],
                [l, y + 0.003, e],
            ],
            k,
        )
    };
    for i in 0..cols {
        let x = l + (r - l) * i as f32 / cols as f32;
        let z = l + (r - l) * (i + 1) as f32 / cols as f32;
        out.push(q(x, x + 0.024, a, e, COBALT_EDGE));
        out.push(q(x + 0.024, x + 0.049, a, e, SKY_RIM));
        let tint = 0.88 + 0.035 * ((i * 7) % 6) as f32;
        out.push(q(x + 0.049, z, a, e, COBALT.map(|v| v * tint)));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cobalt_store_roof_panels_keep_native_blue_and_exact_cap_bounds() {
        for plate @ [l, r, a, e, y] in ROOF_PLATES {
            let faces = roof_panels(plate);
            assert!(faces.len() >= 9);
            let mut area = 0.;
            for (q, k) in faces {
                assert!(k[2] > k[1] && k[1] > k[0]);
                assert!(q.iter().all(|p| p[0] >= l
                    && p[0] <= r
                    && p[2] >= a
                    && p[2] <= e
                    && (p[1] - y - 0.003).abs() < 1e-5));
                let v = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
                let w = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
                let a = v[0] * w[1] - v[1] * w[0];
                assert!(a > 0.);
                area += a;
            }
            assert!((area - (r - l - 0.09) * (e - a - 0.09)).abs() < 1e-3);
        }
    }
    #[test]
    fn the_real_bag_and_canopy_are_coherent_in_both_climates() {
        let q = crest(4., 4.45, 0.25);
        assert_eq!(q.len(), 125);
        assert!(q.iter().all(|(p, _)| p.iter().all(|v| v[0] > 2.8
            && v[0] < 5.2
            && v[1] > 3.3
            && v[1] < 5.6
            && v[2] > 0.)));
        let a = canopy(false);
        let b = canopy(true);
        assert_eq!(a.len(), 50);
        assert_eq!(b.len(), 60);
        assert!(b.iter().all(|(p, _)| p.iter().all(|v| v[0] >= 0.23
            && v[0] < 8.
            && v[1] > 2.49
            && v[1] < 3.40
            && v[2] > 0.
            && v[2] < 2.)));
        assert_eq!(b.iter().filter(|(_, c)| *c == SNOW).count(), 10);
    }
}
