//! Local directions for rooms with multiple entrances or a saved challenge.

use std::collections::BTreeSet;

use super::Landscape::{City, Harbor, Stars};
use super::{Entry, RuntimeShellSnapshot, Town, current, note, note_at};

pub(super) fn entry(snapshot: &RuntimeShellSnapshot) -> Option<Entry> {
    if !current::enabled(&snapshot.boot.modpack_id) {
        return None;
    }
    let flags = &snapshot.progression.active_event_flags;
    let room = &snapshot.overworld;
    if flags.contains("EVENT_MN_LEAGUE_RUN_ACTIVE") {
        let wins = snapshot
            .script_events
            .memory
            .get("wMnLeagueRun")?
            .parse()
            .ok()?;
        let walk_up = snapshot.boot.modpack_id.split('+').any(|part| part == crystal_assets::northstar_friend::SHORES)
            && snapshot.boot.modpack_id.split('+').any(|part| part == "northstar-mille-lacs-basin-v1");
        return league(&room.map_name, wins, walk_up);
    }
    if flags.contains("EVENT_MN_LEAGUE_CHAMPION") {
        if let Some(page) = cup(flags, &room.map_name) {
            return Some(page);
        }
    }
    if let Some(page) = restored_intake(flags, &room.map_name, &snapshot.boot.modpack_id) {
        return Some(page);
    }
    if flags.contains("EVENT_MN_ICE_CAPTIVE_RESCUED") {
        return None;
    }
    dispatch(flags, &room.map_name, room.tile.x, room.tile.y)
}

// Outside the Intake the Harbor badge reminder is right. Inside it, the
// real restored clean-bypass panel offers a freight lift back to Cedar.
// No Fly or clerk access is possible until the player leaves the chamber.
fn restored_intake(flags: &BTreeSet<String>, room: &str, pack: &str) -> Option<Entry> {
    if room != "MnBoundaryIntake"
        || !pack.split('+').any(|part| part == "northstar-mille-lacs-basin-v1")
        || !["EVENT_MN_VERDIGRIM_CLEAN_BYPASS", "EVENT_MN_KETTLURK_RELEASED", "EVENT_MN_SURVEY_RESTORED"]
            .into_iter().all(|flag| flags.contains(flag))
    {
        return None;
    }
    Some(note_at(Town("BOUNDARY WATERS"), Harbor, "BACK TO CEDAR", [
        "READ PANEL 3 AGAIN.",
        "FACE NORTH AT CLEAN",
        "BYPASS. ANSWER YES TO",
        "RIDE TO CEDAR TACKLE.",
    ]))
}

// The title survives a loss. Only the current run counter opens the next door.
fn league(room: &str, wins: usize, walk_up: bool) -> Option<Entry> {
    if wins == 5 {
        let directions = if room == "MnLeagueHallOfFame" {
            ["TALK TO THE ATTENDANT", "LEFT OF THE REGISTER."]
        } else {
            ["TAKE THE NORTH DOORS TO", "THE HALL OF FAME."]
        };
        return Some(note_at(
            Town("ELY"),
            Stars,
            "ELY LEAGUE / 5 OF 5",
            [
                directions[0],
                directions[1],
                "RECORD YOUR TEAM BEFORE",
                "RETURNING TO THE LOBBY.",
            ],
        ));
    }
    let &(target, next) = [
        ("MnLeagueRoom1", "FERN"),
        ("MnLeagueRoom2", "FLINT"),
        ("MnLeagueRoom3", "VEIL"),
        ("MnLeagueRoom4", "HALDEN"),
        ("MnLeagueChampion", "CASEY"),
    ]
    .get(wins)?;
    let heading = format!("ELY LEAGUE / {wins} OF 5");
    let challenge = if walk_up {
        // The centered arena's adjacent coord event starts the existing
        // consent dialogue. No lateral walk or manual interaction required.
        format!("WALK UP TO {next}.")
    } else {
        format!("TALK TO {next} TO BATTLE.")
    };
    let path = if room == target {
        "CHECK YOUR PARTY AND PP."
    } else {
        "FOLLOW THE NORTH DOORS."
    };
    Some(note(
        Stars,
        &heading,
        [
            path,
            &challenge,
            "A LOSS OR A LOBBY VISIT",
            "ENDS THIS RUN.",
        ],
    ))
}

