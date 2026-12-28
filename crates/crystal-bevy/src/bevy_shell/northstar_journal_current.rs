//! Current's investigation can start on either shore. Follow the witnesses
//! the officer still needs, even when the player already proved the forgery.

use std::collections::BTreeSet;

#[path = "northstar_journal_cinematic.rs"]
mod cinematic;
#[path = "northstar_journal_world_quests_north.rs"]
mod world_quests_north;
#[path = "northstar_journal_world_quests_south.rs"]
mod world_quests_south;
#[path = "northstar_journal_western.rs"]
mod western;

use crystal_assets::northstar_friend::{
    BEACON, BEACON_V1, BEACON_V2, BEACON_V3, BEACON_V4, BEACON_V5, BEACON_V6, CURRENT,
};

use super::Landscape::{City, Farm, Harbor, Pines, Rail, Stars};
use super::{Entry, Road, TRIPS, Town, Trip, dispatch, first_steps, legends, note_at, trail};

const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";
const ELLIS: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";

pub(super) fn enabled(pack: &str) -> bool {
    pack.split('+').any(|id| id == CURRENT)
}

pub(super) fn lead(flags: &BTreeSet<String>, badges: &[bool; 8], pack: &str) -> Entry {
    let has = |event: &str| flags.contains(event);
    if pack
        .split('+')
        .any(|id| id == "northstar-mille-lacs-basin-v1")
    {
        if let Some(entry) = cinematic::lead(flags, badges) {
            return entry;
        }
    }
    if has("EVENT_MN_LEAGUE_RUN_ACTIVE") || has(TITLE) {
        return trail(flags, badges, true);
    }
    // A visit to St. Paul before Mina's call is still an ordinary visit.
    // Earlier saves can already be in the Intake or have finished the raid.
    if pack
        .split('+')
        .any(|id| id == "northstar-mille-lacs-basin-v1")
        && has("EVENT_MN_LIGHTHOUSE_SIGNAL")
        && !has(RESTORED)
        && !has("EVENT_MN_REED_BOUNDARY_DEFEATED")
    {
        let legacy = badges[7]
            || has("EVENT_MN_GYM_8_DEFEATED")
            || has("EVENT_MN_INTAKE_FIRST_SEEN")
            || has("EVENT_MN_BASIN_BACKSTAIR");
        if !legacy && !has("EVENT_MN_RADIO_ICE_CLEAR") {
            if !badges[6] {
                return note_at(
                    Town("BEMIDJI"),
                    Pines,
                    "THE PINE BADGE",
                    [
                        "ORLIS RUNS THE GYM IN",
                        "BEMIDJI. WIN THE PINE",
                        "BADGE BEFORE HEADING",
                        "TO THE NORTH SHORE.",
                    ],
                );
            }
            return broadcast(flags);
        }
        if has("EVENT_MN_ARC_LINK_SENT") {
            if legacy && !has("EVENT_MN_INTAKE_FIRST_SEEN") {
                return note_at(
                    Town("BOUNDARY WATERS"),
                    Harbor,
                    "THE INTAKE",
                    [
                        "THE LANDING IS CLEAR.",
                        "FROM THE FREIGHT LIFT,",
                        "GO NORTHEAST TO THE MOTOR",
                        "AND ON TO THE INTAKE.",
                    ],
                );
            }
            return waterworks(flags);
        }
        if has("EVENT_MN_BASIN_LATCH") {
            return note_at(
                Town("BOUNDARY WATERS"),
                Harbor,
                "THE SHORT PADDLE",
                [
                    "THE ASSISTANT IS HERE.",
                    "SHE POINTS TO THE RACK.",
                    "PULL THE SHORT PADDLE",
                    "TO REVEAL THE STAIRS.",
                ],
            );
        }
        if !legacy && !has("EVENT_MN_SURVEY_CHIEF_DEFEATED") {
            return broadcast(flags);
        }
    }
    if pack
        .split('+')
        .any(|part| part == crystal_assets::northstar_friend::SHORES)
    {
        // The modern Shore Pass leaves Route 11 near Split Rock. Once
        // Norek hands over badge eight, don't send the player back through
        // the older Boundary Waters Route 13 approach.
        if has(RESTORED) && has(ELLIS) && badges.iter().all(|&b| b) {
            return note_at(
                Town("ELY"),
                Stars,
                "ROAD TO ELY",
                [
                    "ROUTE 11 NORTH OF DULUTH.",
                    "SPLIT ROCK: WEST PAST",
                    "CLINIC TO ELY SHORE PASS.",
                    "LEAGUE IN TOWN SQUARE.",
                ],
            );
        }
        if has(RESTORED) && badges[6] && !badges[7] {
            return note_at(
                Town("DULUTH"),
                Harbor,
                "THE BOATS ARE BACK",
                if pack.split('+').any(|part| part == "northstar-mille-lacs-basin-v1") {
                    if has("EVENT_MN_N2_HARBOR_RESTORED_SEEN") {
                        [
                            "NOREK REOPENED THE GYM.",
                            "GYM WEST OF MAIN CENTER.",
                            "WIN THE HARBOR BADGE.",
                            "THEN GO NORTH TO ELY.",
                        ]
                    } else {
                        [
                            "ASK CEDAR TACKLE CLERK.",
                            "NW COUNTER: YES, DULUTH.",
                            "OR FLY TO DULUTH.",
                            "ENGINEER MEETS YOU THERE.",
                        ]
                    }
                } else {
                    [
                        "FLY OR ASK CEDAR CLERK.",
                        "RETURN TO DULUTH FOR",
                        "YOUR HARBOR BADGE.",
                        "THEN HEAD TO ELY.",
                    ]
                },
            );
        }
        if badges[1] && !badges[2] && has(ELLIS) {
            return note_at(
                Town("MINNEAPOLIS"),
                City,
                "THE GREEN LIGHT",
                [
                    "ELLIS OPENED ROUTE 4.",
                    "AVRIN CAN BATTLE NOW.",
                    "THE MINNEAPOLIS GYM",
                    "IS EAST OF DISPATCH.",
                ],
            );
        }
    }
    // Earlier saves could finish the intake without ever opening the cell.
    if has(RESTORED) && !has(ELLIS) {
        return rescue(flags);
    }
    if !has(RESTORED) && has("EVENT_MN_LIGHTHOUSE_SIGNAL") {
        if !has("EVENT_MN_SURVEY_CHIEF_DEFEATED") {
            return note_at(
                Town("BOUNDARY WATERS"),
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
            return note_at(
                Town("BOUNDARY WATERS"),
                Harbor,
                "RESCUE BOAT",
                [
                    "TALK TO THE ASSISTANT",
                    "AT THE TOP LEFT OF THE",
                    "TACKLE SHOP, OR USE ITS",
                    "RADIO TO CALL THE BOAT.",
                ],
            );
        }
        if !has("EVENT_MN_REED_BOUNDARY_DEFEATED") {
            return note_at(
                Town("BOUNDARY WATERS"),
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
        return dispatch(flags);
    }
    if !has("EVENT_MN_COURIER_DEFEATED") {
        return note_at(
            Town("ST PAUL"),
            City,
            "THE RING STAMP",
            [
                "ROUTE 4 EAST TO ST. PAUL.",
                "AT UNION DEPOT IN THE",
                "NORTHWEST, SHOW ELLIS'S",
                "SKETCH TO THE COURIER.",
            ],
        );
    }
    if !has("EVENT_MN_REED_STPAUL_DEFEATED") {
        return note_at(
            Town("ST PAUL"),
            City,
            "UNION DEPOT",
            [
                "ST. PAUL UNION DEPOT.",
                "MINA IS JUST LEFT OF",
                "THE COURIER. TALK TO HER",
                "TO CHALLENGE REED.",
            ],
        );
    }
    if !has("EVENT_MN_DEEP_BORE_MANIFEST_READ") {
        return note_at(
            Town("ST PAUL"),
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
        return note_at(
            Town("ST CLOUD"),
            Rail,
            "WHO WAS ON THE LIFT?",
            [
                "ROUTE 4 W TO MINNEAPOLIS.",
                "ROUTE 5 N TO ST. CLOUD.",
                "SERA MEETS YOU ON ENTRY.",
                "OR WEST OF THE STATION.",
            ],
        );
    }
    if has("EVENT_MN_SURVEY_PROVEN") {
        return note_at(
            Town("BEMIDJI"),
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
        return note_at(
            Town("BEMIDJI"),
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
    if !has("EVENT_MN_BRAINERD_REPORT") && !badges[5] {
        return note_at(
            Town("BRAINERD"),
            Pines,
            "THE LAKE BADGE",
            [
                "THE BRAINERD RANGER",
                "NEEDS THE LAKE BADGE.",
                "FOLLOW THE GYM PAGE",
                "THROUGH SIVREN'S GYM.",
            ],
        );
    }
    if has("EVENT_MN_BRAINERD_REPORT") {
        note_at(
            Town("LAKE ITASCA"),
            Pines,
            "AT THE HEADWATERS",
            [
                "ROUTES 7 AND 8 NORTH TO",
                "BEMIDJI. TAKE ROUTE 14",
                "WEST TO LAKE ITASCA.",
                "READ THE BRIDGE GAUGE.",
            ],
        )
    } else {
        note_at(
            Town("BRAINERD"),
            Pines,
            "TWO REPORTS",
            [
                "ROUTE 6 TO BRAINERD.",
                "AT THE EAST PIER,",
                "ASK THE RANGER WHEN",
                "THE LAKE DROPPED.",
            ],
        )
    }
}

fn broadcast(flags: &BTreeSet<String>) -> Entry {
    let has = |flag: &str| flags.contains(flag);
    if has("EVENT_MN_RADIO_ICE_CLEAR") {
        // Gale's actual arrival scene is the authority on the next
        // rescue leg. Do not send the player back to the pilot after
        // that handoff has already been earned.
        if has("EVENT_MN_N2_GALE_RESCUE_HANDOFF") {
            return note_at(
                Town("BOUNDARY WATERS"),
                Harbor,
                "IVY'S CALL",
                [
                    "NORTH FROM GRAND MARAIS.",
                    "WEST TO ROUTE 12, THEN",
                    "NORTH FORK AT RANGER HUT.",
                    "CEDAR ON EAST LAKE SHORE.",
                ],
            );
        }
        return note_at(
            Town("GRAND MARAIS"),
            Harbor,
            "IVY'S CALL",
            [
                "EXIT UNION DEPOT. PILOT",
                "WAITS JUST WEST OF DOOR.",
                "SAY YES TO GRAND MARAIS.",
                "GALE MEETS YOU ON ENTRY.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_BELL") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "GO LIVE",
            [
                "BELL LOST. KEEPER WAITS.",
                "B8 MIC NORTH OF BELL.",
                "FACE IT FROM BELOW, A.",
                "ANSWER YES TO GO LIVE.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_TRAIN") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "ACROSS THE TRACKS",
            [
                "CROSS TRACK, THEN TAKE",
                "NORTH PLATFORM EAST TO",
                "NE B7. WEST UPLINK'S",
                "B8 STAIR IS NORTH-CENTER.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_TOKEN") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE TRAIN TOKEN",
            [
                "SE LIFT E BACK TO B6.",
                "LOWER SHORTCUT TO SW",
                "B5 STAIR. HEAD EAST TO",
                "RED SLOT, SOUTH PLATFORM.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_FEED") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE MAIL YARD",
            [
                "SW STUDIO STAIR TO B4.",
                "NE MAIL YARD STAIR: B5.",
                "WEST TO B6; TAKE LIFT E.",
                "MOSS HAS TOKEN, EAST B7.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_TUNED") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE RECORDER",
            [
                "JOSIE CAN HEAR YOU.",
                "NE STUDIO: RED REC TAG.",
                "FACE RECORDER FROM BELOW.",
                "PRESS A, YES TO SEND.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_SECOND") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE LAKE LINE",
            [
                "MIDDLE AND RIGHT ARE ON.",
                "TURN THE LEFT SWITCH.",
                "THEN USE THE RECORDER",
                "AT THE BACK OF STUDIO.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_FIRST") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "SILENT TAPE",
            [
                "THE MIDDLE IS ON.",
                "USE THE RIGHT SWITCH.",
                "THEN THE LEFT SWITCH",
                "AT THE STUDIO BOOTH.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_TECH") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE THREE DECKS",
            [
                "TOVA IS OUT OF THE WAY.",
                "USE MIDDLE, THEN RIGHT,",
                "THEN LEFT. THE KEEPER",
                "IS ON THE RECORDER.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_GUARD") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE WEST STAIRS",
            [
                "DAX IS OUT OF THE WAY.",
                "A CABLE RUNS FROM THE",
                "EAST SHUTTER TO THE",
                "STUDIO ON THE WEST.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_POWER") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "UNION RADIO",
            [
                "THE STUDIO LAMP IS ON.",
                "B2 NORTH-CENTER STAIR",
                "TO B3 VAULT. USE THE",
                "NORTH B4 STUDIO STAIR.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_ROOK") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE BREAKER",
            [
                "ROOK'S GONE. STAND",
                "WHERE HE STOOD IN B2.",
                "FACE NORTH AT BREAKER.",
                "PRESS A AND ANSWER YES.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_PASS") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "THE CREW PASS",
            [
                "THE PASS OPENS B1'S",
                "SOUTHEAST RED SHUTTER.",
                "LIFT C TO EAST B2.",
                "BATTLE ROOK BY BREAKER.",
            ],
        );
    }
    if has("EVENT_MN_RADIO_ICE_ALERT") {
        return note_at(
            Town("ST PAUL"),
            Rail,
            "ST. PAUL UNION DEPOT",
            [
                "JOSIE: MARAIS CENTER RIDE",
                "DEPOT WEST STAIRS TO B1.",
                "NW STAIR, LIFT A THEN B.",
                "BEAT PAX FOR CREW PASS.",
            ],
        );
    }
    note_at(
        Town("GRAND MARAIS"),
        Harbor,
        "THE NORTH SHORE",
        [
            "IVY CALLED FROM THE",
            "BOUNDARY WATERS. FOLLOW",
            "ROUTE 11 FROM DULUTH",
            "TO GRAND MARAIS.",
        ],
    )
}

fn waterworks(flags: &BTreeSet<String>) -> Entry {
    let has = |flag: &str| flags.contains(flag);
    if has("EVENT_MN_INTAKE_FIRST_SEEN") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "AT THE CONTROLS",
            [
                "REED IS GUARDING THE",
                "DRILL SWITCH. FIND HIM",
                "NORTH OF THE CONTROLS",
                "IN THE INTAKE.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_FOREMAN") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE INTAKE",
            [
                "RUSK CALLED TO REED.",
                "TAKE THE NORTH STAIRS",
                "PAST THE MOTOR. LISTEN",
                "FOR IVY AT THE INTAKE.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_LAKE") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "BACK TO THE MOTOR",
            [
                "LAKE FEED RESTORED.",
                "USE LAKE PANEL AGAIN.",
                "TAKE B1 SERVICE LIFT.",
                "DEFEAT RUSK BY MOTOR.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_REEDBED") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "CLEAR WATER",
            [
                "GO SOUTH ON WEST PATH.",
                "CROSS NORTH OF VALE'S",
                "LOCK BRIDGE, THEN NORTH",
                "ON EAST WALK TO LAKE.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_KEEPER") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE OLD MARSH",
            [
                "VALE LEFT THE GATES OPEN.",
                "THE WATER IS STILL BROWN.",
                "USE THE REEDS SWITCH.",
                "THEN USE LAKE SWITCH.",
            ],
        );
    }
    let west = has("EVENT_MN_BASIN_WEST");
    let east = has("EVENT_MN_BASIN_EAST");
    if west && east {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE CENTER BRIDGE",
            [
                "BOTH FLOATS ARE UP.",
                "NEW WALKWAY BACK TO FORK.",
                "CROSS NORTH CENTER SPAN.",
                "BATTLE VALE AT THE LOCKS.",
            ],
        );
    }
    if west || east {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE OTHER CREEK",
            [
                "THE NEW WALKWAY LEADS",
                "BACK TO THE FORK.",
                if west {
                    "EAST FLOAT STILL LOW."
                } else {
                    "WEST FLOAT STILL LOW."
                },
                if west {
                    "FIND THE FISH LADDER."
                } else {
                    "FIND THE BRASS WHEEL."
                },
            ],
        );
    }
    if has("EVENT_MN_BASIN_EVAC") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE MOTOR GATE",
            [
                "NE LIFT TO B1 LANDING.",
                "FORK WEST OF THE MOTOR.",
                "WEST WHEEL, EAST LADDER.",
                "RAISE BOTH FLOATS.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_PONTOON") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE NORTH PIER",
            [
                "PONTOON AFLOAT. FOLLOW",
                "IT NORTH TO THE PILOT.",
                "SPEAK BEFORE THE NE LIFT.",
                "HE OPENS THE B1 BRIDGES.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_DRAINED") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE DOCKS",
            [
                "THE WALKWAY IS DRY.",
                "CROSS EAST TO THE DOCKS.",
                "4: USE WINCH BY",
                "THE PONTOON.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_POWER") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE DRAIN",
            [
                "THE SUBSTATION IS ON.",
                "CROSS TO THE DAM.",
                "3: USE DRAIN BESIDE",
                "THE FLOODED WALKWAY.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_ISOLATED") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE WEST LAMP",
            [
                "THE EAST LAMP WENT DARK.",
                "2: W START IN THE WEST",
                "SWITCH BAY. THE DRAIN",
                "NEEDS POWER TO OPEN.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_WATCH") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "TWO SWITCHES",
            [
                "WICK LEFT EAST FEED ON.",
                "1: E CUT AT THE EAST",
                "SWITCH. THE WEST START",
                "WON'T WORK WHILE LIVE.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_RESCUE") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE RESERVOIR",
            [
                "BARBELISK SWAM FREE.",
                "NW DAM STAIRS TO B2.",
                "BATTLE WICK FIRST.",
                "THEN USE FOUR CONTROLS.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_DIVERTED") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "SLACK WATER",
            [
                "THE CURRENT HAS SLOWED.",
                "FOLLOW WEST BASIN TO",
                "BARBELISK BELOW FALLS.",
                "FACE FISH, A, SAY YES.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_WORKER") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE WEST GATE",
            [
                "A BARBELISK IS CAUGHT.",
                "TAKE OPEN WEST PATH.",
                "FACE THE BRASS VALVE.",
                "PRESS A AND ANSWER YES.",
            ],
        );
    }
    if has("EVENT_MN_BASIN_GUARD") {
        return note_at(
            Town("BOUNDARY WATERS"),
            Harbor,
            "THE LIFT WORKER",
            [
                "GRIT LEFT HIS POST, BUT",
                "THE GATES ARE STILL SHUT.",
                "WORKER AT THE WEST LOCK",
                "NORTH OF THE LIFT.",
            ],
        );
    }
    note_at(
        Town("BOUNDARY WATERS"),
        Harbor,
        "THE HATCH",
        [
            "THE BOAT CAN'T LAND.",
            "STAIRS BEHIND PADDLE RACK",
            "TO B1 FREIGHT LANDING.",
            "BATTLE GRIT JUST AHEAD.",
        ],
    )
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
        dispatch(flags)
    } else {
        note_at(
            Town("MINNEAPOLIS"),
            City,
            "WHERE IS ELLIS?",
            [
                "ROUTE 3 NORTH OF MANKATO",
                "LEADS TO MINNEAPOLIS.",
                "RAIL DISPATCH IS WEST",
                "OF THE GYM. GO INSIDE.",
            ],
        )
    }
}

