//! Current's investigation can start on either shore. Follow the witnesses
//! the officer still needs, even when the player already proved the forgery.

use std::collections::BTreeSet;

use crystal_assets::northstar_friend::CURRENT;

use super::Landscape::{City, Farm, Harbor, Pines, Rail, Stars};
use super::{Entry, TRIPS, Trip, dispatch, first_steps, note, trail};

const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";
const ELLIS: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";

pub(super) fn enabled(pack: &str) -> bool {
    pack.split('+').any(|id| id == CURRENT)
}

pub(super) fn lead(flags: &BTreeSet<String>, badges: &[bool; 8], pack: &str) -> Entry {
    let has = |event: &str| flags.contains(event);
    if has("EVENT_MN_LEAGUE_RUN_ACTIVE") || has(TITLE) {
        return trail(flags, badges, true);
    }
    // Earlier saves could finish the intake without ever opening the cell.
    if has(RESTORED) && !has(ELLIS) {
        return rescue(flags);
    }
    if !has(RESTORED) && has("EVENT_MN_LIGHTHOUSE_SIGNAL") {
        if !has("EVENT_MN_SURVEY_CHIEF_DEFEATED") {
            return note(
                Harbor,
                "IVY NEEDS HELP",
                [
                    "ROUTE 11 TO GRAND MARAIS",
                    "THEN 12 TO THE BOUNDARY",
                    "WATERS SURVEY SHELTER.",
                    "BATTLE HALE INSIDE.",
                ],
            );
        }
        if !has("EVENT_MN_ARC_LINK_SENT") {
            return note(
                Harbor,
                "RESCUE BOAT",
                [
                    "TALK TO THE ASSISTANT",
                    "AT THE TOP LEFT OF THE",
                    "SURVEY SHELTER. THEY",
                    "WILL CALL THE BOAT.",
                ],
            );
        }
        if !has("EVENT_MN_REED_BOUNDARY_DEFEATED") {
            return note(
                Harbor,
                "THE INTAKE",
                [
                    "THE BOAT CAN'T LAND.",
                    "TAKE THE OPEN HATCH AT",
                    "THE SHELTER'S LOWER",
                    "RIGHT. BATTLE REED.",
                ],
            );
        }
    }
    if [
        RESTORED,
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
        "EVENT_MN_DEPOT_CLEARED",
        "EVENT_MN_MINE_INSTRUMENT_RECOVERED",
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
        "EVENT_MN_HEADWATERS_REPORT",
    ]
    .into_iter()
    .any(has)
    {
        return trail(flags, badges, true);
    }
    if !has("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") {
        return first_steps(flags, badges);
    }
    if !badges[0] || !badges[1] {
        // Leave Josie's field test on top of the first badge instructions.
        if !badges[0] && super::friend::field_test_due(flags, badges, pack) {
            return super::friend::assignment(flags);
        }
        return first_steps(flags, badges);
    }
    if !has(ELLIS) {
        return rescue(flags);
    }
    if !has("EVENT_MN_DISPATCH_NOTE") {
        return dispatch(flags, true);
    }
    if !has("EVENT_MN_COURIER_DEFEATED") {
        return note(
            City,
            "THE RING STAMP",
            [
                "TAKE ROUTE 4 FROM",
                "MINNEAPOLIS TO ST. PAUL.",
                "SHOW ELLIS'S SKETCH TO",
                "UNION DEPOT'S COURIER.",
            ],
        );
    }
    if !has("EVENT_MN_REED_STPAUL_DEFEATED") {
        return note(
            City,
            "UNION DEPOT",
            [
                "REED IS BLOCKING MINA'S",
                "DESK AT UNION DEPOT IN",
                "ST. PAUL. TALK TO MINA",
                "TO CHALLENGE HIM.",
            ],
        );
    }
    if !has("EVENT_MN_DEEP_BORE_MANIFEST_READ") {
        return note(
            City,
            "MINA'S DATE",
            [
                "ASK MINA AT UNION DEPOT",
                "IN ST. PAUL FOR THE DATE",
                "THE MINE FLOODED. TAKE",
                "THE NOTE SHE OFFERS.",
            ],
        );
    }
    if !has("EVENT_MN_REED_WORKER_RELEASED") {
        return note(
            Rail,
            "WHO WAS ON THE LIFT?",
            [
                "FROM MINNEAPOLIS TAKE",
                "ROUTE 5 TO ST. CLOUD.",
                "STAND WITH SERA WEST",
                "OF THE STATION.",
            ],
        );
    }
    if has("EVENT_MN_SURVEY_PROVEN") {
        return note(
            Pines,
            "THE LAST SIGNATURE",
            [
                "RETURN TO BEMIDJI.",
                "SHOW MINA'S DATE TO",
                "THE FIELD OFFICER FOR",
                "A SIGNED REPORT.",
            ],
        );
    }
    if has("EVENT_MN_HEADWATERS_READING") {
        return note(
            Pines,
            "TWO LAKES",
            if has("EVENT_MN_PRAIRIE_NOTEBOOK") {
                [
                    "SHOW THE BEMIDJI FIELD",
                    "OFFICER YOUR ITASCA",
                    "MARKS. USE THE MANKATO",
                    "COPY TO CHECK THE INK.",
                ]
            } else {
                [
                    "SHOW THE BEMIDJI FIELD",
                    "OFFICER YOUR ITASCA",
                    "MARKS. COMPARE THE TWO",
                    "REPORTS OR ASK FOR HELP.",
                ]
            },
        );
    }
    if has("EVENT_MN_BRAINERD_REPORT") {
        note(
            Pines,
            "AT THE HEADWATERS",
            [
                "FROM BEMIDJI TAKE ROUTE",
                "14 WEST TO LAKE ITASCA.",
                "CHECK THE GAUGE OR ASK",
                "FOR THE WATER READINGS.",
            ],
        )
    } else {
        note(
            Pines,
            "TWO REPORTS",
            [
                "ROUTE 6 TO BRAINERD.",
                "AT THE FISHING PIER,",
                "ASK THE RANGER WHEN",
                "THE LAKE DROPPED.",
            ],
        )
    }
}

