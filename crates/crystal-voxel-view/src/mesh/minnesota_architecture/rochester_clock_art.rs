//! Exact original Rochester clock dial. It displays the same four o'clock
//! as the native 2D landmark, physically modeled as an enamel relief.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const IVORY: [f32; 3] = [0.89, 0.82, 0.61];
const GOLD: [f32; 3] = [0.77, 0.49, 0.13];
const BRASS: [f32; 3] = [0.52, 0.28, 0.065];
const DARK: [f32; 3] = [0.034, 0.024, 0.028];
pub(super) fn clock(c: f32, y: f32, d: f32) -> Vec<Face> {
    let mut out = Vec::new();
    use std::f32::consts::TAU;
    let p = |r: f32, a: f32, z: f32| [c + r * a.cos(), y + r * a.sin(), z];
    for i in 0..48 {
        let a = i as f32 * TAU / 48.;
        let b = (i + 1) as f32 * TAU / 48.;
        for (ri, ro, z, k) in [
            (1.71, 1.85, d, DARK),
            (1.56, 1.71, d - 0.025, BRASS),
            (1.45, 1.56, d - 0.055, GOLD),
            (1.34, 1.45, d - 0.065, DARK),
            (0., 1.34, d - 0.086, IVORY),
        ] {
            out.push(([p(ro, a, z), p(ro, b, z), p(ri, b, z), p(ri, a, z)], k));
        }
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let inner = if i % 3 == 0 { 1.03 } else { 1.16 };
        let z = d - 0.107;
        out.push((
            [
                p(1.28, a - 0.026, z),
                p(1.28, a + 0.026, z),
                p(inner, a + 0.045, z),
                p(inner, a - 0.045, z),
            ],
            DARK,
        ));
    }
    // Same 4 o'clock orientation as source: long hand vertical, short
    // hour hand south-east. These are raised bars, not a pasted clock image.
    for (angle, len, w) in [(TAU * 0.25, 1.02, 0.070), (-TAU * 1. / 12., 0.78, 0.076)] {
        let z = d - 0.14;
        let p = |r: f32, s: f32| {
            [
                c + r * angle.cos() - s * angle.sin(),
                y + r * angle.sin() + s * angle.cos(),
                z,
            ]
        };
        out.push(([p(0., -w), p(len, -w), p(len, w), p(0., w)], DARK));
    }
    let r = 0.12;
    out.push((
        [
            [c - r, y - r, d - 0.15],
            [c + r, y - r, d - 0.15],
            [c + r, y + r, d - 0.15],
            [c - r, y + r, d - 0.15],
        ],
        GOLD,
    ));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_four_oclock_has_true_rings_ticks_and_hands() {
        let f = clock(4., 8.45, 0.31);
        assert_eq!(f.len(), 255);
        assert!(f.iter().all(|(q, _)| q.iter().all(|v| v[0] > 2.1
            && v[0] < 5.9
            && v[1] > 6.55
            && v[1] < 10.35
            && v[2] >= 0.16)));
        assert_eq!(f.iter().filter(|(_, c)| *c == IVORY).count(), 48);
        // Long minute hand reaches upwards and short hour hand right/down.
        assert!(f[252].0[1][1] > 9.3);
        assert!(f[253].0[1][0] > 4.5 && f[253].0[1][1] < 8.45);
    }
}