pub(super) fn radio_closed(flags: &BTreeSet<String>) -> bool {
    flags.contains("EVENT_MN_DRILL_STOPPED") || flags.contains(RESTORED)
}

pub(super) fn radio(flags: &BTreeSet<String>) -> (&'static str, [&'static str; 4]) {
    let clues = if flags.contains("EVENT_MN_SERA_RADIO_REPORTED") {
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
    } else if flags.contains("EVENT_MN_DEEP_BORE_MANIFEST_READ") {
        [
            "SERA MEETS YOU ON ENTRY",
            "TO ST. CLOUD. IF ALREADY",
            "HERE, FIND HER ON ROAD",
            "WEST OF THE STATION.",
        ]
    } else {
        return (
            "STATION RADIO",
            [
                "THE STATION IN ST. CLOUD",
                "HAS A RADIO. THE CLERK",
                "CAN SEND MESSAGES TO",
                "THE IRON RANGE.",
            ],
        );
    };
    ("SERA'S WARNING", clues)
}

type TripPage = fn(&BTreeSet<String>, &str) -> Trip;
const TRIPS_CURRENT: [TripPage; 5] = [garden, loon, mill, casey, derby];
const TRIPS_BEACON: [TripPage; 2] = [carvings, granite];
const FIRST_NEIGHBORHOOD: usize = TRIPS.len() + TRIPS_CURRENT.len() + TRIPS_BEACON.len();
const NEIGHBORHOODS: [([&str; 3], TripPage); 3] = [
    (
        [
            "MnMinneapolis",
            "MnMinneapolisArtsStudio",
            "MnMinneapolisMusicRoom",
        ],
        poster,
    ),
    (
        ["MnStPaul", "MnStPaulBoatCoop", "MnStPaulCapitolLibrary"],
        rubbing,
    ),
    (
        ["MnDuluth", "MnDuluthBoatBuilder", "MnDuluthHarborHouse"],
        canoe,
    ),
];
const FIRST_LEGEND: usize = FIRST_NEIGHBORHOOD + NEIGHBORHOODS.len();
const LEGENDS: [TripPage; 2] = [legends::stillroot, legends::intake];