fn rescue(flags: &BTreeSet<String>) -> Entry {
    if [
        "EVENT_MN_REED_JOINED_ICE",
        "EVENT_MN_ICE_HQ_CARD_RECEIVED",
        "EVENT_MN_ICE_CARGO_FEED_OFF",
        "EVENT_MN_ICE_HOLDING_POWER_OFF",
    ]
    .into_iter()
    .any(|event| flags.contains(event))
    {
        dispatch(flags, true)
    } else {
        note(
            City,
            "WHERE IS ELLIS?",
            [
                "ROUTE 3 NORTH OF MANKATO",
                "LEADS TO MINNEAPOLIS.",
                "LOOK FOR ELLIS INSIDE",
                "RAIL DISPATCH.",
            ],
        )
    }
}

pub(super) fn radio_closed(flags: &BTreeSet<String>) -> bool {
    flags.contains("EVENT_MN_DRILL_STOPPED") || flags.contains(RESTORED)
}

pub(super) fn radio(flags: &BTreeSet<String>) -> [&'static str; 4] {
    if flags.contains("EVENT_MN_SERA_RADIO_REPORTED") {
        [
            "THE CLERK WARNED NELL.",
            "SERA HEARD HER REPLY.",
            "THE CREW WILL TAKE THE",
            "LADDER PAST THE LIFT.",
        ]
    } else if radio_closed(flags) {
        [
            "THE DRILL HAS STOPPED.",
            "FINN IS SAFE. SERA IS",
            "OUTSIDE THE STATION",
            "IN ST. CLOUD.",
        ]
    } else if flags.contains("EVENT_MN_SERA_RADIO_SENT") {
        [
            "NELL ANSWERED. VISIT",
            "ST. CLOUD STATION. TALK",
            "TO SERA OUTSIDE OR THE",
            "CLERK INSIDE.",
        ]
    } else if flags.contains("EVENT_MN_REED_WORKER_RELEASED") {
        [
            "AT ST. CLOUD STATION,",
            "TALK TO SERA OUTSIDE OR",
            "THE CLERK INSIDE. THEY",
            "WILL WARN NELL.",
        ]
    } else if flags.contains("EVENT_MN_REED_STPAUL_DEFEATED") {
        [
            "STAND WITH SERA WEST OF",
            "ST. CLOUD STATION. THE",
            "CLERK WILL WARN NELL",
            "ABOUT THE JAMMED LIFT.",
        ]
    } else {
        [
            "FIRST FACE REED AT",
            "ST. PAUL'S UNION DEPOT.",
            "THEN FIND SERA WEST OF",
            "ST. CLOUD STATION.",
        ]
    }
}

