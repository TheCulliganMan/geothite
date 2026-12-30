//! Local rumors turn into directions as the player uncovers the story.

use std::collections::BTreeSet;

use crystal_assets::northstar_friend::TRAILS;

use super::Landscape::{Mine, Pines};
use super::{Road, Town, Trip};

const TRACKS: &str = "EVENT_MN_ANCIENT_MIRE_TRACKS_READ";
const VERGLOOM_CAUGHT: &str = "EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT";
const CONTAINED: &str = "EVENT_MN_VERDIGRIM_CONTAINED";
pub(super) const PAIR: &str = "EVENT_MN_TALL_TALE_OX_REVEALED";
pub(super) const KETTLE: &str = "EVENT_MN_DEVILS_KETTLE_CAUGHT";

pub(super) fn enabled(pack: &str) -> bool {
    pack.split('+').any(|id| id == TRAILS)
}

pub(super) fn nearby_flag(map: &str) -> Option<&'static str> {
    match map {
        "MnR08C00R01" | "MnR08C00R00" | "MnStillrootGrove" => Some(VERGLOOM_CAUGHT),
        "MnBemidjiHeritageHouse" | "MnBemidjiNorthwoods" | "MnTallTaleForestGate"
        | "MnTallTaleTrail" | "MnBlueClayHollow" | "MnCedarHollow" => Some(PAIR),
        "MnBoundaryWaters" | "MnBoundaryWatersSurveyShelter" | "MnBoundaryIntake" => {
            Some(CONTAINED)
        }
        "MnMaraisCedarApproach" | "MnDevilsKettle" => Some(KETTLE),
        _ => None,
    }
}

pub(super) fn stillroot(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let clues = if flags.contains(VERGLOOM_CAUGHT) {
        [
            "YOU CAUGHT VERGLOOM.",
            "THE WARDEN CAN COUNT",
            "THE BIRCHES ON THE WAY",
            "HOME AGAIN.",
        ]
    } else if !flags.contains("EVENT_MN_LEAGUE_CHAMPION") {
        // Older saves can have tracks from Route 8 before the League.
        [
            "BEYOND BIRCH BANK ON",
            "ROUTE 8, THE GROVE IS",
            "CLOSED. COME BACK AFTER",
            "YOU WIN THE LEAGUE.",
        ]
    } else if flags.contains(TRACKS) {
        [
            "VERGLOOM WALKS BY THE",
            "POOL IN STILLROOT GROVE.",
            "IF IT SLIPS AWAY, LEAVE",
            "THE GROVE AND COME BACK.",
        ]
    } else {
        [
            "ON ROUTE 8, ASK THE BIRCH",
            "WALKER. SLIP BETWEEN THE",
            "SAPLINGS. CHECK THE LOG,",
            "THE PRINT AND THE MOSS.",
        ]
    };
    Trip {
        destination: Road(8),
        view: Pines,
        title: "THE WALKING BIRCH",
        flag: Some(VERGLOOM_CAUGHT),
        clues,
    }
}

pub(super) fn intake(flags: &BTreeSet<String>, _pack: &str) -> Trip {
    let clues = if flags.contains("EVENT_MN_VERDIGRIM_CAUGHT") {
        [
            "YOU CAUGHT VERDIGRIM.",
            "THE COPPER WOLF HELD",
            "BACK THE GREEN WATER.",
            "NOW THE VALVE HOLDS.",
        ]
    } else if flags.contains(CONTAINED) {
        [
            "THE CREW IS SAFE. LOOK",
            "FOR VERDIGRIM IN THE",
            "NORTHEAST CUT INSIDE",
            "THE BOUNDARY INTAKE.",
        ]
    } else if flags.contains("EVENT_MN_VERDIGRIM_EXPOSED") {
        [
            "THE HOWL WAS VERDIGRIM!",
            "GET THE CREW TO SAFETY",
            "FIRST. YOU CAN LET THE",
            "WOLF STAY WILD.",
        ]
    } else {
        [
            "AT THE BOUNDARY WATERS,",
            "ASK THE DOCKHAND ABOUT",
            "A HOWL THAT CAME UP",
            "THROUGH A CANOE.",
        ]
    };
    Trip {
        destination: Town("BOUNDARY WATERS"),
        view: Mine,
        title: "A HOWL BELOW",
        flag: Some(CONTAINED),
        clues,
    }
}

