//! Mothlight's dining room, shared by the room drawings and the modeled tables.

/// Service at one of the eight tables in the great hall.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Lamp,
    Tea,
    Daisies,
    Waffles,
    Bread,
    Fruit,
    Pie,
    Pitcher,
}

/// The colors of the woven tablecloths.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Linen {
    Midnight,
    Spruce,
    Cranberry,
}

impl Setting {
    /// Select by the northwest corner of a group in 16px map squares.
    /// The original lamp marks the raspberry table beside the cook.
    pub fn at(x: i32, y: i32) -> Option<Self> {
        Some(match (x, y) {
            (2, 12) => Self::Lamp,
            (8, 12) => Self::Tea,
            (14, 12) => Self::Daisies,
            (20, 12) => Self::Waffles,
            (2, 20) => Self::Bread,
            (8, 20) => Self::Fruit,
            (14, 20) => Self::Pie,
            (20, 20) => Self::Pitcher,
            _ => return None,
        })
    }

    /// Coordinate the alternating linens across the central runner.
    pub fn linen(self) -> Linen {
        match self {
            Self::Lamp | Self::Waffles | Self::Pie | Self::Fruit => Linen::Midnight,
            Self::Tea | Self::Pitcher => Linen::Spruce,
            Self::Bread | Self::Daisies => Linen::Cranberry,
        }
    }
}
