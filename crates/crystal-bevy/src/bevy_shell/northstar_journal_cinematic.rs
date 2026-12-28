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
                if has("EVENT_MN_WATCH_NET") {
                    [
                        "THE ANCHOR IS UNTIED.",
                        "FIND BARBELISK WEST OF",
                        "THE DOCK BY THE SHORE.",
                        "FACE IT AND PRESS A.",
                    ]
                } else if has("EVENT_MN_WATCH_DOCK") {
                    [
                        "THE FISH IS STILL PINNED.",
                        "FIND THE ORANGE ANCHOR",
                        "JUST WEST OF ANJA.",
                        "FACE IT, PRESS A, YES.",
                    ]
                } else {
                    [
                        "FIND ANJA AT THE WEST",
                        "DOCK. TALK TO HER FIRST.",
                        "SHE'LL SHOW YOU THE NET.",
                        "ELY ANJA OFFERS A RIDE.",
                    ]
                },
            ))
        } else if !has("EVENT_MN_WATCH_BIRD") {
            Some(note_at(
                Town("BEMIDJI"),
                Pines,
                "NESTING LANE",
                match (
                    has("EVENT_MN_WATCH_FEN"),
                    has("EVENT_MN_WATCH_NORTH"),
                    has("EVENT_MN_WATCH_EAST"),
                ) {
                    (_, true, true) => [
                        "BOTH MARKERS ARE GONE.",
                        "LOOBIT LANDED BETWEEN",
                        "THE TWO MARKER SITES.",
                        "APPROACH FROM EAST, A.",
                    ],
                    (_, true, false) => [
                        "NORTH CORD IS GONE.",
                        "EAST MARKER IS STILL ON",
                        "THE EAST POOL BY ANJA.",
                        "FACE IT, PRESS A, YES.",
                    ],
                    (_, false, true) => [
                        "EAST CORD IS GONE.",
                        "FOLLOW THE DRY PATH",
                        "NORTHWEST TO NORTH RIB.",
                        "FACE MARKER, A, YES.",
                    ],
                    (true, false, false) => [
                        "EAST MARKER WEST OF ANJA.",
                        "OTHER IS NORTHWEST ON",
                        "NORTH RIB. FACE EACH",
                        "PRESS A, ANSWER YES.",
                    ],
                    (false, false, false) => [
                        "ANJA OFFERS A FEN RIDE.",
                        "FROM DOCK OR ELY CENTER.",
                        "IN LAYERED FEN, TALK TO",
                        "ANJA AT EAST ENTRANCE.",
                    ],
                },
            ))
        } else if !has("EVENT_MN_WATCH_RESCUED") {
            Some(note_at(
                Road(8),
                Pines,
                "STILLROOT RESCUE",
                if has("EVENT_MN_WATCH_SOREN") {
                    [
                        "SOREN OPENED THE SNARE.",
                        "LOOBIT IS SOUTH OF HIM.",
                        "FACE THE BIRD, PRESS A.",
                        "THEN RETURN TO ANJA.",
                    ]
                } else if has("EVENT_MN_WATCH_GROVE") {
                    [
                        "SOREN IS NORTH OF ANJA.",
                        "TALK TO HIM BY THE POOL.",
                        "SAY YES TO HIS BATTLE.",
                        "THEN FREE THE LOOBIT.",
                    ]
                } else {
                    [
                        "ANJA OFFERS A GROVE RIDE.",
                        "FEN EAST ENTRANCE OR ELY.",
                        "TALK TO HER IN STILLROOT.",
                        "SOREN SET A NEW SNARE.",
                    ]
                },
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
                if has("EVENT_MN_MASTER_BALL_RECEIVED") {
                    [
                        "RETURN TO WINONA.",
                        "TAMARACK MEETS ON ENTRY.",
                        "SEE MOM DOWNSTAIRS IN",
                        "THE NORTHWEST HOUSE.",
                    ]
                } else {
                    [
                        "WINONA: TAMARACK ON ENTRY",
                        "MOM: NW HOUSE DOWNSTAIRS.",
                        "OPTIONAL MASTER BALL AT",
                        "THE FIELD STATION.",
                    ]
                },
            ));
        }
        if has("EVENT_MN_WATCH_DONE") && has("EVENT_MN_REED_CHAMPION_DEFEATED") {
            // After the home epilogue and Watch, give the Champion one
            // concrete optional trail instead of a permanent generic
            // destination. Preexisting capture receipts also qualify.
            if !has("EVENT_MN_SURVEY_GROVE") {
                if has("EVENT_MN_ANCIENT_MIRE_TRACKS_READ") || has("EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT") {
                    return Some(note_at(Town("ELY"), Pines, "FIELD EXPEDITION", [
                        "AT ELY LEAGUE, ASK SE", "CHALLENGER FOR ANNEX.",
                        "EAST DESK: FIELD STATION.", "REPORT BIRCH TO ROWE.",
                    ]));
                }
                let timber = has("EVENT_MN_ANCIENT_MIRE_TIMBER");
                let prints = has("EVENT_MN_ANCIENT_MIRE_FOOTPRINT");
                let moss = has("EVENT_MN_ANCIENT_MIRE_MOSS");
                return Some(note_at(Road(8), Pines, "FIELD EXPEDITION", if timber && prints && moss {
                    [
                        "READ ANY CLUE AGAIN.", "WHAT MOVED AGAINST",
                        "THE WIND? COMPARE THE", "MOSS AND THE PRINTS.",
                    ]
                } else {
                    [
                        "STILLROOT GROVE, ROUTE 8.",
                        if timber { "BIRCH: READ." } else { "FALLEN BIRCH: WEST PATH." },
                        if prints { "PRINTS: READ." } else { "READ SNOW PRINTS CENTER." },
                        if moss { "MOSS: READ." } else { "MOSS: EAST OF POOL." },
                    ]
                }));
            }
            if !has("EVENT_MN_SURVEY_TALE") {
                if (has("EVENT_MN_TALL_TALE_OX_REVEALED") || has("EVENT_MN_TALL_TALE_BABEHEMOTH_CAUGHT"))
                    && (has("EVENT_MN_TALL_TALE_CAMP_KEEPER_REVEALED") || has("EVENT_MN_TALL_TALE_BUNJANT_CAUGHT")) {
                    return Some(note_at(Town("ELY"), Pines, "FIELD EXPEDITION", [
                        "AT ELY LEAGUE, ASK SE", "CHALLENGER FOR ANNEX.",
                        "EAST DESK: FIELD STATION.", "REPORT BOTH TO ROWE.",
                    ]));
                }
                let pipe = has("EVENT_MN_TALL_TALE_CULVERT_READ");
                let prints = has("EVENT_MN_TALL_TALE_PRINTS_READ");
                let stack = has("EVENT_MN_TALL_TALE_STACK_READ");
                return Some(note_at(Town("BEMIDJI"), Pines, "FIELD EXPEDITION", if has("EVENT_MN_TALL_TALE_LOG_ACCOUNT_READ") {
                    [
                        "THE MARKED LOG IS READ.", "RETURN TO ROAD WORKER",
                        "AT SOUTHWEST ENTRANCE.", "REPORT WHAT YOU FOUND.",
                    ]
                } else if has("EVENT_MN_TALL_TALE_CAMP_PATH_ACKNOWLEDGED") {
                    [
                        "THE CAMP PATH IS OPEN.", "GO NORTH THROUGH GAP.",
                        "READ THE MARKED LOG.", "THEN RETURN TO WORKER.",
                    ]
                } else if has("EVENT_MN_TALL_TALE_CAMP_DIRECTIONS") {
                    [
                        "WORKER GAVE DIRECTIONS.", "FIND THE BLOCKED TIMBER",
                        "ON THE NORTH CAMP PATH.", "FACE IT, PRESS A, YES.",
                    ]
                } else if pipe && prints && stack {
                    [
                        "ALL THREE CLUES READ.", "RETURN TO ROAD WORKER",
                        "AT SOUTHWEST ENTRANCE.", "REPORT YOUR FINDINGS.",
                    ]
                } else {
                    [
                        "FOLLOW TALL TALE TRAIL.",
                        if pipe { "CULVERT: READ." } else { "READ THE CULVERT." },
                        if prints { "TRACKS: READ." } else { "READ TRACKS BY THE POOL." },
                        if stack { "TIMBER: READ." } else { "READ THE TIMBER STACK." },
                    ]
                }));
            }
            if !has("EVENT_MN_CUP_FIELD_ROWE_GIFT") {
                return Some(note_at(Town("ELY"), Pines, "ROWE'S FIELD TRIAL", if has("EVENT_MN_CUP_FIELD_ROWE_WON") {
                    [
                        "THE TRIAL IS WON.", "ASK ROWE AT FIELD STATION",
                        "FOR HIS LEFTOVERS PRIZE.", "RETURN VIA ANNEX.",
                    ]
                } else if !has("EVENT_MN_SURVEY_PRIZE") {
                    [
                        "FIELD STATION EAST CLERK", "HAS 3 PP UP FOR YOU.",
                        "ROWE'S OPTIONAL TRIAL:", "FOUR PARTNERS LV 58-61.",
                    ]
                } else {
                    [
                        "THE FIELD MAP IS READY.", "RETURN TO ROWE AT THE",
                        "FIELD STATION FOR BATTLE.", "FOUR PARTNERS LV 58-61.",
                    ]
                }));
            }
            if !has("EVENT_MN_SURVEY_PRIZE") {
                return Some(note_at(Town("ELY"), Pines, "FIELD EXPEDITION", [
                    "BOTH REPORTS SUBMITTED.", "ROWE'S TRIAL WON.",
                    "FIELD STATION EAST CLERK", "STILL HAS YOUR 3 PP UP.",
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
                    "VISIT HARBOR WORKSHOP",
                    "SOUTH OF THE CLINIC.",
                    "MEET THE ENGINEER FIRST.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_NORTH_BELL_CLEARED") {
            return Some(note_at(
                Town("DULUTH"),
                Harbor,
                "THE NORTH BELL",
                if has("EVENT_MN_N2_NORTH_BELL_GUARD_WON") {
                    [
                        "VOSS LOST. GET MANIFEST.",
                        "THE HOLD SCENE CONTINUES.",
                        "IF NEEDED, TALK TO THE",
                        "LOADER OR CADET IN HOLD.",
                    ]
                } else {
                    [
                        "SOUTHWEST DOCKS: SHIP.",
                        "BOARD THE NORTH BELL.",
                        "MIDDECK LADDER TO HOLD.",
                        "BATTLE VOSS FOR MANIFEST.",
                    ]
                },
            ));
        }
        return Some(note_at(
            Town("DULUTH"),
            Harbor,
            "SIGNAL THE SHORE",
            [
                "EXIT VIA SW GANGWAY.",
                "DOCK WEST TO SHORE.",
                "ROAD N THEN E: WORKSHOP.",
                "ENGINEER CAN SIGNAL GALE.",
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
                if has("EVENT_MN_SURF_GIFT_RECEIVED") {
                    [
                        "ROUTE 7 TO LEECH LAKE.",
                        "ELLE MEETS YOU ON ENTRY.",
                        "SHE SAW WHAT HAPPENED.",
                        "FOLLOW HER LEAD NORTH.",
                    ]
                } else {
                    [
                        "EAST PIER N OF OUTFITTER.",
                        "RANGER HAS HM SURF.",
                        "THEN ROUTE 7 N: LEECH.",
                        "ELLE MEETS YOU ON ENTRY.",
                    ]
                },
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
                "ROUTE 6 N: BRAINERD.",
                "RANGER MEETS ON ENTRY.",
                "CHALLENGE SIVREN IN SW",
                "GYM. THEN GET HM SURF.",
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
                    "ROUTE 3 NORTH OF MANKATO.",
                    "BATTLE THE ICE GRUNT",
                    "AT THE SOUTH APPROACH.",
                    "THEN GO TO MINNEAPOLIS.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_JO_MET") {
            return Some(note_at(
                Town("MINNEAPOLIS"),
                City,
                "THE SAME UNIFORMS",
                [
                    "CLERK TAKEN TO DISPATCH.",
                    "GO NORTH TO MINNEAPOLIS.",
                    "JO MEETS YOU ON ENTRY.",
                    "SHE NEEDS YOUR HELP.",
                ],
            ));
        }
        if !has("EVENT_MN_N2_JO_SEARCH_STARTED") {
            return Some(note_at(
                Town("MINNEAPOLIS"),
                City,
                "JO NEEDS HELP",
                [
                    "JO'S HOUSE IS SOUTH OF",
                    "RAIL DISPATCH, WEST BANK.",
                    "GO INSIDE FOR THE PAPERS.",
                    "ELLIS HAS NOT COME HOME.",
                ],
            ));
        }
        return Some(note_at(
            Town("MINNEAPOLIS"),
            City,
            "WHERE IS ELLIS?",
            [
                "NORTH TO RAIL DISPATCH.",
                "WEST OF THE CITY GYM.",
                "FOLLOW THE ENTRY AISLE.",
                "HEAR WHAT HAPPENED.",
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
        check(&["N2_CONVOY_LEFT"], 2, "FOLLOW THE CONVOY", "BATTLE THE ICE GRUNT");
        check(
            &["N2_CONVOY_LEFT", "N2_CONVOY_TAIL_DEFEATED"],
            2,
            "THE SAME UNIFORMS",
            "CLERK TAKEN TO DISPATCH. GO NORTH TO MINNEAPOLIS. JO MEETS YOU ON ENTRY.",
        );
        check(
            &["N2_CONVOY_LEFT", "N2_CONVOY_TAIL_DEFEATED", "N2_JO_MET"],
            2,
            "JO NEEDS HELP",
            "RAIL DISPATCH, WEST BANK. GO INSIDE FOR THE PAPERS.",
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
            "FOLLOW THE ENTRY AISLE. HEAR WHAT HAPPENED.",
        );
        assert!(lead(&flags(&["DELIVERED_ROCHESTER_PARCEL"]), &badges(0)).is_none());
        assert!(lead(&flags(&["REED_JOINED_ICE"]), &badges(2)).is_none());
        assert!(lead(&flags(&["ICE_CAPTIVE_RESCUED"]), &badges(2)).is_none());
    }
    #[test]
    fn watershed_notes_follow_each_actual_rescue_receipt() {
        let mut state = flags(&["LEAGUE_CHAMPION"]);
        for (receipt, heading, phrase) in [
            ("WATCH_BRIEF", "THE LOST ANCHOR", "TALK TO HER FIRST"),
            ("WATCH_DOCK", "THE LOST ANCHOR", "ORANGE ANCHOR"),
            ("WATCH_NET", "THE LOST ANCHOR", "THE ANCHOR IS UNTIED"),
            ("WATCH_FISH", "NESTING LANE", "ANJA OFFERS A FEN RIDE"),
            ("WATCH_FEN", "NESTING LANE", "EAST MARKER WEST OF ANJA"),
            ("WATCH_EAST", "NESTING LANE", "NORTHWEST TO NORTH RIB"),
            ("WATCH_NORTH", "NESTING LANE", "LOOBIT LANDED BETWEEN"),
            ("WATCH_BIRD", "STILLROOT RESCUE", "ANJA OFFERS A GROVE RIDE"),
            ("WATCH_GROVE", "STILLROOT RESCUE", "SAY YES TO HIS BATTLE"),
            ("WATCH_SOREN", "STILLROOT RESCUE", "FACE THE BIRD, PRESS A"),
            ("WATCH_RESCUED", "WATERSHED STEWARD", "REGISTER YOUR RESCUES"),
            ("WATCH_DONE", "WATERSHED STEWARD", "LUCKY EGG"),
        ] {
            state.insert(format!("EVENT_MN_{receipt}"));
            let result = lead(&state, &badges(8)).expect("active Watch objective");
            assert_eq!(result.heading, heading, "{receipt}");
            assert!(result.body.join(" ").contains(phrase), "{result:?}");
            assert!(result.body.iter().all(|line| line.len() <= 25), "{result:?}");
            assert_eq!(result.render().len(), 160 * 144 * 4);
            if receipt == "WATCH_FEN" {
                let mut reverse = state.clone();
                reverse.insert("EVENT_MN_WATCH_NORTH".into());
                let page = lead(&reverse, &badges(8)).expect("east marker remains");
                assert!(page.body.join(" ").contains("EAST MARKER IS STILL ON"));
                assert!(page.body.iter().all(|line| line.len() <= 25));
            }
        }
    }
    #[test]
    fn home_finale_note_names_real_arrival_and_only_pending_restoration_reward() {
        let mut state = flags(&[
            "LEAGUE_CHAMPION", "SURVEY_RESTORED", "WATCH_BRIEF", "WATCH_FISH",
            "WATCH_BIRD", "WATCH_RESCUED", "WATCH_DONE", "WATCH_GIFT",
        ]);
        let pending = lead(&state, &badges(8)).expect("home finale");
        assert_eq!(pending.heading, "BACK TO THE RIVER");
        assert!(pending.body.join(" ").contains("WINONA: TAMARACK ON ENTRY"));
        assert!(pending.body.join(" ").contains("MOM: NW HOUSE DOWNSTAIRS."));
        assert!(pending.body.join(" ").contains("OPTIONAL MASTER BALL AT THE FIELD STATION."));
        state.insert("EVENT_MN_MASTER_BALL_RECEIVED".into());
        let claimed = lead(&state, &badges(8)).expect("home still pending");
        assert_eq!(claimed.heading, "BACK TO THE RIVER");
        assert!(claimed.body.join(" ").contains("SEE MOM DOWNSTAIRS IN THE NORTHWEST HOUSE."));
        assert!(!claimed.body.join(" ").contains("MASTER BALL"));
        state.insert("EVENT_MN_N2_HOME_FINALE_SEEN".into());
        assert!(lead(&state, &badges(8)).is_none());
        for page in [pending, claimed] {
            assert!(page.body.iter().all(|line| line.len() <= 25));
            assert_eq!(page.render().len(), 160 * 144 * 4);
        }
    }

    #[test]
    fn field_expedition_notes_follow_actual_clue_reports_and_both_prizes() {
        let mut state = flags(&[
            "LEAGUE_CHAMPION",
            "WATCH_BRIEF", "WATCH_FISH", "WATCH_BIRD", "WATCH_RESCUED",
            "WATCH_DONE", "WATCH_GIFT", "N2_HOME_FINALE_SEEN",
            "REED_CHAMPION_DEFEATED",
        ]);
        let next = |state: &BTreeSet<String>, heading: &str, phrase: &str| {
            let page = lead(state, &badges(8)).expect("field expedition objective");
            assert_eq!(page.heading, heading);
            assert!(page.body.join(" ").contains(phrase), "{page:?}");
            assert!(page.body.iter().all(|line| line.len() <= 25));
            assert_eq!(page.render().len(), 160 * 144 * 4);
        };
        next(&state, "FIELD EXPEDITION", "FALLEN BIRCH: WEST PATH");
        for (receipt, phrase) in [
            ("ANCIENT_MIRE_TIMBER", "BIRCH: READ."),
            ("ANCIENT_MIRE_FOOTPRINT", "PRINTS: READ."),
            ("ANCIENT_MIRE_MOSS", "WHAT MOVED AGAINST"),
            ("ANCIENT_MIRE_TRACKS_READ", "REPORT BIRCH TO ROWE."),
            ("SURVEY_GROVE", "READ THE CULVERT."),
            ("TALL_TALE_CULVERT_READ", "CULVERT: READ."),
            ("TALL_TALE_PRINTS_READ", "TRACKS: READ."),
            ("TALL_TALE_STACK_READ", "RETURN TO ROAD WORKER"),
            ("TALL_TALE_CAMP_DIRECTIONS", "FIND THE BLOCKED TIMBER"),
            ("TALL_TALE_CAMP_PATH_ACKNOWLEDGED", "READ THE MARKED LOG."),
            ("TALL_TALE_LOG_ACCOUNT_READ", "REPORT WHAT YOU FOUND."),
            ("TALL_TALE_OX_REVEALED", "REPORT WHAT YOU FOUND."),
            ("TALL_TALE_CAMP_KEEPER_REVEALED", "REPORT BOTH TO ROWE."),
        ] {
            state.insert(format!("EVENT_MN_{receipt}"));
            next(&state, "FIELD EXPEDITION", phrase);
        }
        state.insert("EVENT_MN_SURVEY_TALE".into());
        next(&state, "ROWE'S FIELD TRIAL", "HAS 3 PP UP FOR YOU.");
        // Both prizes may be collected in either order. Never hide the
        // unclaimed PP UP behind the optional battle reward.
        let mut clerk_first = state.clone();
        clerk_first.insert("EVENT_MN_SURVEY_PRIZE".into());
        next(&clerk_first, "ROWE'S FIELD TRIAL", "FIELD STATION FOR BATTLE.");
        state.insert("EVENT_MN_CUP_FIELD_ROWE_WON".into());
        next(&state, "ROWE'S FIELD TRIAL", "FOR HIS LEFTOVERS PRIZE.");
        state.insert("EVENT_MN_CUP_FIELD_ROWE_GIFT".into());
        next(&state, "FIELD EXPEDITION", "STILL HAS YOUR 3 PP UP.");
        state.insert("EVENT_MN_SURVEY_PRIZE".into());
        next(&state, "WATERSHED STEWARD", "CHAMPION CUP IN ELY.");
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
        check(&["REED_WORKER_RELEASED"], 5, "THE LAKE BADGE", "CHALLENGE SIVREN IN SW GYM. THEN GET HM SURF.");
        check(
            &["REED_WORKER_RELEASED", "N2_NORTH_EXPEDITION"],
            6,
            "THE SHORE WITNESS",
            "EAST PIER N OF OUTFITTER. RANGER HAS HM SURF. THEN ROUTE 7 N: LEECH.",
        );
        check(
            &["REED_WORKER_RELEASED", "N2_NORTH_EXPEDITION", "SURF_GIFT_RECEIVED"],
            6,
            "THE SHORE WITNESS",
            "ROUTE 7 TO LEECH LAKE. ELLE MEETS YOU ON ENTRY.",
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
        check(&["DEPOT_CLEARED"], 7, "THE TWO TIMES", "HARBOR WORKSHOP SOUTH OF THE CLINIC");
        check(
            &["DEPOT_CLEARED", "N2_NORTH_BELL_BRIEFED"],
            7,
            "THE NORTH BELL",
            "SOUTHWEST DOCKS: SHIP. BOARD THE NORTH BELL. MIDDECK LADDER TO HOLD. BATTLE VOSS FOR MANIFEST.",
        );
        check(
            &["DEPOT_CLEARED", "N2_NORTH_BELL_BRIEFED", "N2_NORTH_BELL_GUARD_WON"],
            7,
            "THE NORTH BELL",
            "VOSS LOST. GET MANIFEST. THE HOLD SCENE CONTINUES. IF NEEDED, TALK TO THE LOADER OR CADET IN HOLD.",
        );
        check(
            &[
                "DEPOT_CLEARED",
                "N2_NORTH_BELL_BRIEFED",
                "N2_NORTH_BELL_CLEARED",
            ],
            7,
            "SIGNAL THE SHORE",
            "EXIT VIA SW GANGWAY. DOCK WEST TO SHORE. ROAD N THEN E: WORKSHOP.",
        );
        assert!(lead(&flags(&["LIGHTHOUSE_SIGNAL"]), &badges(7)).is_none());
        assert!(lead(&flags(&["SURVEY_RESTORED"]), &badges(7)).is_none());
    }
}