fn beacon(pack: &str) -> bool {
    beacon_midway_or_later(pack) || pack.split('+').any(|id| id == BEACON_V1)
}

pub(super) fn beacon_midway_or_later(pack: &str) -> bool {
    pack.split('+').any(|id| {
        matches!(
            id,
            BEACON | BEACON_V6 | BEACON_V5 | BEACON_V4 | BEACON_V3 | BEACON_V2
        )
    })
}

fn base_trip_count(pack: &str) -> usize {
    if legends::enabled(pack) {
        FIRST_LEGEND + LEGENDS.len()
    } else if pack.split('+').any(|id| id == BEACON) {
        FIRST_LEGEND
    } else if beacon(pack) {
        FIRST_NEIGHBORHOOD
    } else if enabled(pack) {
        TRIPS.len() + TRIPS_CURRENT.len()
    } else {
        TRIPS.len()
    }
}

pub(super) fn trip_count(pack: &str) -> usize {
    base_trip_count(pack) + world_quests_south::count(pack) + world_quests_north::count(pack)
        + western::count(pack)
}

pub(super) fn trip(i: usize, flags: &BTreeSet<String>, pack: &str) -> Trip {
    let absolute = i + TRIPS.len();
    let base = base_trip_count(pack);
    if absolute >= base && absolute < base + world_quests_south::count(pack) {
        return world_quests_south::trip(absolute - base, flags);
    }
    let north_base = base + world_quests_south::count(pack);
    if absolute >= north_base && absolute < north_base + world_quests_north::count(pack) {
        return world_quests_north::trip(absolute - north_base, flags);
    }
    let west_base = north_base + world_quests_north::count(pack);
    if absolute >= west_base && absolute < west_base + western::count(pack) {
        return western::trip(absolute - west_base, flags);
    }
    if let Some(trip) = TRIPS_CURRENT.get(i) {
        trip(flags, pack)
    } else if let Some(trip) = TRIPS_BEACON.get(i - TRIPS_CURRENT.len()) {
        trip(flags, pack)
    } else if i + TRIPS.len() >= FIRST_LEGEND {
        LEGENDS[i + TRIPS.len() - FIRST_LEGEND](flags, pack)
    } else {
        let (_, page) = NEIGHBORHOODS[i + TRIPS.len() - FIRST_NEIGHBORHOOD];
        page(flags, pack)
    }
}