// Cup rounds are saved independently, unlike the active League run.
// Local notes must not send the Champion back to unrelated Watch/Survey
// objectives while standing in an actual tournament arena.
fn cup(flags: &BTreeSet<String>, room: &str) -> Option<Entry> {
    let wins = [
        "EVENT_MN_CUP_VAREL", "EVENT_MN_CUP_BRANNIC",
        "EVENT_MN_CUP_NOREK", "EVENT_MN_CUP_REED",
    ].into_iter().take_while(|event| flags.contains(*event)).count();
    let prize = flags.contains("EVENT_MN_CUP_PRIZE");
    let lines = match (room, wins, prize) {
        ("MnChampionFinal", 4, false) => [
            "THE FINAL IS WON.",
            "SOUTH DOOR TO TRIAL HALL.",
            "ITS SOUTH DOOR TO ANNEX.",
            "EAST CLERK: SCOPE LENS.",
        ],
        ("MnChampionFinal", 4, true) => [
            "CUP PRIZE IS CLAIMED.",
            "SOUTH DOOR TO TRIAL HALL.",
            "ITS SOUTH DOOR TO ANNEX.",
            "HEAL OR LEAVE VIA LOBBY.",
        ],
        ("MnChampionFinal", 3, _) => [
            "REED WAITS AHEAD.",
            "SAY YES TO HIS BATTLE.",
            "SIX PARTNERS LV 72-76.",
            "YOU MAY HEAL BETWEEN.",
        ],
        ("MnChampionFinal", _, _) => [
            "RETURN SOUTH TO TRIALS.",
            "WIN THE OTHER ROUNDS.",
            "THE CUP SAVES EACH WIN.",
            "RETURN FOR REED.",
        ],
        ("MnChampionTrials", 4, false) => [
            "THE FINAL IS WON.",
            "SOUTH DOOR TO ANNEX.",
            "FIND ITS EAST SIDE CLERK.",
            "CLAIM YOUR SCOPE LENS.",
        ],
        ("MnChampionTrials", 4, true) => [
            "CUP PRIZE IS CLAIMED.",
            "SOUTH DOOR TO ANNEX.",
            "HEAL AT THE LOBBY.",
            "OR VISIT THE FIELD DESK.",
        ],
        ("MnChampionTrials", 3, _) => [
            "THREE ROUNDS WON.",
            "TAKE THE NORTH DOOR.",
            "REED WAITS IN THE FINAL.",
            "HEAL BETWEEN ROUNDS.",
        ],
        ("MnChampionTrials", 2, _) => [
            "NOREK WAITS ON THE EAST.",
            "TALK TO HIM, SAY YES.",
            "SIX PARTNERS LV 69-72.",
            "HEAL BETWEEN ROUNDS.",
        ],
        ("MnChampionTrials", 1, _) => [
            "BRANNIC IS IN THE CENTER.",
            "TALK TO HIM, SAY YES.",
            "SIX PARTNERS LV 66-69.",
            "HEAL BETWEEN ROUNDS.",
        ],
        ("MnChampionTrials", 0, _) => [
            "VAREL WAITS ON THE WEST.",
            "TALK TO HIM, SAY YES.",
            "SIX PARTNERS LV 63-66.",
            "EACH CUP WIN IS SAVED.",
        ],
        ("MnChampionAnnex", 4, false) => [
            "THE CUP IS WON.",
            "TALK TO THE EAST CLERK",
            "ON THE ANNEX FLOOR.",
            "CLAIM YOUR SCOPE LENS.",
        ],
        ("MnChampionAnnex", 1..=3, _) => [
            "YOUR CUP WINS ARE SAVED.",
            "NORTH DOOR TO TRIALS.",
            "HEAL VIA LOBBY IF NEEDED.",
            "RETURN TO THE NEXT FOE.",
        ],
        _ => return None,
    };
    Some(note_at(
        Town("ELY"), Stars, &format!("CHAMPION CUP / {wins} OF 4"), lines,
    ))
}

