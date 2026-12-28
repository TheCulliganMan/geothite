//! Actual Leech Lake rod-bank corner (32,22) and its southern reedy edge.
//! Three installed native blocks: no boardwalk, open basin or wrong coast.
fn source([x, y]: [i32; 2]) -> Option<(u16, u16)> {
    let b = match (x.div_euclid(4), y.div_euclid(4)) {
        (16, 11) => 0x54,
        (16, 12 | 13) => 0x58,
        _ => return None,
    };
    let art = if b == 0x54 {
        [
            92, 76, 76, 76, 61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20,
        ]
    } else {
        [
            61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20, 61, 20, 20, 20,
        ]
    };
    Some((b, art[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize]))
}
pub(super) fn edge(
    w: [i32; 2],
    wb: &str,
    wsrc: [u16; 2],
    d: [i32; 2],
    db: &str,
    dsrc: [u16; 2],
) -> bool {
    matches!(wb, "johto" | "mn_headwaters")
        && matches!(db, "johto" | "mn_headwaters")
        && (w[0] - d[0]).abs() + (w[1] - d[1]).abs() == 1
        && wsrc[1] == 20
        && source(w) == Some((wsrc[0], 20))
        && matches!(dsrc[1], 61 | 76)
        && source(d) == Some((dsrc[0], dsrc[1]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_exact_14_wet_to_sand_contacts_only() {
        let mut count = 0;
        for x in 64..68 {
            for y in 44..56 {
                if let Some((b, 20)) = source([x, y]) {
                    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                        let d = [x + dx, y + dy];
                        if let Some((db, dg @ (61 | 76))) = source(d) {
                            assert!(edge([x, y], "johto", [b, 20], d, "johto", [db, dg]));
                            assert!(!edge([x, y], "mn_live_ice", [b, 20], d, "johto", [db, dg]));
                            assert!(!edge([x, y], "johto", [b, 20], d, "johto", [db, dg ^ 1]));
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(count, 14);
    }
}
