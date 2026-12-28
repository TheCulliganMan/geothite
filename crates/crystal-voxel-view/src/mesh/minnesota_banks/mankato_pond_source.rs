//! Actual southern public pond, 13 installed native WATER blocks. The
//! decorative dry bank source is exact, with the real southeast rock WALL
//! explicitly excluded. No connection, pier or ice-hole changes.
fn wet_block(x: i32, y: i32) -> Option<u16> {
    Some(match (x.div_euclid(4), y.div_euclid(4)) {
        (17, 12) => 0x54,
        (18 | 19, 12) => 0x76,
        (20, 12) => 0x55,
        (16, 13 | 14) => 0x58,
        (17 | 18, 13 | 14) | (19, 13) => 0x35,
        (20, 13) | (19, 14) => 0x59,
        _ => return None,
    })
}
fn wet_recipe(x: i32, y: i32) -> Option<(u16, u16)> {
    let b = wet_block(x, y)?;
    let phase = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
    let q = match b {
        0x54 => [
            92, 76, 76, 76, 61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20,
        ],
        0x55 => [
            76, 76, 76, 93, 20, 20, 20, 59, 20, 20, 20, 59, 20, 20, 20, 59,
        ],
        0x58 => [
            61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20,
        ],
        0x59 => [
            20, 20, 20, 59, 20, 20, 20, 59, 20, 20, 20, 59, 20, 20, 20, 59,
        ],
        0x76 => [
            76, 76, 76, 76, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
        ],
        0x35 => [20; 16],
        _ => unreachable!(),
    };
    Some((b, q[phase]))
}
fn dry_recipe(x: i32, y: i32) -> Option<(u16, u16)> {
    if let Some((b, g)) = wet_recipe(x, y) {
        return (g != 20).then_some((b, g));
    }
    let b = match (x.div_euclid(4), y.div_euclid(4)) {
        (16, 12) | (17 | 18, 15) => 2,
        (16 | 19, 15) => 4,
        _ => return None,
    };
    let q = if b == 2 {
        [5; 16]
    } else {
        [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5]
    };
    Some((b, q[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize]))
}
/// source phase uses native glyph coordinates. In clear weather the actual
/// standard water draw uses johto or its live open-water identity, never ice.
pub(super) fn edge(
    w: [i32; 2],
    wb: &str,
    wsrc: [u16; 2],
    d: [i32; 2],
    db: &str,
    dsrc: [u16; 2],
) -> bool {
    matches!(wb, "johto" | "mn_live_water")
        && db == "johto"
        && (w[0] - d[0]).abs() + (w[1] - d[1]).abs() == 1
        && wet_recipe(w[0], w[1]) == Some((wsrc[0], 20))
        && wsrc[1] == 20
        && dry_recipe(d[0], d[1]) == Some((dsrc[0], dsrc[1]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exactly_native_55_wet_to_bank_edges_excludes_wall_and_other_pond() {
        let mut count = 0;
        for y in 48..60 {
            for x in 64..84 {
                if let Some((b, 20)) = wet_recipe(x, y) {
                    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                        let p = [x + dx, y + dy];
                        if let Some((db, dg)) = dry_recipe(p[0], p[1]) {
                            assert!(edge([x, y], "johto", [b, 20], p, "johto", [db, dg]));
                            assert!(!edge([x, y], "mn_live_ice", [b, 20], p, "johto", [db, dg]));
                            assert!(!edge([x, y], "johto", [b, 20], p, "johto", [db, dg ^ 1]));
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(count, 55);
        assert!(dry_recipe(80, 56).is_none());
        assert!(wet_recipe(68, 16).is_none());
    }
}
