//! Source-facing geometry for Mankato's clock college. Its 12x8 glyph
//! parcel is the campus hall, not another athletic arena. All proportions
//! use native glyph units relative to the unchanged entrance.
pub(super) type Panel = ([[f32; 3]; 4], [f32; 3]);
const SLATE: [f32; 3] = [0.078, 0.14, 0.21];
const DEEP: [f32; 3] = [0.038, 0.065, 0.09];
const SNOW: [f32; 3] = [0.87, 0.932, 0.97];
const BRASS: [f32; 3] = [0.58, 0.35, 0.09];
const GOLD: [f32; 3] = [0.85, 0.57, 0.20];
const IVORY: [f32; 3] = [0.87, 0.81, 0.60];
const INK: [f32; 3] = [0.035, 0.045, 0.06];
fn shade(color: [f32; 3], t: f32) -> [f32; 3] {
    color.map(|v| v * t)
}
fn slope(d: f32) -> f32 {
    4.16 + 1.78 * (1. - ((d - 4.22) / 3.65).abs()).max(0.)
}
pub(super) fn roof(winter: bool) -> Vec<Panel> {
    let mut out = Vec::new();
    for edge in [0.57, 7.87] {
        let ridge = 4.22;
        let p = |x: f32, d: f32, l: f32| [x, slope(d) + l, d];
        let face = |l: f32, r: f32, a: f32, b: f32, lift: f32, c: [f32; 3]| {
            // Structure uses depth northwards (world z = -depth).
            let mut q = [p(l, a, lift), p(r, a, lift), p(r, b, lift), p(l, b, lift)];
            if edge > ridge {
                q.reverse();
            }
            (q, c)
        };
        out.push(face(0.10, 11.90, edge, ridge, 0., DEEP));
        for row in 0..7 {
            let a = edge + (ridge - edge) * row as f32 / 7.;
            let b = edge + (ridge - edge) * (row + 1) as f32 / 7.;
            let off = if row % 2 == 0 { 0.0 } else { 0.58 };
            for col in -1i32..11 {
                let l = (0.14 + col as f32 * 1.17 + off).max(0.14);
                let r = (0.14 + (col + 1) as f32 * 1.17 + off - 0.028).min(11.86);
                if l >= r {
                    continue;
                }
                out.push(face(
                    l,
                    r,
                    a + (b - a) * 0.035,
                    b,
                    0.028,
                    shade(
                        SLATE,
                        0.89 + ((row * 3 + col.rem_euclid(7) * 5) % 9) as f32 * 0.028,
                    ),
                ));
            }
        }
        if winter {
            for i in 0..12 {
                let l = 0.19 + i as f32 * (11.62 / 12.);
                let r = 0.19 + (i + 1) as f32 * (11.62 / 12.);
                let a = edge + (ridge - edge) * (0.095 + ((i * 5) % 7) as f32 * 0.008);
                let b = edge + (ridge - edge) * (0.095 + (((i + 1) * 5) % 7) as f32 * 0.008);
                let mut q = [
                    p(l, a, 0.105),
                    p(r, b, 0.105),
                    p(r, ridge, 0.105),
                    p(l, ridge, 0.105),
                ];
                if edge > ridge {
                    q.reverse();
                }
                out.push((q, SNOW));
            }
        }
    }
    // Coped ridge remains continuous behind and outside the taller clock.
    for (a, b, y0, y1) in [(4.10, 4.22, 5.93, 6.04), (4.22, 4.34, 6.04, 5.93)] {
        out.push((
            [[0.10, y0, a], [11.90, y0, a], [11.90, y1, b], [0.10, y1, b]],
            if winter { SNOW } else { shade(SLATE, 0.75) },
        ));
    }
    out
}

pub(super) fn clock(center: f32, height: f32, depth: f32) -> Vec<Panel> {
    let mut out = Vec::new();
    use std::f32::consts::TAU;
    let point = |r: f32, a: f32, z: f32| [center + r * a.cos(), height + r * a.sin(), z];
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let b = (i + 1) as f32 * TAU / 32.;
        for (ri, ro, z, c) in [
            (1.03, 1.16, depth, BRASS),
            (0.94, 1.03, depth - 0.04, INK),
            (0., 0.94, depth - 0.055, IVORY),
        ] {
            out.push((
                [
                    point(ro, a, z),
                    point(ro, b, z),
                    point(ri, b, z),
                    point(ri, a, z),
                ],
                c,
            ));
        }
    }
    // Twelve short inset markers, with four larger cardinal positions.
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let inner = if i % 3 == 0 { 0.71 } else { 0.80 };
        let d = depth - 0.071;
        out.push((
            [
                point(0.88, a - 0.037, d),
                point(0.88, a + 0.037, d),
                point(inner, a + 0.045, d),
                point(inner, a - 0.045, d),
            ],
            INK,
        ));
    }
    for (angle, len, w) in [(TAU * 0.25, 0.72, 0.058), (-TAU * 0.125, 0.53, 0.072)] {
        let d = depth - 0.085;
        let p = |r: f32, s: f32| {
            [
                center + r * angle.cos() - s * angle.sin(),
                height + r * angle.sin() + s * angle.cos(),
                d,
            ]
        };
        out.push(([p(0., -w), p(len, -w), p(len, w), p(0., w)], INK));
    }
    let r = 0.105;
    out.push((
        [
            [center - r, height - r, depth - 0.095],
            [center + r, height - r, depth - 0.095],
            [center + r, height + r, depth - 0.095],
            [center - r, height + r, depth - 0.095],
        ],
        GOLD,
    ));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_college_roof_and_clock_are_real_seasonal_geometry() {
        let a = roof(false);
        let b = roof(true);
        assert!(a.len() > 100 && b.len() > a.len());
        for (q, _) in a.iter().chain(&b) {
            assert!(q.iter().all(|v| v[0] >= 0.
                && v[0] <= 12.
                && v[2] >= 0.
                && v[2] <= 8.
                && v[1] >= 4.1
                && v[1] < 6.15));
            let dx = q[1][0] - q[0][0];
            let dz = q[1][2] - q[0][2];
            let ex = q[2][0] - q[0][0];
            let ez = q[2][2] - q[0][2];
            assert!(
                dx * ez - dz * ex > 0.,
                "roof panel faces upwards in world coords"
            );
        }
        assert!(!a.iter().any(|(_, c)| c[2] > 0.75));
        assert!(b.iter().filter(|(_, c)| c[2] > 0.75).count() > 20);
        let dial = clock(5., 6.0, 0.20);
        assert_eq!(dial.len(), 111);
        assert!(dial.iter().all(|(q, _)| q.iter().all(|v| v[0] > 3.8
            && v[0] < 6.2
            && v[1] > 4.8
            && v[1] < 7.2
            && v[2] > 0.)));
    }
}
