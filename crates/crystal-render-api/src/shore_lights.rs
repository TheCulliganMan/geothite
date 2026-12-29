//! North Shore lights. The runtime restores land and lake behind both
//! structures. Only the two metatiles at each threshold still form a wall.

/// A native lighthouse foundation, in the map's own visual coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    SplitRock,
    GrandMarais,
}

impl Light {
    /// Select by the map containing the entrance, including a connected map.
    pub fn at(map: &str) -> Option<Self> {
        match map {
            "MnR11C00R02" => Some(Self::SplitRock),
            "MnGrandMarais" => Some(Self::GrandMarais),
            _ => None,
        }
    }

    /// Seconds for the opposed bull's-eyes to complete one rotation.
    pub fn period(self) -> f32 {
        match self {
            Self::SplitRock => 20.,
            Self::GrandMarais => 12.,
        }
    }

    /// Height of the optical axis above the mount, in lantern-room pixels.
    pub fn focus(self) -> f32 {
        match self {
            Self::SplitRock => 19.925,
            Self::GrandMarais => 11.61,
        }
    }

    /// Northwest corner of the remaining 8 by 4 visual tiles.
    pub fn origin(self) -> [i32; 2] {
        match self {
            Self::SplitRock => [100, 4],
            Self::GrandMarais => [28, 52],
        }
    }

    /// Check the native sheet, block, position and glyph before the renderer
    /// can substitute a donor drawing with a different structural meaning.
    pub fn matches(self, bank: &str, x: i32, y: i32, block: u16, glyph: u16) -> bool {
        let [left, top] = self.origin();
        if !(left..left + 8).contains(&x) || !(top..top + 4).contains(&y) {
            return false;
        }
        let right = x >= left + 4;
        let expected = match (self, bank, block, right) {
            (Self::SplitRock, "mn_north_shore", 0x1a, false) =>
                [26,7,7,7, 26,7,7,7, 26,7,55,56, 1,2,57,58],
            (Self::SplitRock, "mn_north_shore", 0x11, true) =>
                [7,7,7,28, 7,38,38,28, 7,7,7,28, 2,2,2,22],
            (Self::GrandMarais, "mn_marais_shore", 0xb5, false) =>
                [161,160,159,158, 154,127,126,125, 181,120,90,89, 174,120,86,74],
            (Self::GrandMarais, "mn_marais_shore", 0xb6, true) =>
                [171,157,156,155, 124,123,122,121, 87,160,171,175, 73,171,160,171],
            _ => return false,
        };
        expected[((y - top) * 4 + (x - left) % 4) as usize] == glyph
    }
}
