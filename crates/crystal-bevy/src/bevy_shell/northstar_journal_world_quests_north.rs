//! Native Side Trips for the four northern local adventures. A page tracks
//! the real script receipts; it never sets a flag or advances a quest.
use super::super::{
    Landscape::{Harbor, Mine, Pines},
    Road, Town, Trip,
};
use crystal_assets::world_quests_north as q;
use std::collections::BTreeSet;

pub(super) fn count(pack: &str) -> usize {
    usize::from(
        pack.split('+')
            .any(|id| id == "northstar-mille-lacs-basin-v1"),
    ) * 4
}

pub(super) fn trip(i: usize, flags: &BTreeSet<String>) -> Trip {
    let has = |f: &str| flags.contains(f);
    match i {
        0 => {
            let clues = if has(q::MILL_PRIZE) {
                [
                    "ARLO'S APPRENTICE BOOK",
                    "HAS YOUR NAME IN IT.",
                    "THE WHEEL TURNS FREELY.",
                    "YOU EARNED METAL COAT.",
                ]
            } else if has(q::MILL_WON) {
                [
                    "YOU WON ARLO'S MATCH.",
                    "RETURN TO THE BENCH AT",
                    "THE LOGGING MUSEUM.",
                    "CLAIM YOUR METAL COAT.",
                ]
            } else if has(q::MILL_WHEEL) {
                [
                    "THE MODEL WHEEL TURNS!",
                    "TALK TO ARLO AT HIS",
                    "LOGGING MUSEUM BENCH.",
                    "TRY THE PRACTICE MATCH.",
                ]
            } else if has(q::MILL_NOTE) {
                [
                    "VISIT THE MILL MODEL",
                    "AT THE LOGGING MUSEUM.",
                    "IT IS TO THE RIGHT",
                    "OF THE CROSSCUT SAW.",
                ]
            } else if has(q::MILL) {
                [
                    "RIVER LIBRARY JUST NORTH",
                    "OF SURVEY DEPOT, SE OF",
                    "THE LOGGING MUSEUM.",
                    "RIVER NOTEBOOK: N SHELF.",
                ]
            } else {
                [
                    "VISIT THE LOGGING",
                    "MUSEUM IN GRAND RAPIDS.",
                    "ARLO AT THE OLD WHEEL",
                    "HAS A TEST FOR YOU.",
                ]
            };
            Trip {
                destination: Town("GRAND RAPIDS"),
                view: Mine,
                title: "THE WHEELWRIGHT",
                flag: Some(q::MILL_PRIZE),
                clues,
            }
        }
        1 => {
            let clues = if has(q::TALE_PRIZE) {
                if has(q::TALE_CHOICE) {
                    [
                        "THE HERITAGE HOUSE HAS",
                        "TWO PAGES: TALE AND",
                        "TRUE MARK. YOU EARNED",
                        "A LEAF STONE.",
                    ]
                } else {
                    [
                        "THE TRUE MARK IS ON",
                        "DISPLAY; THE TALE IS",
                        "SAFE IN THE ALBUM.",
                        "YOU EARNED LEAF STONE.",
                    ]
                }
            } else if has(q::TALE_DONE) {
                [
                    "YOUR DISPLAY IS READY.",
                    "RETURN TO THE ARCHIVIST",
                    "AT THE HERITAGE HOUSE.",
                    "CLAIM YOUR LEAF STONE.",
                ]
            } else if has(q::TALE_GATE) {
                [
                    "WEST DOOR TO NORTHWOODS.",
                    "THEN SOUTH TO BEMIDJI.",
                    "SW HERITAGE HOUSE: ASK",
                    "ARCHIVIST, CHOOSE LABEL.",
                ]
            } else if has(q::TALE_MARK) {
                [
                    "TAKE BEMIDJI NORTH ROAD.",
                    "IN NORTHWOODS TURN EAST",
                    "TALL TALE FOREST GATE.",
                    "ASK THE ATTENDANT.",
                ]
            } else if has(q::TALE) {
                [
                    "SPEAK TO THE OLD LOGGER",
                    "ACROSS THE SAME ROOM",
                    "IN THE HERITAGE HOUSE.",
                    "ASK ABOUT THREE CUTS.",
                ]
            } else {
                [
                    "VISIT THE HERITAGE",
                    "HOUSE IN BEMIDJI.",
                    "THE ARCHIVIST HAS AN",
                    "ODD DRAWING TO EXPLAIN.",
                ]
            };
            Trip {
                destination: Town("BEMIDJI"),
                view: Pines,
                title: "MARK ON THE TREE",
                flag: Some(q::TALE_PRIZE),
                clues,
            }
        }
        2 => {
            let (destination, clues) = if has(q::SNOW_PRIZE) {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "THE TRAVELER TOOK THE",
                        "SAFE SHORE TRAIL.",
                        "INA AND MARTA ARE GLAD.",
                        "YOU EARNED FOCUS BAND.",
                    ],
                )
            } else if has(q::SNOW_DONE) {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "YOUR REPORT IS IN.",
                        "RETURN TO MARTA AT THE",
                        "FALLS WARMING HOUSE.",
                        "CLAIM YOUR FOCUS BAND.",
                    ],
                )
            } else if has(q::SNOW_HUT) {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "ASK GUIDE WEST OF HUT.",
                        "SAY YES BACK TO FALLS.",
                        "MARTA'S WARMING HOUSE",
                        "S OF WEATHER STATION.",
                    ],
                )
            } else if has(q::SNOW_GAUGE) && has(q::SNOW_CHART) {
                (
                    Road(20),
                    [
                        "SKI GUIDE SE OF MART.",
                        "SAY YES TO RAINY RIVER.",
                        "HUT EAST OF GUIDE.",
                        "TELL INA SAFE LAND TRAIL",
                    ],
                )
            } else if has(q::SNOW_GAUGE) {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "READ THE ICE CHART IN",
                        "THE WEATHER STATION",
                        "NORTHEAST OF TOWN.",
                        "KEEP TO THE LAND TRAIL.",
                    ],
                )
            } else if has(q::SNOW_CHART) {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "READ THE THERMOMETER",
                        "IN THE WEATHER STATION",
                        "NORTHEAST OF TOWN.",
                        "NOTE THE WEATHER REPORT.",
                    ],
                )
            } else if has(q::SNOW) {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "READ BOTH BOARDS AT",
                        "THE WEATHER STATION",
                        "NORTHEAST OF TOWN.",
                        "TAKE NOTES FOR INA.",
                    ],
                )
            } else {
                (
                    Town("INTERNATIONAL FALLS"),
                    [
                        "TALK TO MARTA AT THE",
                        "FALLS WARMING HOUSE.",
                        "SHE WORRIES ABOUT HER",
                        "SISTER BY RAINY RIVER.",
                    ],
                )
            };
            Trip {
                destination,
                view: Pines,
                title: "RIVER WHITEOUT",
                flag: Some(q::SNOW_PRIZE),
                clues,
            }
        }
        _ => {
            let (destination, clues) = if has(q::LIGHT_PRIZE) {
                if has(q::LIGHT_CHOICE) {
                    (
                        Town("GRAND MARAIS"),
                        [
                            "SIV PAINTED THE CLIFF",
                            "LIGHT FOR UNCLE LEIF.",
                            "BOTH BEACONS SHINE.",
                            "YOU EARNED WATER STONE.",
                        ],
                    )
                } else {
                    (
                        Town("GRAND MARAIS"),
                        [
                            "SIV PAINTED THE HARBOR",
                            "LIGHT FOR UNCLE LEIF.",
                            "BOTH BEACONS SHINE.",
                            "YOU EARNED WATER STONE.",
                        ],
                    )
                }
            } else if has(q::LIGHT_DONE) {
                (
                    Town("GRAND MARAIS"),
                    [
                        "SIV FINISHED THE ART.",
                        "RETURN TO ARTIST HOUSE",
                        "IN GRAND MARAIS.",
                        "CLAIM YOUR WATER STONE.",
                    ],
                )
            } else if !has(q::LIGHT) {
                (
                    Road(11),
                    [
                        "VISIT SPLIT ROCK ON",
                        "ROUTE 11. FIND LEIF",
                        "IN THE KEEPER QUARTERS.",
                        "ASK ABOUT HIS NIECE.",
                    ],
                )
            } else if !has(q::LIGHT_SPLIT) {
                (
                    Road(11),
                    [
                        "LOOK THROUGH THE",
                        "TELESCOPE UPSTAIRS AT",
                        "SPLIT ROCK LIGHTHOUSE.",
                        "NOTE THE CLIFF BEAM.",
                    ],
                )
            } else if !has(q::LIGHT_HORN) {
                (
                    Road(11),
                    [
                        "READ THE FOG SIGNAL",
                        "EXHIBIT ON THE GROUND",
                        "FLOOR AT SPLIT ROCK.",
                        "TRY THE HORN SIGNAL.",
                    ],
                )
            } else if !has(q::LIGHT_MARAIS) {
                (
                    Town("GRAND MARAIS"),
                    [
                        "LOOK THROUGH THE",
                        "TELESCOPE UPSTAIRS AT",
                        "GRAND MARAIS BEACON.",
                        "NOTE ITS HARBOR LIGHT.",
                    ],
                )
            } else {
                (
                    Town("GRAND MARAIS"),
                    [
                        "ARTIST HOUSE SOUTHWEST",
                        "OF GRAND MARAIS CENTER.",
                        "SHOW SIV BOTH SKETCHES.",
                        "CHOOSE HER POSTCARD.",
                    ],
                )
            };
            Trip {
                destination,
                view: Harbor,
                title: "TWO LIGHTS",
                flag: Some(q::LIGHT_PRIZE),
                clues,
            }
        }
    }
}

