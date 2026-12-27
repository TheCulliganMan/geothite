//! The western towns offer two genuine optional activities, separate from
//! the older ranger observations and prairie trainer circuit. Read their
//! real native event receipts; never set an event or grant a reward here.
use super::super::{Landscape::{Farm, Harbor, Rail}, Town, Trip};
use std::collections::BTreeSet;

const WATCH: &str = "EVENT_MN_RED_RIVER_WATCH";
const MARK: &str = "EVENT_MN_MOORHEAD_GAUGE_READ";
const NORTH: &str = "EVENT_MN_RED_RIVER_NORTH_READ";
const SOUTH: &str = "EVENT_MN_RED_RIVER_SOUTH_READ";
const WATCH_DONE: &str = "EVENT_MN_RED_RIVER_WATCH_DONE";
const CIRCUIT: &str = "EVENT_MN_DETROIT_LAKE_CIRCUIT";
const BRIEF: &str = "EVENT_MN_DETROIT_CIRCUIT_BRIEF";
const CATCH: &str = "EVENT_MN_DETROIT_CIRCUIT_CATCH";
const WIN: &str = "EVENT_MN_DETROIT_CIRCUIT_WON";

pub(super) fn count(pack: &str) -> usize {
    usize::from(pack.split('+').any(|part| part == "northstar-mille-lacs-basin-v1")) * 2
}

pub(super) fn trip(index: usize, flags: &BTreeSet<String>) -> Trip {
    let has = |flag: &str| flags.contains(flag);
    if index == 0 {
        let clues = if has(WATCH_DONE) {
            [
                "SOUTH OUTLET IS OPEN.",
                "BANKMAW CLEARED SILT.",
                "YOU EARNED SOFT SAND.",
                "RIVER SUPPLIES ARE OPEN.",
            ]
        } else if !has(WATCH) {
            [
                "WEST TO MOORHEAD ON R16.",
                "ASK THE RIVER NEIGHBOR",
                "ABOUT RED RIVER WATCH.",
                "READ THE OLD FLOOD MARK.",
            ]
        } else if !has(MARK) {
            [
                "READ THE OLD FLOOD MARK",
                "BY THE RIVER AT THE",
                "NORTH END OF MOORHEAD.",
                "THEN FIND NORTH STAFF.",
            ]
        } else if !has(NORTH) {
            [
                "FROM THE OLD FLOOD MARK",
                "FOLLOW THE WALK SOUTH.",
                "READ THE NORTH STAFF",
                "ON THE EAST SIDE.",
            ]
        } else if !has(SOUTH) {
            [
                "THE NORTH BANK IS CLEAR.",
                "FOLLOW THE LEVEE SOUTH.",
                "READ THE SOUTH DRAIN",
                "AT THE END OF THE WALK.",
            ]
        } else {
            [
                "NORTH IS CLEAR, SOUTH",
                "DRAIN IS BACKING UP.",
                "RETURN TO THE NEIGHBOR.",
                "CHOOSE GATE; BAG SPACE.",
            ]
        };
        Trip {
            destination: Town("MOORHEAD"),
            view: Farm,
            title: "RED RIVER WATCH",
            flag: Some(WATCH_DONE),
            clues,
        }
    } else {
        let (view, clues) = if has(CIRCUIT) {
            if !has(BRIEF) {
                (
                    Harbor,
                    [
                        "REGISTRATION IS READY.",
                        "VISIT CITY BEACH IN",
                        "DETROIT LAKES. TALK TO",
                        "THE BEACH WARDEN.",
                    ],
                )
            } else if !has(CATCH) {
                (
                    Harbor,
                    [
                        "LAND ANY LOCAL FISH.",
                        "TRY OLD ROD FOR JIGLET.",
                        "USE THE BEACH OR ICE",
                        "HOLES WHEN FROZEN.",
                    ],
                )
            } else {
                (
                    Rail,
                    [
                        "A FISH IS ON RECORD!",
                        "RETURN TO GLACIER",
                        "STATION'S PORTER. KEEP",
                        if has(WIN) { "BAG ROOM: 2 LURE BALLS." }
                        else { "BAG ROOM: MYSTIC WATER." },
                    ],
                )
            }
        } else if has(WIN) {
            (
                Rail,
                [
                    "YOU EARNED MYSTIC WATER.",
                    "RETURN TO THE PORTER",
                    "FOR A NEW LAKE CIRCUIT.",
                    "EARN TWO LURE BALLS.",
                ],
            )
        } else {
            (
                Rail,
                [
                    "DETROIT LAKES STATION:",
                    "REGISTER WITH THE PORTER",
                    "FOR THE LAKE CIRCUIT.",
                    "PRIZE: MYSTIC WATER.",
                ],
            )
        };
        Trip {
            destination: Town("DETROIT LAKES"),
            view,
            title: "THE LAKE CIRCUIT",
            // The stamp records the first reward, even during a new round.
            // The actual clues are driven by CYCLE/BRIEF/CATCH first.
            flag: Some(WIN),
            clues,
        }
    }
}