// Entering the second workshop first sets no flags. Point back to the first
// from either end of the trip, including the streets between the two rooms.
pub(super) fn nearby_trip(pack: &str, map: &str, flags: &BTreeSet<String>) -> Option<usize> {
    if let Some(i) = world_quests_south::nearby(pack, map, flags) {
        return Some(base_trip_count(pack) + i);
    }
    if let Some(i) = world_quests_north::nearby(pack, map, flags) {
        return Some(base_trip_count(pack) + world_quests_south::count(pack) + i);
    }
    if let Some(i) = western::nearby(pack, map, flags) {
        return Some(base_trip_count(pack) + world_quests_south::count(pack)
            + world_quests_north::count(pack) + i);
    }
    if legends::enabled(pack)
        && let Some(flag) = legends::nearby_flag(map)
        && !flags.contains(flag)
    {
        return (0..trip_count(pack)).find(|&i| Trip::at(i, flags, pack).flag == Some(flag));
    }
    if !pack.split('+').any(|id| id == BEACON) {
        return None;
    }
    let i = NEIGHBORHOODS
        .iter()
        .position(|(maps, _)| maps.contains(&map))?;
    let (_, page) = NEIGHBORHOODS[i];
    (!page(flags, pack).completed(flags, pack)).then_some(FIRST_NEIGHBORHOOD + i)
}

