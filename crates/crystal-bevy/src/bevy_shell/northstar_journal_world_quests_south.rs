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
                        "THE BLUE KITE IS HOME.",
                        "TWO GOOD KNOTS NOW",
                        "KEEP IT IN THE SKY.",
                        "THE LUCKY CLIP IS YOURS.",
                    ],
                )
            } else if has(q::KITE_FOUND) {
                (
                    Town("WINONA"),
                    [
                        "YOU FOUND THE KITE!",
                        "RETURN TO THE KITE KID",
                        "IN WINONA. LEAVE ROOM",
                        "FOR HIS THANK-YOU.",
                    ],
                )
            } else if has(q::KITE_CLUE) {
                (
                    Road(1),
                    [
                        "LOOK FOR A BLUE BUNDLE",
                        "ON THE FISHING DOCK",
                        "SOUTH OF THE BLUFF.",
                        "THE CREEK KID SAW IT.",
                    ],
                )
            } else if has(q::KITE) {
                (
                    Town("WINONA"),
                    [
                        "ASK THE NET MENDER",
                        "IN WINONA'S NET HOUSE.",
                        "HE SAW WHICH WAY THE",
                        "BROKEN KITE FLEW.",
                    ],
                )
            } else {
                (
                    Town("WINONA"),
                    [
                        "A KITE FLEW AWAY!",
                        "TALK TO THE KITE KID",
                        "IN WINONA, BY THE",
                        "SOUTH PATH.",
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
                        "RETURN TO THE SEEDER",
                        "IN MANKATO SEED HOUSE.",
                        "KEEP AN ITEM SLOT FREE.",
                    ],
                )
            } else if has(q::SEED_LOW) && has(q::SEED_HIGH) {
                (
                    Road(2),
                    [
                        "TALK TO THE DRAIN",
                        "KEEPER BY THE BRIDGE.",
                        "USE BOTH FIELD NOTES",
                        "TO CHOOSE A FIX.",
                    ],
                )
            } else if has(q::SEED) {
                (
                    Road(2),
                    [
                        "READ BOTH FIELD BOARDS:",
                        "LIND FARM AND NURSERY",
                        "BANK ON ROUTE 2.",
                        "COMPARE THE SOIL.",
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
                    "RETURN TO THE CASE",
                    "DESIGNER AT PULSE LAB.",
                    "TELL HER WHAT THE LOT",
                    "RECORD SHOWED.",
                ]
            } else if has(q::PULSE_NOTE) {
                [
                    "AT DEVICE WORKS, READ",
                    "THE TRACE LABEL STATION",
                    "THEN ASK THE PARTS",
                    "INSPECTOR TO CHECK IT.",
                ]
            } else if has(q::PULSE) {
                [
                    "ASK THE DINER AT THE",
                    "COMMUNITY KITCHEN.",
                    "WHAT DID THE DEMO'S",
                    "TWO LABELS SAY?",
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
                    "VISIT THE FIRST",
                    "EXHIBITOR IN THE FAIR",
                    "EXHIBITION HALL.",
                    "HEAR JUNE'S RESULT.",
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
                    "ASK THE CROP GROWER",
                    "AT FAIR AGRICULTURE",
                    "HALL HOW TO WELCOME",
                    "A NERVOUS PARTNER.",
                ]
            } else if has(q::SHOW) {
                [
                    "GET A SOFT RIBBON",
                    "FROM THE LEARNER IN",
                    "FAIR CRAFT HOUSE.",
                    "TOTLIT IS SHY.",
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
