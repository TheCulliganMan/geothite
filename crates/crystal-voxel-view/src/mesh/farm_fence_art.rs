//! Authentic paired post cut from native Prairie route source. Polygonal
//! weathered cedar stakes have grain, a tapered top and small cap snow.
pub(super) type Face = ([[f32; 3]; 4], [f32; 4]);
const WOOD: [f32; 4] = [0.44, 0.255, 0.118, 1.];
const GRAIN: [f32; 4] = [0.22, 0.11, 0.038, 1.];
const CUT: [f32; 4] = [0.64, 0.42, 0.215, 1.];
const SNOW: [f32; 4] = [0.87, 0.93, 0.96, 1.];
pub(super) fn faces(winter: bool, grain: f32) -> Vec<Face> {
    let mut o = Vec::with_capacity(if winter { 56 } else { 40 });
    let ring = |r: f32, y: f32, i: usize| {
        let a = std::f32::consts::TAU * (i % 8) as f32 / 8. + std::f32::consts::PI / 8.;
        [r * a.cos(), y, r * a.sin()]
    };
    for i in 0..8 {
        let j = i + 1;
        let c = WOOD.map(|v| v * (0.80 + 0.055 * ((i * 3) % 7) as f32));
        let c = [c[0], c[1], c[2], 1.];
        // Cut a tapering darker fiber into the face itself. An overlaid
        // sliver would sink into the flared base and flicker near the cap.
        let across = |r, h, t: f32| {
            let a = ring(r, h, i);
            let b = ring(r, h, j);
            std::array::from_fn(|k| a[k] * (1. - t) + b[k] * t)
        };
        let mut strip = |a, b, c, d, paint| {
            o.push(([
                across(0.19, 0., b),
                across(0.19, 0., a),
                across(0.17, 1.26, c),
                across(0.17, 1.26, d),
            ], paint));
        };
        if i % 2 == 0 {
            let a = 0.21 + 0.42 * (grain + i as f32 * 0.113).fract();
            let b = a + 0.14 * (grain - 0.5);
            strip(0., a, 0., b, c);
            strip(a, a + 0.091, b, b + 0.045, GRAIN);
            strip(a + 0.091, 1., b + 0.045, 1., c);
        } else {
            strip(0., 1., 0., 1., c);
        }
        for (r0, y0, r1, y1, col) in [
            (0.17, 1.26, 0.15, 1.39, CUT),
            (0.15, 1.39, 0.07, 1.48, CUT),
        ] {
            o.push((
                [
                    ring(r0, y0, j),
                    ring(r0, y0, i),
                    ring(r1, y1, i),
                    ring(r1, y1, j),
                ],
                col,
            ));
        }
        o.push((
            [
                ring(0.07, 1.48, j),
                ring(0.07, 1.48, i),
                [0., 1.48, 0.],
                [0., 1.48, 0.],
            ],
            CUT,
        ));
        if winter {
            o.push((
                [
                    ring(0.13, 1.41, j),
                    ring(0.13, 1.41, i),
                    ring(0.075, 1.54, i),
                    ring(0.075, 1.54, j),
                ],
                SNOW,
            ));
            o.push((
                [
                    ring(0.075, 1.54, j),
                    ring(0.075, 1.54, i),
                    [0., 1.56, 0.],
                    [0., 1.56, 0.],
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
    fn faceted_post_is_small_and_snow_only_caps_the_top() {
        let a = faces(false, 0.33);
        let b = faces(true, 0.33);
        assert_ne!(a, faces(false, 0.70));
        assert!(a.len() >= 36 && b.len() == a.len() + 16);
        for (q, c) in a.iter().chain(&b) {
            assert!(
                q.iter().all(|p| p[0].abs() <= 0.20
                    && p[2].abs() <= 0.20
                    && p[1] >= 0.
                    && p[1] <= 1.56)
            );
            if *c == SNOW {
                assert!(q.iter().all(|p| p[1] >= 1.41));
            }
        }
        assert!(!a.iter().any(|(_, c)| *c == SNOW));
    }
}
