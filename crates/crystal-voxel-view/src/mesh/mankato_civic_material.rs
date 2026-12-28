type Color = [f32; 4];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Material {
    Limestone,
    Brick,
}
include!("mankato_civic_recipe.rs");
const FLOWERS: [u16; 16] = [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5];
pub(super) fn receipt(
    [x, y]: [i32; 2],
    block: u16,
    glyph: u16,
    phase: [u8; 2],
) -> Option<Material> {
    if x < 0
        || y < 0
        || x >= 96
        || y >= 72
        || phase != [x.rem_euclid(4) as u8, y.rem_euclid(4) as u8]
    {
        return None;
    }
    let xy = (x / 4, y / 4);
    let find = |list: &[(i32, i32, u16)]| list.iter().find(|p| (p.0, p.1) == xy).map(|p| p.2);
    let (expected, mat) = if let Some(b) = find(LIMESTONE) {
        (b, Material::Limestone)
    } else {
        (find(BRICK)?, Material::Brick)
    };
    let expected_glyph = match expected {
        1 => 6,
        2 => 5,
        4 => FLOWERS[(y % 4 * 4 + x % 4) as usize],
        _ => return None,
    };
    (expected == block && expected_glyph == glyph).then_some(mat)
}
fn surface(x: i32, y: i32) -> bool {
    let q = (x.div_euclid(2), y.div_euclid(2));
    LIMESTONE.iter().chain(BRICK).any(|&p|(p.0,p.1)==q)
    // Other real paved surfaces adjoining these courses must not create
    // false curbs across the campus, gravel or lower timber walk.
    || matches!((x,y), (30..=35,12..=15)|(28..=31,32..=33)|(30..=31,24..=31)
        |(32..=41,30..=31)|(42..=43,22..=31)|(36..=39,12..=13)
        |(14..=19,22..=23)|(12..=13,22..=27)|(8..=23,28..=29)|(24..=25,24..=29)|(26..=29,26..=27))
}
fn tint(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| v * k)
}
fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> Color {
    let c = std::array::from_fn::<_, 3, _>(|i| a[i] + (b[i] - a[i]) * t);
    [c[0], c[1], c[2], 1.]
}
fn cuts(lo: f32, hi: f32, period: f32, offset: f32, extra: &[f32], out: &mut Vec<f32>) {
    let start = ((lo + offset) / period).floor() as i32;
    let end = ((hi + offset) / period).ceil() as i32;
    for i in start - 1..=end {
        let base = i as f32 * period - offset;
        for e in extra {
            let q = base + e;
            if q > lo + 1e-4 && q < hi - 1e-4 {
                out.push(q);
            }
        }
    }
}
/// Nonoverlapping source-planar courses with continuous world-pixel joints.
/// Bevel shading is surface material relief, never a new obstacle or datum.
pub(super) fn patches(p: [i32; 2], mat: Material, snow: f32, mut put: impl FnMut([f32; 4], Color)) {
    let [x, z] = p;
    let [x0, z0] = [x as f32 * 8., z as f32 * 8.];
    let [x1, z1] = [x0 + 8., z0 + 8.];
    let mx = x.div_euclid(2);
    let mz = z.div_euclid(2);
    let border = [
        !surface(mx - 1, mz),
        !surface(mx + 1, mz),
        !surface(mx, mz - 1),
        !surface(mx, mz + 1),
    ];
    let (pw, ph, mortar, bevel, stone, joint) = match mat {
        Material::Limestone => (24., 12., 0.55, 0.44, [0.73, 0.66, 0.51], [0.46, 0.42, 0.33]),
        Material::Brick => (12., 6., 0.44, 0.32, [0.65, 0.39, 0.28], [0.34, 0.29, 0.25]),
    };
    let edge_pixels = |u: f32, v: f32| {
        let a = u - mx as f32 * 16.;
        let b = v - mz as f32 * 16.;
        [a, 16. - a, b, 16. - b]
            .into_iter()
            .zip(border)
            .filter_map(|(d, b)| b.then_some(d))
            .fold(16., f32::min)
    };
    let mut ys = vec![z0, z1];
    cuts(
        z0,
        z1,
        ph,
        0.,
        &[0., mortar, mortar + bevel, ph - bevel],
        &mut ys,
    );
    for edge in [
        mz as f32 * 16. + 1.,
        mz as f32 * 16. + 2.,
        mz as f32 * 16. + 3.,
        mz as f32 * 16. + 13.,
        mz as f32 * 16. + 14.,
        mz as f32 * 16. + 15.,
    ] {
        if edge > z0 && edge < z1 {
            ys.push(edge);
        }
    }
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    for yy in ys.windows(2) {
        let v = (yy[0] + yy[1]) * 0.5;
        let row = (v / ph).floor() as i32;
        let offset = row.rem_euclid(2) as f32 * pw * 0.5;
        let mut xs = vec![x0, x1];
        cuts(
            x0,
            x1,
            pw,
            offset,
            &[0., mortar, mortar + bevel, pw - bevel],
            &mut xs,
        );
        for edge in [
            mx as f32 * 16. + 1.,
            mx as f32 * 16. + 2.,
            mx as f32 * 16. + 3.,
            mx as f32 * 16. + 13.,
            mx as f32 * 16. + 14.,
            mx as f32 * 16. + 15.,
        ] {
            if edge > x0 && edge < x1 {
                xs.push(edge);
            }
        }
        xs.sort_by(f32::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        for xx in xs.windows(2) {
            let u = (xx[0] + xx[1]) * 0.5;
            let edge = edge_pixels(u, v);
            let phase_x = (u + offset).rem_euclid(pw);
            let phase_y = v.rem_euclid(ph);
            let slab = ((u + offset) / pw).floor() as i32;
            let grain = ((slab.wrapping_mul(61) ^ row.wrapping_mul(131)).rem_euclid(13) as f32
                - 6.)
                * 0.012;
            let seam = phase_x < mortar || phase_y < mortar;
            let light = phase_x < mortar + bevel || phase_y < mortar + bevel;
            let shade = phase_x > pw - bevel || phase_y > ph - bevel;
            let c = if edge < 1. {
                tint(stone, 0.82)
            } else if edge < 2. {
                tint(stone, 1.075)
            } else if seam {
                joint
            } else if light {
                tint(stone, 1.11 + grain)
            } else if shade {
                tint(stone, 0.90 + grain)
            } else {
                tint(stone, 1. + grain)
            };
            let coat = if edge < 3. {
                0.98
            } else if seam {
                0.83
            } else {
                0.72 + grain * 0.4
            };
            let winter = if seam {
                [0.53, 0.65, 0.75]
            } else if edge < 3. {
                [0.92, 0.95, 0.98]
            } else {
                [0.78, 0.85, 0.90]
            };
            let color = lerp(c, winter, snow.clamp(0., 1.) * coat);
            put(
                [
                    (xx[0] - x0) / 8.,
                    (xx[1] - x0) / 8.,
                    (yy[0] - z0) / 8.,
                    (yy[1] - z0) / 8.,
                ],
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_plot_receipts_and_continuous_level_partition() {
        assert_eq!(LIMESTONE.len(), 43);
        assert_eq!(BRICK.len(), 23);
        for (list, mat) in [(LIMESTONE, Material::Limestone), (BRICK, Material::Brick)] {
            for &(x, y, b) in list {
                for r in 0..4 {
                    for c in 0..4 {
                        let p = [x * 4 + c, y * 4 + r];
                        let glyph = match b {
                            1 => 6,
                            2 => 5,
                            4 => FLOWERS[(r * 4 + c) as usize],
                            _ => panic!(),
                        };
                        assert_eq!(receipt(p, b, glyph, [c as u8, r as u8]), Some(mat));
                        assert!(receipt(p, b, glyph + 1, [c as u8, r as u8]).is_none());
                        let mut dry = Vec::new();
                        let mut snow = Vec::new();
                        patches(p, mat, 0., |q, c| dry.push((q, c)));
                        patches(p, mat, 1., |q, c| snow.push((q, c)));
                        let area: f32 = dry.iter().map(|([a, b, c, d], _)| (b - a) * (d - c)).sum();
                        assert!((area - 1.).abs() < 1e-5);
                        assert_eq!(
                            dry.iter().map(|p| p.0).collect::<Vec<_>>(),
                            snow.iter().map(|p| p.0).collect::<Vec<_>>()
                        );
                        assert_ne!(dry, snow);
                    }
                }
            }
        }
        assert!(receipt([70, 52], 1, 6, [2, 0]).is_none(), "unrelated pond");
    }
}
