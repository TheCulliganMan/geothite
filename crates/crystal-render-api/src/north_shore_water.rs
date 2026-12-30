//! Small drawings in the surface of open North Shore water. The host
//! recognizes a whole panel before projecting its liquid cells. The
//! renderer receives just the marked cells in their original positions.

/// Original North Shore atlas, independent of the season's palette.
pub const SHEET: &str = "mn_north_shore";

/// Returns the first column, width, and row-major marks starting on
/// row one of the four-by-four native metatile.
pub fn drawing(id: u16) -> Option<(u8, u8, &'static [u16])> {
    Some(match id {
        0x98 => (1, 2, &[0x76, 0x75]),
        0x99 => (1, 2, &[0xed, 0xec]),
        0x9a => (0, 3, &[0x7c, 0x7b, 0x7a, 0x79, 0x78, 0x77]),
        0xb7 => (0, 3, &[0x66, 0x65, 0x64, 0x63, 0x62, 0x61]),
        _ => return None,
    })
}

/// The glyph at one of the marked cells, or `None` in the open water.
pub fn mark(block: u16, col: u8, row: u8) -> Option<u16> {
    let (left, width, art) = drawing(block)?;
    let x = col.checked_sub(left)?;
    let y = row.checked_sub(1)?;
    if x >= width {
        return None;
    }
    art.get(usize::from(y) * usize::from(width) + usize::from(x)).copied()
}

/// Checks the complete drawing, including the unmarked water cells.
pub fn matches_panel(sheet: &str, block: u16, cells: &[u8; 16]) -> bool {
    sheet == SHEET && drawing(block).is_some() && cells.iter().enumerate().all(|(i, g)| {
        let mark = mark(block, (i % 4) as u8, (i / 4) as u8);
        mark.unwrap_or(0x14) == u16::from(*g)
    })
}