fn poster(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let gift = "EVENT_MN_ENCORE_GIFT";
    let clues = if flags.contains(gift) {
        [
            "THE WHOLE BAND STOOD UP",
            "FOR YOUR ENCORE IN",
            "MINNEAPOLIS. EVEN THE",
            "CEILING KEPT THE BEAT.",
        ]
    } else if flags.contains("EVENT_MN_ENCORE_PLAYED") {
        [
            "MAKE ROOM IN ITEMS.",
            "THE PIANIST HAS YOUR",
            "MYSTERYBERRY IN THE",
            "MINNEAPOLIS MUSIC ROOM.",
        ]
    } else if flags.contains("EVENT_MN_ENCORE_POSTER") {
        [
            if flags.contains("EVENT_MN_ENCORE_SUN") {
                "TAKE YOUR COPPER SUN TO"
            } else {
                "TAKE YOUR GRAY RIVER TO"
            },
            "NORTH MUSIC ROOM, W OF",
            "LIBRARY. ASK PIANIST.",
            "ECHO TUNE OR PLAY AGAIN.",
        ]
    } else {
        [
            "ARTS STUDIO E OF FOUNDRY",
            "MUSEUM IN MINNEAPOLIS.",
            "ASK HOST TO PAINT.",
            "CHOOSE EITHER POSTER.",
        ]
    };
    Trip {
        destination: Town("MINNEAPOLIS"),
        view: City,
        title: "A PAINTED ENCORE",
        flag: Some(gift),
        clues,
    }
}

fn rubbing(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let gift = "EVENT_MN_COOP_GIFT";
    let clues = if flags.contains(gift) {
        [
            "YOUR RUBBING MATCHED",
            "THREE SETS OF INITIALS",
            "TO ONE RACING CREW IN",
            "THE ST. PAUL RECORDS.",
        ]
    } else if flags.contains("EVENT_MN_COOP_BOOK") {
        [
            "YOU FOUND THE BOAT!",
            "FREE AN ITEM SLOT FOR",
            "YOUR ETHER. RETURN TO",
            "ST. PAUL CAPITOL LIBRARY.",
        ]
    } else if flags.contains("EVENT_MN_COOP_RUBBING") {
        [
            "CAPITOL LIBRARY EAST OF",
            "CAPITOL HALL, ST. PAUL.",
            "ASK LIBRARIAN TO MATCH",
            "RUBBING TO A BOAT NAME.",
        ]
    } else {
        [
            "S. ST. PAUL BOAT CO-OP",
            "WEST OF S. LANDING INN.",
            "TALK TO HOST. CHOOSE",
            "TRACE THE NAME.",
        ]
    };
    Trip {
        destination: Town("ST PAUL"),
        view: City,
        title: "TWO LOST VOWELS",
        flag: Some(gift),
        clues,
    }
}

