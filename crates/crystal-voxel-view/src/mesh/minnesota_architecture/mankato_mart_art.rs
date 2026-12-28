//! Original market's rounded golden bag crest and two-color scalloped
//! textile canopy, fitted inside the authenticated eight-cell storefront.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const BLUE: [f32; 3] = [0.055, 0.24, 0.49];
pub(super) const SKY: [f32; 3] = [0.21, 0.54, 0.78];
pub(super) const CREAM: [f32; 3] = [0.97, 0.78, 0.38];
pub(super) const SNOW: [f32; 3] = [0.90, 0.946, 0.98];
const DARK: [f32; 3] = [0.065, 0.095, 0.22];

/// Native pale shopping crest, dark outer frame, upper gold and lower
/// bronze bevel; an open-handle blue bag and its two original highlights.
/// The prior uniform yellow disc obscured the source's separate rim and icon.
pub(super) fn crest(x: f32, y: f32, d: f32) -> Vec<Face> {
    const IVORY: [f32; 3] = [0.90, 0.87, 0.70];
    const GOLD_RIM: [f32; 3] = [0.94, 0.66, 0.22];
    const LOWER_RIM: [f32; 3] = [0.51, 0.29, 0.09];
    const BAG_BLUE: [f32; 3] = [0.075, 0.15, 0.35];
    let mut out = Vec::new();
    let point = |a: f32, b: f32, z: f32| [x + a, y + b, z];
    let ring = |r: f32, i: usize, z: f32| {
        let a = std::f32::consts::TAU * (i % 32) as f32 / 32.;
        point(r * a.cos(), r * a.sin(), z)
    };
    for i in 0..32 {
        let j = i + 1;
        let rim = if (std::f32::consts::TAU * (i as f32 + 0.5) / 32.).sin() >= 0. {
            GOLD_RIM
        } else {
            LOWER_RIM
        };
        for (ri, ro, zi, zo, k) in [
            (1.08, 1.08, d + 0.10, d + 0.025, DARK),
            (1.00, 1.08, d - 0.006, d + 0.025, DARK),
            (0.89, 1.00, d - 0.02, d - 0.006, rim),
            (0., 0.89, d - 0.022, d - 0.02, IVORY),
        ] {
            out.push((
                [
                    ring(ro, i, zo),
                    ring(ro, j, zo),
                    ring(ri, j, zi),
                    ring(ri, i, zi),
                ],
                k,
            ));
        }
    }
    let face = |l: f32, r: f32, b: f32, t: f32, z: f32, k| {
        (
            [
                point(l, b, z),
                point(r, b, z),
                point(r, t, z),
                point(l, t, z),
            ],
            k,
        )
    };
    // The source BAG icon occupies nine rows: three-pixel rounded handle,
    // open neck, seven-pixel body and wider bottom course. The gesture stays
    // clear and substantial at gameplay size, with an actual open arch.
    for i in 0..12 {
        let angle = |i: usize| std::f32::consts::PI * i as f32 / 12.;
        let p = |r: f32, a: f32, z: f32| point(r * a.cos(), 0.235 + r * a.sin(), z);
        let (a, b) = (angle(i), angle(i + 1));
        out.push((
            [
                p(0.234, a, d - 0.055),
                p(0.234, b, d - 0.055),
                p(0.125, b, d - 0.055),
                p(0.125, a, d - 0.055),
            ],
            BAG_BLUE,
        ));
    }
    out.push(face(-0.234, -0.125, 0.115, 0.235, d - 0.055, BAG_BLUE));
    out.push(face(0.125, 0.234, 0.115, 0.235, d - 0.055, BAG_BLUE));
    // A bevel around the actual body provides thickness rather than flat
    // pixel stamp. The source's widened bottom is an embossed separate band.
    let body = [
        [-0.49, -0.50],
        [0.49, -0.50],
        [0.49, -0.40],
        [0.40, -0.40],
        [0.40, 0.14],
        [-0.40, 0.14],
        [-0.40, -0.40],
        [-0.49, -0.40],
    ];
    for i in 0..body.len() {
        let [a, b] = body[i];
        let [e, f] = body[(i + 1) % body.len()];
        out.push((
            [
                point(a, b, d - 0.027),
                point(e, f, d - 0.027),
                point(e, f, d - 0.060),
                point(a, b, d - 0.060),
            ],
            DARK,
        ));
    }
    out.push(face(-0.40, 0.40, -0.40, 0.14, d - 0.060, BAG_BLUE));
    out.push(face(-0.49, 0.49, -0.50, -0.40, d - 0.060, BAG_BLUE));
    out.push(face(
        -0.26,
        -0.15,
        -0.025,
        0.08,
        d - 0.064,
        [0.97, 0.94, 0.77],
    ));
    out.push(face(
        -0.12,
        0.21,
        -0.15,
        -0.045,
        d - 0.064,
        [0.97, 0.94, 0.77],
    ));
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
        assert_eq!(q.len(), 154);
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
    #[test]
    fn native_bag_has_open_handle_ivory_disc_and_two_distinct_gold_borders() {
        let f = crest(4., 4.45, 0.25);
        assert_eq!(f.len(), 154);
        assert_eq!(
            f.iter().filter(|(_, k)| *k == [0.90, 0.87, 0.70]).count(),
            32
        );
        assert_eq!(
            f.iter().filter(|(_, k)| *k == [0.94, 0.66, 0.22]).count(),
            16
        );
        assert_eq!(
            f.iter().filter(|(_, k)| *k == [0.51, 0.29, 0.09]).count(),
            16
        );
        assert_eq!(
            f.iter().filter(|(_, k)| *k == [0.97, 0.94, 0.77]).count(),
            2
        );
        // The true hole in the arch has no front blue polygon or dark rim.
        let blue: Vec<_> = f
            .iter()
            .filter(|(_, k)| *k == [0.075, 0.15, 0.35])
            .collect();
        assert!(blue.iter().all(|(q, _)| {
            !q.iter()
                .any(|v| v[1] >= 4.45 + 0.235 && (v[0] - 4.).hypot(v[1] - 4.45 - 0.235) < 0.119)
        }));
    }
}
