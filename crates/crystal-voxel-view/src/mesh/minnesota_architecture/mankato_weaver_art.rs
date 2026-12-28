//! The Weaver's original plum/berry/ivory diamond pattern, modeled as
//! a draped woven panel over the actual upper balcony rather than a decal.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
const PLUM: [f32; 3] = [0.17, 0.041, 0.15];
const BERRY: [f32; 3] = [0.51, 0.058, 0.114];
const IVORY: [f32; 3] = [0.86, 0.75, 0.52];
const DARK: [f32; 3] = [0.072, 0.022, 0.055];
const SNOW: [f32; 3] = [0.87, 0.933, 0.97];
pub(super) fn weave_color(dx: i32, dy: i32) -> [f32; 3] {
    let diamond = (dx % 8 - 3).abs() + (dy - 6).abs();
    match (dy, diamond) {
        (0 | 12, _) | (_, 3) => IVORY,
        (2 | 10, _) | (_, 0..=2) => BERRY,
        _ => PLUM,
    }
}
fn cloth_point(x: f32, y: f32) -> [f32; 3] {
    let x_world = 3.75 + x * 0.125;
    let y_world = 3.94 - y * 0.083 - 0.043 * (x / 23. * std::f32::consts::PI).sin();
    // The fold hangs more freely near its lower edge. Each adjacent panel
    // shares endpoints, so there are no detached checkerboard fragments.
    let depth = 0.16 + 0.041 * (x * 0.66).sin() * (y / 14.) + 0.017 * (y * 0.57).sin();
    [x_world, y_world, depth]
}
pub(super) fn cloth() -> Vec<Face> {
    let mut out = Vec::new();
    for dy in 0..14 {
        for dx in 0..23 {
            let l = dx as f32;
            let r = l + 1.;
            let top = dy as f32;
            let b = top + 1.;
            out.push((
                [
                    cloth_point(l, b),
                    cloth_point(r, b),
                    cloth_point(r, top),
                    cloth_point(l, top),
                ],
                weave_color(dx, dy),
            ));
        }
    }
    for dx in (0..23).step_by(2) {
        let a = dx as f32 + 0.30;
        let b = a + 0.38;
        let tip = 15.45 + (dx % 5) as f32 * 0.08;
        out.push((
            [
                cloth_point(a, tip),
                cloth_point(b, tip),
                cloth_point(b, 14.),
                cloth_point(a, 14.),
            ],
            IVORY,
        ));
    }
    // Top return wraps onto the front rail and keeps the fabric physically
    // mounted. The visible colored edge is not a floating painted quad.
    out.push((
        [
            [3.75, 3.94, 0.16],
            [6.625, 3.94, 0.16],
            [6.625, 4.02, 0.29],
            [3.75, 4.02, 0.29],
        ],
        IVORY,
    ));
    out
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    let h = |d: f32| 4.52 + 1.54 * (1. - ((d - 4.) / 3.65).abs()).max(0.);
    for edge in [0.35, 7.65] {
        let f = |l: f32, r: f32, a: f32, b: f32, t: f32, c: [f32; 3]| {
            let mut q = [
                [l, h(a) + t, a],
                [r, h(a) + t, a],
                [r, h(b) + t, b],
                [l, h(b) + t, b],
            ];
            if edge > 4. {
                q.reverse();
            }
            (q, c)
        };
        out.push(f(0.12, 7.88, edge, 4., 0., DARK));
        for row in 0..7 {
            let a = edge + (4. - edge) * row as f32 / 7.;
            let b = edge + (4. - edge) * (row + 1) as f32 / 7.;
            let off = if row % 2 == 0 { 0.0 } else { 0.42 };
            for i in -1i32..10 {
                let l = (0.15 + i as f32 * 0.85 + off).max(0.15);
                let r = (0.15 + (i + 1) as f32 * 0.85 + off - 0.032).min(7.85);
                if r <= l {
                    continue;
                }
                let c =
                    PLUM.map(|v| v * (0.88 + ((row * 5 + i.rem_euclid(7) * 7) % 9) as f32 * 0.031));
                out.push(f(l, r, a + (b - a) * 0.035, b, 0.028, c));
            }
        }
        if snow {
            for i in 0..10 {
                let l = 0.23 + i as f32 * 0.754;
                let r = l + 0.754;
                let a = edge + (4. - edge) * (0.15 + (i * 7 % 5) as f32 * 0.009);
                let b = edge + (4. - edge) * (0.15 + ((i + 1) * 7 % 5) as f32 * 0.009);
                let mut q = [
                    [l, h(a) + 0.105, a],
                    [r, h(b) + 0.105, b],
                    [r, h(4.) + 0.105, 4.],
                    [l, h(4.) + 0.105, 4.],
                ];
                if edge > 4. {
                    q.reverse();
                }
                out.push((q, SNOW));
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_weaving_is_draped_with_real_fringe_and_plum_roof_snow() {
        let a = cloth();
        assert_eq!(a.len(), 335);
        for dy in 0..14 {
            for dx in 0..23 {
                assert_eq!(a[(dy * 23 + dx) as usize].1, weave_color(dx, dy));
            }
        }
        assert!(a.iter().flat_map(|(q, _)| q).all(|v| v[0] > 3.7
            && v[0] < 6.7
            && v[1] > 2.55
            && v[1] < 4.1
            && v[2] > 0.08
            && v[2] < 0.30));
        assert!(a.iter().take(322).any(|(q, _)| q[0][2] != q[1][2]));
        let clear = roof(false);
        let snow = roof(true);
        assert!(snow.len() > clear.len());
        for (q, _) in clear.iter().chain(&snow) {
            assert!(q.iter().all(|v| v[0] >= 0.
                && v[0] <= 8.
                && v[2] >= 0.
                && v[2] <= 8.
                && v[1] > 4.5
                && v[1] < 6.2));
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(a[0] * b[1] - a[1] * b[0] > 0.);
        }
        assert!(snow.iter().any(|(_, c)| *c == SNOW));
    }
}
