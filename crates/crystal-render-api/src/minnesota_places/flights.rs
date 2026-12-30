//! Shared directions for the ladders and lined shafts in Minnesota caves.
//! The same source drawing can lead up or down at opposite ends of a warp.

/// Material and travel direction of a complete flight.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flight {
    TimberRise,
    TimberDrop,
    IceRise,
    IceDrop,
    IronRise,
    IronDrop,
}

/// Resolve a ladder drawing on the ordinary cave and ice sheets. The origin
/// is its upper-left 8px cell in the local map, including the scene offset.
pub fn flight(map: &str, sheet: &str, [x, y]: [i64; 2], block: u16) -> Flight {
    use Flight::{IceDrop, IceRise, IronDrop, IronRise, TimberDrop, TimberRise};

    let at = |column: i64, row: i64| x == column * 2 && y == row * 2;
    match (map, sheet, block) {
        ("MnR01Cave1F", "cave", 0x07) if at(21, 9) => TimberDrop,
        ("MnVoyageursIce1F", "ice_path", 0x03) if at(35, 9) => IceDrop,
        ("MnSuperiorIceCave1F", "ice_path", 0x03) if at(25, 5) => IceDrop,
        // The foreman opens the shaft from the public mine. Both exits
        // from the crosscut climb, to the public mine and to Haulage.
        ("MnR09Cave1F", "cave", 0x07) if at(25, 9) => IronDrop,
        ("MnR10Cave1F", "cave", 0x0b) if at(29, 23) => IronDrop,
        ("MnR10CaveB1F", "cave", 0x07) if at(11, 25) => IronRise,
        ("MnIronDrillApproach", "cave", 0x07) if at(7, 29) || at(19, 5) => IronRise,
        (_, "ice_path", _) => IceRise,
        (_, _, 0x0b | 0x15 | 0x1f) => TimberDrop,
        _ => TimberRise,
    }
}

/// The industrial sheets use the northeast quadrant, sometimes sharing a
/// single block with the track. Coordinates below are in movement squares.
pub struct Layout {
    /// Private rock tileset used by this floor.
    pub sheet: &'static str,
    /// Upper-left glyph of the 2 × 2 ladder drawing.
    pub first_glyph: u16,
    /// Active warp in player squares, source block, and vertical travel.
    pub landings: &'static [([i32; 2], u16, Flight)],
}

/// Return the authored landings for an Iron Range working floor.
pub fn layout(map: &str) -> Option<Layout> {
    use Flight::{IronRise, IronDrop};

    Some(match map {
        "MnIronHaulage" => Layout {
            sheet: "mn_iron_haulage_rock",
            first_glyph: 0x41,
            landings: &[
                ([13, 14], 0x46, IronDrop),
                ([9, 4], 0x56, IronDrop),
                ([15, 4], 0x46, IronDrop),
                ([33, 4], 0x57, IronDrop),
                ([39, 4], 0x46, IronDrop),
            ],
        },
        "MnIronVentilation" => Layout {
            sheet: "mn_iron_vent_rock",
            first_glyph: 0x41,
            landings: &[
                ([7, 4], 0x46, IronRise),
                ([23, 26], 0x46, IronRise),
                ([11, 18], 0x46, IronDrop),
                ([23, 10], 0x46, IronDrop),
            ],
        },
        "MnIronSump" => Layout {
            sheet: "mn_iron_sump_rock",
            first_glyph: 0x55,
            landings: &[
                ([9, 22], 0x4e, IronRise),
                ([9, 4], 0x46, IronRise),
                ([25, 24], 0x46, IronRise),
                ([25, 16], 0x46, IronRise),
                ([23, 6], 0x46, IronDrop),
            ],
        },
        "MnIronPumpGallery" => Layout {
            sheet: "mn_iron_haulage_rock",
            first_glyph: 0x41,
            landings: &[([9, 4], 0x46, IronRise), ([35, 4], 0x46, IronDrop)],
        },
        "MnIronDrillCore" => Layout {
            sheet: "mn_iron_core_rock",
            first_glyph: 0x52,
            landings: &[([13, 24], 0x47, IronRise)],
        },
        _ => return None,
    })
}
