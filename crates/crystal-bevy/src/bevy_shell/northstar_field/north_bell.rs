//! The North Bell crew and the keeper of Captain Nell's house.
//! Draw every native facing from the local cast, keyed by permanent role.
use crystal_render_api::northstar_cast::{Cut, Design, Hair, Hat, Mark, field_design};

const ROSTER: [Design; 9] = [
    field_design(
        "mn_north_bell_deck",
        false,
        [1.42, 1.06],
        [
            0xaa633d, 0x2e2236, 0xce4323, 0x323356, 0xffc053, 0xfff3bc, 0x292330,
        ],
        (Hair::Shag, Hat::Knit, Cut::Vest, Mark::Rescue),
    ),
    field_design(
        "mn_north_bell_mate",
        true,
        [1.41, 1.02],
        [
            0xe99a68, 0x6f3024, 0x20535c, 0x1d2845, 0xf3c87f, 0xeb6028, 0x482435,
        ],
        (Hair::Braids, Hat::Sailor, Cut::Peacoat, Mark::Radio),
    ),
    field_design(
        "mn_north_bell_cook",
        true,
        [1.37, 1.09],
        [
            0x915035, 0x312234, 0xffe5bd, 0x843b26, 0xb2d9cd, 0xd63e2d, 0x352837,
        ],
        (Hair::Bun, Hat::Band, Cut::Tunic, Mark::Scarf),
    ),
    field_design(
        "mn_north_bell_greaser",
        false,
        [1.39, 1.04],
        [
            0xe69968, 0x602f20, 0x346582, 0x2f364e, 0xc6a468, 0xf28428, 0x412436,
        ],
        (Hair::Windswept, Hat::Goggles, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_north_bell_loader",
        false,
        [1.43, 1.11],
        [
            0xc88258, 0xdfc9a1, 0x6b4450, 0x262638, 0xec9c35, 0xffde66, 0x432d28,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_north_bell_cadet",
        true,
        [1.34, 0.97],
        [
            0x915533, 0x2a1931, 0xb84524, 0x303357, 0xffc954, 0xf3ece1, 0x292530,
        ],
        (Hair::Pony, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_north_bell_captain",
        true,
        [1.46, 1.06],
        [
            0xc98253, 0x472335, 0x243875, 0x232440, 0xfff3cd, 0xffb83d, 0x2d2236,
        ],
        (Hair::Wave, Hat::Visor, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_north_bell_lookout",
        false,
        [1.40, 1.00],
        [
            0xefaa74, 0x64382d, 0xe4c99d, 0x2b485b, 0x36698b, 0xdf4126, 0x41303b,
        ],
        (Hair::Fringe, Hat::None, Cut::Shirt, Mark::Spectacles),
    ),
    field_design(
        "mn_nell_keeper",
        true,
        [1.34, 1.02],
        [
            0xe6a478, 0xb5accc, 0x64386d, 0x2e2942, 0xdba9ab, 0xffc957, 0x342336,
        ],
        (Hair::Bun, Hat::None, Cut::Dress, Mark::Amulet),
    ),
];

pub(super) fn uniform(map: &str, script: &str) -> Option<&'static Design> {
    let seat = match (map, script.strip_suffix("FieldHM").unwrap_or(script)) {
        ("MnDuluthOreDeck", "MnBellDeckhand") => 0,
        ("MnDuluthOreDeck", "MnBellMate") => 1,
        ("MnDuluthOreMess", "MnBellCook") => 2,
        ("MnDuluthOreMess", "MnBellGreaser") => 3,
        ("MnDuluthOreHold", "MnBellLoader") => 4,
        ("MnDuluthOreHold", "MnBellCadet") => 5,
        ("MnDuluthOreBridge", "MnBellCaptain") => 6,
        ("MnDuluthOreBridge", "MnBellLookout") => 7,
        ("MnDuluthManorHall", "MnManorKeeper") => 8,
        _ => return None,
    };
    Some(&ROSTER[seat])
}