const TRIPS_CURRENT: [fn(&BTreeSet<String>) -> Trip; 5] = [garden, loon, mill, casey, derby];

pub(super) fn trip_count(pack: &str) -> usize {
    if enabled(pack) {
        TRIPS.len() + TRIPS_CURRENT.len()
    } else {
        TRIPS.len()
    }
}

pub(super) fn trip(i: usize, flags: &BTreeSet<String>) -> Trip {
    TRIPS_CURRENT[i](flags)
}

pub(super) fn recommend(pack: &str, flags: &BTreeSet<String>, badges: &[bool; 8]) -> Option<usize> {
    if !enabled(pack) {
        return None;
    }
    let has = |flag: &str| flags.contains(flag);
    let restored = has(RESTORED);
    let active = [
        (has("EVENT_MN_PRAIRIE_SAND") || has("EVENT_MN_PRAIRIE_MUD") || (badges[0] && !badges[1]))
            && (!has("EVENT_MN_PRAIRIE_SEED") || restored),
        has("EVENT_MN_LOON_NORTH") || has("EVENT_MN_LOON_ISLAND") || (badges[5] && !badges[6]),
        (has("EVENT_MN_MILL_WEST") || has("EVENT_MN_MILL_EAST") || has("EVENT_MN_DEPOT_CLEARED"))
            && (!has("EVENT_MN_MILL_COAT") || restored),
        has(TITLE),
        has("EVENT_MN_LAKE_DERBY") && (!has("EVENT_MN_LAKE_PRIZE") || restored),
    ];
    // A celebration or a pending catch takes priority over revisits.
    (0..TRIPS_CURRENT.len())
        .rev()
        .find(|&i| active[i] && !trip(i, flags).flag.is_some_and(has))
        .map(|i| TRIPS.len() + i)
}

fn garden(flags: &BTreeSet<String>) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if !has("EVENT_MN_PRAIRIE_SAND") {
        [
            "IN MANKATO, FIND KIT'S",
            "LAB WEST OF THE GARDEN.",
            "WATER THE TRAY LEFT OF",
            "THE FRONT DOOR.",
        ]
    } else if !has("EVENT_MN_PRAIRIE_MUD") {
        [
            "IN MANKATO'S LAB, FEEL",
            "THE SOIL IN THE TRAY",
            "RIGHT OF THE DOOR. DOES",
            "IT HOLD WATER?",
        ]
    } else if !has("EVENT_MN_PRAIRIE_STUDY") {
        [
            "KIT MIXED UP THE TAGS.",
            "GO TO THE MANKATO LAB.",
            "TELL KIT WHICH FLOWER",
            "LIKES DRY GROUND.",
        ]
    } else if !has("EVENT_MN_PRAIRIE_SEED") {
        [
            "MAKE ROOM FOR A MIRACLE",
            "SEED. KIT IS KEEPING IT",
            "FOR YOU AT THE LAB IN",
            "MANKATO.",
        ]
    } else if !has(RESTORED) {
        [
            "THE DITCH IS STILL DRY.",
            "STOP THE PUMPS IN THE",
            "BOUNDARY WATERS. THEN",
            "RETURN TO MANKATO.",
        ]
    } else if !has("EVENT_MN_PRAIRIE_BLOOM") {
        [
            "THE DITCH IS WET AGAIN.",
            "CHECK THE SIGN SOUTH OF",
            "MANKATO'S PRAIRIE LAB.",
            "PLANT BOTH POTS.",
        ]
    } else if !has("EVENT_MN_PRAIRIE_STONE") {
        [
            "FREE AN ITEM SLOT. CHECK",
            "THE SIGN SOUTH OF THE",
            "MANKATO LAB TO PICK UP",
            "YOUR SUN STONE.",
        ]
    } else {
        [
            "THE GARDEN IS IN BLOOM.",
            "KIT AND THE GARDENER",
            "ARE COUNTING BEES IN",
            "MANKATO AGAIN.",
        ]
    };
    Trip {
        view: Farm,
        title: "THE PRAIRIE LAB",
        flag: Some(if has("EVENT_MN_PRAIRIE_SEED") {
            "EVENT_MN_PRAIRIE_STONE"
        } else {
            "EVENT_MN_PRAIRIE_SEED"
        }),
        clues,
    }
}

