//! Floating ropes follow blocked movement squares, leaving every opening
//! in the authored channel available to a swimmer.

/// Whether the map uses the cork and cable assembly. The larger harbors
/// have their own navigation beacons.
pub fn has_course(map: &str) -> bool {
    matches!(map, "MnMoorhead" | "MnStCloud" | "MnBemidji" | "MnDetroitLakes" | "MnMinneapolis")
        || matches!(
            map.as_bytes(),
            [b'M', b'n', b'R', b'0'..=b'2', b'0'..=b'9', b'C', b'0', b'0'..=b'9', b'R', b'0', b'0'..=b'9']
        )
}

/// A short buoy aligned with a run, or the taller mooring at a turn or end.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Float {
    EastWest,
    NorthSouth,
    Marker,
}

impl Float {
    /// Select a float using the local movement square and its four connected
    /// neighbors. Keep the marker cadence stable as the camera scrolls.
    pub fn at([x, y]: [i32; 2], [west, east, north, south]: [bool; 4]) -> Self {
        match (west, east, north, south) {
            (true, true, false, false) if x.rem_euclid(7) != 3 => Self::EastWest,
            (false, false, true, true) if y.rem_euclid(7) != 3 => Self::NorthSouth,
            _ => Self::Marker,
        }
    }
}
