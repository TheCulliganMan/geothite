//! Live field assignment and the six prints from Josie's roll of film.

use std::collections::BTreeSet;

use crystal_assets::northstar_friend::{MANIFEST, PRACTICE, STOPS, VOUCHER, current_stop};

use super::Landscape::{Bluffs, Farm, Harbor, Pines, Stars};
use super::{Entry, Road, Section, Town, note, note_at};

pub(super) fn enabled(pack: &str) -> bool {
    pack.split('+').any(|part| part == MANIFEST)
}

pub(super) fn field_test_due(flags: &BTreeSet<String>, badges: &[bool; 8], pack: &str) -> bool {
    enabled(pack)
        && !badges[0]
        && !flags.contains("EVENT_MN_GYM_1_DEFEATED")
        && flags.contains("EVENT_MN_R01_PARCEL_RECEIVED")
        && !flags.contains(STOPS[2].done)
}

pub(super) fn ready_for_bluff(flags: &BTreeSet<String>) -> bool {
    current_stop(|flag| flags.contains(flag)) == 2
        && PRACTICE.iter().filter(|&&f| flags.contains(f)).count() >= 2
}

pub(super) fn assignment(flags: &BTreeSet<String>) -> Entry {
    let has = |name: &str| flags.contains(name);
    let index = current_stop(has);
    let mut entry = match index {
        0 => note_at(
            Road(1),
            Bluffs,
            "A FRIEND WITH A CAMERA",
            [
                "LEAVE WINONA TO THE WEST.",
                "MEET JOSIE ON ROUTE 1",
                "BY THE FIRST GRASS.",
                "VAREL'S FIELD TEST.",
            ],
        ),
        1 => note_at(
            Road(1),
            Farm,
            "NELSON FARM",
            [
                "VAREL'S FIELD TEST",
                "GO WEST FROM WINONA.",
                "HEAD NORTH AT THE GRASS.",
                "FIND JOSIE IN THE FARM.",
            ],
        ),
        2 => {
            let [brook, lena, pat] = PRACTICE.map(has);
            let wins = [brook, lena, pat].into_iter().filter(|won| *won).count();
            if wins >= 2 {
                note_at(
                    Road(1),
                    Bluffs,
                    "FIELD TEST / 2 OF 2",
                    [
                        "WEST OF NELSON FARM,",
                        "CLIMB THE BLUFF STEPS.",
                        "BEAT JOSIE'S TEAM.",
                        "REST FREE AT THE FARM.",
                    ],
                )
            } else {
                let mut practice = note_at(
                    Road(1),
                    Farm,
                    "ROUTE 1 / WIN TWO",
                    [
                        "BROOK SOUTH OF THE FARM",
                        "LENA BY THE CREEK",
                        "PAT UP ON THE BLUFF",
                        "THEN JOSIE ON THE BLUFF.",
                    ],
                );
                for (line, won) in practice.body.iter_mut().zip([brook, lena, pat]) {
                    line.insert_str(0, if won { "+ " } else { "- " });
                }
                practice.heading = format!("ROUTE 1 / {wins} OF 2 WINS");
                practice
            }
        }
        3 => note_at(
            Road(2),
            Farm,
            "PRAIRIE BRIDGE",
            [
                "AFTER THE CARE BADGE,",
                "TAKE ROUTE 2 WEST FROM",
                "ROCHESTER. FIND JOSIE",
                "AT THE BRIDGE. LV 16",
            ],
        ),
        4 => note_at(
            Town("BRAINERD"),
            Pines,
            "THE NEST",
            [
                "AFTER THE ST. PAUL GYM,",
                "MEET JOSIE WHERE THE",
                "BRAINERD FISHING PIER",
                "MEETS THE SHORE. LV 28",
            ],
        ),
        5 => note_at(
            Town("DULUTH"),
            Harbor,
            "THE BASKETS",
            [
                "AFTER THE PINE BADGE,",
                "FIND THE FISHER ON THE",
                "DULUTH PIER. JOSIE IS",
                "JUST NORTH. LV 38",
            ],
        ),
        6 => note_at(
            Town("ELY"),
            Stars,
            "ONE FRAME LEFT",
            [
                "EARN ALL EIGHT BADGES.",
                "MEET JOSIE AT ELY,",
                "LEFT OF THE LEAGUE",
                "ENTRANCE. LV 47",
            ],
        ),
        _ if has(STOPS[7].done) => note_at(
            Town("WINONA"),
            Bluffs,
            "THE TIN IS YOURS",
            [
                "ALL SIX PRINTS ARE HERE.",
                "UP OR DOWN TO BROWSE.",
                "REMATCH JOSIE IN WINONA",
                "EAST OF THE LAB. LV 60",
            ],
        ),
        _ => note_at(
            Town("WINONA"),
            Bluffs,
            "BACK TO THE FORT",
            [
                "AFTER YOU WIN THE LEAGUE,",
                "GO HOME TO WINONA.",
                "JOSIE IS BY THE RIVER",
                "EAST OF THE LAB. LV 60",
            ],
        ),
    };
    if !has("EVENT_MN_STARTER_RECEIVED") {
        entry = note_at(
            Town("WINONA"),
            Bluffs,
            "THE FIRST PHOTO",
            [
                "CHOOSE A PARTNER AT",
                "THE FIELD STATION IN",
                "WINONA. JOSIE WILL BE",
                "ON ROUTE 1 TO THE WEST.",
            ],
        );
    }
    entry
}

