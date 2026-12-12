//! The four listening posts shared by the expedition scripts and the field journal.

/// Pack revision that installs the four calls and the portage guide's tape.
pub const MANIFEST: &str = "northstar-boundary-v1";
/// Set only once the portage guide has handed over the prize.
pub const REWARDED: &str = "EVENT_MN_BWS_CALLS_REWARDED";

/// One camp's native background event and the local species that answers it.
pub struct Camp {
    pub name: &'static str,
    pub map: &'static str,
    pub marker: &'static str,
    pub flag: &'static str,
    pub species: &'static str,
    pub tile: [u16; 2],
}

/// Clockwise from the check-in dock. The player may discover them in any order.
pub const CAMPS: [Camp; 4] = [
    Camp {
        name: "REED",
        map: "MnBoundarySafariC00R02",
        marker: "BWS_REED_CAMP_MARKER",
        flag: "EVENT_MN_BWS_REED_CALL",
        species: "CHORIP",
        tile: [32, 8],
    },
    Camp {
        name: "PINE",
        map: "MnBoundarySafariC00R00",
        marker: "BWS_PINE_CAMP_MARKER",
        flag: "EVENT_MN_BWS_PINE_CALL",
        species: "LATCHQUILL",
        tile: [32, 28],
    },
    Camp {
        name: "GRANITE",
        map: "MnBoundarySafariC01R00",
        marker: "BWS_GRANITE_CAMP_MARKER",
        flag: "EVENT_MN_BWS_GRANITE_CALL",
        species: "BANDRAKE",
        tile: [52, 42],
    },
    Camp {
        name: "QUIET",
        map: "MnBoundarySafariC01R01",
        marker: "BWS_QUIET_CAMP_MARKER",
        flag: "EVENT_MN_BWS_QUIET_CALL",
        species: "YODELOON",
        tile: [40, 46],
    },
];