pub(super) fn tall_tales(flags: &BTreeSet<String>) -> [&'static str; 4] {
    let has = |flag: &str| flags.contains(flag);
    if has(PAIR) {
        let ox = has("EVENT_MN_TALL_TALE_BABEHEMOTH_CAUGHT");
        let keeper = has("EVENT_MN_TALL_TALE_BUNJANT_CAUGHT");
        return [
            "TWO BUILDERS, ONE DAM.",
            if ox {
                "BABEHEMOTH CAUGHT."
            } else {
                "BABEHEMOTH UP THE BANK."
            },
            if keeper {
                "BUNJANT CAUGHT."
            } else {
                "BUNJANT BEYOND THE CAMP."
            },
            if ox && keeper {
                "THE WOODS ARE QUIET."
            } else {
                "LOOK NORTH FOR A GAP."
            },
        ];
    }
    if has("EVENT_MN_TALL_TALE_LOG_ACCOUNT_READ") {
        [
            "THREE CUTS AND A CURVE",
            "OF BLUE CLAY. TELL THE",
            "ROAD WORKER NEAR THE",
            "GATE WHAT YOU FOUND.",
        ]
    } else if has("EVENT_MN_TALL_TALE_CAMP_PATH_ACKNOWLEDGED") {
        [
            "A HAND SAVED THE PINE.",
            "FOLLOW THE OPEN PATH",
            "NORTH TO CAMP. CHECK THE",
            "CUT END OF THE LOG.",
        ]
    } else if has("EVENT_MN_TALL_TALE_CAMP_DIRECTIONS") {
        [
            "LEAVE THE PILE IN PLACE.",
            "WALK NORTH FROM IT.",
            "ROLL THE LOOSE LOG OFF",
            "THE OLD CAMP PATH.",
        ]
    } else if has("EVENT_MN_TALL_TALE_CULVERT_READ")
        && has("EVENT_MN_TALL_TALE_PRINTS_READ")
        && has("EVENT_MN_TALL_TALE_STACK_READ")
    {
        [
            "WATER RUNS OVER THE ROAD",
            "BUT THE HOUSE IS DRY.",
            "TELL THE ROAD WORKER",
            "BEFORE THE LOGS GO.",
        ]
    } else {
        [
            "A POND IN A HOOFPRINT?",
            "FIND THE ROAD WORKER IN",
            "BEMIDJI'S NORTHWOODS.",
            "CHECK PIPE, PRINT, LOGS.",
        ]
    }
}

pub(super) fn falls(flags: &BTreeSet<String>) -> [&'static str; 4] {
    if flags.contains(KETTLE) {
        [
            "YOU CAUGHT KETTLURK.",
            "AT DEVIL'S KETTLE, THE",
            "LEAVES STILL RACE BACK",
            "TO THE BANK.",
        ]
    } else if flags.contains("EVENT_MN_KETTLURK_RELEASED")
        && flags.contains("EVENT_MN_SURVEY_RESTORED")
    {
        [
            "NORTH OF GRAND MARAIS,",
            "TAKE THE NORTHWEST STEPS",
            "TO THE TWIN FALLS.",
            "KETTLURK CAN STAY WILD.",
        ]
    } else {
        [
            "KIDS RACE LEAVES AT THE",
            "FALLS NORTH OF GRAND",
            "MARAIS. FIRST ONE BACK",
            "WINS. VISIT AFTER RESCUE.",
        ]
    }
}
