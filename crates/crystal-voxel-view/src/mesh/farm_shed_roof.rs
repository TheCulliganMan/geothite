//! Roof geometry for the exact Prairie Farm tool shed. Unit coordinates
//! occupy its original 12x8 glyph plot. The front cross gable is a real
//! intersecting roof, not the former vertical triangular stamp.
type Face = ([[f32; 3]; 4], [f32; 4]);
const RED: [f32; 4] = [0.32, 0.095, 0.060, 1.];
const TRIM: [f32; 4] = [0.105, 0.039, 0.024, 1.];
const BRASS: [f32; 4] = [0.56, 0.29, 0.08, 1.];
const SNOW: [f32; 4] = [0.87, 0.934, 0.97, 1.];
fn tint(c: [f32; 4], s: f32) -> [f32; 4] {
    [c[0] * s, c[1] * s, c[2] * s, c[3]]
}
fn slope(z: f32) -> f32 {
    4.20 + 1.98 * (1. - ((z - 4.10) / 3.48).abs()).max(0.)
}
fn main_panel(mut q: [[f32; 3]; 4], reverse: bool, c: [f32; 4]) -> Face {
    if reverse {
        q.reverse();
    }
    (q, c)
}
pub(super) fn faces(winter: bool) -> Vec<Face> {
    let mut o = Vec::new();
    for (edge, ridge) in [(0.65, 4.10), (7.58, 4.10)] {
        let reverse = edge > ridge;
        let face = |x0: f32, x1: f32, z0: f32, z1: f32, lift: f32, c: [f32; 4]| {
            main_panel(
                [
                    [x0, slope(z0) + lift, z0],
                    [x0, slope(z1) + lift, z1],
                    [x1, slope(z1) + lift, z1],
                    [x1, slope(z0) + lift, z0],
                ],
                reverse,
                c,
            )
        };
        // A continuous dark roof underneath individual staggered ceramic
        // courses. A narrow recessed joint is real exposed material.
        o.push(face(0.20, 11.80, edge, ridge, 0., TRIM));
        for row in 0..7 {
            let z0 = edge + (ridge - edge) * row as f32 / 7.;
            let z1 = edge + (ridge - edge) * (row + 1) as f32 / 7.;
            let offset = if row % 2 == 0 { 0.0 } else { 0.58 };
            for col in -1i32..11 {
                let x0 = (0.22 + col as f32 * 1.16 + offset).max(0.22);
                let x1 = (0.22 + (col + 1) as f32 * 1.16 + offset - 0.045).min(11.78);
                if x1 <= x0 {
                    continue;
                }
                let grain = (row * 13 + col.rem_euclid(7) * 7) % 11;
                let c = tint(RED, 0.86 + grain as f32 * 0.027);
                o.push(face(x0, x1, z0 + (z1 - z0) * 0.035, z1, 0.035, c));
            }
            // A course lip catches light without giant longitudinal strips.
            let z2 = z1 - (z1 - z0) * 0.065;
            o.push(face(0.22, 11.78, z2, z1, 0.06, tint(RED, 0.69)));
        }
        // Wind-scoured two-eave margin and physical snow depth. Vary only
        // the low edge, never expose checkerboard seams between caps.
        if winter {
            for i in 0..12 {
                let x0 = 0.32 + i as f32 * (11.36 / 12.);
                let x1 = 0.32 + (i + 1) as f32 * (11.36 / 12.);
                let e0 = edge + (ridge - edge) * (0.12 + ((i * 7) % 5) as f32 * 0.012);
                let e1 = edge + (ridge - edge) * (0.12 + (((i + 1) * 7) % 5) as f32 * 0.012);
                o.push(main_panel(
                    [
                        [x0, slope(e0) + 0.12, e0],
                        [x0, slope(ridge) + 0.12, ridge],
                        [x1, slope(ridge) + 0.12, ridge],
                        [x1, slope(e1) + 0.12, e1],
                    ],
                    reverse,
                    tint(SNOW, 0.97 + ((i * 5) % 3) as f32 * 0.01),
                ));
            }
        }
    }
    // Full ridge cap with two bevels: both eaves meet at one closed ridge.
    for (a, b, y0, y1) in [(4.01, 4.10, 6.20, 6.27), (4.10, 4.19, 6.27, 6.20)] {
        o.push(main_panel(
            [[0.20, y0, a], [0.20, y1, b], [11.80, y1, b], [11.80, y0, a]],
            false,
            if winter { SNOW } else { tint(RED, 0.86) },
        ));
    }
    // The classic gear medallion hangs in the forward-facing cross gable.
    // It intersects the main roof near the center ridge, with two real
    // perpendicular planes and their own staggered ceramic seams.
    for side in [-1.0f32, 1.0] {
        let center = 5.10;
        let x_edge = center + side * 2.12;
        let y_edge = 4.24;
        let peak = 6.34;
        let d0 = 7.65;
        let d1 = 4.1;
        let point = |t: f32, z: f32, lift: f32| {
            // The lower intersection rises toward the principal ridge.
            let foot = y_edge + (slope(z) - y_edge).max(0.);
            let y = foot + (peak - foot) * t + lift;
            [x_edge + (center - x_edge) * t, y, z]
        };
        let panel = |a: f32, b: f32, z0: f32, z1: f32, lift: f32, c: [f32; 4]| {
            let mut q = [
                point(a, z0, lift),
                point(a, z1, lift),
                point(b, z1, lift),
                point(b, z0, lift),
            ];
            // z decreases toward the ridge; right and left winding differ.
            if side < 0. {
                q.reverse();
            }
            (q, c)
        };
        o.push(panel(0., 1., d0, d1, 0.02, TRIM));
        for i in 0..5 {
            let a = i as f32 / 5.;
            let b = (i + 1) as f32 / 5.;
            for j in 0..5 {
                let z0 = d0 + (d1 - d0) * j as f32 / 5.;
                let z1 = d0 + (d1 - d0) * (j + 1) as f32 / 5.;
                o.push(panel(
                    a + 0.007,
                    b - 0.007,
                    z0 + (z1 - z0) * 0.025,
                    z1,
                    0.055,
                    tint(RED, 0.88 + ((i * 5 + j * 3) % 7) as f32 * 0.028),
                ));
            }
        }
        o.push(panel(0.0, 0.055, d0, d1, 0.07, BRASS));
        if winter {
            o.push(panel(0.10, 1., d0 - 0.12, d1 + 0.02, 0.15, SNOW));
        }
    }
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roof_has_real_cross_gable_and_climate_keeps_the_same_original_plot() {
        let clear = faces(false);
        let snow = faces(true);
        assert!(clear.len() > 200 && snow.len() > clear.len());
        assert!(clear.iter().all(|(q, _)| q.iter().all(|v| v[0] >= 0.
            && v[0] <= 12.
            && v[2] >= 0.
            && v[2] <= 8.
            && v[1] >= 4.1
            && v[1] < 6.55)));
        assert!(snow.iter().all(|(q, _)| q.iter().all(|v| v[0] >= 0.
            && v[0] <= 12.
            && v[2] >= 0.
            && v[2] <= 8.
            && v[1] >= 4.1
            && v[1] < 6.55)));
        // Real cross-gable pitch runs perpendicular to the main ridge.
        assert!(
            clear
                .iter()
                .any(|(q, _)| q[0][1] != q[3][1] && q[0][2] == q[3][2] && q[0][1] > 5.9)
        );
        // Every opaque slope has an upward-facing normal in source xyz.
        for (q, _) in clear.iter().chain(&snow) {
            let ax = q[1][0] - q[0][0];
            let az = q[1][2] - q[0][2];
            let bx = q[2][0] - q[0][0];
            let bz = q[2][2] - q[0][2];
            assert!(az * bx - ax * bz > 0.);
        }
        assert!(!clear.iter().any(|(_, c)| c[2] > 0.75));
        assert!(snow.iter().filter(|(_, c)| c[2] > 0.75).count() > 20);
    }
}
