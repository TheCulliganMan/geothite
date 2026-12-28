//! Physical Winona Mart roof: slate hip with a left clock dormer and a
//! separate raised shopping-bag crest, as on the native blue/gold drawing.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const BLUE: [f32; 3] = [0.042, 0.18, 0.38];
pub(super) const LIGHT: [f32; 3] = [0.09, 0.42, 0.68];
pub(super) const DARK: [f32; 3] = [0.038, 0.055, 0.105];
pub(super) const GOLD: [f32; 3] = [0.82, 0.51, 0.11];
pub(super) const IVORY: [f32; 3] = [0.96, 0.85, 0.57];
pub(super) const SNOW: [f32; 3] = [0.90, 0.95, 0.98];
const RED: [f32; 3] = [0.74, 0.18, 0.15];
const OCHRE: [f32; 3] = [0.89, 0.48, 0.08];
const BLOCKS: [[u16; 2]; 2] = [[0xa0, 0x98], [0xa1, 0xa2]];
const GLYPHS: [[u16; 16]; 4] = [
    [
        32, 33, 33, 33, 33, 33, 33, 33, 33, 33, 105, 106, 33, 33, 107, 108,
    ],
    [
        33, 33, 33, 109, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33,
    ],
    [
        48, 48, 48, 48, 53, 53, 53, 53, 91, 91, 101, 102, 96, 96, 103, 104,
    ],
    [48, 48, 48, 48, 53, 53, 53, 53, 24, 25, 7, 28, 23, 23, 2, 22],
];
pub(super) fn source(x: usize, y: usize) -> (u16, u16) {
    let p = y / 4 * 2 + x / 4;
    (BLOCKS[y / 4][x / 4], GLYPHS[p][y % 4 * 4 + x % 4])
}
fn front(x: f32, y: f32, w: f32, h: f32, d: f32, c: [f32; 3]) -> Face {
    (
        [[x, y, d], [x + w, y, d], [x + w, y + h, d], [x, y + h, d]],
        c,
    )
}
fn dial(x: f32, y: f32, d: f32, r: f32, n: usize) -> Vec<Face> {
    let p = |i: usize, s: f32, z: f32| {
        let a = std::f32::consts::TAU * (i % n) as f32 / n as f32;
        [x + s * a.cos(), y + s * a.sin(), z]
    };
    let mut out = Vec::new();
    for i in 0..n {
        out.push((
            [
                p(i, r, d + 0.09),
                p(i + 1, r, d + 0.09),
                p(i + 1, r, d),
                p(i, r, d),
            ],
            DARK,
        ));
        out.push((
            [
                p(i, r, d),
                p(i + 1, r, d),
                p(i + 1, r * 0.89, d - 0.04),
                p(i, r * 0.89, d - 0.04),
            ],
            GOLD,
        ));
        out.push((
            [
                [x, y, d - 0.04],
                p(i, r * 0.89, d - 0.04),
                p(i + 1, r * 0.89, d - 0.04),
                [x, y, d - 0.04],
            ],
            IVORY,
        ));
    }
    out
}
pub(super) fn badges() -> Vec<Face> {
    let mut o = dial(1.82, 4.98, 0.38, 0.85, 32);
    // Clock hands at the same three-o'clock position, cardinal studs.
    for (x, y) in [(1.82, 5.57), (2.41, 4.98), (1.82, 4.39), (1.23, 4.98)] {
        o.push(front(x - 0.047, y - 0.047, 0.094, 0.094, 0.31, DARK));
    }
    o.push(front(1.76, 4.94, 0.10, 0.55, 0.30, DARK));
    o.push(front(1.80, 4.94, 0.46, 0.10, 0.29, DARK));
    // Separate octagonal bag sign. Like the native source, this stands on the
    // broad lower hip beside the projecting clock. Icon is raised blue enamel.
    let (x, y, d) = (5.53, 4.62, 0.48);
    o.extend(dial(x, y, d, 1.05, 8));
    o.push((
        [
            [x - 0.38, y - 0.40, d - 0.08],
            [x + 0.38, y - 0.40, d - 0.08],
            [x + 0.27, y + 0.21, d - 0.08],
            [x - 0.27, y + 0.21, d - 0.08],
        ],
        BLUE,
    ));
    for (l, b, w, h) in [
        (-0.18, 0.15, 0.08, 0.28),
        (0.10, 0.15, 0.08, 0.28),
        (-0.18, 0.36, 0.36, 0.08),
        (-0.10, -0.01, 0.20, 0.075),
    ] {
        o.push(front(
            x + l,
            y + b,
            w,
            h,
            d - 0.09,
            if b < 0. { IVORY } else { BLUE },
        ));
    }
    o
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut o = Vec::new();
    let z0 = 0.72;
    let z1 = 7.58;
    let mid = (z0 + z1) * 0.5;
    let low = 3.82;
    let high = 5.20;
    // The broad right-hand hip and rear roof share this slate course.
    for side in [0, 1] {
        for row in 0..8 {
            for col in 0..10 {
                let a = row as f32 / 8.;
                let b = (row + 1) as f32 / 8.;
                let s = col as f32 / 10.;
                let t = (col + 1) as f32 / 10.;
                let point = |u: f32, v: f32| {
                    let x = 0.32 + u * 0.84 + (7.36 - 1.68 * u) * v;
                    let z = if side == 0 {
                        z0 + (mid - z0) * u
                    } else {
                        z1 - (z1 - mid) * u
                    };
                    [x, low + (high - low) * u, z]
                };
                let mut q = [point(a, s), point(a, t), point(b, t), point(b, s)];
                if side == 1 {
                    q.reverse();
                }
                let c = if (row + col) % 3 == 0 { LIGHT } else { BLUE };
                o.push((q, c));
                if snow {
                    let mut w = q;
                    for v in &mut w {
                        v[1] += 0.065;
                    }
                    o.push((w, SNOW));
                }
            }
        }
    }
    // Hipped returns close the true tapered roof volume.
    for right in [false, true] {
        let x = if right { 7.68 } else { 0.32 };
        let r = if right { 6.84 } else { 1.16 };
        let mut q = [[x, low, z0], [r, high, mid], [x, low, z1], [x, low, z1]];
        if right {
            q.swap(0, 2);
            q[3] = q[2];
        }
        o.push((q, BLUE));
        if snow {
            let mut p = q;
            for v in &mut p {
                v[1] += 0.065;
            }
            o.push((p, SNOW));
        }
    }
    // Closed physical gabled dormer, roof fitted above the main south slope.
    o.push((
        [
            [0.60, 5.46, 0.46],
            [3.06, 5.46, 0.46],
            [1.83, 6.32, 0.46],
            [1.83, 6.32, 0.46],
        ],
        BLUE,
    ));
    for right in [false, true] {
        let (a, b) = if right {
            ([1.83, 6.32], [3.16, 5.40])
        } else {
            ([0.50, 5.40], [1.83, 6.32])
        };
        let q = [
            [a[0], a[1], 0.35],
            [b[0], b[1], 0.35],
            [b[0], b[1], 2.31],
            [a[0], a[1], 2.31],
        ];
        o.push((q, LIGHT));
        if snow {
            let mut p = q;
            for v in &mut p {
                v[1] += 0.075;
            }
            o.push((p, SNOW));
        }
    }
    o
}
pub(super) fn canopy(snow: bool) -> Vec<Face> {
    let mut o = Vec::new();
    for i in 0..9 {
        let l = 0.22 + i as f32 * 0.84;
        let r = l + 0.84;
        o.push((
            [
                [l, 2.89, 0.16],
                [r, 2.89, 0.16],
                [r, 3.35, 1.02],
                [l, 3.35, 1.02],
            ],
            LIGHT,
        ));
        for j in 0..4 {
            let a = l + 0.84 * j as f32 / 4.;
            let b = l + 0.84 * (j + 1) as f32 / 4.;
            let edge = |j: usize| 2.66 - 0.13 * (std::f32::consts::PI * j as f32 / 4.).sin();
            o.push((
                [
                    [a, edge(j), 0.15],
                    [b, edge(j + 1), 0.15],
                    [b, 2.89, 0.15],
                    [a, 2.89, 0.15],
                ],
                BLUE,
            ));
        }
        if i > 0 {
            o.push(front(l - 0.026, 2.72, 0.052, 0.17, 0.13, GOLD));
        }
        let x = (l + r) * 0.5;
        let c = if i % 2 == 0 { RED } else { OCHRE };
        o.push((
            [
                [x - 0.16, 3.44, 0.17],
                [x, 3.15, 0.17],
                [x + 0.13, 3.44, 0.17],
                [x, 3.15, 0.17],
            ],
            c,
        ));
        if snow {
            o.push((
                [
                    [l, 2.95, 0.19],
                    [r, 2.95, 0.19],
                    [r, 3.42, 1.02],
                    [l, 3.42, 1.02],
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
    fn source_and_distinct_clock_bag_geometry_are_bounded() {
        assert_eq!(source(2, 6), (0xa1, 101));
        assert_eq!(source(3, 7), (0xa1, 104));
        assert_eq!(source(7, 7), (0xa2, 22));
        let a = roof(false);
        let b = roof(true);
        assert_eq!(b.len(), a.len() * 2 - 1);
        assert!(badges().len() > 120);
        assert!(canopy(true).len() > canopy(false).len());
        for (q, _) in b.into_iter().chain(badges()).chain(canopy(true)) {
            assert!(q.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] > 2.4
                && p[1] < 6.5
                && p[2] > 0.
                && p[2] < 8.));
            let a = q[1]
                .iter()
                .zip(q[0])
                .map(|(a, b)| a - b)
                .collect::<Vec<_>>();
            let b = q[2]
                .iter()
                .zip(q[0])
                .map(|(a, b)| a - b)
                .collect::<Vec<_>>();
            assert!(
                (a[0] * b[1] - a[1] * b[0]).abs()
                    + (a[1] * b[2] - a[2] * b[1]).abs()
                    + (a[2] * b[0] - a[0] * b[2]).abs()
                    > 0.00001
            );
        }
    }
}
