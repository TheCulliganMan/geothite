//! Minneapolis oak waterfront parcels, audited against the fresh base624
//! game's raw FLOOR collision, block recipes and actual 2D Oak artist.
pub const MAP: &str = "MnMinneapolis";
pub const BANK: &str = "mn_minneapolis_city";
/// Movement coordinate, original block, actual water-facing W/E/N/S edges.
const CELLS: &[(i32, i32, u16, u8)] = &[
    (2, 32, 0x01, 0),
    (3, 32, 0x01, 0),
    (4, 32, 0x02, 0),
    (5, 32, 0x02, 0),
    (6, 32, 0x01, 0),
    (7, 32, 0x01, 0),
    (8, 32, 0x01, 0),
    (9, 32, 0x01, 0),
    (10, 32, 0x01, 0),
    (11, 32, 0x01, 0),
    (12, 32, 0x01, 0),
    (13, 32, 0x01, 2),
    (16, 32, 0x02, 1),
    (17, 32, 0x02, 0),
    (2, 33, 0x01, 0),
    (3, 33, 0x01, 0),
    (4, 33, 0x02, 0),
    (5, 33, 0x02, 0),
    (6, 33, 0x01, 0),
    (7, 33, 0x01, 0),
    (8, 33, 0x01, 0),
    (9, 33, 0x01, 0),
    (10, 33, 0x01, 0),
    (11, 33, 0x01, 0),
    (12, 33, 0x01, 0),
    (13, 33, 0x01, 2),
    (16, 33, 0x02, 9),
    (17, 33, 0x02, 8),
    (2, 34, 0x06, 0),
    (3, 34, 0x06, 0),
    (4, 34, 0x06, 0),
    (5, 34, 0x06, 0),
    (6, 34, 0x06, 0),
    (7, 34, 0x06, 0),
    (8, 34, 0x06, 0),
    (9, 34, 0x06, 0),
    (10, 34, 0x06, 0),
    (11, 34, 0x06, 0),
    (12, 34, 0x06, 0),
    (13, 34, 0x06, 0),
    (2, 35, 0x06, 0),
    (3, 35, 0x06, 0),
    (4, 35, 0x06, 8),
    (5, 35, 0x06, 8),
    (6, 35, 0x06, 0),
    (7, 35, 0x06, 0),
    (8, 35, 0x06, 0),
    (9, 35, 0x06, 0),
    (10, 35, 0x06, 0),
    (11, 35, 0x06, 0),
    (12, 35, 0x06, 0),
    (13, 35, 0x06, 0),
    (2, 36, 0x01, 0),
    (3, 36, 0x01, 2),
    (6, 36, 0x01, 1),
    (7, 36, 0x01, 0),
    (8, 36, 0x01, 0),
    (9, 36, 0x01, 0),
    (10, 36, 0x01, 0),
    (11, 36, 0x01, 0),
    (12, 36, 0x01, 0),
    (13, 36, 0x01, 2),
    (2, 37, 0x01, 0),
    (3, 37, 0x01, 2),
    (6, 37, 0x01, 9),
    (7, 37, 0x01, 8),
    (8, 37, 0x01, 8),
    (9, 37, 0x01, 8),
    (10, 37, 0x01, 8),
    (11, 37, 0x01, 8),
    (12, 37, 0x01, 8),
    (13, 37, 0x01, 10),
    (2, 38, 0x01, 0),
    (3, 38, 0x01, 2),
    (2, 39, 0x01, 0),
    (3, 39, 0x01, 2),
    (2, 40, 0x01, 0),
    (3, 40, 0x01, 2),
    (2, 41, 0x01, 0),
    (3, 41, 0x01, 2),
    (2, 42, 0x01, 0),
    (3, 42, 0x01, 0),
    (14, 42, 0x02, 5),
    (15, 42, 0x02, 4),
    (16, 42, 0x02, 4),
    (17, 42, 0x02, 4),
    (18, 42, 0x01, 0),
    (19, 42, 0x01, 0),
    (2, 43, 0x01, 0),
    (3, 43, 0x01, 0),
    (14, 43, 0x02, 1),
    (15, 43, 0x02, 0),
    (16, 43, 0x02, 0),
    (17, 43, 0x02, 0),
    (18, 43, 0x01, 0),
    (19, 43, 0x01, 0),
    (2, 44, 0x01, 0),
    (3, 44, 0x01, 0),
    (38, 44, 0x01, 0),
    (39, 44, 0x01, 0),
    (2, 45, 0x01, 0),
    (3, 45, 0x01, 0),
    (38, 45, 0x01, 0),
    (39, 45, 0x01, 0),
    (38, 46, 0x01, 0),
    (39, 46, 0x01, 0),
    (38, 47, 0x01, 0),
    (39, 47, 0x01, 0),
    (39, 48, 0x45, 0),
    (38, 49, 0x45, 0),
    (39, 49, 0x45, 0),
    (38, 53, 0x8e, 1),
    (39, 53, 0x8e, 0),
    (28, 54, 0x01, 0),
    (29, 54, 0x01, 0),
    (28, 55, 0x01, 0),
    (29, 55, 0x01, 0),
];
pub fn recipe(b: u16) -> Option<[u8; 16]> {
    Some(match b {
        0x01 => [6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
        0x02 => [5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
        0x06 => [
            47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47,
        ],
        0x45 => [78, 79, 6, 6, 94, 95, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
        0x8e => [
            165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 174, 175, 176, 0, 176, 0,
        ],
        _ => return None,
    })
}
pub fn position(x: i32, y: i32, b: u16) -> Option<u8> {
    let (mx, my) = (x.div_euclid(2), y.div_euclid(2));
    let &(_, _, _, e) = CELLS
        .iter()
        .find(|&&(a, d, id, _)| (a, d, id) == (mx, my, b))?;
    Some(
        e & ((if x.rem_euclid(2) == 0 { 1 } else { 2 })
            | (if y.rem_euclid(2) == 0 { 4 } else { 8 })),
    )
}
/// Source geometry projection may fold byte-identical clean sheets to their
/// stock donor banks. Custom block 8e is never accepted from a borrowed sheet.
pub fn site(map: &str, bank: &str, x: i32, y: i32, b: u16, g: u16) -> Option<u8> {
    if map != MAP
        || !(bank == BANK
            || matches!(bank, "johto" | "johto_modern") && matches!(b, 1 | 2 | 6 | 0x45))
    {
        return None;
    }
    let e = position(x, y, b)?;
    let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
    (g == u16::from(recipe(b)?[i])).then_some(e)
}
pub fn raw_glyph(x: i32, y: i32, b: u16) -> Option<u16> {
    position(x, y, b)?;
    Some(u16::from(
        recipe(b)?[(y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize],
    ))
}
pub fn vertical(x: i32, y: i32) -> bool {
    x < 40 && (64..76).contains(&y)
}
/// Preserve the north landing's vertical timber and transverse courses on
/// narrow shoreline paths. Stagger end joints and tiny fastener heads.
pub fn ink(x: i32, y: i32) -> u8 {
    let (u, v) = if vertical(x.div_euclid(8), y.div_euclid(8)) {
        (y, x)
    } else {
        (x, y)
    };
    let course = v.div_euclid(6);
    let end = (u + course.rem_euclid(3) * 11).rem_euclid(32);
    let seam = v.rem_euclid(6);
    match (end, seam) {
        (0 | 31, _) | (_, 0) => 3,
        (2 | 29, 2 | 4) => 3,
        (1 | 30, _) | (_, 1) => 0,
        (_, 4) if (u + v * 7).rem_euclid(17) < 10 => 2,
        _ => 1,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_native_ledger() {
        assert_eq!(CELLS.len(), 117);
        let mut count = 0;
        let mut wet_edges = 0;
        for &(x, y, b, _) in CELLS {
            for dy in 0..2 {
                for dx in 0..2 {
                    let (a, d) = (2 * x + dx, 2 * y + dy);
                    let g = raw_glyph(a, d, b).unwrap();
                    let e = site(MAP, BANK, a, d, b, g).unwrap();
                    count += 1;
                    wet_edges += e.count_ones();
                }
            }
        }
        assert_eq!(count, 468);
        assert!(wet_edges > 40);
        assert!(site(MAP, BANK, 30, 70, 1, 6).is_none());
        assert!(site(MAP, BANK, 4, 64, 1, 5).is_none());
        assert!(site("MnStCloud", BANK, 4, 64, 1, 6).is_none());
        assert!(site(MAP, "johto_modern", 76, 106, 0x8e, 0xb0).is_none());
    }
}
