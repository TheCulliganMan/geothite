//! Visual ownership for the changeable Union Depot displays. The two
//! separate lanes of floor below the signs stay in the native tile pass.

/// The block may use a different glyph address when the pack shares art.
pub const BLOCKS: [u16; 7] = [0x5f, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78];

/// The seven authored shapes occupying the clock, benches and stairwell.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Part {
    Clock,
    Sign,
    Steps,
    Shutter,
    Banner,
    Cordon,
    Cases,
}

const PARTS: [Part; 7] = [
    Part::Clock, Part::Sign, Part::Steps, Part::Shutter, Part::Banner, Part::Cordon, Part::Cases,
];

impl Part {
    /// Restrict an authenticated drawing to its scripted position in 8px cells.
    pub fn at(block: u16, [x, y]: [i32; 2]) -> Option<Self> {
        Some(match (block, x, y) {
            (0x5f, 28..=35, 24..=25) => Self::Clock,
            (0x73 | 0x78, 8..=11, 20..=21) => Self::Sign,
            (0x73, 8..=9, 22..=23) => Self::Steps,
            (0x78, 8..=9, 22..=23) => Self::Shutter,
            (0x74, 28..=31, 24..=25) | (0x75, 32..=35, 24..=25) => Self::Banner,
            (0x76, 28..=35, 28..=29) => Self::Cordon,
            (0x77, 24..=27 | 36..=39, 36..=37) => Self::Cases,
            _ => return None,
        })
    }

    /// Store the column of the whole drawing, including the join between
    /// the left and right blocks of the clock or crowd barrier.
    pub fn tag(block: u16, [x, y]: [i32; 2]) -> Option<u16> {
        let part = Self::at(block, [x, y])?;
        let offset = match part {
            Self::Clock | Self::Banner | Self::Cordon => x - 28,
            _ => x.rem_euclid(4),
        };
        Some(0x1800 + (part as u16) * 8 + offset as u16)
    }

    /// Return the original fixture, column and width for a projected cell.
    pub fn read(tag: u16) -> Option<(Self, u8, usize)> {
        let code = tag.checked_sub(0x1800)?;
        let kind = *PARTS.get(usize::from(code / 8))?;
        let width = match kind {
            Self::Steps | Self::Shutter => 2,
            Self::Sign | Self::Cases => 4,
            Self::Clock | Self::Banner | Self::Cordon => 8,
        };
        let x = (code % 8) as u8;
        (usize::from(x) < width).then_some((kind, x, width))
    }
}
