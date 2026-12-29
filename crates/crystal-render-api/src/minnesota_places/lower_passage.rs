//! Northstar's three unfrozen survey chambers. All positions are full
//! metatiles, with north toward decreasing row numbers. Both views lay these
//! markings only on the current floor, after the gate or sluice changes.

/// Chambers drawn with the unfrozen survey sheet.
pub fn mapped(map: &str) -> bool {
    matches!(map, "MnR10CaveB1F" | "MnR13CaveB1F" | "MnR17CaveB1F")
}

/// Native dust variants. These are the actual sixteen glyphs in each block,
/// including the brighter chips and the three different sediment drawings.
pub fn dust(block: u16) -> Option<[u16; 16]> {
    Some(match block {
        0x6f => [
            0x7d, 1, 0x7d, 0x7d, 0x7d, 0x7d, 0x7d, 0x7b,
            0x7d, 0x7d, 1, 0x7d, 0x7c, 0x7d, 0x7d, 0x7d,
        ],
        0x70 => [
            1, 0x7d, 0x7c, 0x7d, 0x7d, 0x7d, 0x7d, 0x7d,
            0x7d, 0x7b, 0x7d, 0x7d, 0x7d, 0x7d, 1, 0x7d,
        ],
        0x71 => [
            0x7d, 0x7d, 1, 0x7d, 0x7d, 0x7c, 0x7d, 0x7d,
            1, 0x7d, 0x7d, 0x7b, 0x7d, 0x7d, 0x7d, 1,
        ],
        _ => return None,
    })
}

/// North edge of a survey block.
pub const N: u8 = 1;
/// East edge.
pub const E: u8 = 2;
/// South edge.
pub const S: u8 = 4;
/// West edge.
pub const W: u8 = 8;

/// Edges crossed by rails in Taconite Signals. A single edge ends in a buffer.
pub fn rails(x: i32, y: i32) -> u8 {
    match (x, y) {
        (4, 1) | (2, 10) => E,
        (5..=7, 1) | (3..=7, 10) | (9..=15, 6) => E | W,
        (8, 1) => S | W,
        (8, 2..=5 | 7..=9) | (16, 3..=5) => N | S,
        (8, 6) => N | E | S,
        (8, 10) | (16, 6) => N | W,
        (16, 2) => S,
        _ => 0,
    }
}

/// Facing of the silt line in Cedar Aquifer.
pub fn bank(x: i32, y: i32) -> u8 {
    match (x, y) {
        (3, 2..=7) | (2, 6) => E,
        (9, 2..=7) => W,
        (4..=8, 1) => S,
        (4..=8, 8) => N,
        _ => 0,
    }
}

/// An old benchmark on the Granite Survey walking lane.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Datum {
    /// Center of the long crossing.
    Compass,
    /// Pin and chalk with an arrow toward a nearby marker.
    Arrow(u8),
    /// Small traverse pin.
    Pin,
}

/// Marks in the order and orientation of the mapped traverse.
pub fn datum(x: i32, y: i32) -> Option<Datum> {
    Some(match (x, y) {
        (9, 10) => Datum::Compass,
        (4, 1) => Datum::Arrow(S),
        (16, 12) => Datum::Arrow(N),
        (3, 5) | (5, 8) | (8, 10) | (13, 10) | (14, 2) | (14, 5) => Datum::Pin,
        _ => return None,
    })
}
