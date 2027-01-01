//! Multi-square furnishings on Minnesota house plans. Visual indices stay
//! local to the renderer. No change to the tileset, movement or saved map.

/// Fitted objects with one continuous frame across the whole footprint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fitting {
    /// Tall clock and the mat in front of its pendulum.
    Clock,
    /// Broad floor loom with a seat and shuttle.
    Loom,
    /// Music house upright with a padded bench.
    Piano,
    /// Concert upright with room for a duet.
    Duet,
    /// Mending frame with a stretched net.
    Net,
    /// Cutting table and its pieced quilt.
    Quilt,
    /// Painter's easel and paint cart.
    Easel,
    /// Bicycle with a repair stand.
    Bicycle,
    /// Scale railway in the Duluth flat.
    Railway,
    /// Tucked-in double bed.
    Bed,
    /// Small kitchen with a counter-height cooler.
    Galley,
    /// Felt-covered watchmaker's bench.
    Repairs,
}

// Keep the low three bits for the section in walking-square order.
const BASE: u16 = 0x1800;
const PIECES: &[Fitting] = &[
    Fitting::Clock,
    Fitting::Loom,
    Fitting::Piano,
    Fitting::Duet,
    Fitting::Net,
    Fitting::Quilt,
    Fitting::Easel,
    Fitting::Bicycle,
    Fitting::Railway,
    Fitting::Bed,
    Fitting::Galley,
    Fitting::Repairs,
];

impl Fitting {
    /// Width and depth in movement squares.
    pub fn size(self) -> [usize; 2] {
        match self {
            Self::Clock => [2, 4],
            Self::Loom | Self::Bicycle | Self::Railway | Self::Duet => [4, 2],
            _ => [2, 2],
        }
    }

    /// Encode a section. Addresses outside the footprint have no tag.
    pub fn tag(self, x: usize, z: usize) -> Option<u16> {
        let [w, d] = self.size();
        if x >= w || z >= d {
            return None;
        }
        let i = PIECES.iter().position(|&p| p == self)?;
        Some(BASE + (i * 8 + z * w + x) as u16)
    }

    /// Decode a tag and recover its position within the object.
    pub fn section(tag: u16) -> Option<(Self, usize, usize)> {
        let slot = usize::from(tag.checked_sub(BASE)?);
        let piece = *PIECES.get(slot / 8)?;
        let [w, d] = piece.size();
        let q = slot % 8;
        (q < w * d).then_some((piece, q % w, q / w))
    }
}
