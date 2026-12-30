//! Snow trail on the dry tongue inside Stillroot Grove.

/// Center of each print in native pixels and its left or right foot.
pub const TRACKS: &[(i32, i32, i32)] = &[
    (268, 474, 1),
    (276, 458, -1),
    (265, 441, 1),
    (272, 426, -1),
    (282, 411, 1),
    (265, 398, -1),
    (271, 382, 1),
    (257, 371, -1),
    (263, 356, 1),
    (238, 304, -1),
    (246, 288, 1),
    (239, 266, -1),
    (254, 248, 1),
    (251, 226, -1),
];

/// The three objects the player can examine on the stone shelves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clue {
    /// Broken birch with exposed end grain.
    Timber,
    /// Intact five-toed track in the snow.
    Cast,
    /// Hanging moss beside the spring.
    Moss,
}

/// Northwest corner of each occupied 32-pixel plot.
pub const STONES: [(i32, i32, Clue); 3] = [
    (160, 256, Clue::Timber),
    (224, 320, Clue::Cast),
    (320, 224, Clue::Moss),
];

/// Returns the clue covering an 8-pixel source cell, if any.
pub fn stone(x: i32, y: i32) -> Option<Clue> {
    STONES.into_iter().find_map(|(px, py, clue)| {
        (x.div_euclid(4) == px / 32 && y.div_euclid(4) == py / 32).then_some(clue)
    })
}
