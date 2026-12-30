//! Lake Superior agate beds shared by field interactions and scenery.

/// Inspectable banded stones in local walking squares (map, column, row).
/// Keep their order fixed so each encounter retains its event identity.
pub const STONES: &[(&str, u16, u16)] = &[
    ("MnR11C00R00", 48, 30),
    ("MnR11C00R01", 53, 15),
    ("MnR11C00R03", 53, 10),
];

/// True on a small stone the player can examine from an adjacent square.
pub fn stone(map: &str, x: i32, y: i32) -> bool {
    STONES.iter().any(|&(name, col, row)| {
        name == map && x == i32::from(col) && y == i32::from(row)
    })
}
