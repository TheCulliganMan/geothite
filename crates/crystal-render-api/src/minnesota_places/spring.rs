//! Fixed drawings on the Gunflint and Voyageurs waterlines. The low
//! islets occupy four blocked squares. The camp seat occupies just two.

/// A matched detail along the waterline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Detail {
    /// Quartz on the fluted limestone in Gunflint.
    Quartz,
    /// Amethyst on the ledge under the Voyageurs geode wall.
    Amethyst,
    /// Folding bench at the existing camp rest.
    Bench,
}

impl Detail {
    /// Look up the current metatile without applying this sheet to other caves.
    pub fn at(map: &str, block: u16) -> Option<Self> {
        match (map, block) {
            ("MnR12Cave1F", 0x31) => Some(Self::Quartz),
            ("MnR20Cave1F", 0x31) => Some(Self::Amethyst),
            ("MnR12Cave1F", 0x53) => Some(Self::Bench),
            _ => None,
        }
    }

    /// Source cells in row order. The walking lane below the bench is excluded.
    pub fn glyphs(self) -> &'static [u16] {
        match self {
            Self::Bench => &[0x45, 0x46, 0x47, 0x01, 0x5c, 0x5d, 0x5e, 0x01],
            Self::Quartz | Self::Amethyst => &[
                0x05, 0x24, 0x24, 0x07, 0x15, 0x16, 0x16, 0x17,
                0x15, 0x16, 0x16, 0x17, 0x25, 0x26, 0x26, 0x27,
            ],
        }
    }

    /// Whether the current glyph still belongs to this detail.
    pub fn matches(self, column: u8, row: u8, tile: u16) -> bool {
        column < 4 && row < 4
            && self.glyphs().get(usize::from(row * 4 + column)) == Some(&tile)
    }
}