pub(super) fn nearby(pack: &str, map: &str, flags: &BTreeSet<String>) -> Option<usize> {
    if count(pack) == 0 {
        return None;
    }
    // Optional rumour on the town itself, or its actual adjacent western
    // route after accepting. This selects only Side Trips, never main Trail.
    if !flags.contains(WATCH_DONE)
        && (map == "MnMoorhead"
            || (flags.contains(WATCH) && matches!(map, "MnR16C00R00" | "MnR16C01R00")))
    {
        return Some(0);
    }
    if map == "MnDetroitLakesStation"
        || (map == "MnDetroitLakes" && (!flags.contains(WIN) || flags.contains(CIRCUIT)))
        || (flags.contains(CIRCUIT) && matches!(map, "MnDetroitLakesApproach" | "MnR15C00R00"))
    {
        return Some(1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn western_watch_and_repeat_circuit_follow_real_receipts_without_shifting_old_cards() {
        let basin = "northstar-mille-lacs-basin-v1";
        let old = format!("{}+{}", crystal_assets::northstar_friend::CURRENT,
            crystal_assets::northstar_friend::BEACON);
        let pack = format!("{old}+{basin}");
        assert_eq!(count(&old), 0);
        assert_eq!(count(&pack), 2);
        let first = super::super::base_trip_count(&pack)
            + super::super::world_quests_south::count(&pack)
            + super::super::world_quests_north::count(&pack);
        assert_eq!(super::super::trip_count(&pack), first + 2);
        let mut flags = BTreeSet::new();
        for (map, index, title) in [
            ("MnMoorhead", 0, "RED RIVER WATCH"),
            ("MnDetroitLakesStation", 1, "THE LAKE CIRCUIT"),
        ] {
            assert_eq!(nearby(&old, map, &flags), None);
            assert_eq!(super::super::nearby_trip(&pack, map, &flags), Some(first + index));
            assert_eq!(super::super::trip(first + index - super::super::super::TRIPS.len(), &flags, &pack).title, title);
        }
        let check = |i, f: &BTreeSet<String>, expected: &str| {
            let t = trip(i, f);
            assert!(t.clues.iter().all(|line| line.chars().count() <= 24), "{:?}", t.clues);
            assert!(t.clues.join(" ").contains(expected), "{:?}", t.clues);
        };
        check(0, &flags, "RIVER NEIGHBOR");
        for (flag, expected) in [
            (WATCH, "OLD FLOOD MARK"),
            (MARK, "NORTH STAFF"),
            (NORTH, "SOUTH DRAIN"),
            (SOUTH, "CHOOSE GATE"),
            (WATCH_DONE, "SOFT SAND"),
        ] {
            flags.insert(flag.into());
            check(0, &flags, expected);
        }
        assert_eq!(nearby(&pack, "MnMoorhead", &flags), None);
        assert!(trip(0, &flags).completed(&flags, &pack));
        check(1, &flags, "REGISTER");
        for (flag, expected) in [
            (CIRCUIT, "WARDEN"),
            (BRIEF, "OLD ROD"),
            (CATCH, "MYSTIC WATER"),
        ] {
            flags.insert(flag.into());
            check(1, &flags, expected);
        }
        assert!(!trip(1, &flags).completed(&flags, &pack));
        // Reward receipt, not fishing alone, completes the first card.
        flags.insert(WIN.into());
        for receipt in [CIRCUIT, BRIEF, CATCH] { flags.remove(receipt); }
        assert!(trip(1, &flags).completed(&flags, &pack));
        check(1, &flags, "TWO LURE BALLS");
        flags.insert(CIRCUIT.into());
        check(1, &flags, "WARDEN");
        flags.insert(BRIEF.into());
        check(1, &flags, "OLD ROD");
        flags.insert(CATCH.into());
        check(1, &flags, "2 LURE BALLS");
        assert_eq!(nearby(&pack, "MnDetroitLakes", &flags), Some(1));
        assert_eq!(nearby(&pack, "MnMinneapolis", &flags), None);
    }
}