fn dispatch(flags: &BTreeSet<String>, room: &str, x: i16, y: i16) -> Option<Entry> {
    let has = |event: &str| flags.contains(event);
    let key = has("EVENT_MN_ICE_HQ_CARD_RECEIVED");
    let off = has("EVENT_MN_ICE_HOLDING_POWER_OFF");
    let lines = match room {
        "MnMinneapolisDispatchOffice" if !has("EVENT_MN_ICE_ENFORCER_DEFEATED") => [
            "BEAT VOSS TO THE LEFT OF",
            "THE DISPATCH ENTRANCE.",
            "HE DEMANDS THE PRAIRIE",
            "BADGE FROM MANKATO GYM.",
        ],
        "MnMinneapolisDispatchOffice" if off => [
            "BOTH LOCKS ARE CLEAR.",
            "GO TO THE CELL IN THE",
            "NORTHEAST. LIFT THE",
            "LATCH ON ITS WEST SIDE.",
        ],
        "MnMinneapolisDispatchOffice" if has("EVENT_MN_ICE_CARGO_FEED_OFF") => [
            "NORTHWEST STAIRS TO",
            "CARGO. THE NORTHEAST",
            "STAIRS THERE ARE OPEN.",
            "GO TO OPERATIONS.",
        ],
        "MnMinneapolisDispatchOffice" => [
            "NORTHWEST STAIRS TO",
            "CARGO. THE BREAKER THERE",
            "OPENS THE STAIRS TO",
            "OPERATIONS.",
        ],
        "MnIceCargoBasement" if off => [
            "TAKE THE SOUTHWEST STAIRS",
            "BACK TO RAIL DISPATCH.",
            "CHECK THE WEST SIDE OF",
            "ELLIS'S CELL.",
        ],
        "MnIceCargoBasement" if !has("EVENT_MN_ICE_CARGO_FEED_OFF") => [
            "SWITCH OFF THE BREAKER",
            "TWO STEPS EAST OF UMA.",
            "TAKE THE NORTHEAST STAIRS",
            "TO OPERATIONS.",
        ],
        "MnIceCargoBasement" => [
            "THE BREAKER IS OFF.",
            "TAKE THE NORTHEAST STAIRS",
            "TO OPERATIONS. CELL LOCK",
            "IS ON THE RELAY FLOOR.",
        ],
        // Pad H lands north of RETURN. Even an open OPERATIONS shutter
        // does not connect this pocket to the rest of the floor.
        "MnIceOperations" if x < 12 && y < 8 && !key => [
            "TAKE PAD H BACK TO ADA.",
            "ASK FOR THE CARD KEY.",
            "TAKE H HERE AGAIN AND",
            "OPEN RETURN TO THE SOUTH.",
        ],
        "MnIceOperations" if x < 12 && y < 8 && !has("EVENT_MN_ICE_HQ_DOOR_RETURN") => [
            "USE THE CARD KEY ON",
            "RETURN SOUTH OF PAD H.",
            "GO THROUGH THE SHUTTER",
            "TO THE MAIN FLOOR.",
        ],
        "MnIceOperations" if off => [
            "SOUTHWEST STAIRS TO",
            "CARGO. TAKE THE SOUTHWEST",
            "STAIRS THERE BACK TO",
            "RAIL DISPATCH.",
        ],
        "MnIceOperations" if !key => [
            "NORTH STAIRS TO RECORDS.",
            "NORTH TO MAINTENANCE.",
            "TAKE PAD A, THEN PAD B",
            "TO ADA FOR THE CARD KEY.",
        ],
        "MnIceOperations" if has("EVENT_MN_ICE_HQ_DOOR_OPERATIONS") => [
            "THE SHUTTER IS OPEN.",
            "SOUTHEAST STAIRS TO THE",
            "RELAY FLOOR. CELL LOCK",
            "IS IN THE NORTHEAST.",
        ],
        "MnIceOperations" => [
            "USE THE CARD KEY ON THE",
            "OPERATIONS SHUTTER IN",
            "THE MIDDLE. GO SOUTHEAST",
            "TO THE RELAY STAIRS.",
        ],
        // Records has a sealed NE office. The north stairs in the public
        // hall lead away from Ada once the player has reached her via pad B.
        "MnIceRecords" if x >= 20 && y < 12 && key => [
            "PAD H SOUTHEAST OF ADA",
            "RETURNS TO OPERATIONS.",
            "OPEN RETURN, THEN THE",
            "OPERATIONS SHUTTER.",
        ],
        "MnIceRecords" if x >= 20 && y < 12 => [
            "YOU REACHED ADA'S OFFICE.",
            "ASK HER FOR THE CARD KEY.",
            "PAD H IS SOUTHEAST OF",
            "HER DESK.",
        ],
        "MnIceRecords" if x < 18 && !key => [
            "ADA IS BEHIND THE WALL.",
            "NORTH TO MAINTENANCE.",
            "TAKE PAD A, THEN PAD B",
            "TO HER DESK IN RECORDS.",
        ],
        "MnIceMaintenance" if x >= 20 && y >= 14 && key => [
            "TAKE PAD C ON THE LEFT",
            "BACK TO OPERATIONS.",
            "THE CARD KEY OPENS THE",
            "SHUTTER IN THE MIDDLE.",
        ],
        "MnIceMaintenance" if x >= 20 && y >= 14 => [
            "TAKE PAD D ON THE RIGHT",
            "TO RECORDS. GO UPSTAIRS",
            "TO MAINTENANCE, THEN",
            "TAKE PAD A AND PAD B.",
        ],
        "MnIceMaintenance" if !key && (x < 14 || y >= 14) => [
            "TAKE NORTHWEST PAD A TO",
            "TRANSFER. GO NORTH TO",
            "PAD B. ASK ADA FOR HER",
            "CARD KEY IN RECORDS.",
        ],
        "MnIceTransfer" if !key && x < 16 => [
            "STEP ON PAD B IN THE",
            "NORTH TO REACH RECORDS.",
            "ADA IS EAST OF THE PAD.",
            "ASK FOR HER CARD KEY.",
        ],
        "MnIceRelayFloor" if off => [
            "CELL LOCK IS OFF.",
            "GO SOUTHWEST TO THE",
            "OPERATIONS STAIRS. BACK",
            "VIA CARGO TO DISPATCH.",
        ],
        "MnIceRelayFloor" if has("EVENT_MN_REED_RELAY_DEFEATED") => [
            "REED IS BEATEN. USE THE",
            "CELL LOCK SWITCH ON THE",
            "NORTHEAST WALL. RETURN",
            "TO RAIL DISPATCH.",
        ],
        "MnIceRelayFloor" => [
            "BEAT REED IN THE",
            "NORTHEAST CORNER.",
            "THEN TURN OFF CELL LOCK",
            "ON THE WALL BEHIND HIM.",
        ],
        _ => return None,
    };
    let mut page = note_at(Town("MINNEAPOLIS"), City, "FREE ELLIS", lines);
    page.hint = Some(0);
    Some(page)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::Entry;
    use super::{cup, dispatch, league, restored_intake};

    fn check(page: Entry, expected: &str) {
        assert!(
            page.heading.len() <= 25 && page.body.iter().all(|line| line.len() <= 25),
            "{page:?}"
        );
        assert!(page.body.join(" ").contains(expected), "{page:?}");
        assert_eq!(page.render().len(), 160 * 144 * 4);
    }

    #[test]
    fn restored_intake_note_requires_actual_lift_receipts_and_local_room() {
        const PACK: &str = "northstar-mille-lacs-basin-v1";
        let mut flags = BTreeSet::new();
        for flag in ["EVENT_MN_VERDIGRIM_CLEAN_BYPASS", "EVENT_MN_KETTLURK_RELEASED", "EVENT_MN_SURVEY_RESTORED"] {
            assert!(restored_intake(&flags, "MnBoundaryIntake", PACK).is_none());
            flags.insert(flag.to_owned());
        }
        let page = restored_intake(&flags, "MnBoundaryIntake", PACK).expect("actual service lift unlocked");
        assert_eq!(page.heading, "BACK TO CEDAR");
        check(page, "READ PANEL 3 AGAIN. FACE NORTH AT CLEAN BYPASS. ANSWER YES TO RIDE TO CEDAR TACKLE.");
        assert!(restored_intake(&flags, "MnBoundarySurveyShelter", PACK).is_none());
        assert!(restored_intake(&flags, "MnBoundaryIntake", "legacy").is_none());
    }

    #[test]
    fn league_uses_run_wins_even_when_backtracking() {
        for (wins, opponent) in ["FERN", "FLINT", "VEIL", "HALDEN", "CASEY"]
            .into_iter()
            .enumerate()
        {
            let page = league("MnLeagueRoom1", wins, true).expect("running challenge");
            assert_eq!(page.body[0].contains("NORTH"), wins > 0);
            assert!(page.body[1].contains("WALK UP TO"));
            check(page, opponent);
            let legacy = league("MnLeagueRoom1", wins, false).expect("pre-arena challenge");
            assert!(legacy.body[1].contains("TALK TO"));
            check(legacy, opponent);
        }
        check(
            league("MnLeagueChampion", 5, true).expect("final win"),
            "NORTH DOORS",
        );
        check(
            league("MnLeagueHallOfFame", 5, true).expect("need to record"),
            "ATTENDANT",
        );
        assert!(league("MnLeagueRoom1", 6, true).is_none());
    }

    #[test]
    fn cup_notes_follow_persistent_wins_and_actual_south_prize_path() {
        let mut flags = BTreeSet::new();
        assert!(cup(&flags, "MnChampionAnnex").is_none());
        for (receipt, opponent) in [
            ("EVENT_MN_CUP_VAREL", "VAREL"),
            ("EVENT_MN_CUP_BRANNIC", "BRANNIC"),
            ("EVENT_MN_CUP_NOREK", "NOREK"),
        ] {
            check(cup(&flags, "MnChampionTrials").expect("next round"), opponent);
            flags.insert(receipt.into());
        }
        check(cup(&flags, "MnChampionAnnex").expect("return to trials"), "NORTH DOOR");
        check(cup(&flags, "MnChampionTrials").expect("final door"), "NORTH DOOR");
        check(cup(&flags, "MnChampionFinal").expect("fourth round"), "REED");
        flags.insert("EVENT_MN_CUP_REED".into());
        check(cup(&flags, "MnChampionFinal").expect("first south door"), "SOUTH DOOR TO TRIAL HALL");
        check(cup(&flags, "MnChampionTrials").expect("second south door"), "SOUTH DOOR TO ANNEX");
        check(cup(&flags, "MnChampionAnnex").expect("prize clerk"), "EAST CLERK");
        assert!(!flags.contains("EVENT_MN_CUP_PRIZE"));
        flags.insert("EVENT_MN_CUP_PRIZE".into());
        assert!(cup(&flags, "MnChampionAnnex").is_none());
        check(cup(&flags, "MnChampionFinal").expect("leave after prize"), "PRIZE IS CLAIMED");
        assert!(cup(&flags, "MnChampionSurvey").is_none());
    }

    #[test]
    fn dispatch_directions_stay_on_the_accessible_side_of_each_shutter() {
        let mut flags = BTreeSet::new();
        let pocket = |flags: &BTreeSet<String>| {
            dispatch(flags, "MnIceOperations", 4, 5).expect("pad H arrival")
        };
        check(pocket(&flags), "PAD H BACK TO ADA");
        check(
            dispatch(&flags, "MnIceMaintenance", 17, 19).expect("west of corridor wall"),
            "PAD A",
        );
        for x in [20, 26] {
            check(
                dispatch(&flags, "MnIceMaintenance", x, 19).expect("service corridor"),
                "PAD D",
            );
        }
        flags.insert("EVENT_MN_ICE_HQ_CARD_RECEIVED".into());
        flags.insert("EVENT_MN_ICE_HQ_DOOR_OPERATIONS".into());
        check(pocket(&flags), "RETURN");
        check(
            dispatch(&flags, "MnIceMaintenance", 26, 19).expect("return from Records"),
            "PAD C",
        );
        flags.insert("EVENT_MN_ICE_HQ_DOOR_RETURN".into());
        check(pocket(&flags), "RELAY");
        flags.insert("EVENT_MN_ICE_HOLDING_POWER_OFF".into());
        check(pocket(&flags), "CARGO");
    }

    #[test]
    fn dispatch_distinguishes_separated_rooms_and_open_shutters() {
        let mut flags = BTreeSet::new();
        for (new_flag, map, x, y, instruction) in [
            ("", "MnMinneapolisDispatchOffice", 10, 14, "VOSS"),
            (
                "ICE_ENFORCER_DEFEATED",
                "MnMinneapolisDispatchOffice",
                10,
                14,
                "NORTHWEST",
            ),
            ("", "MnIceCargoBasement", 4, 19, "UMA"),
            (
                "ICE_CARGO_FEED_OFF",
                "MnIceCargoBasement",
                22,
                5,
                "NORTHEAST",
            ),
            ("", "MnIceOperations", 4, 19, "NORTH STAIRS"),
            ("", "MnIceRecords", 8, 19, "MAINTENANCE"),
            ("", "MnIceMaintenance", 4, 19, "PAD A"),
            ("", "MnIceTransfer", 4, 19, "PAD B"),
            ("", "MnIceRecords", 20, 5, "ASK HER"),
            ("ICE_HQ_CARD_RECEIVED", "MnIceRecords", 20, 5, "PAD H"),
            ("", "MnIceOperations", 4, 5, "RETURN"),
            (
                "ICE_HQ_DOOR_RETURN",
                "MnIceOperations",
                6,
                10,
                "OPERATIONS SHUTTER",
            ),
            (
                "ICE_HQ_DOOR_OPERATIONS",
                "MnIceOperations",
                18,
                14,
                "SOUTHEAST",
            ),
            ("", "MnIceRelayFloor", 4, 15, "BEAT REED"),
            ("REED_RELAY_DEFEATED", "MnIceRelayFloor", 21, 4, "CELL LOCK"),
            (
                "ICE_HOLDING_POWER_OFF",
                "MnIceRelayFloor",
                21,
                4,
                "SOUTHWEST",
            ),
            ("", "MnIceOperations", 26, 19, "CARGO"),
            ("", "MnIceCargoBasement", 22, 5, "DISPATCH"),
            ("", "MnMinneapolisDispatchOffice", 5, 2, "WEST SIDE"),
        ] {
            if !new_flag.is_empty() {
                flags.insert(format!("EVENT_MN_{new_flag}"));
            }
            check(
                dispatch(&flags, map, x, y).expect("room instructions"),
                instruction,
            );
        }
        assert!(dispatch(&flags, "MnMinneapolis", 25, 33).is_none());
    }
}
