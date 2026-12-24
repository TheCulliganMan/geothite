//! Walking squares. Home order fixes group 68 IDs 49–58 and warp pairs
//! 77–96. People are appended after the installed actors in each room.

pub(super) type Tile = (u16, u16);
pub(super) type Resident = (Tile, &'static str, &'static str, &'static str);

pub(super) struct Home {
    pub name: &'static str,
    pub constant: &'static str,
    pub door: Tile,
    pub people: &'static [Resident],
    pub fixture: (Tile, &'static str),
}

pub(super) const HOMES: &[Home] = &[
    Home {
        name: "MnDuluthWeaverHome",
        constant: "MN_DULUTH_WEAVER_HOME",
        door: (19, 23),
        people: &[((4, 3), "GRANNY", "LEFT", "MN_DL_WEAVER")],
        fixture: ((2, 3), "MN_DL_LOOM"),
    },
    Home {
        name: "MnDuluthPrintFlat",
        constant: "MN_DULUTH_PRINT_FLAT",
        door: (25, 23),
        people: &[((3, 2), "SUPER_NERD", "DOWN", "MN_DL_PRINTMAKER")],
        fixture: ((5, 3), "MN_DL_PRINT"),
    },
    Home {
        name: "MnDuluthOrchardHouse",
        constant: "MN_DULUTH_ORCHARD_HOUSE",
        door: (119, 9),
        people: &[
            ((5, 3), "POKEFAN_F", "RIGHT", "MN_DL_GROWER"),
            ((8, 4), "TWIN", "DOWN", "MN_DL_PICKER"),
        ],
        fixture: ((10, 5), "MN_DL_PRESERVES"),
    },
    Home {
        name: "MnDuluthLakeviewFlat",
        constant: "MN_DULUTH_LAKEVIEW_FLAT",
        door: (97, 23),
        people: &[((6, 3), "SCIENTIST", "RIGHT", "MN_DL_GEOLOGIST")],
        fixture: ((8, 3), "MN_DL_AGATES"),
    },
    Home {
        name: "MnDuluthPilotHouse",
        constant: "MN_DULUTH_PILOT_HOUSE",
        door: (87, 77),
        people: &[((3, 4), "SAILOR", "RIGHT", "MN_DL_PILOT")],
        fixture: ((4, 5), "MN_DL_CHART"),
    },
    Home {
        name: "MnDuluthBicycleHouse",
        constant: "MN_DULUTH_BICYCLE_HOUSE",
        door: (3, 43),
        people: &[((6, 3), "COOLTRAINER_F", "DOWN", "MN_DL_CYCLIST")],
        fixture: ((8, 5), "MN_DL_BICYCLE"),
    },
    Home {
        name: "MnDuluthClockmakerHome",
        constant: "MN_DULUTH_CLOCKMAKER_HOME",
        door: (67, 39),
        people: &[((4, 4), "GRAMPS", "LEFT", "MN_DL_CLOCKMAKER")],
        fixture: ((2, 5), "MN_DL_GEARS"),
    },
    Home {
        name: "MnDuluthRailFlat",
        constant: "MN_DULUTH_RAIL_FLAT",
        door: (19, 55),
        people: &[((4, 5), "GAMEBOY_KID", "LEFT", "MN_DL_MODEL_BUILDER")],
        fixture: ((2, 5), "MN_DL_MODEL_TRAIN"),
    },
    Home {
        name: "MnDuluthMusicHouse",
        constant: "MN_DULUTH_MUSIC_HOUSE",
        door: (75, 31),
        people: &[
            ((7, 3), "BEAUTY", "RIGHT", "MN_DL_PIANIST"),
            ((4, 6), "YOUNGSTER", "UP", "MN_DL_DUET"),
        ],
        fixture: ((9, 3), "MN_DL_PIANO"),
    },
    Home {
        name: "MnDuluthGlassHouse",
        constant: "MN_DULUTH_GLASS_HOUSE",
        door: (113, 35),
        people: &[
            ((8, 5), "TEACHER", "LEFT", "MN_DL_GLAZIER"),
            ((3, 4), "LASS", "RIGHT", "MN_DL_APPRENTICE"),
        ],
        fixture: ((5, 5), "MN_DL_GLASS"),
    },
];

// Each outdoor resident stands on newly opened ground beside an existing
// street, never on an old save square, an approach trigger or a scene walk.
pub(super) const OUTSIDE: &[Resident] = &[
    ((22, 23), "LASS", "DOWN", "MN_DL_SCARF"),
    ((30, 31), "BLACK_BELT", "DOWN", "MN_DL_ORE"),
    ((32, 53), "POKEFAN_M", "LEFT", "MN_DL_FOREMAN"),
    ((92, 35), "COOLTRAINER_M", "LEFT", "MN_DL_MAGNET"),
    ((110, 25), "RECEPTIONIST", "LEFT", "MN_DL_MEDIC"),
    ((112, 63), "FISHER", "LEFT", "MN_DL_ANGLER"),
    ((108, 77), "GENTLEMAN", "LEFT", "MN_DL_ON_THE_POINT"),
    ((121, 12), "GRANNY", "UP", "MN_DL_APPLE_PIE"),
    ((95, 29), "BUG_CATCHER", "RIGHT", "MN_DL_LAKEWALK"),
    ((75, 36), "TWIN", "RIGHT", "MN_DL_CHOIR"),
    ((45, 51), "SAILOR", "DOWN", "MN_DL_WHISTLE"),
    ((15, 9), "ROCKER", "DOWN", "MN_DL_CLAY"),
];

pub(super) const PARKS: &[Resident] = &[
    ((17, 57), "POKEFAN_M", "RIGHT", "MN_DL_RAILFAN"),
    ((110, 37), "LASS", "RIGHT", "MN_DL_JEWEL"),
    ((115, 38), "GRAMPS", "LEFT", "MN_DL_COPPER"),
    ((77, 33), "ROCKER", "LEFT", "MN_DL_WHISTLER"),
    ((69, 41), "GENTLEMAN", "LEFT", "MN_DL_WATCH"),
    ((88, 81), "LASS", "UP", "MN_DL_KITE"),
    ((5, 46), "YOUNGSTER", "RIGHT", "MN_DL_WHEELS"),
    ((99, 25), "FISHER", "LEFT", "MN_DL_FOSSIL"),
    ((51, 53), "GRANNY", "RIGHT", "MN_DL_TULIP"),
    ((81, 57), "POKEFAN_F", "DOWN", "MN_DL_BAY"),
    ((106, 65), "TEACHER", "RIGHT", "MN_DL_SKIPPER"),
    ((103, 66), "TWIN", "RIGHT", "MN_DL_STAR"),
    ((15, 53), "SAILOR", "LEFT", "MN_DL_CABLE"),
    ((102, 83), "SCIENTIST", "LEFT", "MN_DL_SAND"),
    ((85, 41), "COOLTRAINER_F", "LEFT", "MN_DL_FRIEND"),
    ((85, 12), "BLACK_BELT", "RIGHT", "MN_DL_SUITCASE"),
    ((14, 12), "FISHER", "LEFT", "MN_DL_LODGE"),
    ((23, 13), "LASS", "RIGHT", "MN_DL_POTTERY"),
    ((48, 12), "SUPER_NERD", "LEFT", "MN_DL_PAGES"),
    ((81, 9), "COOLTRAINER_M", "DOWN", "MN_DL_PACK"),
    ((105, 12), "SCIENTIST", "LEFT", "MN_DL_WIND"),
    ((63, 32), "TEACHER", "RIGHT", "MN_DL_CLINIC"),
    ((104, 27), "POKEFAN_M", "LEFT", "MN_DL_BURN"),
    ((12, 42), "BLACK_BELT", "RIGHT", "MN_DL_LOADER"),
    ((28, 46), "GRANNY", "LEFT", "MN_DL_TOOL"),
    ((53, 53), "TWIN", "RIGHT", "MN_DL_GARDEN"),
    ((81, 60), "BEAUTY", "LEFT", "MN_DL_SKETCH"),
    ((108, 60), "SAILOR", "DOWN", "MN_DL_COOP"),
    ((91, 80), "FISHER", "LEFT", "MN_DL_BOOTS"),
    ((18, 61), "POKEFAN_F", "LEFT", "MN_DL_GREEN"),
    ((13, 67), "ROCKER", "LEFT", "MN_DL_CARGO"),
    ((18, 71), "LASS", "RIGHT", "MN_DL_SAIL"),
    ((7, 74), "GRANNY", "LEFT", "MN_DL_WAKE"),
    ((18, 78), "GENTLEMAN", "LEFT", "MN_DL_TACKLE"),
    ((14, 84), "YOUNGSTER", "RIGHT", "MN_DL_SHORE"),
];

// Clockwise sidewalk circuits, anchored at the upper left corner.
pub(super) const WALKS: &[(Resident, Tile)] = &[
    (((9, 12), "POKEFAN_F", "RIGHT", "MN_DL_HIKER"), (3, 1)),
    (((42, 12), "LASS", "RIGHT", "MN_DL_RETURN_BOOK"), (4, 1)),
    (((76, 12), "YOUNGSTER", "RIGHT", "MN_DL_GUEST"), (4, 1)),
    (((99, 29), "GENTLEMAN", "RIGHT", "MN_DL_RECOVERY"), (3, 1)),
    (
        ((114, 42), "COOLTRAINER_F", "RIGHT", "MN_DL_RUNNER"),
        (3, 1),
    ),
    (((11, 59), "SUPER_NERD", "RIGHT", "MN_DL_INSPECTOR"), (4, 1)),
    (((10, 69), "SAILOR", "DOWN", "MN_DL_COURIER"), (1, 3)),
    (((94, 79), "BUG_CATCHER", "RIGHT", "MN_DL_SHELLS"), (3, 1)),
];

pub(super) const VISITORS: &[(&str, Resident)] = &[
    (
        "MnDuluthBoatBuilder",
        ((11, 7), "SAILOR", "LEFT", "MN_DL_CANOE"),
    ),
    (
        "MnDuluthHillsideHostel1F",
        ((3, 6), "LASS", "UP", "MN_DL_ROLLS"),
    ),
    (
        "MnDuluthHillsideHostel2F",
        ((9, 7), "GRANNY", "RIGHT", "MN_DL_SWEATER"),
    ),
    (
        "MnDuluthLookoutLodge1F",
        ((4, 8), "POKEFAN_M", "UP", "MN_DL_HORN"),
    ),
    (
        "MnDuluthLookoutLodge2F",
        ((4, 7), "YOUNGSTER", "RIGHT", "MN_DL_SKYLINE"),
    ),
    (
        "MnDuluthReadingHall2F",
        ((3, 7), "COOLTRAINER_F", "UP", "MN_DL_FOG"),
    ),
    (
        "MnDuluthSailorClub1F",
        ((7, 7), "FISHER", "LEFT", "MN_DL_WAIT"),
    ),
    (
        "MnDuluthSailorClub2F",
        ((6, 7), "GRAMPS", "RIGHT", "MN_DL_CARDS"),
    ),
    (
        "MnDuluthWeatherStudy1F",
        ((5, 8), "SAILOR", "RIGHT", "MN_DL_GALE"),
    ),
    (
        "MnDuluthUnionHall2F",
        ((4, 7), "POKEFAN_F", "RIGHT", "MN_DL_FAMILY"),
    ),
    (
        "MnDuluthMart",
        ((5, 2), "COOLTRAINER_M", "RIGHT", "MN_DL_MART_GUEST"),
    ),
    (
        "MnDuluthCommunityKitchen",
        ((4, 8), "POKEFAN_F", "RIGHT", "MN_DL_DINER"),
    ),
    (
        "MnDuluthMaritimeCoop1F",
        ((10, 4), "GRAMPS", "UP", "MN_DL_CAPTAIN"),
    ),
    (
        "MnDuluthReadingHall1F",
        ((10, 8), "SUPER_NERD", "LEFT", "MN_DL_READER"),
    ),
    (
        "MnDuluthDockSupplies",
        ((6, 4), "FISHING_GURU", "UP", "MN_DL_LURES"),
    ),
];
