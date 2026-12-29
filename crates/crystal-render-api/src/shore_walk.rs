//! Short spans of Lake Superior's shore path. The structural rail runs
//! through the WALL side of an otherwise level metatile.

/// One row of three native metatiles. The longer Split Rock walk has two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course {
    Crossing,
    North,
    South,
    Overlook,
}

impl Course {
    /// Identify the exact address, phase and indexed art before a generic
    /// rail or ground drawing can take over the source tile.
    pub fn at(
        map: &str, bank: &str, x: i32, y: i32, block: u16, glyph: u16,
    ) -> Option<(Self, usize)> {
        if bank != "mn_north_shore" || x < 0 || y < 0 {
            return None;
        }
        let (first_block, course) = match (map, y / 4) {
            ("MnR11C00R00", 18) => (21, Self::Overlook),
            ("MnR11C00R00", 20) | ("MnR11C00R01", 14)
            | ("MnR11C00R02", 7) | ("MnR11C00R03", 9) => (19, Self::Crossing),
            ("MnR11C00R02", 0) => (21, Self::North),
            ("MnR11C00R02", 1) => (21, Self::South),
            ("MnR11C00R02", 13) => (16, Self::Crossing),
            ("MnR11C00R03", 21) => (22, Self::Crossing),
            _ => return None,
        };
        let column = usize::try_from(x - first_block * 4).ok()?;
        let (recipe, art) = if course == Self::Overlook {
            let art = match (y % 4, column) {
                (2, _) => 0x5a,
                (3, _) => 0x59,
                (_, 0 | 11) => 0x4a,
                _ => 6,
            };
            ([0x48, 0x49, 0x4a], art)
        } else {
            ([0x85, 0x01, 0x86], if matches!(column, 0 | 11) { 0x4a } else { 6 })
        };
        (*recipe.get(column / 4)? == block && art == glyph).then_some((course, column))
    }
}