fn canoe(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let gift = "EVENT_MN_CEDAR_GIFT";
    let clues = if flags.contains(gift) {
        [
            "THE NEW RIB HELD!",
            "A BOAT IN DULUTH HARBOR",
            "ANSWERED THE FIRST NOTE",
            "OF THE LAUNCH.",
        ]
    } else if flags.contains("EVENT_MN_CEDAR_LAUNCH") {
        [
            "THE CANOE IS AFLOAT.",
            "FREE AN ITEM SLOT FOR",
            "YOUR MAX REPEL AT HARBOR",
            "HOUSE IN DULUTH.",
        ]
    } else if flags.contains("EVENT_MN_CEDAR_RIB") {
        [
            "DULUTH HARBOR HOUSE:",
            "WEST OF HISTORY HOUSE.",
            "ASK HOST WHERE TO LAUNCH",
            "THE CANOE. PICK A SITE.",
        ]
    } else {
        [
            "BOAT BUILDER, E DULUTH.",
            "SOUTH OF FIELD CLINIC.",
            "ASK APPRENTICE HOW TO",
            "BEND THE CEDAR RIB.",
        ]
    };
    Trip {
        destination: Town("DULUTH"),
        view: Harbor,
        title: "A CEDAR RIB",
        flag: Some(gift),
        clues,
    }
}

pub(super) fn recommend(pack: &str, flags: &BTreeSet<String>, badges: &[bool; 8]) -> Option<usize> {
    if !enabled(pack) {
        return None;
    }
    let has = |flag: &str| flags.contains(flag);
    let restored = has(RESTORED);
    if beacon(pack) {
        let pending = [
            has("EVENT_MN_CANOE_ITASCA")
                || has("EVENT_MN_CANOE_MILLE")
                || (badges[6] && !badges[7]),
            has("EVENT_MN_GRANITE_STUDY"),
        ];
        for (i, active) in pending.into_iter().enumerate().rev() {
            if active && !TRIPS_BEACON[i](flags, pack).flag.is_some_and(has) {
                return Some(TRIPS.len() + TRIPS_CURRENT.len() + i);
            }
        }
    }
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
        .find(|&i| active[i] && !trip(i, flags, pack).flag.is_some_and(has))
        .map(|i| TRIPS.len() + i)
}

