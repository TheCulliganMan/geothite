//! Three floors of the Duluth manor. The paired south carpets are the
//! way back down. A single open tread (house 0x25, northwest quadrant)
//! marks the next flight, with a clear landing immediately to its south.

pub(crate) use super::st_cloud::Plan;

pub(crate) fn plan(name: &str) -> Option<Plan> {
    Some(match name {
        "MnDuluthManorHall" => HALL,
        "MnDuluthManorGallery" => GALLERY,
        "MnDuluthManorAttic" => ATTIC,
        _ => return None,
    })
}

// The runner ends under the organ manuals. Keep its full width clear,
// including the approach from the keeper's register on the west side.
const HALL: Plan = Plan {
    bank: "house",
    width: 9,
    exit: (8, 13),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // cornice
        0x06, 0x0a, 0x0f, 0x0a, 0x0a, 0x0a, 0x0f, 0x25, 0x07, // organ, gallery stairs
        0x06, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x07, // transept
        0x06, 0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, 0x07, // candelabra
        0x06, 0x0f, 0x0a, 0x0f, 0x0f, 0x0f, 0x0a, 0x0f, 0x07, // register
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, // entry alcoves
        0x06, 0x0f, 0x0f, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, 0x07, // front door
    ],
    palette: "manorWine",
    floor: ["mhWood", "mhJoin"],
    drawing: &[
        "mhCornice mhRaven shoreClockA shoreClockB mhLustreA mhLustreB mhPipeA mhPipeB mhPipeC mhPipeD mhPipeE mhPipeF mhLustreA mhLustreB mhStairTop mhCornice mhPaneA mhPaneB",
        "mhPillar mhSkirt shoreClockC shoreClockD mhLustreC mhLustreD mhPipeG mhPipeH mhPipeI mhPipeJ mhPipeK mhPipeL mhLustreC mhLustreD mhStairMid mhLamp mhPaneC mhPaneD",
        "mhPost mhShade shoreClockE shoreClockF mhShade mhShade mhPipeM mhPipeN mhPipeO mhPipeP mhPipeQ mhPipeR mhShade mhShade mhUp mhShade mhShade mhPost",
        "mhPillar . shoreClockG shoreClockH . . mhPipeS mhPipeT mhPipeU mhPipeV mhPipeW mhPipeX . . mhLanding . . mhPillar",
        "mhLamp . mhShade mhShade . . mhShade mhRunA mhRunB mhRunC mhRunD mhShade . . . . . mhLamp",
        "mhSkirt . . . . . . mhRunE mhRunF mhRunG mhRunH . . . . . . mhSkirt",
        "mhPost . mhCandleA mhCandleB . . . mhRunI mhRunJ mhRunK mhRunL . . . mhCandleA mhCandleB . mhPost",
        "mhPillar . mhCandleC mhCandleD . . . mhRunE mhRunF mhRunG mhRunH . . . mhCandleC mhCandleD . mhPillar",
        "mhRaven . mhShade mhShade readingLamp readingBundle . mhRunI mhRunJ mhRunK mhRunL . dlSetteeA dlSetteeB mhShade mhShade . mhPillar",
        "mhSkirt . . . readingLedgerL readingLedgerR . mhMedalA mhMedalB mhMedalC mhMedalD . dlCabinetA dlCabinetB . . . mhSkirt",
        "mhPillar mhLamp . . mhShade mhShade . mhMedalE mhMedalF mhMedalG mhMedalH . mhShade mhShade . . mhLamp mhPillar",
        "mhSkirt travelChest . . . . . mhRunI mhRunJ mhRunK mhRunL . . . . . walnutDrawers mhSkirt",
        "mhPost mhShade . . . . . mhRunM mhRunN mhRunO mhRunP . . . . . mhShade mhPost",
        "mhCornerL mhLip mhLip mhLip mhLip mhLip mhLip mhLip cranberryExitL cranberryExitR mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhCornerR",
    ],
};

