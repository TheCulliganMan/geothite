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
#[cfg(test)]
mod tests {
    use super::*;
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
