//! Vector enamel pavement lettering, shared dimensional source for all seven
//! real Fair directions. Coordinates are 8px glyph-local; no new collider.
use crystal_render_api::fair_surface::Waymark;
type P = [f32; 2];
type Color = [f32; 4];
fn srgb(v: u8) -> f32 {
    let x = v as f32 / 255.;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
fn paint(mark: Waymark, index: usize, snow: f32, edge: bool) -> Color {
    let c = mark.colors[index].map(srgb);
    let frost = if edge {
        [0.82, 0.90, 0.95]
    } else {
        [0.46, 0.57, 0.67]
    };
    // These real wayfinding plaques are shoveled in Classic. A cold coat
    // on the brass edge and subtle winter wash leave the direction readable.
    let t = snow.clamp(0., 1.) * if edge { 0.48 } else { 0.10 };
    let b = std::array::from_fn::<_, 3, _>(|k| c[k] * (1. - t) + frost[k] * t);
    [b[0], b[1], b[2], 1.]
}
fn segments(c: u8) -> &'static [(P, P)] {
    // Condensed hand-drawn block capitals, not raster glyph sampling.
    match c {
        b'A' => &[
            ([0., 6.], [2., 0.]),
            ([2., 0.], [4., 6.]),
            ([0.9, 3.8], [3.1, 3.8]),
        ],
        b'B' => &[
            ([0., 0.], [0., 6.]),
            ([0., 0.], [3., 0.]),
            ([3., 0.], [4., 1.]),
            ([4., 1.], [4., 2.]),
            ([4., 2.], [3., 3.]),
            ([3., 3.], [0., 3.]),
            ([3., 3.], [4., 4.]),
            ([4., 4.], [4., 5.]),
            ([4., 5.], [3., 6.]),
            ([3., 6.], [0., 6.]),
        ],
        b'C' => &[
            ([4., 0.], [1., 0.]),
            ([1., 0.], [0., 1.]),
            ([0., 1.], [0., 5.]),
            ([0., 5.], [1., 6.]),
            ([1., 6.], [4., 6.]),
        ],
        b'D' => &[
            ([0., 0.], [0., 6.]),
            ([0., 0.], [2.8, 0.]),
            ([2.8, 0.], [4., 1.2]),
            ([4., 1.2], [4., 4.8]),
            ([4., 4.8], [2.8, 6.]),
            ([2.8, 6.], [0., 6.]),
        ],
        b'E' => &[
            ([0., 0.], [0., 6.]),
            ([0., 0.], [4., 0.]),
            ([0., 3.], [3.4, 3.]),
            ([0., 6.], [4., 6.]),
        ],
        b'F' => &[
            ([0., 0.], [0., 6.]),
            ([0., 0.], [4., 0.]),
            ([0., 3.], [3.4, 3.]),
        ],
        b'H' => &[
            ([0., 0.], [0., 6.]),
            ([4., 0.], [4., 6.]),
            ([0., 3.], [4., 3.]),
        ],
        b'I' => &[
            ([0., 0.], [4., 0.]),
            ([2., 0.], [2., 6.]),
            ([0., 6.], [4., 6.]),
        ],
        b'L' => &[([0., 0.], [0., 6.]), ([0., 6.], [4., 6.])],
        b'M' => &[
            ([0., 6.], [0., 0.]),
            ([0., 0.], [2., 2.8]),
            ([2., 2.8], [4., 0.]),
            ([4., 0.], [4., 6.]),
        ],
        b'N' => &[
            ([0., 6.], [0., 0.]),
            ([0., 0.], [4., 6.]),
            ([4., 6.], [4., 0.]),
        ],
        b'O' => &[
            ([1., 0.], [3., 0.]),
            ([3., 0.], [4., 1.]),
            ([4., 1.], [4., 5.]),
            ([4., 5.], [3., 6.]),
            ([3., 6.], [1., 6.]),
            ([1., 6.], [0., 5.]),
            ([0., 5.], [0., 1.]),
            ([0., 1.], [1., 0.]),
        ],
        b'R' => &[
            ([0., 6.], [0., 0.]),
            ([0., 0.], [3., 0.]),
            ([3., 0.], [4., 1.]),
            ([4., 1.], [4., 2.]),
            ([4., 2.], [3., 3.]),
            ([3., 3.], [0., 3.]),
            ([2., 3.], [4., 6.]),
        ],
        b'S' => &[
            ([4., 0.], [1., 0.]),
            ([1., 0.], [0., 1.]),
            ([0., 1.], [0., 2.]),
            ([0., 2.], [1., 3.]),
            ([1., 3.], [3., 3.]),
            ([3., 3.], [4., 4.]),
            ([4., 4.], [4., 5.]),
            ([4., 5.], [3., 6.]),
            ([3., 6.], [0., 6.]),
        ],
        b'T' => &[([0., 0.], [4., 0.]), ([2., 0.], [2., 6.])],
        b'W' => &[
            ([0., 0.], [0.8, 6.]),
            ([0.8, 6.], [2., 3.1]),
            ([2., 3.1], [3.2, 6.]),
            ([3.2, 6.], [4., 0.]),
        ],
        b'Y' => &[
            ([0., 0.], [2., 3.]),
            ([4., 0.], [2., 3.]),
            ([2., 3.], [2., 6.]),
        ],
        b' ' => &[],
        _ => &[],
    }
}
fn clip(poly: &[P], bounds: [f32; 4]) -> Vec<P> {
    let mut p = poly.to_vec();
    for (axis, value, positive) in [
        (0, bounds[0], true),
        (0, bounds[1], false),
        (1, bounds[2], true),
        (1, bounds[3], false),
    ] {
        let mut next = Vec::new();
        if p.is_empty() {
            return p;
        }
        let inside = |q: P| {
            if positive {
                q[axis] >= value
            } else {
                q[axis] <= value
            }
        };
        let mut a = *p.last().unwrap();
        for &b in &p {
            if inside(a) != inside(b) {
                let t = (value - a[axis]) / (b[axis] - a[axis]);
                next.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
            if inside(b) {
                next.push(b);
            }
            a = b;
        }
        p = next;
    }
    p
}
/// Each polygon is clipped to one exact native glyph, even when a curved
/// letter or border crosses it. Y is measured in hundredths of a source
/// pixel: the material layers are visual, not raised walking geometry.
pub(super) fn cell(
    mark: Waymark,
    source: [i32; 2],
    snow: f32,
    mut put: impl FnMut(&[P], f32, Color),
) {
    let origin = [
        (source[0] - mark.x * 2) as f32 * 8.,
        (source[1] - mark.y * 2) as f32 * 8.,
    ];
    let [x, z] = origin;
    let w = mark.w as f32 * 16.;
    let h = mark.h as f32 * 16.;
    let mut poly = |p: &[P], layer: f32, c: Color| {
        let p = clip(p, [x, x + 8., z, z + 8.]);
        if p.len() < 3 {
            return;
        }
        let p: Vec<_> = p
            .into_iter()
            .map(|q| [(q[0] - x) / 8., (q[1] - z) / 8.])
            .collect();
        put(&p, layer, c);
    };
    let rect = |a: f32, b: f32, c: f32, d: f32| [[a, c], [a, d], [b, d], [b, c]];
    poly(&rect(0., w, 0., h), 0., paint(mark, 3, snow, false));
    // Mitered metal edge, two enamel keylines, original district pigment.
    for (offset, width, ink) in [(0., 1.8, 2), (1.8, 0.65, 1), (2.45, 1.05, 0)] {
        let lo = offset;
        let hi = offset + width;
        let c = paint(mark, ink, snow, true);
        poly(
            &[[lo, lo], [w - lo, lo], [w - hi, hi], [hi, hi]],
            0.01 + offset * 0.001,
            c,
        );
        poly(
            &[
                [lo, h - lo],
                [hi, h - hi],
                [w - hi, h - hi],
                [w - lo, h - lo],
            ],
            0.01 + offset * 0.001,
            c,
        );
        poly(
            &[[lo, lo], [hi, hi], [hi, h - hi], [lo, h - lo]],
            0.01 + offset * 0.001,
            c,
        );
        poly(
            &[
                [w - lo, lo],
                [w - lo, h - lo],
                [w - hi, h - hi],
                [w - hi, hi],
            ],
            0.01 + offset * 0.001,
            c,
        );
    }
    for u in [5., h - 5.] {
        poly(
            &rect(5., w - 5., u - 0.27, u + 0.27),
            0.02,
            paint(mark, 1, snow, false),
        );
    }
    let ink = paint(mark, 0, snow, false);
    let width = (mark.label.len() as f32 * 5.65 - 1.65).max(1.);
    let scale = ((w - 31.) / width).clamp(0.84, 2.46);
    let ox = 6. + ((w - 28.) - width * scale).max(0.) * 0.2;
    let sy = 2.15;
    let oz = (h - 6. * sy) * 0.5;
    for (i, ch) in mark.label.bytes().enumerate() {
        for &(a, b) in segments(ch) {
            let transform = |p: P| [ox + (i as f32 * 5.65 + p[0]) * scale, oz + p[1] * sy];
            let a = transform(a);
            let b = transform(b);
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let r = 0.43 * scale + 0.08;
            let n = [-d[1] * r / len, d[0] * r / len];
            let add = |a: P, b: P| [a[0] + b[0], a[1] + b[1]];
            poly(
                &[
                    add(a, n),
                    add(b, n),
                    add(b, [-n[0], -n[1]]),
                    add(a, [-n[0], -n[1]]),
                ],
                0.024,
                ink,
            );
            // Chamfered stroke caps close joins without jagged raster stairs.
            for t in [a, b] {
                poly(
                    &[
                        [t[0] - r, t[1]],
                        [t[0], t[1] - r],
                        [t[0] + r, t[1]],
                        [t[0], t[1] + r],
                    ],
                    0.024,
                    ink,
                );
            }
        }
    }
    let center = [w - 13., h / 2.];
    let arrow_transform = |[a, b]: P| {
        let (a, b) = if mark.arrow == '<' { (b, -a) } else { (a, b) };
        [center[0] + a, center[1] + b]
    };
    poly(
        &[[-2.3, -1.5], [2.3, -1.5], [2.3, 8.], [-2.3, 8.]].map(arrow_transform),
        0.024,
        ink,
    );
    poly(
        &[[-7., 0.8], [0., -8.5], [7., 0.8]].map(arrow_transform),
        0.024,
        ink,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::fair_surface::{WAYMARKS, waymark_receipt};
    #[test]
    fn every_actual_waymark_has_readable_vector_ink_only_inside_native_cells() {
        let mut receipts = 0;
        for m in WAYMARKS {
            assert!(
                m.label
                    .bytes()
                    .all(|b| b == b' ' || !segments(b).is_empty())
            );
            let mut n = 0;
            for y in m.y * 2..(m.y + m.h) * 2 {
                for x in m.x * 2..(m.x + m.w) * 2 {
                    let b = if m.label == "FAIR"
                        || m.label == "NORTH"
                        || m.label == "MIDWAY" && x < 100
                    {
                        0x71
                    } else if m.label == "WHEEL" {
                        2
                    } else {
                        1
                    };
                    let glyph = if b == 0x71 {
                        0x3c
                    } else if b == 2 {
                        5
                    } else {
                        6
                    };
                    let p = [x, y];
                    let phase = [(x % 4) as u8, (y % 4) as u8];
                    assert_eq!(waymark_receipt(p, b, glyph, phase), Some(m));
                    assert!(waymark_receipt(p, b, glyph + 1, phase).is_none());
                    let mut dry = Vec::new();
                    let mut snow = Vec::new();
                    cell(m, p, 0., |q, h, c| dry.push((q.to_vec(), h, c)));
                    cell(m, p, 1., |q, h, c| snow.push((q.to_vec(), h, c)));
                    assert!(dry.iter().all(|(q, h, _)| {
                        q.iter()
                            .all(|p| p.iter().all(|v| *v >= -1e-5 && *v <= 1.00001))
                            && *h <= 0.025
                    }));
                    assert_ne!(dry, snow);
                    assert_eq!(
                        dry.iter().map(|v| (&v.0, v.1)).collect::<Vec<_>>(),
                        snow.iter().map(|v| (&v.0, v.1)).collect::<Vec<_>>()
                    );
                    n += dry.iter().filter(|(_, h, _)| *h == 0.024).count();
                    receipts += 1;
                }
            }
            assert!(n > m.label.len() * 5);
        }
        assert_eq!(receipts, 320);
    }
}
