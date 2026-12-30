//! Equipment mounted on Minnesota's readable route boards.

/// The model name and classic emblem at an existing sign's movement square.
/// Coordinates are local to the source chunk, even across a map seam.
pub fn at(owner: &str, x: i32, y: i32) -> Option<&'static str> {
    Some(match (owner, x, y) {
        ("MnR01C00R00", 52, 16) => "DinnerBell",
        ("MnR02C00R00", 15, 15) => "Windpump",
        ("MnR03C00R00", 28, 26) => "Level",
        ("MnR04C00R00", 11, 12) => "Trellis",
        ("MnR05C00R00", 50, 18) => "Outlook",
        ("MnR06C00R00", 30, 34) => "Cabin",
        ("MnR07C00R00", 28, 12) => "Oars",
        ("MnR08C00R00", 8, 32) => "Vane",
        ("MnR09C00R00", 38, 42) => "Winding",
        ("MnR10C00R00", 38, 24) => "Lamp",
        ("MnR11C00R01", 42, 44) => "Beacon",
        ("MnR12C00R00", 5, 27) => "Canoe",
        ("MnR12C00R01", 47, 1) => "Shelter",
        ("MnR12C00R01", 47, 7) => "Transit",
        ("MnR12C00R01", 55, 5) => "Creel",
        ("MnR12C00R01", 61, 5) => "Gunflint",
        ("MnR13C00R01", 16, 8) => "Shelter",
        ("MnR14C00R00", 20, 12) => "Transit",
        ("MnR15C00R00", 49, 25) => "Helm",
        ("MnR16C01R00", 14, 22) => "Grain",
        ("MnR17C00R00", 25, 25) => "Snowshoes",
        ("MnR18C00R00", 14, 28) => "Propeller",
        ("MnR19C00R00", 54, 14) => "Cone",
        ("MnR19C00R00", 40, 34) => "Pitcher",
        ("MnR19C00R00", 22, 44) => "Sunflower",
        ("MnR20C00R00", 58, 34) => "Cairn",
        _ => return None,
    })
}