pub(super) fn page(flags: &BTreeSet<String>, index: usize, pack: &str) -> Entry {
    // The boot print opens at the farmhouse. Each win up to Ely adds one.
    let marks: Vec<_> = STOPS[1..7].iter().map(|s| flags.contains(s.done)).collect();
    let stamped = marks[1] && pack.split('+').any(|part| part == VOUCHER);
    let mut entry = match index {
        0 if stamped && !flags.contains("EVENT_MN_GYM_1_DEFEATED") => note_at(
            Town("ROCHESTER"),
            Bluffs,
            "THE STAMPED PRINT",
            [
                "GO WEST TO ROCHESTER.",
                "YOUR GYM VOUCHER IS ON",
                "THE BACK OF PHOTO 02.",
                "UP OR DOWN TO BROWSE.",
            ],
        ),
        0 => assignment(flags),
        n if !marks[n - 1] => note(
            Stars,
            "UNDEVELOPED",
            [
                "SAVE THIS SPACE.",
                "THERE'S MORE OF THE",
                "ROLL TO COME.",
                "UP OR DOWN FOR PHOTOS.",
            ],
        ),
        1 => note(
            Farm,
            "01 / RIVER SHELLS",
            [
                "WHAT WE THOUGHT WAS DIRT",
                "TURNED OUT TO BE SHELLS.",
                "I USED TO SWIM HERE.",
                "- JOSIE",
            ],
        ),
        2 if stamped => note(
            Bluffs,
            "02 / GYM VOUCHER",
            [
                "ROCHESTER / TEST PASSED",
                "TAPDUCK'S BEAK FILLED",
                "THE FRONT. I STAMPED THE",
                "BACK. - JOSIE",
            ],
        ),
        2 => note(
            Bluffs,
            "02 / THE OLD FORT",
            [
                "THE FORT IS A SPECK.",
                "THE BEAK FILLS HALF",
                "THE PICTURE.",
                "- JOSIE",
            ],
        ),
        3 => note(
            Farm,
            "03 / UNDER THE BRIDGE",
            [
                "THE KIDS SAY THE CREEK",
                "USED TO REACH THE TOP",
                "STRIPE. I BELIEVE THEM.",
                "- JOSIE",
            ],
        ),
        4 => note(
            Pines,
            "04 / TWO BLURS",
            [
                "THAT BROWN STREAK IS",
                "MY GOOD JACKET. THE",
                "NEST MADE IT INTACT.",
                "- JOSIE",
            ],
        ),
        5 => note(
            Harbor,
            "05 / ROOM FOR ONE",
            [
                "GREYTAG HAS THREE",
                "BASKETS TO HIMSELF.",
                "HE STILL WANTS MINE.",
                "- JOSIE",
            ],
        ),
        _ => note(
            Stars,
            "06 / BOTH OF US",
            [
                "IF YOU LOOK UNDER THE",
                "STRAP YOU CAN SEE WE'RE",
                "BOTH LAUGHING.",
                "- JOSIE",
            ],
        ),
    };
    entry.section = Section::Photos(index);
    entry.marks = marks;
    entry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bluff_print_keeps_its_stamp_after_the_gym() {
        let pack = format!("{MANIFEST}+{VOUCHER}");
        let mut flags = BTreeSet::from([
            "EVENT_MN_STARTER_RECEIVED".to_owned(),
            STOPS[0].done.to_owned(),
            STOPS[1].done.to_owned(),
        ]);
        assert_eq!(page(&flags, 2, &pack).heading, "UNDEVELOPED");
        flags.insert(STOPS[2].done.to_owned());
        assert_eq!(page(&flags, 2, MANIFEST).heading, "02 / THE OLD FORT");
        assert!(page(&flags, 0, &pack).body[1].contains("VOUCHER"));
        let print = page(&flags, 2, &pack);
        assert_eq!(print.heading, "02 / GYM VOUCHER");
        assert!(print.body.iter().all(|line| line.len() <= 25));
        flags.insert("EVENT_MN_GYM_1_DEFEATED".into());
        assert_eq!(page(&flags, 2, &pack).body, print.body);
        assert_eq!(page(&flags, 0, &pack).heading, "PRAIRIE BRIDGE");
    }

    #[test]
    fn friend_album_tracks_real_wins_and_only_appears_in_the_new_edition() {
        let (trail, photos, gyms) = (Section::Trail, Section::Photos(0), Section::Gyms);
        assert_eq!(trail.next(trail, "northstar-ice-out-v1"), gyms);
        assert_eq!(trail.next(trail, MANIFEST), photos);
        assert_eq!(photos.next(trail, MANIFEST), gyms);
        assert_eq!(gyms.previous(trail, MANIFEST), photos);
        assert_eq!(photos.previous(trail, MANIFEST), trail);
        assert_eq!(photos.browse(-1, ""), Some(Section::Photos(6)));
        let mut flags = BTreeSet::from([
            "EVENT_MN_STARTER_RECEIVED".to_owned(),
            "EVENT_MN_R01_PARCEL_RECEIVED".to_owned(),
        ]);
        for stop in STOPS {
            for (index, visit) in STOPS.iter().enumerate().take(7) {
                let entry = page(&flags, index, MANIFEST);
                assert!(
                    entry.heading.len() <= 25 && entry.body.iter().all(|line| line.len() <= 25),
                    "{entry:?}"
                );
                assert_eq!(entry.render().len(), 160 * 144 * 4);
                if index > 0 {
                    assert_eq!(entry.heading != "UNDEVELOPED", flags.contains(visit.done));
                }
            }
            assert_eq!(
                field_test_due(&flags, &[false; 8], MANIFEST),
                !flags.contains(STOPS[2].done)
            );
            assert!(!field_test_due(&flags, &[true; 8], MANIFEST));
            if stop.actor == "MN_FRIEND_BLUFF" {
                flags.insert(PRACTICE[1].into());
                assert!(assignment(&flags).body[1].starts_with("+ LENA"));
                flags.insert(PRACTICE[2].into());
                assert_eq!(assignment(&flags).body[2], "BEAT JOSIE'S TEAM.");
            }
            flags.insert(stop.done.into());
        }
        assert!(page(&flags, 0, MANIFEST).body[2].starts_with("REMATCH"));
    }
}
