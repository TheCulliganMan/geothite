pub(super) const BANK: &str = "johto_modern";
const GLYPHS: [[u16; 16]; 4] = [
    [
        49, 50, 50, 50, 65, 70, 70, 70, 65, 70, 70, 70, 81, 82, 82, 82,
    ],
    [
        50, 50, 50, 52, 70, 70, 70, 68, 70, 70, 70, 68, 82, 82, 82, 84,
    ],
    [26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58],
    [7, 7, 7, 28, 7, 38, 38, 28, 7, 7, 7, 28, 2, 2, 2, 22],
];
pub(super) fn source(x: usize, y: usize) -> (u16, u16) {
    let i = (y / 4) * 2 + x / 4;
    ([8, 9, 0x1a, 0x11][i], GLYPHS[i][(y % 4) * 4 + x % 4])
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Camera,
    Tea,
    Bike,
}
pub(super) fn kind(door: [i32; 2]) -> Option<Kind> {
    match door {
        [15, 25] => Some(Kind::Camera),
        [25, 25] => Some(Kind::Tea),
        [11, 17] => Some(Kind::Bike),
        _ => None,
    }
}
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const SNOW: [f32; 3] = [0.89, 0.945, 0.98];
pub(super) fn colour(k: Kind) -> [f32; 3] {
    match k {
        Kind::Camera => [0.075, 0.19, 0.26],
        Kind::Tea => [0.045, 0.14, 0.25],
        Kind::Bike => [0.45, 0.13, 0.065],
    }
}
pub(super) fn y(k: Kind, d: f32) -> f32 {
    let (peak, rise) = match k {
        Kind::Camera => (3.9, 1.42),
        Kind::Tea => (4.0, 0.94),
        Kind::Bike => (3.15, 1.98),
    };
    let extent = if d < peak { peak - 0.4 } else { 7.6 - peak };
    3.47 + rise * (1. - ((d - peak) / extent).abs()).max(0.)
}
pub(super) fn roof(k: Kind, snow: bool) -> Vec<Face> {
    let peak = match k {
        Kind::Camera => 3.9,
        Kind::Tea => 4.,
        Kind::Bike => 3.15,
    };
    let mut out = Vec::new();
    for edge in [0.4, 7.6] {
        let f = |l: f32, r: f32, a: f32, b: f32, h: f32, c: [f32; 3]| {
            let mut q = [
                [l, y(k, a) + h, a],
                [r, y(k, a) + h, a],
                [r, y(k, b) + h, b],
                [l, y(k, b) + h, b],
            ];
            if edge > peak {
                q.reverse()
            }
            (q, c)
        };
        out.push(f(0.10, 7.90, edge, peak, 0., [0.049, 0.057, 0.063]));
        for j in 0..8 {
            let a = edge + (peak - edge) * j as f32 / 8.;
            let b = edge + (peak - edge) * (j + 1) as f32 / 8.;
            for i in -1i32..13 {
                let l = (0.13 + i as f32 * 0.65 + (j % 2) as f32 * 0.325).max(0.13);
                let r = (l + 0.62).min(7.87);
                if l >= r {
                    continue;
                }
                out.push(f(
                    l,
                    r,
                    a,
                    b,
                    0.03,
                    colour(k).map(|v| v * (0.85 + 0.035 * ((i.rem_euclid(7) + j) % 7) as f32)),
                ));
            }
            if snow && j > 0 {
                out.push(f(0.21, 7.79, a, b, 0.078, SNOW));
            }
        }
    }
    out
}
pub(super) fn wheel(x: f32, y: f32, r: f32, depth: f32) -> Vec<[[f32; 3]; 4]> {
    (0..24)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 24.;
            let b = std::f32::consts::TAU * (i + 1) as f32 / 24.;
            let p = |q: f32, t: f32| [x + q * t.cos(), y + q * t.sin(), depth];
            [p(r, a), p(r, b), p(r - 0.07, b), p(r - 0.07, a)]
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_source_and_distinct_roofs_are_bounded() {
        assert_eq!(source(2, 6), (0x1a, 55));
        assert_eq!(source(3, 7), (0x1a, 58));
        assert_eq!(source(7, 3), (9, 84));
        assert!(kind([7, 17]).is_none());
        for k in [Kind::Camera, Kind::Tea, Kind::Bike] {
            let a = roof(k, false);
            let b = roof(k, true);
            assert!(a.len() > 190 && b.len() > a.len());
            for (q, _) in a.iter().chain(&b) {
                assert!(q.iter().all(|p| p[0] > 0.
                    && p[0] < 8.
                    && p[1] >= 3.46
                    && p[1] < 5.54
                    && p[2] >= 0.
                    && p[2] <= 8.));
                let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
                let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
                assert!(a[0] * b[1] - a[1] * b[0] > 0.);
            }
            assert!(!a.iter().any(|(_, c)| *c == SNOW));
            assert!(b.iter().any(|(_, c)| *c == SNOW));
        }
        let w = wheel(5.35, 0.87, 0.48, 0.22);
        assert_eq!(w.len(), 24);
        for (i, q) in w.iter().enumerate() {
            let p = &w[(i + 1) % 24];
            assert!((q[1][0] - p[0][0]).abs() < 0.00001 && (q[1][1] - p[0][1]).abs() < 0.00001);
        }
    }
}