// The upper landing opens into a long picture rail. Both approaches to
// the portrait and the model freighter stay clear of the display cases.
const GALLERY: Plan = Plan {
    bank: "house",
    width: 8,
    exit: (12, 11),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // portraits
        0x06, 0x25, 0x0f, 0x0a, 0x0a, 0x0f, 0x0f, 0x07, // nursery stairs
        0x06, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x07, // runner
        0x06, 0x0a, 0x0f, 0x0f, 0x0a, 0x0a, 0x0f, 0x07, // glass cases
        0x06, 0x0f, 0x0f, 0x0a, 0x0f, 0x0f, 0x0f, 0x07, // seat
        0x06, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0b, 0x07, // hall stairs
    ],
    palette: "manorPeacock",
    floor: ["mhWood", "mhJoin"],
    drawing: &[
        "mhCornice mhCornice mhStairTop mhRaven mhLustreA mhLustreB mhFrameA mhFrameB mhFrameC mhFrameD mhLustreA mhLustreB mhPictureA mhPictureB mhCornice mhCornice",
        "mhPillar mhLamp mhStairMid mhSkirt mhLustreC mhLustreD mhFrameE mhFrameF mhFrameG mhFrameH mhLustreC mhLustreD mhPictureC mhPictureD mhLamp mhPillar",
        "mhPillar mhShade mhUp mhShade mhShade mhShade mhFrameI mhFrameJ mhFrameK mhFrameL mhShade mhShade mhShade mhShade mhShade mhPillar",
        "mhSkirt . mhLanding . . . mhFrameM mhFrameN mhFrameO mhFrameP . . . . . mhSkirt",
        "mhPost . mhEndA mhPathA mhPathB mhPathA mhPathB mhPathA mhPathB mhPathA mhPathB mhPathA mhPathB mhEndB . mhPost",
        "mhLamp . mhEndC mhPathC mhPathD mhPathC mhPathD mhPathC mhPathD mhPathC mhPathD mhPathC mhPathD mhEndD . mhLamp",
        "mhPillar . mhCaseA mhCaseB . . . . mhShipA mhShipB mhShipC mhShipD . . . mhRaven",
        "mhSkirt . mhCaseC mhCaseD . . . . mhShipE mhShipF mhShipG mhShipH . . . mhSkirt",
        "mhPillar . mhShade mhShade . . dlSetteeA dlSetteeB mhShade mhShade mhShade mhShade . . . mhPillar",
        "mhLamp . . . . . dlCabinetA dlCabinetB . . . . . . . mhLamp",
        "mhPost . . . . . mhShade mhShade . . . . mhDownA mhDownB . mhPost",
        "mhCornerL mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhDownC mhDownD mhLip mhCornerR",
    ],
};

// At the top of the last flight the toy is visible beyond the frayed rug.
// Leave a free square east of the hull for the apparition.
const ATTIC: Plan = Plan {
    bank: "house",
    width: 7,
    exit: (4, 9),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // rafters
        0x06, 0x0a, 0x0f, 0x0f, 0x0f, 0x0a, 0x07, // crib, toys
        0x06, 0x0f, 0x0f, 0x0a, 0x0f, 0x0f, 0x07, // luminous boat
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, // trunks
        0x06, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, 0x07, // gallery stairs
    ],
    palette: "manorDusk",
    floor: ["mhScuff", "mhDust"],
    drawing: &[
        "mhWeb mhBeamL mhCornice mhRaven mhBeamR mhCornice mhPaneA mhPaneB mhCornice mhBeamL mhCornice mhCornice mhBeamR mhWeb",
        "mhPillar mhPillar displayloon displayboat mhPillar mhSkirt mhPaneC mhPaneD mhSkirt mhPillar displaytrain displaybell mhPillar mhPillar",
        "mhBeamL mhShade mhCribA mhCribB mhShade mhShade mhGlowA mhGlowB mhShade mhShade mhHorseA mhHorseB mhShade mhBeamR",
        "mhSkirt . mhCribC mhCribD . . mhGlowC mhGlowD . . mhHorseC mhHorseD . mhSkirt",
        "mhPillar . mhShade mhShade . . mhBoatA mhBoatB . . mhShade mhShade . mhPillar",
        "mhLamp . . . . . mhBoatC mhBoatD . . . . . mhWeb",
        "mhPillar mhWeb . . mhWornA mhWornB mhWornC mhWornD . . . . dlCargoA dlCargoB",
        "mhSkirt travelChest . . mhWornE mhWornF mhWornG mhWornH . . . . travelChest mhSkirt",
        "mhPost mhShade . . mhDownA mhDownB . . . . . . mhShade mhPost",
        "mhCornerL mhLip mhLip mhLip mhDownC mhDownD mhLip mhLip mhLip mhLip mhLip mhLip mhLip mhCornerR",
    ],
};
