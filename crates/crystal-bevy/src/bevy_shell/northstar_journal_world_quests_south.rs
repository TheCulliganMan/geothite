//! Step-specific Side Trips pages for the southern optional adventures.
//! Current flags decide the clue and destination; nothing advances here.
use super::super::{
    Landscape::{Bluffs, City, Farm},
    Road, Town, Trip,
};
use crystal_assets::world_quests_south as q;
use std::collections::BTreeSet;
pub(super) fn count(pack: &str) -> usize {
    if pack
        .split('+')
        .any(|id| id == "northstar-mille-lacs-basin-v1")
    {
        4
    } else {
        0
    }
}
pub(super) fn trip(i: usize, flags: &BTreeSet<String>) -> Trip {
    let has = |f: &str| flags.contains(f);
    match i {
        0 => {
            let (dest, clues) = if has(q::KITE_DONE) {
                (
                    Town("WINONA"),
                    [
                        "YOU RETURNED THE KITE",
                        "TO THE KID IN WINONA.",
                        "YOU GOT A QUICK CLAW.",
                        "LET A POKEMON HOLD IT.",
                    ],
                )
            } else if has(q::KITE_FOUND) {
                (
                    Town("WINONA"),
                    [
                        "RETURN IT TO THE KID",
                        "SOUTHWEST OF WINONA'S",
                        "FIELD STATION.",
                        "KEEP AN ITEM SLOT FREE.",
                    ],
                )
            } else if has(q::KITE_CLUE) {
                (
                    Road(1),
                    [
                        "TAKE ROUTE 1 WEST.",
                        "GO SOUTH AT THE BLUFF.",
                        "PICK UP THE BLUE KITE",
                        "ON THE CREEK DOCK.",
                    ],
                )
            } else if has(q::KITE) {
                (
                    Town("WINONA"),
                    [
                        "WINONA NET HOUSE IS SE",
                        "OF THE POKEMON CENTER.",
                        "ASK THE NET MENDER",
                        "ABOUT THE BLUE KITE.",
                    ],
                )
            } else {
                (
                    Town("WINONA"),
                    [
                        "A KID LOST A BLUE KITE.",
                        "LOOK SOUTHWEST OF THE",
                        "FIELD STATION IN WINONA.",
                        "ASK IF YOU CAN HELP.",
                    ],
                )
            };
            Trip {
                destination: dest,
                view: Bluffs,
                title: "THE LOST KITE",
                flag: Some(q::KITE_DONE),
                clues,
            }
        }
        1 => {
            let (dest, clues) = if has(q::SEED_DONE) {
                (
                    Town("MANKATO"),
                    [
                        "THE PRAIRIE SEEDLINGS",
                        "ARE STANDING STRAIGHT.",
                        "THE LOW BED DRAINS.",
                        "THE WILD GRASS STAYS.",
                    ],
                )
            } else if has(q::SEED_FIXED) {
                (
                    Town("MANKATO"),
                    [
                        "THE DRAIN IS CLEAR.",
                        "MANKATO SEED HOUSE JUST",
                        "E OF PRAIRIE GREENHOUSE.",
                        "KEEP AN ITEM SLOT FREE.",
                    ],
                )
            } else if has(q::SEED_LOW) && has(q::SEED_HIGH) {
                (
                    Road(2),
                    [
                        "DRAIN KEEPER AT EAST",
                        "END OF THE BRIDGE.",
                        "SHOW BOTH FIELD NOTES,",
                        "CHOOSE A FIX.",
                    ],
                )
            } else if has(q::SEED_LOW) {
                (
                    Road(2),
                    [
                        "LOW BOARD READ.",
                        "CROSS BRIDGE TO NE BANK.",
                        "NURSERY BOARD NORTH OF",
                        "TOOL SHED. READ IT.",
                    ],
                )
            } else if has(q::SEED_HIGH) {
                (
                    Road(2),
                    [
                        "HIGH BOARD READ.",
                        "CROSS BRIDGE WEST.",
                        "LIND FARM BOARD SE OF",
                        "WEST BANK FARMHOUSE.",
                    ],
                )
            } else if has(q::SEED) {
                (
                    Road(2),
                    [
                        "LIND FARM BOARD SE OF",
                        "FARMHOUSE ON WEST BANK.",
                        "CROSS BRIDGE: NURSERY",
                        "BOARD N OF TOOL SHED.",
                    ],
                )
            } else {
                (
                    Town("MANKATO"),
                    [
                        "AFTER THE PRAIRIE BADGE",
                        "ASK THE SEEDER IN THE",
                        "MANKATO SEED HOUSE.",
                        "SOMETHING IS WILTING.",
                    ],
                )
            };
            Trip {
                destination: dest,
                view: Farm,
                title: "THE WET SEED BED",
                flag: Some(q::SEED_DONE),
                clues,
            }
        }
        2 => {
            let clues = if has(q::PULSE_DONE) {
                [
                    "THE DEMO'S LABEL MATCHES",
                    "ITS VERIFIED LOT NUMBER.",
                    "PIPULSE AND VALORYTHM",
                    "HELPED TRACE THE FAULT.",
                ]
            } else if has(q::PULSE_QA) {
                [
                    "FROM DEVICE WORKS, EAST",
                    "ALONG SAME BANK TO",
                    "PULSE LAB. TELL DESIGNER",
                    "WHAT LOT RECORD SHOWED.",
                ]
            } else if has(q::PULSE_NOTE) {
                [
                    "SOUTH BRIDGE WEST TO",
                    "DEVICE WORKS W OF LAB.",
                    "READ TRACE LABEL STATION",
                    "THEN ASK INSPECTOR.",
                ]
            } else if has(q::PULSE) {
                [
                    "CROSS THE SOUTH BRIDGE.",
                    "COMMUNITY KITCHEN SE OF",
                    "TOWN, SOUTH OF GYM.",
                    "ASK DINER ABOUT LABELS.",
                ]
            } else {
                [
                    "AFTER THE CITY GYM,",
                    "MEET THE CASE DESIGNER",
                    "IN MINNEAPOLIS PULSE",
                    "LAB. A DEMO IS MIXED UP.",
                ]
            };
            Trip {
                destination: Town("MINNEAPOLIS"),
                view: City,
                title: "THE DEMO MONITOR",
                flag: Some(q::PULSE_DONE),
                clues,
            }
        }
        _ => {
            let clues = if has(q::SHOW_DONE) {
                [
                    "TOTLIT WALKED THROUGH",
                    "THE GATE BY ITSELF.",
                    "JUNE HAS ITS RIBBON.",
                    "YOU HAVE A FAIR KEEPSAKE.",
                ]
            } else if has(q::SHOW_READY) {
                [
                    "STAY IN ST PAUL.",
                    "FAIR EXHIBITION HALL",
                    "WEST OF BREEDER BARN.",
                    "ASK FIRST EXHIBITOR.",
                ]
            } else if has(q::SHOW_RIBBON) && has(q::SHOW_TIP) && has(q::SHOW_BATTLE) {
                [
                    "RETURN TO THE KEEPER",
                    "IN FAIR BREEDER BARN.",
                    "SHE'LL WALK JUNE AND",
                    "TOTLIT TO THE RING.",
                ]
            } else if has(q::SHOW_RIBBON) && has(q::SHOW_TIP) {
                [
                    "CHALLENGE JUNE TO HER",
                    "FRIENDLY MATCH BY THE",
                    "RAIL IN FAIR BREEDER",
                    "BARN. THEN TELL KEEPER.",
                ]
            } else if has(q::SHOW_RIBBON) {
                [
                    "E OF ST PAUL UNION DEPOT",
                    "FAIR AGRICULTURE HALL.",
                    "ASK THE CROP GROWER",
                    "HOW TO WELCOME TOTLIT.",
                ]
            } else if has(q::SHOW) {
                [
                    "STAY IN ST PAUL.",
                    "FAIR CRAFT HOUSE NE OF",
                    "BREEDER BARN. ASK THE",
                    "LEARNER FOR SOFT RIBBON.",
                ]
            } else {
                [
                    "AFTER THE ST PAUL GYM,",
                    "TALK TO THE KEEPER IN",
                    "FAIR BREEDER BARN.",
                    "JUNE HAS A FIRST SHOW.",
                ]
            };
            Trip {
                destination: Town("ST PAUL"),
                view: Farm,
                title: "JUNE'S FIRST SHOW",
                flag: Some(q::SHOW_DONE),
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
            q::KITE,
            q::KITE_DONE,
            &["MnWinona", "MnWinonaNetHouse", "MnR01C00R00"][..],
        ),
        (
            q::SEED,
            q::SEED_DONE,
            &["MnMankato", "MnMankatoSeedHouse", "MnR02C00R00"][..],
        ),
        (
            q::PULSE,
            q::PULSE_DONE,
            &[
                "MnMinneapolis",
                "MnMinneapolisPulseLab",
                "MnMinneapolisDeviceWorks",
                "MnMinneapolisCommunityKitchen",
            ][..],
        ),
        (
            q::SHOW,
            q::SHOW_DONE,
            &[
                "MnStPaul",
                "MnStPaulFairBreederBarn",
                "MnStPaulFairCraftHouse",
                "MnStPaulFairAgricultureHall",
                "MnStPaulFairExhibitionHall",
            ][..],
        ),
    ]
    .into_iter()
    .position(|(active, done, rooms)| {
        flags.contains(active) && !flags.contains(done) && rooms.contains(&map)
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn southern_notes_name_native_landmarks_and_track_both_seed_board_orders() {
        for (i, receipts, expected) in [
            (0, &[q::KITE][..], "NET HOUSE IS SE OF THE POKEMON CENTER"),
            (0, &[q::KITE, q::KITE_CLUE][..], "PICK UP THE BLUE KITE"),
            (0, &[q::KITE, q::KITE_FOUND][..], "KID SOUTHWEST OF WINONA'S FIELD STATION"),
            (1, &[q::SEED][..], "LIND FARM BOARD SE OF FARMHOUSE ON WEST BANK"),
            (1, &[q::SEED, q::SEED_LOW][..], "NURSERY BOARD NORTH OF TOOL SHED"),
            (1, &[q::SEED, q::SEED_HIGH][..], "LIND FARM BOARD SE OF WEST BANK FARMHOUSE"),
            (1, &[q::SEED, q::SEED_LOW, q::SEED_HIGH][..], "DRAIN KEEPER AT EAST END OF THE BRIDGE"),
            (1, &[q::SEED, q::SEED_FIXED][..], "E OF PRAIRIE GREENHOUSE"),
            (2, &[q::PULSE][..], "SOUTH BRIDGE. COMMUNITY KITCHEN SE OF TOWN, SOUTH OF GYM"),
            (2, &[q::PULSE, q::PULSE_NOTE][..], "DEVICE WORKS W OF LAB. READ TRACE LABEL STATION"),
            (2, &[q::PULSE, q::PULSE_QA][..], "EAST ALONG SAME BANK TO PULSE LAB"),
            (3, &[q::SHOW][..], "STAY IN ST PAUL. FAIR CRAFT HOUSE NE OF BREEDER BARN"),
            (3, &[q::SHOW, q::SHOW_RIBBON][..], "E OF ST PAUL UNION DEPOT FAIR AGRICULTURE HALL"),
            (3, &[q::SHOW, q::SHOW_READY][..], "STAY IN ST PAUL. FAIR EXHIBITION HALL WEST OF BREEDER BARN"),
        ] {
            let state = receipts.iter().map(|r| (*r).to_owned()).collect();
            let page = trip(i, &state);
            assert!(page.clues.join(" ").contains(expected), "{:?}", page.clues);
            assert!(page.clues.iter().all(|line| line.len() <= 24));
            assert!(!state.contains(page.flag.expect("unclaimed reward")));
        }
    }
}
