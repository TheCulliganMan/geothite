//! Direct, state-derived handoffs for the cinematic Minnesota journey.
//! A missed cutscene never grants an earned quest result. A later legacy
//! milestone is sufficient to avoid sending older saves back to the opening.
use super::super::Landscape::Bluffs;
use super::{City, Entry, Farm, Harbor, Pines, Rail, Road, Town, note_at};
use std::collections::BTreeSet;

pub(super) fn lead(flags: &BTreeSet<String>, badges: &[bool; 8]) -> Option<Entry> {
    let has = |name: &str| flags.contains(name);
    let delivered = has("EVENT_MN_DELIVERED_ROCHESTER_PARCEL");
    let rescued = has("EVENT_MN_ICE_CAPTIVE_RESCUED");
    let joined = has("EVENT_MN_REED_JOINED_ICE");
    let date = has("EVENT_MN_DEEP_BORE_MANIFEST_READ");
    let sera = has("EVENT_MN_REED_WORKER_RELEASED");
    let report = has("EVENT_MN_HEADWATERS_REPORT");
    let measured = has("EVENT_MN_HEADWATERS_READING");
    let mine = has("EVENT_MN_MINE_INSTRUMENT_RECOVERED");
    let depot = has("EVENT_MN_DEPOT_CLEARED");
    let signal = has("EVENT_MN_LIGHTHOUSE_SIGNAL");
    let restored = has("EVENT_MN_SURVEY_RESTORED");
    let champion = has("EVENT_MN_LEAGUE_CHAMPION");
    if has("EVENT_MN_LEAGUE_RUN_ACTIVE") {
        return None;
    }
    if champion {
        // The title opens a substantive second act, separate from Cup or
        // capture tasks. Old champions are invited without replaying events.
        let watch = if !has("EVENT_MN_WATCH_BRIEF") {
            Some(note_at(
                Town("ELY"),
                Pines,
                "WATERSHED WATCH",
                [
                    "SURVEYOR ANJA WAITS",
                    "INSIDE ELY CENTER.",
                    "HELP THE WILDLIFE",
                    "RETURN TO ITS HOME.",
                ],
            ))
        } else if !has("EVENT_MN_WATCH_FISH") {
            Some(note_at(
                Town("BOUNDARY WATERS"),
                Pines,
                "THE LOST ANCHOR",
                [
                    "FIND ANJA AT THE WEST",
                    "DOCK. REMOVE THE NET",
                    "ANCHOR, THEN RESCUE",
                    "THE TRAPPED BARBELISK.",
                ],
            ))
        } else if !has("EVENT_MN_WATCH_BIRD") {
            Some(note_at(
                Town("BEMIDJI"),
                Pines,
                "NESTING LANE",
                [
                    "FIND ANJA IN LAYERED",
                    "FEN. REMOVE THE NORTH",
                    "AND EAST MARKERS,",
                    "THEN CHECK ON LOOBIT.",
                ],
            ))
        } else if !has("EVENT_MN_WATCH_RESCUED") {
            Some(note_at(
                Road(8),
                Pines,
                "STILLROOT RESCUE",
                [
                    "MEET ANJA IN THE GROVE.",
                    "STOP SOREN, THEN",
                    "FREE THE TRAPPED",
                    "LOOBIT BY THE POOL.",
                ],
            ))
        } else if !has("EVENT_MN_WATCH_DONE") {
            Some(note_at(
                Road(8),
                Pines,
                "WATERSHED STEWARD",
                [
                    "RETURN TO ANJA AT",
                    "THE GROVE ENTRANCE.",
                    "REGISTER YOUR RESCUES",
                    "AND CLAIM YOUR GIFT.",
                ],
            ))
        } else if !has("EVENT_MN_WATCH_GIFT") {
            Some(note_at(
                Road(8),
                Pines,
                "WATERSHED STEWARD",
                [
                    "THE WATCH IS COMPLETE.",
                    "ANJA STILL HAS YOUR",
                    "LUCKY EGG. RETURN",
                    "WHEN YOU HAVE SPACE.",
                ],
            ))
        } else {
            None
        };
        if watch.is_some() {
            return watch;
        }
        if !has("EVENT_MN_N2_HOME_FINALE_SEEN") && !has("EVENT_MN_WINONA_CHAMPION_SUPPER") {
            return Some(note_at(
                Town("WINONA"),
                Bluffs,
                "BACK TO THE RIVER",
                [
                    "TAMARACK IS WAITING.",
                    "GO BACK TO WINONA.",
                    "MEET HER AT THE FIELD",
                    "STATION OR RIVERBANK.",
                ],
            ));
        }
        if has("EVENT_MN_WATCH_DONE") && has("EVENT_MN_REED_CHAMPION_DEFEATED") {
            // After the home epilogue and Watch, give the Champion one
            // concrete optional trail instead of a permanent generic
            // destination. Preexisting capture receipts also qualify.
            if !has("EVENT_MN_SURVEY_GROVE") {
                if has("EVENT_MN_ANCIENT_MIRE_TRACKS_READ") || has("EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT") {
                    return Some(note_at(Town("ELY"), Pines, "FIELD EXPEDITION", [
                        "REPORT THE BIRCH SIGHTING", "TO ROWE AT THE LEAGUE",
                        "ANNEX FIELD STATION.", "NO CAPTURE IS REQUIRED.",
                    ]));
                }
                return Some(note_at(Road(8), Pines, "FIELD EXPEDITION", [
                    "ROWE AT THE ELY ANNEX", "NEEDS A BIRCH SIGHTING.",
                    "READ STILLROOT'S 3 CLUES.", "REVEAL THE OLD GUARDIAN.",
                ]));
            }
            if !has("EVENT_MN_SURVEY_TALE") {
                if (has("EVENT_MN_TALL_TALE_OX_REVEALED") || has("EVENT_MN_TALL_TALE_BABEHEMOTH_CAUGHT"))
                    && (has("EVENT_MN_TALL_TALE_CAMP_KEEPER_REVEALED") || has("EVENT_MN_TALL_TALE_BUNJANT_CAUGHT")) {
                    return Some(note_at(Town("ELY"), Pines, "FIELD EXPEDITION", [
                        "BOTH KEEPERS WERE FOUND.", "RETURN TO ROWE AT THE",
                        "LEAGUE ANNEX FIELD", "STATION WITH YOUR NOTES.",
                    ]));
                }
                return Some(note_at(Town("BEMIDJI"), Pines, "FIELD EXPEDITION", [
                    "FOLLOW TALL TALE TRAIL.", "READ THE THREE CLUES.",
                    "HELP THE WORKER FIND", "BOTH OLD GUARDIANS.",
                ]));
            }
            if !has("EVENT_MN_CUP_FIELD_ROWE_GIFT") {
                return Some(note_at(Town("ELY"), Pines, "ROWE'S FIELD TRIAL", [
                    "THE FIELD MAP IS READY.", "RETURN TO ROWE AT THE",
                    if has("EVENT_MN_CUP_FIELD_ROWE_WON") { "ANNEX FOR YOUR PRIZE." } else { "ANNEX FOR A BATTLE." },
                    "FOUR PARTNERS LV 58-61.",
                ]));
            }
            return Some(note_at(
                Town("ELY"),
                Pines,
                "WATERSHED STEWARD",
                [
                    "THREE WILDLIFE RESCUES.",
                    "THE FIELD WATCH IS",
                    "COMPLETE. VISIT THE",
                    "CHAMPION CUP IN ELY.",
                ],
            ));
        }
        return None;
    }
    if restored {
        // Existing Harbor badge and League guidance remain authoritative.
        return None;
    }
    if signal {
        // The radio and waterworks continue to use each earned control.
        return None;
    }
    if depot {
        if !has("EVENT_MN_N2_NORTH_BELL_BRIEFED") {
            return Some(note_at(
                Town("DULUTH"),
                Harbor,
                "THE TWO TIMES",
                [
                    "ROUTE 10 TO DULUTH.",
                    "MEET THE HARBOR ENGINEER.",
                    "THE NORTH BELL IS AT",
                    "THE ORE DOCK.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_NORTH_BELL_CLEARED") {
            return Some(note_at(
                Town("DULUTH"),
                Harbor,
                "THE NORTH BELL",
                [
                    "BOARD THE NORTH BELL.",
                    "FIND THE MIDDECK LADDER.",
                    "TO THE ORE HOLD BELOW.",
                    "STOP THE ICE SHIPMENT.",
                ],
            ));
        }
        return Some(note_at(
            Town("DULUTH"),
            Harbor,
            "SIGNAL THE SHORE",
            [
                "THE CAPTAIN KNOWS.",
                "RETURN TO THE HARBOR",
                "WORKSHOP. THE ENGINEER",
                "CAN SIGNAL GALE.",
            ],
        ));
    }
    if mine || has("EVENT_MN_DEPOT_FOREMAN_DEFEATED") {
        return None;
    }
    if report {
        if !badges[6] {
            return Some(note_at(
                Town("BEMIDJI"),
                Pines,
                "THE SIGNED REPORT",
                [
                    "THE REPORT IS SIGNED.",
                    "ORLIS IS AT THE GYM.",
                    "WIN THE PINE BADGE.",
                    "THEN GO TO THE MINE.",
                ],
            ));
        }
        return None;
    }
    if rescued && !badges[2] && badges[1] {
        return None;
    }
    if date && !badges[3] && badges[2] {
        return Some(note_at(
            Town("ST PAUL"),
            City,
            "THE CAPITOL BADGE",
            [
                "MINA HAS THE DATE.",
                "CHALLENGE BRANNIC AT",
                "THE ST. PAUL GYM.",
                "THEN GO TO ST. CLOUD.",
            ],
        ));
    }
    if sera && !badges[4] && badges[3] {
        return Some(note_at(
            Town("ST CLOUD"),
            Rail,
            "THE WIND BADGE",
            [
                "SERA WARNED NELL.",
                "CHALLENGE SAVEN AT",
                "THE ST. CLOUD GYM.",
                "SAVEN GIVES HM FLY.",
            ],
        ));
    }
    if badges[5] && (sera || badges[4]) {
        if has("EVENT_MN_SURVEY_PROVEN") || (measured && has("EVENT_MN_N2_ITASCA_WITNESSED")) {
            return Some(note_at(
                Town("BEMIDJI"),
                Pines,
                "THE LAST SIGNATURE",
                if has("EVENT_MN_N2_ITASCA_WITNESSED") {
                    [
                        "RETURN EAST ON ROUTE 14.",
                        "MINA MEETS YOU ON ENTRY.",
                        "GIVE HER THE RIVER LOG.",
                        "THEN SHE CAN SIGN IT.",
                    ]
                } else {
                    [
                        "RETURN TO BEMIDJI.",
                        "MEET ORLIS AND THE",
                        "FIELD OFFICER. THEY",
                        "WILL SIGN THE REPORT.",
                    ]
                },
            ));
        }
        if has("EVENT_MN_N2_ITASCA_REQUEST") {
            return Some(note_at(
                Town("LAKE ITASCA"),
                Pines,
                "THE HONEST READING",
                [
                    "TAKE ROUTE 14 WEST.",
                    "GO THROUGH ITASCA",
                    "GATEHOUSE. THE KEEPER",
                    "MEETS YOU AT PARK GATE.",
                ],
            ));
        }
        if has("EVENT_MN_N2_LEECH_HANDOFF") {
            return Some(note_at(
                Town("BEMIDJI"),
                Pines,
                "MEET THE KEEPERS",
                [
                    "ROUTE 8 NORTH TO BEMIDJI.",
                    "MINA MEETS YOU ON ENTRY.",
                    "GIVE ELLE'S DAWN TIME.",
                    "SHE NEEDS THE ITASCA LOG.",
                ],
            ));
        }
        // A pre-cinematic save may already have copied an independent reading.
        if measured {
            return Some(note_at(
                Town("BEMIDJI"),
                Pines,
                "TWO LAKES",
                [
                    "RETURN TO BEMIDJI.",
                    "SHOW THE FIELD OFFICER",
                    "THE ITASCA READING.",
                    "ASK HIM ABOUT THE DATE.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_NORTH_EXPEDITION") && !has("EVENT_MN_BRAINERD_REPORT") {
            return Some(note_at(
                Town("BRAINERD"),
                Pines,
                "THE NEXT EXPEDITION",
                [
                    "FIND SIVREN AND THE",
                    "RANGER IN BRAINERD.",
                    "THEY NEED TO SEND YOU",
                    "NORTH TO LEECH LAKE.",
                ],
            ));
        }
        if has("EVENT_MN_N2_NORTH_EXPEDITION") {
            return Some(note_at(
                Town("LEECH LAKE"),
                Pines,
                "THE SHORE WITNESS",
                [
                    "ROUTE 7 TO LEECH LAKE.",
                    "ELLE IS AT THE LANDING.",
                    "SHE SAW WHAT HAPPENED.",
                    "FOLLOW HER LEAD NORTH.",
                ],
            ));
        }
        // Legacy ranger/date states should continue at the next old location.
        return None;
    }
    if badges[4] && sera && !badges[5] {
        return Some(note_at(
            Town("BRAINERD"),
            Pines,
            "THE LAKE BADGE",
            [
                "ROUTE 6 TO BRAINERD.",
                "TEACH FLY TO A PARTNER.",
                "MEET THE LAKE RANGER.",
                "CHALLENGE SIVREN.",
            ],
        ));
    }
    if badges[1] && !badges[2] && !rescued && !joined {
        if !has("EVENT_MN_N2_R3_CONVOY_ACTIVE") && !has("EVENT_MN_N2_CONVOY_LEFT") {
            return None;
        }
        if !has("EVENT_MN_N2_CONVOY_LEFT") {
            return Some(note_at(
                Town("MANKATO"),
                Farm,
                "THE ICE CONVOY",
                [
                    "LEAVE TORVEN'S GYM.",
                    "WATCH THE ICE CONVOY.",
                    "FOLLOW THE SQUAD NORTH",
                    "ON ROUTE 3.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_CONVOY_TAIL_DEFEATED") {
            return Some(note_at(
                Road(3),
                Farm,
                "FOLLOW THE CONVOY",
                [
                    "TAKE ROUTE 3 NORTH.",
                    "AN ICE GRUNT LAGS",
                    "BEHIND THE SQUAD.",
                    "FOLLOW TO MINNEAPOLIS.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_JO_MET") {
            return Some(note_at(
                Town("MINNEAPOLIS"),
                City,
                "THE SAME UNIFORMS",
                [
                    "FOLLOW ICE TO THE CITY.",
                    "JO IS AT THE APPROACH.",
                    "SHE NEEDS YOUR HELP.",
                    "MEET HER IN THE STREET.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_JO_SEARCH_STARTED") {
            return Some(note_at(
                Town("MINNEAPOLIS"),
                City,
                "JO NEEDS HELP",
                [
                    "FOLLOW JO TO HER HOUSE",
                    "SOUTH OF RAIL DISPATCH.",
                    "ELLIS HAS NOT COME HOME.",
                    "SHE WILL EXPLAIN.",
                ],
            ));
        }
        return Some(note_at(
            Town("MINNEAPOLIS"),
            City,
            "WHERE IS ELLIS?",
            [
                "GO TO RAIL DISPATCH,",
                "WEST OF THE CITY GYM.",
                "ASK ADA IN STAFF WING.",
                "SHE HAS THE CARD KEY.",
            ],
        ));
    }
    if delivered && !badges[0] && !rescued && !joined {
        if has("EVENT_MN_N2_IVY_REPORT_SENT") && !has("EVENT_MN_N2_TAMARACK_DEBRIEF") {
            return Some(note_at(
                Town("WINONA"),
                Bluffs,
                "REPORT TO TAMARACK",
                [
                    "IVY'S REPORT IS URGENT.",
                    "TAKE ROUTE 1 EAST.",
                    "TAMARACK IS WAITING AT",
                    "THE WINONA FIELD STATION.",
                ],
            ));
        }
        // A previously delivered legacy parcel cannot retrigger Ivy's report.
        // The existing Josie/Varel objectives and gate accept that old receipt.
        return None;
    }
    if delivered && badges[0] && !badges[1] && !rescued && !joined {
        return Some(note_at(
            Town("MANKATO"),
            Farm,
            "ACROSS THE PRAIRIE",
            [
                "TAKE ROUTE 2 WEST.",
                "TORVEN IS IN MANKATO.",
                "ICE BLOCKED THE NORTH",
                "ROAD. TALK TO TORVEN.",
            ],
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flags(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|n| format!("EVENT_MN_{n}")).collect()
    }
    fn badges(count: usize) -> [bool; 8] {
        std::array::from_fn(|i| i < count)
    }
    fn check(names: &[&str], count: usize, heading: &str, phrase: &str) {
        let result = lead(&flags(names), &badges(count)).expect("scene objective");
        assert_eq!(result.heading, heading);
        assert!(result.body.join(" ").contains(phrase), "{result:?}");
        assert!(
            result.heading.len() <= 25 && result.body.iter().all(|line| line.len() <= 25),
            "{result:?}"
        );
    }
    #[test]
    fn cinematic_southern_handoffs_are_specific_without_optional_notes() {
        check(
            &["DELIVERED_ROCHESTER_PARCEL", "N2_IVY_REPORT_SENT"],
            0,
            "REPORT TO TAMARACK",
            "WINONA",
        );
        check(
            &["DELIVERED_ROCHESTER_PARCEL", "N2_TAMARACK_DEBRIEF"],
            1,
            "ACROSS THE PRAIRIE",
            "TORVEN",
        );
        check(
            &["DELIVERED_ROCHESTER_PARCEL", "N2_R3_CONVOY_ACTIVE"],
            2,
            "THE ICE CONVOY",
            "ROUTE 3",
        );
        check(&["N2_CONVOY_LEFT"], 2, "FOLLOW THE CONVOY", "ICE GRUNT");
        check(
            &["N2_CONVOY_LEFT", "N2_CONVOY_TAIL_DEFEATED"],
            2,
            "THE SAME UNIFORMS",
            "JO",
        );
        check(
            &["N2_CONVOY_LEFT", "N2_CONVOY_TAIL_DEFEATED", "N2_JO_MET"],
            2,
            "JO NEEDS HELP",
            "HOUSE",
        );
        check(
            &[
                "N2_CONVOY_LEFT",
                "N2_CONVOY_TAIL_DEFEATED",
                "N2_JO_MET",
                "N2_JO_SEARCH_STARTED",
            ],
            2,
            "WHERE IS ELLIS?",
            "RAIL DISPATCH",
        );
        assert!(lead(&flags(&["DELIVERED_ROCHESTER_PARCEL"]), &badges(0)).is_none());
        assert!(lead(&flags(&["REED_JOINED_ICE"]), &badges(2)).is_none());
        assert!(lead(&flags(&["ICE_CAPTIVE_RESCUED"]), &badges(2)).is_none());
    }
    #[test]
    fn cinematic_northern_handoffs_and_legacy_completion() {
        check(
            &["DEEP_BORE_MANIFEST_READ"],
            3,
            "THE CAPITOL BADGE",
            "BRANNIC",
        );
        check(&["REED_WORKER_RELEASED"], 4, "THE WIND BADGE", "SAVEN");
        check(&["REED_WORKER_RELEASED"], 5, "THE LAKE BADGE", "SIVREN");
        check(
            &["REED_WORKER_RELEASED", "N2_NORTH_EXPEDITION"],
            6,
            "THE SHORE WITNESS",
            "ELLE",
        );
        check(
            &["REED_WORKER_RELEASED", "N2_LEECH_HANDOFF"],
            6,
            "MEET THE KEEPERS",
            "MINA MEETS YOU ON ENTRY.",
        );
        check(
            &["REED_WORKER_RELEASED", "N2_ITASCA_REQUEST"],
            6,
            "THE HONEST READING",
            "GATEHOUSE. THE KEEPER MEETS YOU AT PARK GATE.",
        );
        check(
            &[
                "REED_WORKER_RELEASED",
                "N2_ITASCA_WITNESSED",
                "HEADWATERS_READING",
            ],
            6,
            "THE LAST SIGNATURE",
            "RETURN EAST ON ROUTE 14. MINA MEETS YOU ON ENTRY.",
        );
        check(
            &["REED_WORKER_RELEASED", "SURVEY_PROVEN"],
            6,
            "THE LAST SIGNATURE",
            "FIELD OFFICER",
        );
        check(&["HEADWATERS_REPORT"], 6, "THE SIGNED REPORT", "PINE BADGE");
        check(&["DEPOT_CLEARED"], 7, "THE TWO TIMES", "ENGINEER");
        check(
            &["DEPOT_CLEARED", "N2_NORTH_BELL_BRIEFED"],
            7,
            "THE NORTH BELL",
            "MIDDECK LADDER",
        );
        check(
            &[
                "DEPOT_CLEARED",
                "N2_NORTH_BELL_BRIEFED",
                "N2_NORTH_BELL_CLEARED",
            ],
            7,
            "SIGNAL THE SHORE",
            "GALE",
        );
        assert!(lead(&flags(&["LIGHTHOUSE_SIGNAL"]), &badges(7)).is_none());
        assert!(lead(&flags(&["SURVEY_RESTORED"]), &badges(7)).is_none());
    }
}
