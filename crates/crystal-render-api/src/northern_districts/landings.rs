//! Dry portions of the public fishing decks. Each bank also contains
//! animated water cells in the same 32 px blocks. Keep these separate.

/// A public pier and its local coordinate system in eight-pixel tiles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pier {
    /// East-facing log landing in Bemidji.
    Logging,
    /// West-facing public fishing deck in Detroit Lakes.
    Sailing,
    /// T-shaped fishing pier in Grand Rapids.
    Mill,
}

impl Pier {
    /// Match one exact timber tile in the current map's original bank.
    pub fn at(map: &str, bank: &str, x: i32, y: i32, block: u16, glyph: u16) -> Option<Self> {
        let col = x.rem_euclid(4) as u16;
        let row = y.rem_euclid(4) as usize;
        let (pier, expected) = match (map, bank, x, y) {
            ("MnBemidji", "mn_winter_bemidji", 60..=79, 70..=73) => {
                let tile = match (x < 64, y < 72) {
                    (true, true) => 0x88,
                    (true, false) => 0x8a,
                    (false, true) => 0x87,
                    (false, false) => 0x89,
                };
                if tile != block {
                    return None;
                }
                (Self::Logging, [0xb8 + col % 2, 0xb0 + col, 0xb4, 0xb0 + col][row])
            }
            ("MnDetroitLakes", "mn_detroit_lakes_glacier_rail", 34..=55, 56..=59) => {
                if block != (if x < 36 { 0x8c } else { 0x8b }) {
                    return None;
                }
                (Self::Sailing, [0xd4, 0xd0 + col, 0xd8 + col % 2, 0xd0 + (col + 2) % 4][row])
            }
            ("MnGrandRapids", "mn_winter_grand_rapids", 50..=51, 68..=75) if block == 0x80 => {
                (Self::Mill, 0x81)
            }
            ("MnGrandRapids", "mn_winter_grand_rapids", 52..=53, 68..=75) if block == 0x81 => {
                (Self::Mill, 0x81)
            }
            ("MnGrandRapids", "mn_winter_grand_rapids", 48..=55, 76..=77) if block == 0x82 => {
                (Self::Mill, 0x81)
            }
            _ => return None,
        };
        (expected == glyph).then_some(pier)
    }

    /// Local left, top, width and depth, including the T's open corners.
    pub fn bounds(self) -> [i32; 4] {
        match self {
            Self::Logging => [60, 70, 20, 4],
            Self::Sailing => [34, 56, 22, 4],
            Self::Mill => [48, 68, 8, 10],
        }
    }

    /// Horizontal interval of the dry deck for a row within the bounds.
    pub fn span(self, row: usize) -> std::ops::Range<usize> {
        if self == Self::Mill && row < 8 {
            2..6
        } else {
            0..self.bounds()[2] as usize
        }
    }
}

/// The co-op forecourt reuses the same parent as a door panel elsewhere.
pub fn harbor_boards(map: &str, bank: &str, x: i32, y: i32, block: u16, glyph: u16) -> bool {
    matches!(
        (map, bank, x, y, block),
        ("MnGrandMarais", "mn_marais_shore", 60..=71, 12..=19, 0xbb)
    ) && glyph == [0x47, 0x46, 0x46, 0x45][y.rem_euclid(4) as usize]
}
