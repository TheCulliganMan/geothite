//! Exact Route19 original native $04 flower beds. The classic geographic
//! palette already selects one gold or lavender perennial species per bed;
//! use the same original chart/contour in the physical flower presentation.
//! Source roots do not move or change their encounter/terrain roles.
pub(super) fn bed(
    map: &str,
    bank: &str,
    block: u16,
    glyph: u16,
    p: [i32; 2],
    phase: [u8; 2],
) -> Option<[[u8; 3]; 2]> {
    if !matches!(bank, "johto" | "mn_outdoor_johto_stairs")
        || block != 4
        || glyph != 3
        || p.map(|v| v.rem_euclid(4) as u8) != phase
        || !matches!(phase, [1, 1] | [3, 1] | [0, 2] | [2, 2])
    {
        return None;
    }
    let xy = (p[0].div_euclid(4), p[1].div_euclid(4));
    let south = match map {
        "MnR19C00R00"
            if matches!(
                xy,
                (20 | 21, 4)
                    | (7, 5)
                    | (10, 7)
                    | (19, 8)
                    | (8, 9)
                    | (5, 11)
                    | (12 | 16, 13)
                    | (12 | 13, 15)
                    | (3 | 6 | 7, 20)
                    | (6 | 7 | 18 | 19, 21)
                    | (8 | 9, 22)
                    | (11, 23)
            ) =>
        {
            0
        }
        "MnR19C00R01" if matches!(xy, (22 | 23, 1) | (6 | 13, 3) | (1, 4)) => 96,
        _ => return None,
    };
    // Exact existing classic `family` FNV salt; chart shifts southern
    // chunk by 96 glyphs. Every original four-root bed shares one ramp.
    let seed = ("MnR19".bytes().fold(2166136261u32, |a, b| {
        (a ^ u32::from(b)).wrapping_mul(16777619)
    }) % 4093) as i32
        + 377;
    let wx = p[0].div_euclid(4) * 32 + 16;
    let wy = (p[1] + south).div_euclid(4) * 32 + 16;
    let patch = contour(wx, wy, 76, 64, seed);
    Some(if patch > 164 {
        [[172, 104, 173], [244, 210, 244]]
    } else {
        [[230, 171, 66], [255, 240, 152]]
    })
}
fn hash(x: i32, y: i32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35) ^ 0x7149_c1bf;
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}
fn contour(wx: i32, wy: i32, sx: i32, sy: i32, seed: i32) -> u32 {
    let (cx, cy) = (wx.div_euclid(sx), wy.div_euclid(sy));
    let smooth = |v: i32, t: i32| {
        let n = v * 256 / t;
        ((n * n * (768 - 2 * n)) / 65536) as u32
    };
    let (u, v) = (smooth(wx.rem_euclid(sx), sx), smooth(wy.rem_euclid(sy), sy));
    let at = |x, y| hash(x + seed, y - seed) >> 24;
    let mix = |a, b, n| (a * (256 - n) + b * n + 128) / 256;
    mix(
        mix(at(cx, cy), at(cx + 1, cy), u),
        mix(at(cx, cy + 1), at(cx + 1, cy + 1), u),
        v,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_104_original_roots_share_each_authentic_classic_bed_palette() {
        let mut count = [0; 2];
        let mut gold = 0;
        let mut violet = 0;
        for (m, map) in ["MnR19C00R00", "MnR19C00R01"].into_iter().enumerate() {
            for y in 0i32..96 {
                for x in 0i32..128 {
                    let p = [x, y];
                    let phase = p.map(|v| v.rem_euclid(4) as u8);
                    let Some(c) = bed(map, "johto", 4, 3, p, phase) else {
                        continue;
                    };
                    count[m] += 1;
                    if c[0][0] == 230 {
                        gold += 1;
                    } else {
                        violet += 1;
                    }
                    let base = p.map(|v| v.div_euclid(4) * 4);
                    for q in [[1, 1], [3, 1], [0, 2], [2, 2]] {
                        assert_eq!(
                            bed(
                                map,
                                "johto",
                                4,
                                3,
                                [base[0] + q[0] as i32, base[1] + q[1] as i32],
                                q
                            ),
                            Some(c)
                        );
                    }
                    assert_eq!(bed(map, "mn_outdoor_johto_stairs", 4, 3, p, phase), Some(c));
                    assert!(bed(map, "johto", 4, 5, p, phase).is_none());
                    assert!(bed(map, "johto", 1, 3, p, phase).is_none());
                    assert!(bed("MnR18C00R00", "johto", 4, 3, p, phase).is_none());
                }
            }
        }
        assert_eq!(count, [84, 20]);
        assert!(gold > 0 && violet > 0);
        println!("gold roots {gold}; violet roots {violet}");
    }
}
