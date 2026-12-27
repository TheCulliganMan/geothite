//! The North Bell crew and the keeper of Captain Nell's house.
//! Draw every native facing from the local cast, keyed by permanent role.
use crystal_render_api::northstar_cast::Design;

use crystal_render_api::northstar_cast::NORTH_BELL_CREW as ROSTER;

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
