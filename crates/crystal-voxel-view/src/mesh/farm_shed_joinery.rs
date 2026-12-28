//! Physical trim and windows for the authenticated 12x8 Prairie Farm shed.
//! Source glass shows bright glazing, golden timber and paired planters.
pub(super) type BoxPaint = ([f32; 6], [f32; 4]);
const HONEY: [f32; 4] = [0.78, 0.44, 0.17, 1.];
const WOOD: [f32; 4] = [0.48, 0.21, 0.095, 1.];
const DARK: [f32; 4] = [0.10, 0.042, 0.027, 1.];
const SEA: [f32; 4] = [0.052, 0.27, 0.33, 1.];
const SKY: [f32; 4] = [0.24, 0.57, 0.62, 1.];
const GREEN: [f32; 4] = [0.075, 0.34, 0.14, 1.];
const FLOWER: [f32; 4] = [0.68, 0.13, 0.20, 1.];
const SNOW: [f32; 4] = [0.89, 0.94, 0.97, 1.];
pub(super) fn faces(snow: bool) -> Vec<BoxPaint> {
    let mut v = Vec::new();
    let mut b = |q, c| v.push((q, c));
    // Raised ornamental cornice and solid door jamb, no entry obstruction.
    for (y, c) in [(3.55, WOOD), (3.69, HONEY), (3.87, DARK)] {
        b([0.44, 11.56, y, y + 0.09, 7.18, 7.38], c);
    }
    b([3.95, 6.12, 3.54, 3.69, 7.21, 7.45], HONEY);
    for x in [0.63, 3.84, 6.19, 11.30] {
        b([x - 0.085, x + 0.085, 0.44, 4.01, 7.31, 7.41], WOOD);
        for y in [0.50, 3.63] {
            b([x - 0.15, x + 0.15, y, y + 0.17, 7.29, 7.45], HONEY);
        }
    }
    for (l, r) in [(0.95, 3.45), (6.43, 8.35), (8.6, 10.95)] {
        // Glazing sits inside its raised frame, each pane slightly differently
        // coloured to reflect the source's bright slivers and blue depth.
        for i in 0..2 {
            let a = l + 0.16 + (r - l - 0.32) * i as f32 / 2.;
            let z = l + 0.16 + (r - l - 0.32) * (i + 1) as f32 / 2.;
            b(
                [a + 0.055, z - 0.055, 2.04, 3.17, 7.30, 7.315],
                if i == 0 { SEA } else { [0.042, 0.20, 0.26, 1.] },
            );
            b([a + 0.09, z - 0.12, 2.98, 3.10, 7.317, 7.329], SKY);
            b(
                [a + 0.07, a + 0.14, 2.12, 2.94, 7.318, 7.33],
                [0.13, 0.40, 0.46, 1.],
            );
            b(
                [a + 0.06, z - 0.06, 1.43, 1.86, 7.30, 7.32],
                [0.065, 0.18, 0.20, 1.],
            );
        }
        for x in [l - 0.025, r + 0.025] {
            b([x - 0.055, x + 0.055, 1.22, 3.43, 7.32, 7.43], HONEY);
        }
        b([l - 0.15, r + 0.15, 3.30, 3.45, 7.27, 7.44], WOOD);
        b([l - 0.13, r + 0.13, 1.18, 1.30, 7.25, 7.51], HONEY);
        if snow {
            b([l - 0.11, r + 0.11, 1.30, 1.35, 7.29, 7.49], SNOW);
        }
    }
    // Individual door lights and lower raised oak panels. Door remains on
    // the same source threshold, with no object placed in its approach.
    for i in 0..3 {
        let x = 4.42 + i as f32 * 0.40;
        b([x, x + 0.28, 2.03, 3.16, 7.39, 7.405], SEA);
        b([x + 0.045, x + 0.23, 2.98, 3.10, 7.405, 7.419], SKY);
        b([x + 0.28, x + 0.35, 1.98, 3.24, 7.40, 7.46], HONEY);
    }
    for (l, r) in [(4.40, 4.91), (5.13, 5.64)] {
        b([l, r, 0.68, 1.67, 7.35, 7.42], WOOD);
        b([l + 0.075, r - 0.075, 0.80, 1.56, 7.41, 7.45], HONEY);
    }
    b([4.28, 5.83, 1.76, 1.91, 7.39, 7.46], HONEY);
    // Two visible ornamental containers nestle against the original facade
    // corners. Summer blooms and snow on the same evergreen silhouettes.
    for x in [0.56, 11.44] {
        b([x - 0.32, x + 0.32, 0.41, 0.83, 7.39, 7.93], WOOD);
        b([x - 0.36, x + 0.36, 0.78, 0.91, 7.37, 7.95], HONEY);
        b(
            [x - 0.29, x + 0.29, 0.91, 0.97, 7.45, 7.88],
            if snow { SNOW } else { DARK },
        );
        for i in 0..5 {
            let dx = (i as f32 - 2.) * 0.10;
            let y = 1.08 + (i % 3) as f32 * 0.13;
            b([x + dx - 0.055, x + dx + 0.055, 0.96, y, 7.52, 7.75], GREEN);
            if snow {
                b(
                    [
                        x + dx - 0.08,
                        x + dx + 0.08,
                        y - 0.035,
                        y + 0.055,
                        7.50,
                        7.77,
                    ],
                    SNOW,
                );
            } else {
                b(
                    [x + dx - 0.065, x + dx + 0.065, y, y + 0.09, 7.50, 7.76],
                    FLOWER,
                );
            }
        }
    }
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joinery_lies_on_front_and_preserves_door_approach() {
        let a = faces(false);
        let b = faces(true);
        assert!(a.len() > 75 && b.len() > a.len());
        for (q, _) in a.iter().chain(&b) {
            assert!(
                q[0] >= 0.
                    && q[0] < q[1]
                    && q[1] <= 12.
                    && q[2] >= 0.
                    && q[2] < q[3]
                    && q[3] <= 4.1
                    && q[4] >= 7.18
                    && q[4] < q[5]
                    && q[5] < 8.
            );
            // No box protrudes beyond the current door's glazed surface in the
            // entrance approach; the deeper planters are on its distant corners.
            assert!(!(q[0] < 5.85 && q[1] > 4.22 && q[2] < 2.0 && q[5] > 7.46));
        }
        assert!(!a.iter().any(|(_, c)| *c == SNOW));
        assert!(b.iter().any(|(_, c)| *c == SNOW));
        assert!(a.iter().any(|(_, c)| *c == FLOWER));
        assert!(!b.iter().any(|(_, c)| *c == FLOWER));
    }
}
