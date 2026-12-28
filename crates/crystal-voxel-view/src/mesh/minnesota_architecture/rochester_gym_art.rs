//! Rochester's own low crimson vaulted gym, with two swallowtail challenge
//! pennants and a winged octagonal gold trophy. Exact native 96-glyph lot.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const RED: [f32; 3] = [0.67, 0.105, 0.09];
pub(super) const HIGH: [f32; 3] = [0.83, 0.23, 0.11];
pub(super) const EDGE: [f32; 3] = [0.25, 0.06, 0.08];
pub(super) const GOLD: [f32; 3] = [0.90, 0.56, 0.12];
pub(super) const CREAM: [f32; 3] = [0.97, 0.82, 0.48];
pub(super) const SNOW: [f32; 3] = [0.90, 0.95, 0.98];
const BLOCKS: [[u16; 3]; 2] = [[0x8e, 0x99, 0x8f], [0x9a, 0x9b, 0x9c]];
const GLYPHS: [[u16; 16]; 6] = [
    [
        132, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133,
    ],
    [
        139, 140, 145, 139, 141, 142, 146, 147, 143, 107, 121, 148, 144, 109, 123, 149,
    ],
    [
        133, 133, 133, 134, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133,
    ],
    [
        158, 158, 159, 179, 158, 158, 180, 181, 158, 158, 182, 182, 158, 158, 182, 182,
    ],
    [
        35, 36, 27, 27, 27, 27, 27, 27, 114, 115, 183, 184, 116, 117, 185, 186,
    ],
    [
        159, 179, 158, 158, 180, 181, 158, 158, 182, 182, 158, 158, 182, 182, 158, 158,
    ],
];
pub(super) fn source(x: usize, y: usize) -> (u16, u16) {
    (
        BLOCKS[y / 4][x / 4],
        GLYPHS[y / 4 * 3 + x / 4][y % 4 * 4 + x % 4],
    )
}
fn rect(l: f32, r: f32, b: f32, t: f32, d: f32, c: [f32; 3]) -> Face {
    ([[l, b, d], [r, b, d], [r, t, d], [l, t, d]], c)
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = vec![];
    let z0 = 0.65;
    let z1 = 7.86;

    let p = |t: f32, x: f32| {
        let a = std::f32::consts::PI * t;
        [x, 4.25 + 1.70 * a.sin(), z0 + (z1 - z0) * t]
    };
    // A single real barrel roof spans the hall; no arbitrary pitched box.
    for i in 0..16 {
        let a = i as f32 / 16.;
        let b = (i + 1) as f32 / 16.;
        for j in 0..12 {
            let l = 0.28 + j as f32 * 11.44 / 12.;
            let r = 0.28 + (j + 1) as f32 * 11.44 / 12.;
            let q = [p(a, l), p(a, r), p(b, r), p(b, l)];
            out.push((q, if (i + j) % 4 == 0 { HIGH } else { RED }));
            if snow {
                let mut cap = q;
                for v in &mut cap {
                    v[1] += 0.07;
                }
                out.push((cap, SNOW));
            }
        }
    }
    // Side tympana taper to the actual vault's profile. Burnt-red ribs remain
    // visible vertically in winter instead of turning the whole exterior white.
    for side in [0.28, 11.72] {
        for i in 0..16 {
            let a = i as f32 / 16.;
            let b = (i + 1) as f32 / 16.;
            let l = p(a, side);
            let r = p(b, side);
            let mut q = [[side, 4.24, l[2]], [side, 4.24, r[2]], r, l];
            if side < 6. {
                q.reverse();
            }
            out.push((q, EDGE));
        }
    }
    // Curved front fascia is centered under the actual wide roof, rather than
    // a tall tower that hides the player when approaching from south.
    for i in 0..12 {
        let x = 0.4 + i as f32 * 11.2 / 12.;
        let r = 0.4 + (i + 1) as f32 * 11.2 / 12.;
        let profile = |x: f32| 5.22 + 0.60 * (1. - ((x - 6.) / 5.8).abs().powi(2));
        out.push((
            [
                [x, 4.15, 0.55],
                [r, 4.15, 0.55],
                [r, profile(r), 0.55],
                [x, profile(x), 0.55],
            ],
            if i % 2 == 0 { RED } else { HIGH },
        ));
    }

    out
}
pub(super) fn crest() -> Vec<Face> {
    let mut o = vec![];
    let (x, y, d) = (6.0, 4.67, 0.27);
    let p = |r: f32, i: usize, z: f32| {
        let a = std::f32::consts::TAU * (i % 8) as f32 / 8. + std::f32::consts::FRAC_PI_8;
        [x + r * a.cos(), y + r * a.sin(), z]
    };
    for i in 0..8 {
        let j = i + 1;
        o.push((
            [
                p(1.18, i, d + 0.18),
                p(1.18, j, d + 0.18),
                p(1.18, j, d + 0.06),
                p(1.18, i, d + 0.06),
            ],
            EDGE,
        ));
        o.push((
            [
                p(1.18, i, d + 0.06),
                p(1.18, j, d + 0.06),
                p(1.03, j, d),
                p(1.03, i, d),
            ],
            GOLD,
        ));
        o.push(([[x, y, d], p(1.03, i, d), p(1.03, j, d), [x, y, d]], EDGE));
    }
    // Three actual wing bars flare outward, then the gold trophy cutout.
    for (i, (l, r)) in [(3.15, 4.90), (3.30, 4.87), (3.66, 4.89)]
        .into_iter()
        .enumerate()
    {
        let b = 4.91 - i as f32 * 0.35;
        o.push(rect(l, r, b, b + 0.22, 0.36, GOLD));
        o.push(rect(12. - r, 12. - l, b, b + 0.22, 0.36, GOLD));
    }
    o.push((
        [
            [x - 0.20, y + 0.06, d - 0.08],
            [x + 0.20, y + 0.06, d - 0.08],
            [x + 0.43, y + 0.50, d - 0.08],
            [x - 0.43, y + 0.50, d - 0.08],
        ],
        CREAM,
    ));
    for (l, r, b, t) in [
        (-0.09, 0.09, -0.36, 0.10),
        (-0.30, 0.30, -0.50, -0.33),
        (-0.53, -0.43, 0.12, 0.45),
        (0.43, 0.53, 0.12, 0.45),
        (-0.47, -0.30, 0.10, 0.20),
        (0.30, 0.47, 0.10, 0.20),
    ] {
        o.push(rect(x + l, x + r, y + b, y + t, d - 0.08, GOLD));
    }
    o
}
pub(super) fn flags() -> Vec<Face> {
    let mut o = vec![];
    for x in [1.20, 10.80] {
        let l = x - 0.66;
        let r = x + 0.66;
        let d = 0.14;
        let c = RED;
        o.push(rect(l, r, 3.08, 5.84, d, c));
        o.push(([[l, 2.62, d], [x, 3.08, d], [l, 3.08, d], [l, 3.08, d]], c));
        o.push(([[x, 3.08, d], [r, 2.62, d], [r, 3.08, d], [r, 3.08, d]], c));
        for (a, b) in [(l, r)] {
            o.push(rect(a, a + 0.09, 2.76, 5.76, d - 0.016, GOLD));
            o.push(rect(b - 0.09, b, 2.76, 5.76, d - 0.016, GOLD));
        }
        // Gold and ivory stylized chevrons reproduce the native badge pennants.
        for (y, c) in [(4.83, CREAM), (4.16, GOLD)] {
            let p = |x, y| [x, y, d - 0.025];
            o.push((
                [
                    p(x - 0.06, y - 0.33),
                    p(x + 0.035, y - 0.28),
                    p(x - 0.36, y + 0.32),
                    p(x - 0.43, y + 0.32),
                ],
                c,
            ));
            o.push((
                [
                    p(x - 0.06, y - 0.33),
                    p(x + 0.035, y - 0.28),
                    p(x + 0.42, y + 0.32),
                    p(x + 0.34, y + 0.32),
                ],
                c,
            ));
        }
    }
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roof_flags_and_badge_keep_real_source_footprint() {
        assert_eq!(source(4, 6), (0x9b, 114));
        assert_eq!(source(5, 7), (0x9b, 117));
        let a = roof(false);
        let b = roof(true);
        assert_eq!(b.len() - a.len(), 192);
        assert!(crest().len() > 32);
        assert!(flags().len() > 10);
        for (q, _) in b.into_iter().chain(crest()).chain(flags()) {
            assert!(q.iter().all(|p| p[0] >= 0.
                && p[0] <= 12.
                && p[1] > 2.5
                && p[1] < 6.2
                && p[2] > 0.
                && p[2] < 8.));
            let a = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]];
            assert!(
                (a[0] * b[1] - a[1] * b[0]).abs()
                    + (a[1] * b[2] - a[2] * b[1]).abs()
                    + (a[2] * b[0] - a[0] * b[2]).abs()
                    > 0.000001
            );
        }
    }
}
