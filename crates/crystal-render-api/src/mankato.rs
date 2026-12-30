//! Ground art outside Mankato Campus Hall and around the two ponds.
//!
//! Addresses refer to the walkable map after the valley buildings have
//! been installed. A movement square is 16 pixels, or two visual cells.

/// Center of the split geode in source pixels, aligned with the hall door.
pub const GEODE_CENTER: [i32; 2] = [32 * 16 + 8, 14 * 16];

/// Source block for the complete six by four limestone court below the hall.
/// The center pair was paved when the hall opened.
pub fn campus_block(x: i32, y: i32) -> Option<u16> {
    match (x, y) {
        (30..=31, 12..=15) | (34..=35, 14..=15) => Some(2),
        (32..=33, 12..=15) | (34..=35, 12..=13) => Some(1),
        _ => None,
    }
}

/// The north landing, south pond walks and the canoe shop's front step.
/// The shop occupies two former sections of the west walk.
pub fn boardwalk_block(x: i32, y: i32) -> Option<u16> {
    match (x, y) {
        (36..=39, 12..=13) | (30..=31, 24..=27) | (42..=43, 22..=31)
        | (28..=29, 32..=33) => Some(1),
        (32..=33 | 38..=39, 30..=31) => Some(4),
        (34..=37 | 40..=41, 30..=31) => Some(2),
        (30..=31, 32..=33) => Some(0xfe),
        _ => None,
    }
}
