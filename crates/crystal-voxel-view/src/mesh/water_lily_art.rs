//! Geometry for the native 32x16 floating lily stencil. Coordinates are
//! source pixels: no additional shoreline vegetation or traversal claims.
use std::f32::consts::TAU;
#[derive(Clone, Copy)]
pub(super) struct Pad {
    pub center: [f32; 2],
    pub radius: [f32; 2],
    pub angle: f32,
}
// The five recognizable leaves and cream bloom in the original print.
pub(super) const PADS: [Pad; 5] = [
    Pad {
        center: [10., 4.5],
        radius: [4.6, 3.1],
        angle: 0.18,
    },
    Pad {
        center: [25., 4.1],
        radius: [4.2, 2.9],
        angle: 2.8,
    },
    Pad {
        center: [3.4, 10.0],
        radius: [2.3, 2.0],
        angle: 0.7,
    },
    Pad {
        center: [16.0, 11.2],
        radius: [4.6, 3.0],
        angle: 0.0,
    },
    Pad {
        center: [25., 10.8],
        radius: [4.6, 3.0],
        angle: 3.0,
    },
];
pub(super) const FLOWER: [f32; 2] = [18.7, 6.8];
pub(super) type Face = ([[f32; 3]; 3], usize, f32);
fn point(p: Pad, a: f32, r: f32, y: f32) -> [f32; 3] {
    [
        p.center[0] + p.radius[0] * a.cos() * r,
        y,
        p.center[1] + p.radius[1] * a.sin() * r,
    ]
}
pub(super) fn leaf(p: Pad) -> Vec<Face> {
    let c = [p.center[0], 0.14, p.center[1]];
    let mut out = Vec::new();
    // A missing 36-degree sector leaves a true split in the silhouette.
    let steps = 15;
    let begin = p.angle + 0.32;
    let span = TAU - 0.64;
    for i in 0..steps {
        let a = begin + span * i as f32 / steps as f32;
        let b = begin + span * (i + 1) as f32 / steps as f32;
        let shade = 0.86 + 0.10 * (a.sin() + 1.) * 0.5;
        let ra = point(p, a, 1., 0.23);
        let rb = point(p, b, 1., 0.23);
        let la = point(p, a, 0.82, 0.16);
        let lb = point(p, b, 0.82, 0.16);
        out.extend([
            ([c, la, lb], 0, shade),
            ([la, ra, rb], 1, 0.92),
            ([la, rb, lb], 1, 0.92),
            ([ra, point(p, a, 1., 0.04), point(p, b, 1., 0.04)], 1, 0.72),
            ([ra, point(p, b, 1., 0.04), rb], 1, 0.72),
        ]);
        if i % 3 == 1 {
            // Fine raised veins converge at the attachment point.
            out.push((
                [
                    point(p, a - 0.018, 0.15, 0.152),
                    point(p, a + 0.018, 0.15, 0.152),
                    point(p, a, 0.83, 0.173),
                ],
                1,
                0.98,
            ));
        }
    }
    out
}
pub(super) fn flower() -> Vec<Face> {
    let mut out = Vec::new();
    let c = [FLOWER[0], 0.44, FLOWER[1]];
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let point =
            |a: f32, r: f32, y: f32| [FLOWER[0] + a.cos() * r, y, FLOWER[1] + a.sin() * r * 0.83];
        let left = point(a - 0.27, 1.75, 0.77);
        let right = point(a + 0.27, 1.75, 0.77);
        let tip = point(a, 2.3, 1.07);
        let ridge = point(a, 1.05, 0.91);
        out.extend([
            ([c, left, ridge], 2, 0.91),
            ([left, tip, ridge], 2, 1.),
            ([ridge, tip, right], 2, 0.96),
            ([ridge, right, c], 2, 0.87),
        ]);
        out.push((
            [
                point(a, 0.0, 0.72),
                point(a, 0.63, 0.68),
                point(a + TAU / 8., 0.63, 0.68),
            ],
            0,
            1.,
        ));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_leaf_has_a_notch_and_real_rim_inside_the_native_print() {
        for p in PADS {
            let faces = leaf(p);
            assert!(faces.len() > 70);
            assert!(
                faces
                    .iter()
                    .flat_map(|f| f.0)
                    .all(|v| v[0] > 0. && v[0] < 32. && v[2] > 0. && v[2] < 16.)
            );
            assert!(faces.iter().any(|(q, _, _)| q.iter().any(|v| v[1] == 0.23)));
            assert!(faces.iter().any(|(q, _, _)| q.iter().any(|v| v[1] == 0.04)));
        }
        assert_eq!(flower().len(), 40);
        assert!(
            flower()
                .iter()
                .flat_map(|f| f.0)
                .all(|v| v[0] > 0. && v[0] < 32. && v[2] > 0. && v[2] < 16.)
        );
    }
}
