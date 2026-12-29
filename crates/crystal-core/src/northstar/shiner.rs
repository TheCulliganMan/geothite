//! Native Shiner Narrows timber and water signatures, shared by the map
//! authoring pass and the source geometry adapters.

/// Return the exact four-row drawing for a deck or a rail and its reflection.
pub fn bridge(block: u16) -> Option<[u8; 16]> {
    Some(match block {
        0x86 => [
            126, 97, 126, 99, 127, 96, 97, 126, 96, 126, 127, 98, 97, 127, 96, 126,
        ],
        0xab => [
            144, 145, 144, 146, 144, 144, 147, 144, 122, 123, 114, 115, 124, 125, 118, 119,
        ],
        0xac => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 114, 115, 116, 117, 118, 119,
        ],
        0xad => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 114, 115, 116, 117, 118, 119,
        ],
        0xae => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 122, 123, 116, 117, 124, 125,
        ],
        0xaf => [
            122, 123, 130, 131, 124, 125, 134, 135, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        0xb0 => [
            128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        0xb1 => [
            128, 129, 122, 123, 132, 133, 124, 125, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        _ => return None,
    })
}

/// Native fishing pier planking, sill and small strip of shore at the landing.
pub fn dock(block: u16) -> Option<[u8; 16]> {
    Some(match block {
        0x8b => [
            101, 100, 100, 100, 96, 97, 98, 99, 110, 111, 110, 111, 103, 102, 102, 102,
        ],
        0x8c => [
            100, 100, 100, 100, 96, 97, 98, 99, 110, 111, 110, 111, 102, 102, 102, 102,
        ],
        0x8d => [
            100, 100, 109, 35, 96, 97, 109, 35, 110, 111, 109, 57, 102, 102, 109, 35,
        ],
        _ => return None,
    })
}

/// Project the four dry-neighbor bits (north, east, south, west) onto
/// the deep-water drawing. Horizontal banks own the two corner pixels.
pub fn shore(mut water: [u8; 16], mask: u8) -> [u8; 16] {
    for (i, glyph) in water.iter_mut().enumerate() {
        let (row, col) = (i / 4, i % 4);
        if (row == 0 && mask & 1 != 0)
            || (row == 3 && mask & 4 != 0)
            || (col == 0 && mask & 8 != 0)
        {
            *glyph = 0x33;
        } else if col == 3 && mask & 2 != 0 {
            *glyph = 0x54;
        }
    }
    water
}