fn loon(flags: &BTreeSet<String>) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if !has("EVENT_MN_LOON_NORTH") {
        [
            "ASK ELLE AT LEECH LAKE",
            "PIER. TAKE A CANOE TO",
            "THE FAR NORTH BANK.",
            "LISTEN TO LOOBIT.",
        ]
    } else if !has("EVENT_MN_LOON_ISLAND") {
        [
            "FROM THE NORTH BANK, GO",
            "SOUTH TO THE ISLAND IN",
            "LEECH LAKE. CHECK THE",
            "ROCK ABOVE THE LEDGE.",
        ]
    } else if !has("EVENT_MN_LOON_RETURN") {
        [
            "YOU HEARD TWO CRIES.",
            "HOW MANY LOOBIT? TELL",
            "ELLE AT THE PIER ON",
            "LEECH LAKE.",
        ]
    } else if !has("EVENT_MN_LOON_CHARM") {
        [
            "FREE AN ITEM SLOT FOR",
            "MYSTIC WATER. ELLE HAS",
            "IT FOR YOU AT THE PIER",
            "ON LEECH LAKE.",
        ]
    } else {
        [
            "ONE LOOBIT AND AN ECHO.",
            "EVEN THE COUGH CAME",
            "BACK. TRY A WHISPER AT",
            "THE ISLAND ROCK.",
        ]
    };
    Trip {
        view: Pines,
        title: "LEECH LAKE LOOBIT",
        flag: Some("EVENT_MN_LOON_CHARM"),
        clues,
    }
}

fn mill(flags: &BTreeSet<String>) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if !has("EVENT_MN_MILL_WEST") {
        [
            "ASK MIRI AT THE GRAND",
            "RAPIDS DEPOT ABOUT THE",
            "BELL. GO WEST THEN NORTH",
            "PAST THE CENTER.",
        ]
    } else if !has("EVENT_MN_MILL_EAST") {
        [
            "FROM GRAND RAPIDS DEPOT",
            "GO EAST, THEN NORTH.",
            "LOOK FOR TRACKS NEAR",
            "MIRI'S FLOUR SACK.",
        ]
    } else if !has("EVENT_MN_MILL_BELL") {
        [
            "FLOUR ON THE ROPE AND",
            "TRACKS BY THE SACK.",
            "TELL MIRI AT THE DEPOT",
            "WHO RINGS THE BELL.",
        ]
    } else if !has("EVENT_MN_MILL_COAT") {
        [
            "MAKE ROOM FOR A METAL",
            "COAT. TALK TO MIRI BY",
            "THE SURVEY DEPOT IN",
            "GRAND RAPIDS.",
        ]
    } else if !has(RESTORED) {
        [
            "OATLET RINGS FOR FOOD.",
            "COME BACK TO THE BELL",
            "IN GRAND RAPIDS WHEN THE",
            "WATER IS FLOWING AGAIN.",
        ]
    } else if !has("EVENT_MN_MILL_HOME") {
        [
            "FINN IS HOME. MEET HIM",
            "AT THE MILL BELL ON THE",
            "WEST TRAIL IN GRAND",
            "RAPIDS. TAKE THE ROPE.",
        ]
    } else {
        [
            "TWO RINGS MEAN EVERYONE",
            "IS HOME. BACK IN GRAND",
            "RAPIDS, ASK FINN HOW",
            "SUPPER WENT.",
        ]
    };
    Trip {
        view: Rail,
        title: "THE MILL BELL",
        flag: Some(if has("EVENT_MN_MILL_COAT") {
            "EVENT_MN_MILL_HOME"
        } else {
            "EVENT_MN_MILL_COAT"
        }),
        clues,
    }
}

