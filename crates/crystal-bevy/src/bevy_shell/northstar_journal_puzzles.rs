//! Pre-badge clues for the live wall fixtures. Read the switches afresh on
//! each visit to the journal, including lamps a player has turned back off.

use std::collections::BTreeSet;

pub(super) fn hint(flags: &BTreeSet<String>, gym: usize) -> Option<[&'static str; 2]> {
    let has = |suffix: &str| flags.contains(&format!("EVENT_MN_GYM_{gym}_{suffix}"));
    let first = has("TRAINER_1_DEFEATED");
    let second = has("TRAINER_2_DEFEATED");
    Some(match gym {
        1 if !flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") => return None,
        1 if !has("CLOCK") => ["FACE THE LOBBY SUN.", "PRESS A TO START A LAP."],
        1 if !first => ["THE CLOCK IS RUNNING.", "BEAT TAVEL. NO RUSH!"],
        1 if !has("LAP") => ["TAG THE WEST MOON OR", "THE EAST STAR TO FINISH."],
        1 => ["THE MIDDLE RAIL IS DOWN.", "RACE ON TO VAREL!"],

        2 if !first => ["CLIMB THE WEST BLUFF.", "BEAT CALDREN."],
        2 if !has("LOADED") => ["LOAD THE WEST MOON", "BEFORE YOU JUMP EAST."],
        2 if !has("BALANCED") => [
            if has("HEAVY") {
                "THREE IN THE MOON."
            } else {
                "ONE IN THE MOON."
            },
            "MAKE FIVE AT THE STAR.",
        ],
        2 if !second => ["FIVE STONES IN PLACE.", "BEAT JOREL IN THE PIT."],
        2 => ["THE HOIST IS UP.", "EAST STAIRS TO TORVEN."],

        3 if has("LINKED") => ["BOTH COILS HUM.", "CROSS NORTH TO AVRIN."],
        3 if !first => ["BEAT LENVI AT THE WEST", "FEEDER. SWITCH IT ON."],
        3 if has("V2_EAST_FEED_ON") && !has("ISOLATED") => {
            ["TURN EAST OFF FIRST.", "CUT WEST AT THE MOON."]
        }
        3 if has("V2_EAST_FEED_ON") => ["EAST IS LIVE. GO BACK", "TO MOON TO JOIN THE TWO."],
        3 if has("V2_WEST_FEED_ON") => ["CROSS THE WEST BRIDGE.", "CUT POWER AT THE MOON."],
        3 if !has("ISOLATED") => ["TURN ON LENVI'S FEEDER.", "CROSS THE WEST BRIDGE."],
        // The service drop leads back below both retracted bridges.
        3 => [
            if second {
                "POWER EAST BY JOSSA."
            } else {
                "BEAT JOSSA. POWER EAST."
            },
            "BACK BELOW? POWER WEST.",
        ],

        4 if !first && !second => ["TAKE EITHER LIFT.", "WIN ONE TRAINER VOTE."],
        4 if has("MINTED") => ["MEDAL AND VOTE IN HAND!", "GO NORTH TO BRANNIC."],
        4 if has("DIE") && has("BLANK") => ["TAKE BOTH PIECES TO", "THE LOBBY SUN TO STAMP."],
        4 if has("DIE") => ["DIE IN HAND. GET A BLANK", "AT THE WORKSHOP STAR."],
        4 if has("BLANK") => ["BLANK IN HAND. GET A DIE", "AT THE ARCHIVE MOON."],
        4 => ["GET A DIE AT LEFT MOON,", "A BLANK AT RIGHT STAR."],

        5 if !first => ["BEAT WYREL. SET THE", "LOW FAN TO BLOW EAST."],
        5 if !has("V2_RELAY_EAST") => ["SET THE LOW FAN EAST.", "ANY DIAL WILL DO."],
        5 if !has("CROSSED") => ["RIDE EAST. TAP MOON TO", "REVERSE THE UPPER FAN."],
        5 => ["LEAVE LOW BLOWING EAST.", "RIDE HIGH WEST TO SAVEN."],

        6 if has("LOW_TIDE") => [
            "WADE NORTH TO SIVREN.",
            if first && second {
                "THE GUIDE CAN HEAL YOU."
            } else {
                "WIN BOTH FOR A HEAL."
            },
        ],
        6 if first && second => ["TAP MOON OR STAR TO", "DRAIN THE FORD."],
        6 if first => ["CATCH LORLA'S BEAM.", "TAP THE EAST STAR."],
        6 if second => ["CATCH BRAVEL'S BEAM.", "TAP THE WEST MOON."],
        6 => ["WIN ON EITHER SHORE.", "LOOK ACROSS THE LAKE."],

        7 if !has("SUN") && !has("CUT_HM_RECEIVED") && !first && !second => {
            ["ASK THE GUIDE FOR CUT.", "LIGHT THE LOBBY SUN."]
        }
        7 if !has("SUN") => ["LIGHT THE LOBBY SUN.", "IT FLIPS THE MOON TOO."],
        7 if !has("STAR") && !second => ["CUT THE NORTH HEDGE.", "FIND ELVREN BY THE STAR."],
        7 if !has("STAR") => ["LIGHT THE NORTHERN STAR.", "IT FLIPS THE MOON TOO."],
        7 if !has("BLOOM") => ["SUN AND STAR ARE LIT.", "TAP THE WEST MOON LAST."],
        7 if !first => ["CUT THE SOUTH HEDGE.", "BEAT MOSLEN TO THE WEST."],
        7 if !second => ["CUT THE NORTH HEDGE.", "BEAT ELVREN IN THE EAST."],
        7 => ["ALL THREE LAMPS GLOW.", "FIND ORLIS UP NORTH."],

        8 if !first => ["AMBER STOPS YOUR SLIDE.", "GO WEST TO BEAT LIVRA."],
        8 if !has("BEACON") => ["SLIDE UP UNDER THE MOON.", "FACE UP AND PRESS A."],
        8 if !second => ["TAKE THE EAST LAUNCH.", "BEAT TORDEL FOR A STOP."],
        8 => ["EAST WALL, THEN SOUTH.", "TURN WEST AND GO NORTH."],
        _ => return None,
    })
}
