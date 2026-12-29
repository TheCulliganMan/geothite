//! Only the occupied strips, radio, table and a clean square of boards
//! need native identities. The rest of each room keeps its illustrated sheet.

/// Farm kitchen with a known arrangement of occupied floor squares.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Farm {
    /// Route 1. The deep hearth is opposite the preserves hutch.
    Nelson,
    /// Route 2. A seed bench sits west of the door.
    Lind,
}

impl Farm {
    /// Identifies the installed farm by map name.
    pub fn kitchen(map: &str) -> Option<Self> {
        match map {
            "MnR01Farmhouse" => Some(Self::Nelson),
            "MnR02Farmhouse" => Some(Self::Lind),
            _ => None,
        }
    }

    /// Returns the expected dimensions in metatiles.
    pub fn size(self) -> (u16, u16) {
        match self {
            Self::Nelson => (6, 5),
            Self::Lind => (5, 5),
        }
    }

    /// A plain 16px floor square, in movement coordinates.
    pub fn boards(self) -> (i32, i32) {
        match self {
            Self::Nelson => (2, 4),
            Self::Lind => (6, 6),
        }
    }

    /// Matches an original drawing in 8px coordinates. If a block changes
    /// live, its original model no longer owns the changed square.
    pub fn owns(self, bank: &str, x: i32, y: i32, block: u16) -> bool {
        let square = (x.div_euclid(2), y.div_euclid(2));
        let expected = match (self, bank) {
            (Self::Nelson, "mn_echo_farm") => match square {
                (11, 1) => 0x56,
                (0, 2..=7) => 0x57,
                (11, 2..=8) => 0x59,
                (5, 5) => 0x4c,
                (6, 5) => 0x4d,
                (5, 6) => 0x5a,
                (6, 6) => 0x5b,
                p if p == self.boards() => 0x58,
                _ => return false,
            },
            (Self::Lind, "mn_home_house_r02farmhouse") => match square {
                (9, 1) => 0x1d,
                (0, 2..=3) => 0x06,
                (0, 4) => 0x44,
                (9, 2..=3) => 0x07,
                (9, 4) => 0x46,
                (3, 5) => 0x01,
                (4, 5) => 0x02,
                (3, 6) => 0x0c,
                (4, 6) => 0x0d,
                p if p == self.boards() => 0x48,
                _ => return false,
            },
            _ => return false,
        };
        block == expected
    }
}
