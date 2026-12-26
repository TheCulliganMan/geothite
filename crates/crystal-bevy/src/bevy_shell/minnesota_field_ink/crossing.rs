//! The timber crossing over the drain on Prairie Farm Road.

use super::{BattleTransitionTile, Palette};

const RAIL: Palette = [[255, 222, 147], [241, 166, 83], [180, 92, 48], [92, 49, 47]];

// Each bay has a square post and two pairs of diagonal braces. The cap
// shows the cut end of the timber, with a pin through the face below it.
const POST: [&[u8; 8]; 16] = [
    b"33333333",
    b"30000013",
    b"30122113",
    b"30111123",
    b"31111223",
    b"32222223",
    b"33333333",
    b"30111223",
    b"31303223",
    b"31333223",
    b"31111223",
    b"31121223",
    b"32121223",
    b"32111223",
    b"33222233",
    b"33333333",
];
const BRACE: [&[u8; 8]; 16] = [
    b"00000000",
    b"00000000",
    b"33333333",
    b"11111111",
    b"11122211",
    b"22222222",
    b"33333333",
    b"11333333",
    b"21113333",
    b"32211133",
    b"33322111",
    b"33333221",
    b"33333332",
    b"11111111",
    b"22222222",
    b"33333333",
];

fn rail(column: usize, row: usize, tile: &mut BattleTransitionTile) {
    let post = column.is_multiple_of(5);
    tile.palette = RAIL;
    // Two pixels of the bank or stream show above the back rail. The front
    // rail's original clear ink instead falls on its cap and dark underside.
    tile.palette[0] = match row {
        44 if !post && (5..=10).contains(&column) => [55, 141, 201],
        44 if !post => [248, 216, 151],
        54 => [252, 196, 103],
        55 => RAIL[3],
        _ => RAIL[0],
    };
    let drawing = if post { &POST } else { &BRACE };
    let mirrored = matches!(column % 5, 2 | 4);
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let x = if mirrored { 7 - i % 8 } else { i % 8 };
        let color = drawing[row % 2 * 8 + i / 8][x] - b'0';
        if row < 54 {
            *ink = color;
        } else if *ink != 0 {
            *ink = color.max(1);
        }
    }
}

fn plank(column: usize, row: usize, tile: &mut BattleTransitionTile) {
    // Keep each plank's colour and grain continuous across all eight glyphs.
    let boards = [
        [227, 159, 89],
        [237, 174, 99],
        [221, 149, 85],
        [232, 164, 89],
    ];
    let base = boards[(column + column / 5) % boards.len()];
    tile.palette = [[255, 209, 126], base, [198, 120, 67], [146, 78, 49]];
    if row == 53 {
        tile.palette[0] = [183, 105, 60];
    }
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let x = i % 8;
        let y = (row - 46) * 8 + i / 8;
        let grain = (y + column * 13) % 37;
        *ink = match (x, y) {
            // The last four rows retain the original foreground mask where
            // the near rail meets the trainer's boots.
            (_, 60..) => 3 * u8::from(*ink != 0),
            (0, _) | (_, 0) => 3,
            (_, 1..=2 | 59) => 2,
            (3, 5 | 56) => 0,
            (3..=4, 5..=6 | 56..=57) => 3,
            (1, _) if grain < 27 => 0,
            (7, _) if grain > 11 => 2,
            (3, _) if (4..=9).contains(&grain) => 2,
            (4, _) if grain == 10 || grain == 11 => 2,
            (5, _) if (22..=25).contains(&grain) => 0,
            _ => 1,
        };
    }
}

/// Draw one daylight glyph only when the source still matches the crossing.
/// The caller selects the farm map and applies the current clock lighting.
pub(super) fn draw(x: i32, y: i32, block: u16, glyph: u8, tile: &mut BattleTransitionTile, snow: bool) -> bool {
    if !(56..=71).contains(&x) {
        return false;
    }
    let column = (x - 56) as usize;
    let expected = match y {
        44 => (0x51, 0x2a + (column % 2) as u8),
        45 => (0x51, 0x3a + (column % 2) as u8),
        46..=47 => (0x51, 0x2c),
        48..=51 => (0x31, 0x39),
        52..=53 => (0x77, 0x39),
        54 => (0x77, 0x0e),
        55 => (0x77, 0x55),
        _ => return false,
    };
    if (block, glyph) != expected {
        return false;
    }
    if (46..=53).contains(&y) {
        plank(column, y as usize, tile);
        if snow {
            tile.palette = [[242, 249, 252], [213, 220, 224], [175, 177, 183], [114, 120, 136]];
        }
    } else {
        rail(column, y as usize, tile);
        if snow {
            // On the rear rail, ink zero can be OPEN WATER. Keep that
            // gap exact. Snow sits on the timber and its brace, never on
            // the animated drain or the transparent front mask.
            if y != 44 || column.is_multiple_of(5) {
                tile.palette[0] = [238, 247, 251];
            } else if !(5..=10).contains(&column) {
                tile.palette[0] = [236, 247, 254];
            }
            tile.palette[1] = [219, 227, 231];
            tile.palette[2] = [154, 149, 148];
            tile.palette[3] = [96, 98, 120];
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, draw};

    fn source() -> BattleTransitionTile {
        BattleTransitionTile {
            indices: std::array::from_fn(|i| (i % 4) as u8),
            palette: [[0; 3]; 4],
            priority_from_row: None,
        }
    }

    #[test]
    fn adjacent_fences_and_changed_art_are_left_alone() {
        for (x, y, block, glyph) in [
            (55, 54, 0x77, 0x0e),
            (72, 48, 0x31, 0x39),
            (56, 43, 0x51, 0x2a),
            (57, 44, 0x51, 0x2a),
            (60, 48, 0x77, 0x39),
            (59, 52, 0x77, 0x55),
        ] {
            let mut tile = source();
            assert!(!draw(x, y, block, glyph, &mut tile, false), "at {x}, {y}");
            assert_eq!(tile.indices, source().indices);
            assert_eq!(tile.palette, source().palette);
        }
    }

    #[test]
    fn near_rail_retains_the_boot_mask_on_every_board() {
        for (y, glyph, first) in [(53, 0x39, 4), (54, 0x0e, 0), (55, 0x55, 0)] {
            for x in 56..=71 {
                let mut tile = source();
                tile.priority_from_row = Some(first);
                let original = tile.indices;
                assert!(draw(x, y, 0x77, glyph, &mut tile, false));
                assert_eq!(tile.priority_from_row, Some(first));
                for (i, &ink) in original.iter().enumerate().skip(usize::from(first) * 8) {
                    assert_eq!(tile.indices[i] == 0, ink == 0, "{x}, {y} pixel {i}");
                }
            }
        }
    }
}