fn casey(flags: &BTreeSet<String>) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if has("EVENT_MN_ELY_CHEER") {
        [
            "ELY CHEERED FOR YOU!",
            "FIND CASEY BESIDE",
            "GREYTAG IN TOWN FOR",
            "ANOTHER CHEER.",
        ]
    } else if has(TITLE) {
        [
            "YOU WON THE TITLE!",
            "TALK TO CASEY BESIDE",
            "GREYTAG IN ELY. WHO IS",
            "YOUR FIRST LAP FOR?",
        ]
    } else if has(RESTORED) || has("EVENT_MN_CASEY_HORN") {
        [
            "CASEY'S NEXT STOP IS",
            "THE LEAGUE IN ELY.",
            "BRING ALL EIGHT BADGES",
            "AFTER THE WATER RETURNS.",
        ]
    } else if has("EVENT_MN_GYM_7_DEFEATED") {
        if has("EVENT_MN_GRAND_MARAIS_SIGNAL") {
            [
                "THE LIGHT IS ON! JOIN",
                "CASEY AT THE HARBOR IN",
                "GRAND MARAIS. WHISTLE",
                "BACK TO THE BOAT.",
            ]
        } else {
            [
                "ASK GALE AT THE GRAND",
                "MARAIS FIELD STATION.",
                "FIX THE LIGHT AND MEET",
                "CASEY AT THE HARBOR.",
            ]
        }
    } else if has("EVENT_MN_CASEY_PIER") {
        [
            "THE LINE IS TIED.",
            "AFTER BADGE SEVEN, LOOK",
            "FOR CASEY AT THE HARBOR",
            "IN GRAND MARAIS.",
        ]
    } else if has("EVENT_MN_GYM_4_DEFEATED") {
        [
            "CASEY NEEDS A HAND WITH",
            "A LINE. FIND THE PIER",
            "BY THE RANGER IN",
            "BRAINERD.",
        ]
    } else if has("EVENT_MN_CASEY_HILL") {
        [
            "AFTER BADGE FOUR, FIND",
            "CASEY AT THE BRAINERD",
            "PIER. LOOK NEAR THE",
            "RANGER.",
        ]
    } else {
        [
            "BEFORE BADGE FOUR, JOIN",
            "CASEY AND GREYTAG ON",
            "THE HILL BY THE COACH",
            "IN MANKATO.",
        ]
    };
    Trip {
        view: Stars,
        title: "CASEY ON THE ROAD",
        flag: Some("EVENT_MN_ELY_CHEER"),
        clues,
    }
}

fn derby(flags: &BTreeSet<String>) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if has("EVENT_MN_LAKE_RIBBON") {
        [
            "THREE CATCHES ON MILLE",
            "LACS. DOT AT THE DOCK",
            "GAVE YOU A KING'S ROCK.",
            "EVEN LATCHUSK BIT!",
        ]
    } else if !has("EVENT_MN_LAKE_DERBY") {
        [
            "TALK TO DOT ON THE DOCK",
            "AT MILLE LACS BEFORE",
            "YOU CAST. DOT COUNTS",
            "BITES, EVEN LOST FISH.",
        ]
    } else if !has("EVENT_MN_LAKE_KEYPOUT") {
        [
            "GET A GOOD ROD FROM",
            "THE ROUTE 18 RANGER.",
            "TRY FOR KEYPOUT AT",
            "MILLE LACS AT NIGHT.",
        ]
    } else if !has("EVENT_MN_LAKE_CRAPPELLER") {
        [
            "THE ROUTE 6 GURU HAS",
            "A SUPER ROD. USE IT AT",
            "MILLE LACS TO HOOK",
            "CRAPPELLER.",
        ]
    } else if !has("EVENT_MN_LAKE_PRIZE") {
        [
            "YOU HOOKED BOTH FISH.",
            "MAKE ROOM FOR MYSTIC",
            "WATER. SEE DOT ON",
            "THE MILLE LACS DOCK.",
        ]
    } else if !has(RESTORED) {
        [
            "RETURN TO MILLE LACS",
            "AFTER THE WATER RISES.",
            "DOT HAS ONE MORE",
            "FISH FOR YOU TO FIND.",
        ]
    } else if !has("EVENT_MN_LAKE_LATCHUSK") {
        [
            "CAST AT MILLE LACS AT",
            "NIGHT. USE THE SUPER",
            "ROD TO HOOK LATCHUSK.",
            "REPORT TO DOT.",
        ]
    } else {
        [
            "LATCHUSK BIT! FREE AN",
            "ITEM SLOT AND RETURN TO",
            "DOT AT MILLE LACS",
            "FOR A KING'S ROCK.",
        ]
    };
    Trip {
        view: Harbor,
        title: "MILLE LACS DERBY",
        flag: Some("EVENT_MN_LAKE_RIBBON"),
        clues,
    }
}