fn garden(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if !has("EVENT_MN_PRAIRIE_SAND") {
        [
            "IN MANKATO, FIND THE",
            "LAB WEST OF THE GARDEN.",
            "FACE TRAY LEFT OF DOOR.",
            "PRESS A TO TEST SOIL.",
        ]
    } else if !has("EVENT_MN_PRAIRIE_MUD") {
        [
            "IN MANKATO'S LAB, FACE",
            "TRAY RIGHT OF THE DOOR.",
            "PRESS A TO TEST SOIL.",
            "DOES IT HOLD WATER?",
        ]
    } else if !has("EVENT_MN_PRAIRIE_STUDY") {
        [
            "COMPARE THE PLANT TAGS.",
            "WHICH LIKES DRY GROUND?",
            "TALK TO KIT IN THE LAB.",
            "ANSWER HIS QUESTION.",
        ]
    } else if !has("EVENT_MN_PRAIRIE_SEED") {
        [
            "MAKE ROOM FOR A MIRACLE",
            "SEED. KIT IS KEEPING IT",
            "FOR YOU AT THE LAB IN",
            "MANKATO.",
        ]
    } else if !has(RESTORED) && !has("EVENT_MN_LIGHTHOUSE_SIGNAL") {
        [
            "THE DITCH IS STILL DRY.",
            "KIT CAN KEEP THE ROOTS",
            "DAMP. RETURN TO MANKATO",
            "WHEN THE WATER RISES.",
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
            "READ THE SIGN SOUTHEAST",
            "OF THE MANKATO LAB.",
            "WHICH PLANT LIKES WET?",
        ]
    } else if !has("EVENT_MN_PRAIRIE_STONE") {
        [
            "FREE AN ITEM SLOT. CHECK",
            "THE SIGN SOUTHEAST OF",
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
        destination: Town("MANKATO"),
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

fn loon(flags: &BTreeSet<String>, pack: &str) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if !has("EVENT_MN_LOON_NORTH") {
        [
            "ELLE AT LONG PIER.",
            "CROSS NE TO NORTH BANK.",
            "LAND RIGHT OF LOOBIT.",
            "FACE WEST; PRESS A.",
        ]
    } else if !has("EVENT_MN_LOON_ISLAND") {
        [
            "CROSS SOUTH TO ISLAND.",
            "LAND AT WEST BANK GAP.",
            "FACE ROCK EAST, PRESS A.",
            "DON'T JUMP DOWN LEDGE.",
        ]
    } else if !has("EVENT_MN_LOON_RETURN") {
        [
            "TWO CRIES, HOW MANY?",
            "RETURN TO ELLE AT LONG",
            "LEECH LAKE PIER.",
            "GIVE YOUR ANSWER.",
        ]
    } else if !has("EVENT_MN_LOON_CHARM") {
        [
            "FREE AN ITEM SLOT FOR",
            if beacon_midway_or_later(pack) {
                "BRIGHTPOWDER. ELLE HAS"
            } else {
                "MYSTIC WATER. ELLE HAS"
            },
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
        destination: Town("LEECH LAKE"),
        view: Pines,
        title: "LEECH LAKE LOOBIT",
        flag: Some("EVENT_MN_LOON_CHARM"),
        clues,
    }
}

fn mill(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if !has("EVENT_MN_MILL_WEST") {
        [
            "ASK MIRI AT DEPOT.",
            "GO WEST, N PAST CENTER.",
            "FACE BELL ROPE, PRESS A.",
            if has("EVENT_MN_MILL_EAST") {
                "THEN RETURN TO MIRI."
            } else {
                "THEN FIND EAST TRAIL."
            },
        ]
    } else if !has("EVENT_MN_MILL_EAST") {
        [
            "FROM DEPOT EAST THEN N.",
            "TRACKS AT FLOUR SACK.",
            "FACE SACK AND PRESS A.",
            "THEN RETURN TO MIRI.",
        ]
    } else if !has("EVENT_MN_MILL_BELL") {
        [
            "FLOUR ON THE ROPE AND",
            "TRACKS BY THE SACK.",
            "TELL THE WOMAN BY THE",
            "DEPOT WHO RINGS IT.",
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
            "AT WEST TRAIL MILL BELL.",
            "TALK TO FINN, SAY YES.",
            "HE'LL GIVE YOU THE ROPE.",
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
        destination: Town("GRAND RAPIDS"),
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

fn casey(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let met = has("EVENT_MN_CASEY_HILL")
        || has("EVENT_MN_CASEY_PIER")
        || has("EVENT_MN_CASEY_HORN")
        || has(TITLE)
        || has("EVENT_MN_ELY_CHEER");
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
            "ELY TOWN SQUARE: CASEY",
            "BESIDE GREYTAG. CHOOSE",
            "WHO GETS YOUR FIRST LAP.",
        ]
    } else if has(RESTORED) || has("EVENT_MN_CASEY_HORN") {
        [
            if met {
                "CASEY'S NEXT STOP IS"
            } else {
                "LOOK FOR THE RUNNER AT"
            },
            "THE LEAGUE IN ELY.",
            "BRING ALL EIGHT BADGES",
            "AFTER THE WATER RETURNS.",
        ]
    } else if has("EVENT_MN_GYM_7_DEFEATED") {
        if has("EVENT_MN_GRAND_MARAIS_SIGNAL") {
            [
                "THE LIGHT IS ON! FIND",
                "CASEY AT GRAND MARAIS",
                "HARBOR. TALK, SAY YES",
                "TO ANSWER THE WHISTLE.",
            ]
        } else {
            [
                "THE GRAND MARAIS HARBOR",
                "LIGHT IS OUT. ASK AT",
                "THE FIELD STATION, THEN",
                "CHECK THE HARBOR.",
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
            "FIND CASEY AT BRAINERD",
            "FISHING PIER, NEAR",
            "THE RANGER. ASK ABOUT",
            "THE DOCK LINE.",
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
            "BEFORE BADGE FOUR, FIND",
            "CASEY ON MANKATO HILL",
            "BY COACH AND GREYTAG.",
            "SAY YES TO TIME GREYTAG.",
        ]
    };
    Trip {
        destination: if has(TITLE) || has(RESTORED) || has("EVENT_MN_CASEY_HORN") {
            Town("ELY")
        } else if has("EVENT_MN_GYM_7_DEFEATED") || has("EVENT_MN_CASEY_PIER") {
            Town("GRAND MARAIS")
        } else if has("EVENT_MN_GYM_4_DEFEATED") || has("EVENT_MN_CASEY_HILL") {
            Town("BRAINERD")
        } else {
            Town("MANKATO")
        },
        view: Stars,
        title: if met {
            "CASEY ON THE ROAD"
        } else {
            "ON THE ROAD"
        },
        flag: Some("EVENT_MN_ELY_CHEER"),
        clues,
    }
}

#[cfg(test)]
#[test]
fn casey_optional_notes_match_actual_temporal_visits_and_consent() {
    let mut flags = BTreeSet::new();
    let page: super::Trip = casey(&flags, "");
    assert!(page.clues.join(" ").contains("CASEY ON MANKATO HILL"));
    assert!(page.clues.join(" ").contains("SAY YES TO TIME GREYTAG."));
    for (receipt, clue) in [
        ("EVENT_MN_GYM_4_DEFEATED", "FIND CASEY AT BRAINERD FISHING PIER"),
        ("EVENT_MN_CASEY_PIER", "AFTER BADGE SEVEN"),
        ("EVENT_MN_GYM_7_DEFEATED", "LIGHT IS OUT"),
        ("EVENT_MN_GRAND_MARAIS_SIGNAL", "HARBOR. TALK, SAY YES TO ANSWER THE WHISTLE."),
        ("EVENT_MN_CASEY_HORN", "THE LEAGUE IN ELY."),
        ("EVENT_MN_LEAGUE_CHAMPION", "ELY TOWN SQUARE: CASEY BESIDE GREYTAG"),
        ("EVENT_MN_ELY_CHEER", "ELY CHEERED FOR YOU!"),
    ] {
        flags.insert(receipt.to_owned());
        let page: super::Trip = casey(&flags, "");
        assert!(page.clues.join(" ").contains(clue), "{:?}", page.clues);
        assert!(page.clues.iter().all(|line|line.len()<=24));
        assert!(!page.clues.join(" ").contains("LEAVE SLACK"));
    }
}

fn derby(flags: &BTreeSet<String>, pack: &str) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    let clues = if has("EVENT_MN_LAKE_RIBBON") {
        [
            "THREE BITES ON MILLE",
            "LACS. DOT AT THE DOCK",
            "GAVE YOU A KING'S ROCK.",
            "EVEN LATCHUSK BIT!",
        ]
    } else if !has("EVENT_MN_LAKE_DERBY") {
        [
            "DOT: SE LONG DOCK.",
            "ASK TO JOIN BEFORE CAST.",
            "PIER OR MARKED ICE HOLE.",
            "BITES COUNT, NO CATCH.",
        ]
    } else if !has("EVENT_MN_LAKE_KEYPOUT") {
        [
            "GET A GOOD ROD AT THE",
            "ROUTE 3 FISHING HOUSE.",
            "USE IT AT MILLE LACS",
            "AT NIGHT FOR KEYPOUT.",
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
            "FREE AN ITEM SLOT FOR",
            if beacon_midway_or_later(pack) {
                "A FOCUS BAND. SEE DOT ON"
            } else {
                "MYSTIC WATER. SEE DOT ON"
            },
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
            "AT NIGHT, USE SUPER ROD.",
            "HOOK LATCHUSK FROM",
            "PIER OR MARKED ICE HOLE.",
            "NO CATCH NEEDED. SEE DOT",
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
        destination: Town("MILLE LACS"),
        view: Harbor,
        title: "MILLE LACS DERBY",
        flag: Some("EVENT_MN_LAKE_RIBBON"),
        clues,
    }
}

fn carvings(flags: &BTreeSet<String>, pack: &str) -> Trip {
    let received = flags.contains("EVENT_MN_CANOE_LENS");
    let clues = if received && beacon_midway_or_later(pack) {
        [
            "SCOPE LENS HELPS LAND",
            "CRITICAL HITS. CHECK BOTH",
            "ROCKS AGAIN FOR DAD'S",
            "NOTES UNDER EACH BOW.",
        ]
    } else if received {
        [
            "YOU READ BOTH CARVINGS",
            "TO THE BEMIDJI FISHER.",
            "THE SCOPE LENS HELPS",
            "LAND CRITICAL HITS.",
        ]
    } else if !flags.contains("EVENT_MN_GYM_7_DEFEATED")
        && !flags.contains("EVENT_MN_CANOE_ITASCA")
        && !flags.contains("EVENT_MN_CANOE_MILLE")
    {
        [
            "BRING THE PINE BADGE TO",
            "THE BEMIDJI PIER FISHER",
            "FOR WHIRLPOOL. TEACH IT",
            "AND BRING SURF TOO.",
        ]
    } else if !flags.contains("EVENT_MN_CANOE_ITASCA") {
        [
            "BEMIDJI PIER: WHIRLPOOL.",
            "ITASCA N COVE, FROM S.",
            "CLEAR EDDY. ENTER GAP.",
            "FACE RIGHT, PRESS A.",
        ]
    } else if !flags.contains("EVENT_MN_CANOE_MILLE") {
        [
            "MILLE LACS NE COVE:",
            "APPROACH FROM BELOW.",
            "WHIRLPOOL. ENTER GAP.",
            "FACE RIGHT, PRESS A.",
        ]
    } else {
        [
            "BOTH CARVINGS FOUND.",
            "MAKE ROOM IN ITEMS FOR",
            "A SCOPE LENS. TALK TO",
            "THE BEMIDJI PIER FISHER.",
        ]
    };
    Trip {
        destination: if !received
            && flags.contains("EVENT_MN_GYM_7_DEFEATED")
            && !flags.contains("EVENT_MN_CANOE_ITASCA")
        {
            Town("LAKE ITASCA")
        } else if !received
            && flags.contains("EVENT_MN_CANOE_ITASCA")
            && !flags.contains("EVENT_MN_CANOE_MILLE")
        {
            Town("MILLE LACS")
        } else {
            Town("BEMIDJI")
        },
        view: Pines,
        title: "TWO CARVINGS",
        flag: Some("EVENT_MN_CANOE_LENS"),
        clues,
    }
}

#[cfg(test)]
#[test]
fn canoe_carving_notes_match_both_active_read_events() {
    let mut flags = BTreeSet::from(["EVENT_MN_GYM_7_DEFEATED".to_owned()]);
    let itasca: super::Trip = carvings(&flags, "");
    assert_eq!(itasca.clues, [
        "BEMIDJI PIER: WHIRLPOOL.",
        "ITASCA N COVE, FROM S.",
        "CLEAR EDDY. ENTER GAP.",
        "FACE RIGHT, PRESS A.",
    ]);
    flags.insert("EVENT_MN_CANOE_MILLE".to_owned());
    let reverse: super::Trip = carvings(&flags, "");
    assert_eq!(reverse.clues, itasca.clues);
    flags.remove("EVENT_MN_CANOE_MILLE");
    flags.insert("EVENT_MN_CANOE_ITASCA".to_owned());
    let mille: super::Trip = carvings(&flags, "");
    assert_eq!(mille.clues, [
        "MILLE LACS NE COVE:",
        "APPROACH FROM BELOW.",
        "WHIRLPOOL. ENTER GAP.",
        "FACE RIGHT, PRESS A.",
    ]);
    flags.insert("EVENT_MN_CANOE_MILLE".to_owned());
    let reward: super::Trip = carvings(&flags, "");
    assert!(reward.clues.join(" ").contains("THE BEMIDJI PIER FISHER."));
    assert!(reward.clues.join(" ").contains("SCOPE LENS"));
    assert!(itasca.clues.iter().chain(mille.clues.iter()).chain(reward.clues.iter()).all(|line|line.len()<=24));
}

fn granite(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let clues = if flags.contains("EVENT_MN_GRANITE_CLAW") {
        [
            "THE LICHEN CROSSED THE",
            "CRACK IN GRANITE DEN.",
            "THE RESEARCHER GAVE",
            "YOU A QUICK CLAW.",
        ]
    } else if flags.contains("EVENT_MN_GRANITE_STUDY") {
        [
            "FREE AN ITEM SLOT FOR A",
            "QUICK CLAW. ASK THE",
            "RESEARCHER IN GRANITE",
            "DEN ON ROUTE 17.",
        ]
    } else {
        [
            "ROUTE 1 CAVE: GET FLASH.",
            "ROUTE 17 WEST: GRANITE.",
            "USE FLASH. EAST THEN N.",
            "ASK RESEARCHER, SAY YES.",
        ]
    };
    Trip {
        destination: Road(17),
        view: Pines,
        title: "GRANITE DEN",
        flag: Some("EVENT_MN_GRANITE_CLAW"),
        clues,
    }
}