pub(super) fn nearby(pack: &str, map: &str, flags: &BTreeSet<String>) -> Option<usize> {
    if count(pack) == 0 {
        return None;
    }
    [
        (
            q::MILL,
            q::MILL_PRIZE,
            &[
                "MnGrandRapids",
                "MnGrandRapidsLoggingMuseum",
                "MnGrandRapidsRiverLibrary",
            ][..],
        ),
        (
            q::TALE,
            q::TALE_PRIZE,
            &[
                "MnBemidji",
                "MnBemidjiHeritageHouse",
                "MnBemidjiTallTaleTrail",
                "MnTallTaleTrail",
                "MnBlueClayHollow",
                "MnCedarHollow",
                "MnTallTaleForestGate",
            ][..],
        ),
        (
            q::SNOW,
            q::SNOW_PRIZE,
            &[
                "MnInternationalFalls",
                "MnInternationalFallsWarmingHouse",
                "MnInternationalFallsWeatherStation",
                "MnRainyRiverIcefields",
                "MnRainyRiverWarmingHut",
                "MnR20C00R00",
            ][..],
        ),
        (
            q::LIGHT,
            q::LIGHT_PRIZE,
            &[
                "MnR11C00R02",
                "MnR11SplitRockLighthouse",
                "MnR11SplitRockLighthouseQuarters",
                "MnR11SplitRockLighthouseLantern",
                "MnGrandMarais",
                "MnGrandMaraisLighthouse",
                "MnGrandMaraisLighthouseQuarters",
                "MnGrandMaraisLighthouseLantern",
                "MnGrandMaraisArtistHouse",
            ][..],
        ),
    ]
    .into_iter()
    .position(|(start, prize, maps)| {
        flags.contains(start) && !flags.contains(prize) && maps.contains(&map)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn northern_side_trip_notes_name_actual_transport_and_return_landmarks() {
        for (i, receipt, cue) in [
            (0, q::MILL, "RIVER LIBRARY JUST NORTH OF SURVEY DEPOT"),
            (1, q::TALE_MARK, "NORTHWOODS TURN EAST TALL TALE FOREST GATE"),
            (1, q::TALE_GATE, "WEST DOOR TO NORTHWOODS. THEN SOUTH TO BEMIDJI."),
            (2, q::SNOW_HUT, "GUIDE WEST OF HUT. SAY YES BACK TO FALLS."),
        ] {
            let state = BTreeSet::from([q::MILL.into(), q::TALE.into(), q::SNOW.into(), receipt.into()]);
            let page = trip(i, &state);
            assert!(page.clues.join(" ").contains(cue), "{:?}", page.clues);
            assert!(page.clues.iter().all(|line| line.len() <= 24));
            assert!(!state.contains(page.flag.expect("unclaimed reward")));
        }
        let weather = BTreeSet::from([q::SNOW.into(), q::SNOW_GAUGE.into(), q::SNOW_CHART.into()]);
        let page = trip(2, &weather);
        assert!(page.clues.join(" ").contains("SKI GUIDE SE OF MART. SAY YES TO RAINY RIVER."));
        assert!(page.clues.join(" ").contains("HUT EAST OF GUIDE."));
        assert!(page.clues.join(" ").contains("SAFE LAND TRAIL"));
        assert!(page.clues.iter().all(|line| line.len() <= 24));
        let light = BTreeSet::from([q::LIGHT.into(), q::LIGHT_SPLIT.into(), q::LIGHT_HORN.into(), q::LIGHT_MARAIS.into()]);
        let page = trip(3, &light);
        assert!(page.clues.join(" ").contains("ARTIST HOUSE SOUTHWEST OF GRAND MARAIS CENTER."));
        assert!(page.clues.iter().all(|line| line.len() <= 24));
        assert!(!light.contains(q::LIGHT_PRIZE));
    }

    #[test]
    fn native_north_adventures_follow_stages_and_wait_for_reward() {
        let pack = "northstar-mille-lacs-basin-v1";
        assert_eq!(count(pack), 4);
        assert_eq!(count("northstar-other"), 0);
        let full = format!(
            "{}+{}+{}",
            crystal_assets::northstar_friend::CURRENT,
            crystal_assets::northstar_friend::BEACON,
            pack
        );
        let base = super::super::base_trip_count(&full);
        let south = super::super::world_quests_south::count(&full);
        let old = super::super::super::TRIPS.len();
        let blank = BTreeSet::new();
        assert_eq!(south, 4);
        assert_eq!(super::super::trip_count(&full), base + south + 4 + 2);
        assert_eq!(
            super::super::trip(base - old, &blank, &full).title,
            "THE LOST KITE"
        );
        assert_eq!(
            super::super::trip(base + south - old, &blank, &full).title,
            "THE WHEELWRIGHT"
        );
        let mut flags = BTreeSet::new();
        let case = [
            (
                0,
                q::MILL,
                q::MILL_NOTE,
                q::MILL_WON,
                q::MILL_PRIZE,
                "MnGrandRapidsLoggingMuseum",
                "RIVER NOTEBOOK",
                "METAL COAT",
            ),
            (
                1,
                q::TALE,
                q::TALE_MARK,
                q::TALE_DONE,
                q::TALE_PRIZE,
                "MnTallTaleForestGate",
                "FOREST GATE",
                "LEAF STONE",
            ),
            (
                2,
                q::SNOW,
                q::SNOW_GAUGE,
                q::SNOW_DONE,
                q::SNOW_PRIZE,
                "MnRainyRiverWarmingHut",
                "ICE CHART",
                "FOCUS BAND",
            ),
            (
                3,
                q::LIGHT,
                q::LIGHT_SPLIT,
                q::LIGHT_DONE,
                q::LIGHT_PRIZE,
                "MnGrandMaraisArtistHouse",
                "FOG SIGNAL",
                "WATER STONE",
            ),
        ];
        for (i, start, clue, done, prize, map, expected, reward) in case {
            assert_eq!(nearby(pack, map, &flags), None);
            flags.insert(start.into());
            assert_eq!(nearby(pack, map, &flags), Some(i));
            if i != 0 {
                flags.insert(clue.into());
            }
            assert!(trip(i, &flags).clues.join(" ").contains(expected));
            flags.insert(done.into());
            assert!(trip(i, &flags).clues.join(" ").contains(reward));
            assert_eq!(trip(i, &flags).flag, Some(prize));
            assert!(!flags.contains(prize));
            flags.insert(prize.into());
            assert!(trip(i, &flags).clues.join(" ").contains(reward));
            assert_eq!(nearby(pack, map, &flags), None);
        }
        for i in 0..4 {
            let t = trip(i, &flags);
            assert!(t.clues.iter().all(|line| line.chars().count() <= 24));
        }
    }
}
