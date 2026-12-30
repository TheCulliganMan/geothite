//! Single-door plots in Duluth's hillside and lake neighborhoods.
//! The repacked houses share roof and door tiles with public buildings.
//! Newer lots place an entrance on a full course of solid tree art.
//! The street address and destination distinguish them.

/// A house identified by its live street door and destination.
#[derive(Clone, Copy)]
pub struct Home {
    /// Walking coordinates in MnDuluth.
    pub door: [i32; 2],
    /// The target map constant on the street warp.
    pub destination: &'static str,
    /// Width in movement cells.
    pub width: i32,
    /// Number of movement cells west of the entrance.
    pub offset: i32,
}

impl Home {
    const fn new(door: [i32; 2], destination: &'static str, width: i32, offset: i32) -> Self {
        Self { door, destination, width, offset }
    }

    /// Left, top, width and depth in map-local 8-pixel cells.
    pub fn bounds(self) -> [i32; 4] {
        let [x, y] = self.door;
        [(x - self.offset) * 2, (y - 3) * 2, self.width * 2, 8]
    }
}

/// The original residential addresses. Require the target and the full
/// wall and sill footprint before marking any part of the drawing.
pub const HOMES: &[Home] = &[
    Home::new([19, 23], "MN_DULUTH_WEAVER_HOME", 4, 1),
    Home::new([25, 23], "MN_DULUTH_PRINT_FLAT", 4, 1),
    Home::new([119, 9], "MN_DULUTH_ORCHARD_HOUSE", 4, 1),
    Home::new([97, 23], "MN_DULUTH_LAKEVIEW_FLAT", 4, 1),
    Home::new([87, 77], "MN_DULUTH_PILOT_HOUSE", 4, 3),
    Home::new([3, 43], "MN_DULUTH_BICYCLE_HOUSE", 4, 1),
    Home::new([67, 39], "MN_DULUTH_CLOCKMAKER_HOME", 4, 1),
    Home::new([19, 55], "MN_DULUTH_RAIL_FLAT", 4, 1),
    Home::new([75, 31], "MN_DULUTH_MUSIC_HOUSE", 6, 3),
    Home::new([113, 35], "MN_DULUTH_GLASS_HOUSE", 6, 3),
    Home::new([41, 31], "MN_DULUTH_HILL_HOUSE", 4, 1),
    Home::new([39, 51], "MN_DULUTH_HARBOR_HOUSE", 4, 1),
    Home::new([39, 7], "MN_DULUTH_X_HILLGARDENHOUSE", 4, 1),
    Home::new([9, 19], "MN_DULUTH_X_HILLRANGER", 4, 1),
    Home::new([111, 9], "MN_DULUTH_X_LAKESIDEHOME", 4, 1),
    Home::new([23, 57], "MN_DULUTH_X_FOREMANHOME", 4, 1),
    Home::new([81, 71], "MN_DULUTH_X_BEACHSHELTER", 4, 1),
    Home::new([117, 85], "MN_DULUTH_X_FISHERCOTTAGE", 4, 1),
];
