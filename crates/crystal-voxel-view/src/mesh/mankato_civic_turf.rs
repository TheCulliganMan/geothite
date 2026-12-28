//! Mint-green native Mankato civic lawn, not cultivated seed rows or roads.
//! Source table is the exact Market/ornamental pond plots from the installed
//! map, including the plain green backing of the original flower beds.
use super::*;
fn block(p: [i32; 2]) -> Option<u16> {
    Some(match (p[0].div_euclid(4), p[1].div_euclid(4)) {
        (14 | 18 | 19, 9) | (13 | 15, 10) | (16, 12) | (14, 14) | (17 | 18 | 20, 15) => 2,
        (15, 9)
        | (14 | 20, 10)
        | (15, 11)
        | (14, 12)
        | (13 | 14, 13)
        | (13, 14)
        | (16 | 19, 15) => 4,
        _ => return None,
    })
}
pub(super) fn source(map: &str, p: [i32; 2], t: &VisualTile) -> bool {
    let s = &t.source;
    if map != "MnMankato"
        || t.priority
        || s.tileset_id.as_ref() != "johto"
        || block(p) != Some(s.metatile_id)
        || [s.subtile_column, s.subtile_row] != p.map(|v| v.rem_euclid(4) as u8)
    {
        return false;
    }
    let g = if s.metatile_id == 2 {
        5
    } else {
        [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5]
            [s.subtile_row as usize * 4 + s.subtile_column as usize]
    };
    s.tile_index == g
}
// Actual south Market peninsula, raw [16,12] full-floor $02 lawn.
// It is genuine grass even where its southern native glyphs contact water.
pub(super) fn pond_lawn_source(map: &str, p: [i32; 2], t: &VisualTile) -> bool {
    (64..68).contains(&p[0])
        && (48..52).contains(&p[1])
        && source(map, p, t)
        && t.source.metatile_id == 2
        && t.source.tile_index == 5
}

