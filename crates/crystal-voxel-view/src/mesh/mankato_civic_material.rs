type Color = [f32; 4];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Material {
    Limestone,
    Brick,
    Gravel,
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
    } else if let Some(b) = find(BRICK) {
        (b, Material::Brick)
    } else {
        (find(GRAVEL)?, Material::Gravel)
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
    LIMESTONE.iter().chain(BRICK).chain(GRAVEL).any(|&p|(p.0,p.1)==q)
    // Other real paved surfaces adjoining these courses must not create
    // false curbs across the campus, gravel or lower timber walk.
    || crystal_render_api::mankato::campus_block(x, y).is_some()
    || crystal_render_api::mankato::boardwalk_block(x, y).is_some()
    || matches!((x,y), (14..=19,22..=23)|(12..=13,22..=27)|(8..=23,28..=29)|(24..=25,24..=29)|(26..=29,26..=27))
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
// Exact native limestone/brick painter samples lip widths of 1..3 pixels
// from landscape::variation(u/5,v/3). Interpolate that same stable source
// field in 3D rather than a crisp, uniformly white movement-square border.
fn variation(x: i32, y: i32) -> u32 {
    let n = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    (n ^ (n >> 16)).wrapping_mul(0x7feb_352d) >> 16
}
fn sample_field(u: f32, v: f32, sample: impl Fn(i32, i32) -> f32) -> f32 {
    let x = u.floor() as i32;
    let y = v.floor() as i32;
    let f = u - x as f32;
    let g = v - y as f32;
    let f = f * f * (3. - 2. * f);
    let g = g * g * (3. - 2. * g);
    let a = sample(x, y) * (1. - f) + sample(x + 1, y) * f;
    let b = sample(x, y + 1) * (1. - f) + sample(x + 1, y + 1) * f;
    a * (1. - g) + b * g
}
fn winter_pigment(base: [f32; 3], u: f32, v: f32, edge: f32, seam: bool, snow: f32) -> Color {
    if snow <= 0. {
        return [base[0], base[1], base[2], 1.];
    }
    let lip = sample_field(u / 5., v / 3., |x, y| 1. + (variation(x, y) % 3) as f32);
    let t = (1. - edge / (lip + 1.)).clamp(0., 1.);
    let accumulation = t * t * (3. - 2. * t);
    let broad = sample_field(u / 8.2, v / 7.1, |x, y| {
        (variation(x + 39, y - 7) % 17) as f32 / 16.
    });
    let fine = sample_field(u / 1.8, v / 2.5, |x, y| {
        (variation(x - 15, y + 53) % 13) as f32 / 12.
    });
    // Original palette: pale powder on irregular lip, slate-blue compressed
    // joints and subtle granular variation on individual limestone flags.
    // Snow fills the seam but its physical stone courses remain readable.
    let icy = if seam {
        [0.54, 0.66, 0.76]
    } else {
        [0.73, 0.81, 0.87]
    };
    let powder = [0.86, 0.92, 0.95];
    let q = (accumulation * (0.45 + 0.40 * broad) + 0.10 * broad).clamp(0., 1.);
    let winter = std::array::from_fn::<_, 3, _>(|i| {
        icy[i] + (powder[i] - icy[i]) * q + (fine - 0.5) * 0.028 + (broad - 0.5) * 0.04
    });
    let coat = (if seam { 0.85 } else { 0.88 }) + accumulation * 0.065 + broad * 0.045;
    lerp(base, winter, snow.clamp(0., 1.) * coat.min(0.98))
}
/// The native compacted pale buff gravel is neither brick nor orange bare
/// soil. Continuous source-pixel grain is shared across every cell edge.
fn gravel_color(u: f32, v: f32, edge: f32, snow: f32) -> Color {
    let broad = sample_field(u / 8.3, v / 7.7, |a, b| {
        (variation(a + 73, b - 19) % 29) as f32 / 28.
    });
    let fine = sample_field(u / 1.45, v / 1.8, |a, b| {
        (variation(a - 5, b + 17) % 21) as f32 / 20.
    });
    let stones = sample_field(u / 2.7, v / 2.5, |a, b| {
        (variation(a + 11, b + 71) % 19) as f32 / 18.
    });
    let grain = (broad - 0.5) * 0.055 + (fine - 0.5) * 0.068 + (stones - 0.5) * 0.032;
    let margin = (1. - edge / 2.6).clamp(0., 1.);
    let d = margin * margin * 0.034 * (0.55 + 0.45 * broad);
    let base = [
        0.77 + grain - d,
        0.66 + grain - d * 0.88,
        0.49 + grain * 0.82 - d * 0.66,
    ];
    winter_pigment(base, u, v, edge, false, snow)
}
fn gravel_patches([x, z]: [i32; 2], snow: f32, put: &mut impl FnMut([f32; 4], [Color; 4])) {
    let mx = x.div_euclid(2);
    let mz = z.div_euclid(2);
    let border = [
        !surface(mx - 1, mz),
        !surface(mx + 1, mz),
        !surface(mx, mz - 1),
        !surface(mx, mz + 1),
    ];
    let point = |a: f32, b: f32| {
        let u = x as f32 * 8. + a * 8.;
        let v = z as f32 * 8. + b * 8.;
        let ux = u - mx as f32 * 16.;
        let vz = v - mz as f32 * 16.;
        let edge = [ux, 16. - ux, vz, 16. - vz]
            .into_iter()
            .zip(border)
            .filter_map(|(d, on)| on.then_some(d))
            .fold(16., f32::min);
        let mut color = gravel_color(u, v, edge, snow);
        if (16..48).contains(&x) && (56..60).contains(&z) {
            // The lower walk is compacted down the middle. Damp fines
            // collect against the buildings and at the uneven verge.
            let grit = sample_field(u / 2.4, v / 1.73, |sx, sy| {
                (variation(sx, sy) % 43) as f32 / 42.
            });
            let rim = (1. - edge / (3.8 + grit * 3.)).clamp(0., 1.);
            let fleck = (grit - 0.5) * 0.17;
            let tone = (fleck - rim * (0.36 - 0.12 * grit)) * (1. - snow);
            for channel in &mut color[..3] {
                *channel *= 1. + tone;
            }
        }
        color
    };
    for j in 0..4 {
        for i in 0..4 {
            let a = i as f32 / 4.;
            let b = (i + 1) as f32 / 4.;
            let c = j as f32 / 4.;
            let d = (j + 1) as f32 / 4.;
            put(
                [a, b, c, d],
                [point(a, c), point(a, d), point(b, d), point(b, c)],
            );
        }
    }
}
/// Nonoverlapping source-planar courses with continuous world-pixel joints.
/// Bevel shading is surface material relief, never a new obstacle or datum.
pub(super) fn patches(
    p: [i32; 2],
    mat: Material,
    snow: f32,
    mut put: impl FnMut([f32; 4], [Color; 4]),
) {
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
        Material::Gravel => {
            gravel_patches(p, snow, &mut put);
            return;
        }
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
            let color = [
                [xx[0], yy[0]],
                [xx[0], yy[1]],
                [xx[1], yy[1]],
                [xx[1], yy[0]],
            ]
            .map(|[u, v]| winter_pigment(c, u, v, edge_pixels(u, v), seam, snow));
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
        assert_eq!(GRAVEL.len(), 17);
        for (list, mat) in [
            (LIMESTONE, Material::Limestone),
            (BRICK, Material::Brick),
            (GRAVEL, Material::Gravel),
        ] {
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
    #[test]
    fn native_gravel_is_pale_continuous_and_has_no_masonry_grid() {
        let mut warm = Vec::new();
        let mut cold = Vec::new();
        gravel_patches([52, 52], 0., &mut |q, c| warm.push((q, c)));
        gravel_patches([52, 52], 1., &mut |q, c| cold.push((q, c)));
        assert_eq!(warm.len(), 16);
        assert_eq!(
            warm.iter().map(|p| p.0).collect::<Vec<_>>(),
            cold.iter().map(|p| p.0).collect::<Vec<_>>()
        );
        assert!(
            warm.iter()
                .flat_map(|p| p.1)
                .all(|c| c[0] > 0.69 && c[1] > 0.58 && c[2] > 0.42)
        );
        assert!(
            cold.iter()
                .flat_map(|p| p.1)
                .all(|c| c[2] > c[1] && c[1] > c[0])
        );
        let render = |p, snow| {
            let mut v = Vec::new();
            gravel_patches(p, snow, &mut |q, c| v.push((q, c)));
            v
        };
        // Both halves of the real lower lane (source blocks 6..11,14).
        for snow in [0., 1.] {
            let a = render([26, 57], snow);
            let b = render([27, 57], snow);
            let edge = |v: &Vec<([f32; 4], [Color; 4])>, east| {
                let mut q = Vec::new();
                for (r, c) in v {
                    if east && r[1] == 1. {
                        q.push(c[3]);
                        q.push(c[2]);
                    }
                    if !east && r[0] == 0. {
                        q.push(c[0]);
                        q.push(c[1]);
                    }
                }
                q
            };
            assert_eq!(edge(&a, true), edge(&b, false));
        }
        assert!(receipt([24, 48], 5, 30, [0, 0]).is_none(), "actual wall");
        assert!(receipt([48, 56], 0x45, 78, [0, 0]).is_none(), "actual sign");
    }

    #[test]
    fn native_powder_lip_is_irregular_and_cold_not_a_crisp_white_curb() {
        let base = [0.73, 0.66, 0.51];
        let mut min = 1.0f32;
        let mut max = 0.0f32;
        for u in 64..200 {
            for v in 96..144 {
                let u = u as f32;
                let v = v as f32;
                let lip = winter_pigment(base, u, v, 0., false, 1.);
                let middle = winter_pigment(base, u, v, 4., false, 1.);
                assert_eq!(
                    winter_pigment(base, u, v, 0., false, 0.),
                    [base[0], base[1], base[2], 1.]
                );
                assert!(lip[2] > lip[1] && lip[1] > lip[0] && lip[0] < 0.9);
                assert!((lip[0] - middle[0]).abs() < 0.14);
                min = min.min(lip[0]);
                max = max.max(lip[0]);
                for a in [0., 0.5, 1., 1.5, 2., 2.5, 3., 3.5] {
                    let x = winter_pigment(base, u, v, a, false, 1.);
                    let y = winter_pigment(base, u, v, a + 0.5, false, 1.);
                    assert!((x[0] - y[0]).abs() < 0.06);
                }
            }
        }
        assert!(
            max - min > 0.04,
            "real drift variation, not a uniform border"
        );
    }
}
