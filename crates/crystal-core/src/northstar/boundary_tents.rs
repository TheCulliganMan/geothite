//! Walk-in Boundary Waters camps shared by the field and both renderers.

/// A two-by-two pitch. Its southeast walking square is the open flap.
#[derive(Clone, Copy, Debug)]
pub struct BoundaryTent {
    /// Map containing the campsite.
    pub exterior: &'static str,
    /// Northwest walking square of the tent.
    pub origin: [u16; 2],
    /// Original forest block required before installing the entrance.
    pub tree: u16,
    /// Interior map name.
    pub name: &'static str,
    /// Interior warp target.
    pub constant: &'static str,
}

/// Native Boundary Waters doorway with a single entrance on the right.
pub const BOUNDARY_TENT_DOOR: u16 = 0x2e;

/// Each campsite has a separate room and return to dry ground.
pub const BOUNDARY_TENTS: [BoundaryTent; 3] = [
    BoundaryTent {
        exterior: "MnBoundarySafariC00R00",
        origin: [28, 18],
        tree: 0x90,
        name: "MnBoundaryPineTent",
        constant: "MN_BOUNDARY_PINE_TENT",
    },
    BoundaryTent {
        exterior: "MnBoundarySafariC01R02",
        origin: [36, 10],
        tree: 0xd7,
        name: "MnBoundaryQuietTent",
        constant: "MN_BOUNDARY_QUIET_TENT",
    },
    BoundaryTent {
        exterior: "MnBoundaryWaters",
        origin: [84, 22],
        tree: 0xd6,
        name: "MnBoundaryBaseTent",
        constant: "MN_BOUNDARY_BASE_TENT",
    },
];

/// Return the tent on this section of the map, if any.
pub fn campsite(map: &str) -> Option<&'static BoundaryTent> {
    BOUNDARY_TENTS.iter().find(|site| site.exterior == map)
}
