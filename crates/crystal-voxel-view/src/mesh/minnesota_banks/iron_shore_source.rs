//! Exact original Superior-facing Iron Descent shores. Nested water
//! blocks own all four WATER roles in the actual pack; only their dry
//! shore glyphs meet genuine liquid. Private drawings are indexed-art
//! aliases of the canonical Johto samples, not new terrain roles.
const WEST: &[(i32, i32, u16)] = &[
    (28, 14, 0xb7),
    (29, 14, 0x76),
    (30, 14, 0x76),
    (31, 14, 0x76),
    (23, 15, 0xb7),
    (24, 15, 0xb8),
    (28, 15, 0xb9),
    (22, 16, 0xb7),
    (23, 16, 0xc7),
    (24, 16, 0xc8),
    (25, 16, 0xc6),
    (26, 16, 0xc6),
    (27, 16, 0x76),
    (28, 16, 0x79),
    (21, 17, 0xb7),
    (22, 17, 0xc7),
    (21, 18, 0xb9),
];
const EAST: &[(i32, i32, u16)] = &[
    (0, 14, 0x76),
    (1, 14, 0x76),
    (2, 14, 0x55),
    (8, 14, 0x54),
    (9, 14, 0x76),
    (10, 14, 0x76),
    (11, 14, 0x76),
    (12, 14, 0x76),
    (13, 14, 0x76),
    (14, 14, 0x76),
    (2, 15, 0x7a),
    (3, 15, 0x76),
    (4, 15, 0x76),
    (5, 15, 0x76),
    (6, 15, 0x76),
    (7, 15, 0x76),
    (8, 15, 0x79),
];
fn canonical(b: u16) -> u16 {
    match b {
        0xb7 => 0x54,
        0xb8 => 0x55,
        0xb9 => 0x58,
        0xc6 => 0x76,
        0xc7 => 0x79,
        0xc8 => 0x7a,
        _ => b,
    }
}
fn source(map: &str, [x, y]: [i32; 2], bank: &str, [b, g]: [u16; 2]) -> bool {
    let sites = match map {
        "MnR10C00R00" => WEST,
        "MnR10C01R00" => EAST,
        _ => return false,
    };
    let Some(&(_, _, raw)) = sites
        .iter()
        .find(|&&(col, row, _)| col == x.div_euclid(4) && row == y.div_euclid(4))
    else {
        return false;
    };
    let c = canonical(raw);
    let private = bank == "mn_iron_descent_thaw";
    if if private {
        b != raw
    } else {
        !matches!(bank, "johto" | "johto_modern") || b != c
    } {
        return false;
    }
    let art = match c {
        0x54 => [
            92, 76, 76, 76, 61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20,
        ],
        0x55 => [
            76, 76, 76, 93, 20, 20, 20, 59, 20, 20, 20, 59, 20, 20, 20, 59,
        ],
        0x58 => [
            61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20,
        ],
        0x76 => [
            76, 76, 76, 76, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
        ],
        0x79 => [
            77, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
        ],
        0x7a => [
            20, 20, 20, 75, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
        ],
        _ => return false,
    };
    let glyph = art[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize];
    g == if private && matches!(raw, 0xb7 | 0xb8 | 0xc6) && glyph == 76 {
        33
    } else {
        glyph
    }
}
pub(super) fn edge(
    map: &str,
    w: [i32; 2],
    wb: &str,
    ws: [u16; 2],
    d: [i32; 2],
    db: &str,
    ds: [u16; 2],
) -> bool {
    (w[0] - d[0]).abs() + (w[1] - d[1]).abs() == 1
        && ws[1] == 20
        && ds[1] != 20
        && source(map, w, wb, ws)
        && source(map, d, db, ds)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_exact_shore_glyph_and_only_real_liquid_contacts() {
        let mut counts = [0, 0];
        for (k, (map, sites)) in [("MnR10C00R00", WEST), ("MnR10C01R00", EAST)]
            .into_iter()
            .enumerate()
        {
            for &(x, y, b) in sites {
                for r in 0..4 {
                    for c in 0..4 {
                        let d = [x * 4 + c, y * 4 + r];
                        for g in [20, 59, 61, 75, 76, 77, 92, 93] {
                            if !source(map, d, "johto", [canonical(b), g]) {
                                continue;
                            }
                            assert!(!source(map, d, "mn_live_ice", [canonical(b), g]));
                            assert!(source(
                                map,
                                d,
                                "mn_iron_descent_thaw",
                                [
                                    b,
                                    if matches!(b, 0xb7 | 0xb8 | 0xc6) && g == 76 {
                                        33
                                    } else {
                                        g
                                    }
                                ]
                            ));
                            if g == 20 {
                                continue;
                            }
                            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                let w = [d[0] + dx, d[1] + dy];
                                for wb in [0x54, 0x55, 0x58, 0x76, 0x79, 0x7a] {
                                    if edge(
                                        map,
                                        w,
                                        "johto",
                                        [wb, 20],
                                        d,
                                        "johto",
                                        [canonical(b), g],
                                    ) {
                                        assert!(!edge(
                                            map,
                                            w,
                                            "mn_live_ice",
                                            [wb, 20],
                                            d,
                                            "johto",
                                            [canonical(b), g]
                                        ));
                                        counts[k] += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(counts, [70, 68]);
    }
}