fn damp_peninsula([x, z]: [f32; 2], turf: [f32; 3], snow: f32) -> [f32; 3] {
    // Called only from the verified native turf owner. Keep the actual
    // rectangular shoreline extent, but give wet soil a soft irregular
    // green/turf transition within that same grade, not a tile-wide brown
    // cap. The neighboring actual rock bank remains physically distinct.
    if !(64. ..=68.).contains(&x) || !(48. ..=52.).contains(&z) {
        return turf;
    }
    let edge = (68. - x).min(52. - z).max(0.);
    let noise = new_bark::meadow_noise(x * 2.3 - 19., z * 2.1 + 6.);
    let width = 0.67 + noise * 0.34;
    let near = (1. - edge / width).clamp(0., 1.);
    let f = near * near * (3. - 2. * near) * 0.48 * (1. - snow.clamp(0., 1.));
    let damp = [0.16 + noise * 0.025, 0.30 + noise * 0.027, 0.075];
    std::array::from_fn(|i| turf[i] + (damp[i] - turf[i]) * f)
}
pub(super) fn color([x, z]: [f32; 2], snow: f32) -> [f32; 4] {
    let broad = new_bark::meadow_noise(x * 0.31 + 2., z * 0.31 - 6.) + 0.5;
    let small = new_bark::meadow_noise(x * 2.7 + 12., z * 2.7 - 9.) + 0.5;
    let t = (broad * 0.78 + small * 0.22).clamp(0., 1.);
    // Classic grass is yellow-green, but the previous 3D town-wide linear
    // yellow tint made its public lawns read as bare straw. Keep a local
    // green base derived from native day turf with muted shaded pockets.
    let linear = |c: [u8; 3]| c.map(|v| (f32::from(v) / 255.).powf(2.2));
    let lo = linear([118, 166, 80]);
    let hi = linear([171, 213, 126]);
    let clear = std::array::from_fn::<_, 3, _>(|i| lo[i] + (hi[i] - lo[i]) * t);
    let winter = [0.71 + 0.15 * t, 0.80 + 0.12 * t, 0.86 + 0.10 * t];
    let f = snow.clamp(0., 1.);
    let c = std::array::from_fn::<_, 3, _>(|i| clear[i] * (1. - f) + winter[i] * f);
    let c = damp_peninsula([x, z], c, snow);
    [c[0], c[1], c[2], 1.]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_pond_peninsula_has_softer_damp_grass_not_brown_or_winter_mud() {
        for z in 48i32..52 {
            for x in 64i32..68 {
                let p = [x, z];
                let mut t = crate::mesh::tests::frame(
                    1,
                    1,
                    vec![crate::mesh::tests::source_with_tile(
                        2,
                        (x % 4) as u8,
                        (z % 4) as u8,
                        5,
                    )],
                )
                .tiles[0]
                    .clone();
                assert!(pond_lawn_source("MnMankato", p, &t));
                assert!(!pond_lawn_source("MnRochester", p, &t));
                t.source.tile_index = 0x14;
                assert!(!pond_lawn_source("MnMankato", p, &t));
            }
        }
        let dry = [0.31, 0.47, 0.17];
        let edge = damp_peninsula([67.99, 51.75], dry, 0.);
        assert!(edge[1] > edge[0] && edge[1] < dry[1]);
        assert_eq!(damp_peninsula([65., 49.], dry, 0.), dry);
        assert_eq!(damp_peninsula([63.99, 51.75], dry, 0.), dry);
        assert_eq!(damp_peninsula([67.99, 51.75], dry, 1.), dry);
        let mut prior = damp_peninsula([65.5, 51.], dry, 0.);
        for d in 1..=100 {
            let q = damp_peninsula([65.5, 51. + d as f32 / 100.], dry, 0.);
            assert!((q[0] - prior[0]).abs() < 0.01);
            assert!(q[1] > q[0]);
            prior = q;
        }
    }
    #[test]
    fn exact_lawn_plots_exclude_crops_roads_water_and_building() {
        let count = (0..96)
            .flat_map(|x| (0..72).map(move |z| [x, z]))
            .filter(|&p| block(p).is_some())
            .count();
        assert_eq!(count, 320);
        assert_eq!(block([72, 36]), Some(2));
        assert_eq!(block([64, 48]), Some(2));
        assert_eq!(block([64, 44]), None);
        assert_eq!(block([66, 26]), None);
        assert_eq!(block([69, 49]), None);
    }
    #[test]
    fn civic_lawn_is_green_in_clear_and_neutral_in_snow() {
        for x in 50..84 {
            for z in 36..64 {
                let p = [x as f32 + 0.5, z as f32 + 0.5];
                let clear = color(p, 0.);
                let snow = color(p, 1.);
                assert!(clear[1] > clear[0] + 0.1 && clear[0] > clear[2]);
                assert!(snow[..3].iter().all(|v| *v >= 0.7));
            }
        }
    }
    #[test]
    fn source_authenticates_exact_native_280_grass_and_40_flower_roots() {
        let mut counts = [0, 0];
        for z in 0..72 {
            for x in 0..96 {
                if let Some(b) = block([x, z]) {
                    let c = (x % 4) as u8;
                    let r = (z % 4) as u8;
                    let glyph = if b == 2 {
                        5
                    } else {
                        [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5]
                            [r as usize * 4 + c as usize]
                    };
                    let mut t = crate::mesh::tests::frame(
                        1,
                        1,
                        vec![crate::mesh::tests::source_with_tile(b, c, r, glyph)],
                    )
                    .tiles[0]
                        .clone();
                    assert!(source("MnMankato", [x, z], &t));
                    counts[usize::from(glyph == 3)] += 1;
                    t.source.tile_index ^= 1;
                    assert!(!source("MnMankato", [x, z], &t));
                }
            }
        }
        assert_eq!(counts, [280, 40]);
    }
}
