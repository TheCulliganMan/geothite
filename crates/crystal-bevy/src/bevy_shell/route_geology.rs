//! Weathered upper surfaces in the authored Minnesota route sheets.
//! The 2D painter and 3D projection both need the rock floor identity.

pub(super) fn scree(bank: &str, block: u16) -> bool {
    matches!(
        (bank, block),
        ("mn_winter_iron_range", 0xab | 0xb3 | 0xb4)
            | ("mn_north_shore", 0xf0..=0xf2)
            | ("mn_outdoor_winter_stairs", 0xa1 | 0xa3 | 0xa4)
            | ("mn_winter_north_shore", 0xab | 0xac | 0xad)
            | ("mn_outdoor_johto_stairs", 0xbd..=0xbf)
            | ("mn_winter_tamarack", 0xb0 | 0xb1 | 0xb3)
    )
}
