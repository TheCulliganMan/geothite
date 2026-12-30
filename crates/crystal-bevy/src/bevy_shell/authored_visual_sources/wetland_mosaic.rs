//! Coastal forest tiles mix short crowns, full trees and water in one
//! drawing. A strip cut short at the bank is not a four-row spruce.

use std::sync::Arc;

use crystal_render_api::VisualTileSource;

// Only the individual tracks and pieces of timber have relief. Keep
// the surrounding trees, turf and shore in the ordinary woodland family.
pub(super) fn trail_landmark(block: u16, glyph: u8) -> bool {
    matches!(
        (block, glyph),
        (0x81..=0x85, 0xc4..=0xdf) | (0x83, 0x1e | 0x1f | 0x3e | 0x3f)
    )
}

/// Restore the complete compact and tall drawings in place. A three-row
/// crown uses the complete pair above or below its clipped row. The
/// spare row is either ground or an original bank, never a partial card.
fn crown(block: u16, x: u8, y: u8, glyph: u8) -> Option<(u16, u8)> {
    let compact = match (block, x / 2, y / 2) {
        (0xaf | 0xb3, 1, 0) => 0x3d,
        (0xac..=0xae, _, 0) => 0x5d,
        (0xb0 | 0xb4 | 0xc7, 0, 0) => 0x3c,
        (0xb8 | 0xba | 0xbd, 0, 1) => 0x3e,
        (0xb9, 1, 1) => 0x3f,
        (0xc2, _, _) => 0x61,
        _ => 0,
    };
    let clipped = matches!(
        (block, glyph),
        (0xb3, 0x05 | 0x5d) | (0xba, 0x74 | 0x05) | (0xc2, 0x75 | 0x05)
    );
    if compact != 0
        && (clipped || matches!(glyph, 0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f | 0xe0..=0xe2))
    {
        return Some((compact, (if y % 2 == 0 { 0x1e } else { 0x3e }) + x % 2));
    }
    let tall = matches!(
        (block, x / 2),
        (0xa8 | 0xa9, _) | (0xaf | 0xb6 | 0xb9, 0) | (0xb5 | 0xb8, 1)
    );
    if tall && matches!(glyph, 0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f | 0x78..=0x7d) {
        return Some((0x05, [0x1e, 0x2e, 0x2e, 0x3e][usize::from(y)] + x % 2));
    }
    None
}

pub(super) fn cell(block: u16, [x, y]: [i32; 2], glyph: u8) -> Option<VisualTileSource> {
    let column = x.rem_euclid(4) as u8;
    let row = y.rem_euclid(4) as u8;
    let (drawing, tile) = crown(block, column, row, glyph).or_else(|| {
        Some(match glyph {
            0x04 => (0x03, glyph),
            0x05 => (0x02, glyph),
            0x06 => (0x01, glyph),
            0x14 => (0x35, glyph),
            // A clipped bough or a narrow shadow belongs to the crown
            // next to it. Its ground remains covered by needles.
            0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f | 0xe0..=0xe2 => (0x02, 0x05),
            0x3d => (0x58, glyph),
            0x3b => (0x59, glyph),
            0x4b..=0x4d | 0x2c | 0x5c | 0x5d | 0x74..=0x77 => (0x76, 0x4c),
            0x6f | 0x70 if matches!(block, 0xaa | 0xab) => (0x01, 0x06),
            _ => return None,
        })
    })?;
    Some(VisualTileSource {
        tileset_id: Arc::from("johto"),
        metatile_id: drawing,
        subtile_column: column,
        subtile_row: row,
        tile_index: u16::from(tile),
    })
}
