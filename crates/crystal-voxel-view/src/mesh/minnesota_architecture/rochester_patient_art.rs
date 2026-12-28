//! Real twin projecting gables on Rochester's resting house.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const SLATE: [f32; 3] = [0.055, 0.15, 0.25];
pub(super) const SNOW: [f32; 3] = [0.89, 0.946, 0.98];
const DARK: [f32; 3] = [0.025, 0.063, 0.102];
pub(super) const CENTERS: [f32; 2] = [2.10, 5.90];
pub(super) fn roof_y(d: f32) -> f32 {
    3.55 + 1.80 * (1. - ((d - 4.) / 3.60).abs()).max(0.)
}
pub(super) fn gable_y(x: f32, c: f32) -> f32 {
    5.57 - 1.20 * (x - c).abs() / 1.18
}
fn tint(c: [f32; 3], f: f32) -> [f32; 3] {
    c.map(|v| v * f)
}
pub(super) fn roof(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    for edge in [0.40, 7.60] {
        let face = |l: f32, r: f32, a: f32, b: f32, lift: f32, col: [f32; 3]| {
            let mut q = [
                [l, roof_y(a) + lift, a],
                [r, roof_y(a) + lift, a],
                [r, roof_y(b) + lift, b],
                [l, roof_y(b) + lift, b],
            ];
            if edge > 4. {
                q.reverse();
            }
            (q, col)
        };
        out.push(face(0.10, 7.90, edge, 4., 0., DARK));
        for j in 0..8 {
            let a = edge + (4. - edge) * j as f32 / 8.;
            let b = edge + (4. - edge) * (j + 1) as f32 / 8.;
            for i in -1i32..12 {
                let l = (0.13 + i as f32 * 0.70 + (j % 2) as f32 * 0.35).max(0.13);
                let r = (l + 0.67).min(7.87);
                if l >= r {
                    continue;
                }
                out.push(face(
                    l,
                    r,
                    a,
                    b,
                    0.024,
                    tint(SLATE, 0.85 + 0.03 * ((i.rem_euclid(7) + j) % 7) as f32),
                ));
            }
            if snow && j >= 1 {
                out.push(face(0.23, 7.77, a, b, 0.075, SNOW));
            }
        }
    }
    // Two gable wings share original roof but are separate volumes, not stickers.
    for c in CENTERS {
        for edge in [c - 1.18, c + 1.18] {
            let face = |a: f32, b: f32, d: f32, e: f32, lift: f32, col: [f32; 3]| {
                let mut q = [
                    [a, gable_y(a, c) + lift, d],
                    [b, gable_y(b, c) + lift, d],
                    [b, gable_y(b, c) + lift, e],
                    [a, gable_y(a, c) + lift, e],
                ];
                if edge > c {
                    q.reverse();
                }
                (q, col)
            };
            out.push(face(edge, c, 0.65, 3.15, 0., DARK));
            for i in 0..5 {
                let a = edge + (c - edge) * i as f32 / 5.;
                let b = edge + (c - edge) * (i + 1) as f32 / 5.;
                for j in 0..5 {
                    let d = 0.65 + j as f32 * 0.50;
                    out.push(face(
                        a,
                        b,
                        d,
                        d + 0.475,
                        0.03,
                        tint(SLATE, 0.87 + 0.04 * ((i + j) % 4) as f32),
                    ));
                }
                if snow && i > 0 {
                    out.push(face(a, b, 0.80, 3.10, 0.085, SNOW));
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twin_gables_and_live_snow_are_upward_and_bounded() {
        let a = roof(false);
        let b = roof(true);
        assert!(a.len() > 200 && b.len() > a.len());
        for (q, _) in a.iter().chain(&b) {
            assert!(q.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[2] >= 0.
                && p[2] <= 8.
                && p[1] >= 3.54
                && p[1] < 5.70));
            let v = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let w = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            assert!(v[0] * w[1] - v[1] * w[0] > 0.);
        }
        for c in CENTERS {
            assert!(a.iter().any(|(q, _)| {
                q.iter()
                    .all(|p| p[0] >= c - 1.18 && p[0] <= c + 1.18 && p[2] <= 3.15)
                    && q.iter().any(|p| p[1] > roof_y(p[2]) + 0.7)
            }));
        }
        assert!(!a.iter().any(|(_, k)| *k == SNOW));
        assert!(b.iter().any(|(_, k)| *k == SNOW));
    }
}
