//! Isolated Blue Slip conversations and a rescue fixture. Same-pack saves only.
use std::path::PathBuf;
use std::sync::OnceLock;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life;
use super::native_city_ports::city_port;
use super::northstar_ice_lair::{actions, choice, event, page, talk, walk};
use super::r10_gallery::{continue_save, settle};
use super::winona::{at, press, travel};

const SAT: &str = "EVENT_MN_SAT_WITH_CROOKIT";
const SLIP: &str = "EVENT_MN_SLIP_DECIDED";
const RETURNED: &str = "EVENT_MN_SLIP_RETURNED";
const ROLL: &str = "EVENT_MN_ROLL_DECIDED";
const NAMES: &str = "EVENT_MN_ROLL_NAMES";
const TAPE: &str = "EVENT_MN_TAPE_DECIDED";
const AIRED: &str = "EVENT_MN_TAPE_AIRED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const GUIDED: &str = "EVENT_MN_IVER_GUIDED";
const TAPPED: &str = "EVENT_MN_IVER_TAPPED";
const HOUSE: &str = "MnMinneapolisDispatcherHouse";
const STATION: &str = "MnStCloudStation";
const INTAKE: &str = "MnBoundaryIntake";

fn load() -> &'static (AssetRoot, CrystalRuntime) {
    static INPUT: OnceLock<(AssetRoot, CrystalRuntime)> = OnceLock::new();
    INPUT.get_or_init(|| {
        let path =
            PathBuf::from(std::env::var_os("CRYSTAL_KEEPSAKES_PACK").expect("Keepsakes test pack"))
                .canonicalize()
                .expect("external Keepsakes pack");
        let root = AssetRoot::new(path.parent().expect("pack parent"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(path).expect("verified Keepsakes pack"),
        )
        .expect("Keepsakes runtime");
        (root, runtime)
    })
}

fn setup(map: &str, tile: (i16, i16), flags: &[&str]) -> VisibleShellController {
    let (root, runtime) = load();
    let mut c = interior_life::fixture(root, runtime, map, tile);
    let state = c.shell.shell.session_mut().state_mut();
    for flag in flags {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("fixture flag");
    }
    if map == INTAKE {
        let partner = runtime
            .data()
            .create_pokemon("POUCHID", 5, Dv::default())
            .expect("partner");
        state.storage.party.pokemon[0] = Some(partner);
        state.sync_party_from_storage();
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c
}

// REED and ELLIS are hidden by the room's entry callback before the rescue.
// Set the chapter outside and use the actual door to load the correct roster.
fn enter(city: &str, map: &str, tile: (i16, i16), flags: &[&str]) -> VisibleShellController {
    let (_, runtime) = load();
    let (outside, inside) = city_port(runtime, city, map);
    let mut c = setup(city, outside, flags);
    travel(&mut c, GameButton::Up, map, inside);
    walk(&mut c, runtime, tile);
    c
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_story_crookit_and_reed_remember_the_chair() {
    let mut c = setup(
        "MnRochesterPokecenter1F",
        (5, 5),
        &[
            "EVENT_MN_REED_ROCHESTER_MET",
            "EVENT_MN_REED_ROCHESTER_DEFEATED",
        ],
    );
    for sit in [false, true] {
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnArcRCAfterText");
        choice(&mut c, sit);
        page(
            &mut c,
            if sit {
                "MnBlueSeatYesText"
            } else {
                "MnBlueSeatNoText"
            },
        );
        settle(&mut c, "clinic favor");
        assert_eq!(event(&c, SAT), sit);
    }
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnBlueSeatRestText");
    settle(&mut c, "CROOKIT falls asleep");

    // A passenger stands immediately west of REED. Walk along the bottom aisle.
    let mut c = enter(
        "MnStCloud",
        STATION,
        (15, 17),
        &[
            RESTORED,
            SAT,
            "EVENT_MN_REED_WORKER_RELEASED",
            "EVENT_MN_LEAGUE_CHAMPION",
            "EVENT_MN_REED_CHAMPION_DEFEATED",
        ],
    );
    let s = c.snapshot().expect("station roster");
    for (id, x) in [
        ("MN_ST_CLOUD_STATION_PASSENGER", 14),
        ("MN_ARC_AFTERMATH_REED", 15),
    ] {
        assert!(
            s.visible_objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some(id)),
            "missing {id}"
        );
        let pos = c
            .shell
            .shell
            .session()
            .overworld()
            .object_runtime_tile_by_id(id)
            .expect("live station actor");
        assert_eq!((pos.x, pos.y), (x, 16));
    }
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnBluePillowText");
    settle(&mut c, "CROOKVEIL remembers");
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_story_slip_choice_survives_continue_without_unlocking_the_cell() {
    let (root, runtime) = load();
    let defeated = "EVENT_MN_REED_RELAY_DEFEATED";
    let off = "EVENT_MN_ICE_HOLDING_POWER_OFF";
    for give in [false, true] {
        let mut flags = vec![defeated];
        if give {
            flags.push(SAT);
        }
        let mut c = setup("MnIceRelayFloor", (21, 5), &flags);
        let bag = c.shell.shell.session().state().bag.clone();
        talk(&mut c, GameButton::Up);
        if give {
            page(&mut c, "MnBluePawText");
        }
        if !give && actions::installed(&c, "MnBlueSlipMenu") {
            actions::SLIP.cancel(&mut c);
            settle(&mut c, "leave the slip undecided");
            assert!(!event(&c, SLIP) && !event(&c, RETURNED));
            talk(&mut c, GameButton::Up);
        }
        actions::SLIP.pick(&mut c, if give { "GIVE BACK" } else { "KEEP SLIP" });
        page(
            &mut c,
            if give {
                "MnBlueGiveText"
            } else {
                "MnBlueKeepText"
            },
        );
        assert!(!event(&c, SLIP));
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        assert!(event(&c, SLIP));
        assert_eq!(event(&c, RETURNED), give);
        assert!(!event(&c, off));
        assert_eq!(c.shell.shell.session().state().bag, bag);
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnNICEReedAfterText");
        settle(&mut c, "slip cannot change hands twice");
    }
    let mut c = setup("MnIceRelayFloor", (21, 5), &[defeated, off]);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnNICEReedAfterText");
    settle(&mut c, "save already past the relay");
    assert!(!event(&c, SLIP));
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_story_date_from_either_direction_keeps_the_evidence_and_changes_the_log() {
    let date = "EVENT_MN_DEEP_BORE_MANIFEST_READ";
    for (source, intro, names) in [
        (vec![], "MnBlueRollOldText", true),
        (vec![SLIP], "MnBlueRollKeepText", false),
        (
            vec![SLIP, RETURNED, "EVENT_MN_BRAINERD_REPORT"],
            "MnBlueRollGiveText",
            true,
        ),
    ] {
        let mut flags = vec!["EVENT_MN_COURIER_DEFEATED", "EVENT_MN_REED_STPAUL_DEFEATED"];
        flags.extend(source);
        let mut c = setup("MnStPaulUnionDepot", (18, 17), &flags);
        talk(&mut c, GameButton::Up);
        choice(&mut c, false);
        page(&mut c, "MnNSTPMinaDeclinedText");
        settle(&mut c, "date declined");
        assert!(!event(&c, date));
        assert!(!event(&c, ROLL));
        talk(&mut c, GameButton::Up);
        choice(&mut c, true);
        page(&mut c, intro);
        if !names && actions::installed(&c, "MnBlueRollMenu") {
            actions::ROLL.cancel(&mut c);
            actions::ROLL.show(&mut c);
            assert!(event(&c, date) && !event(&c, ROLL) && !event(&c, NAMES));
        }
        actions::ROLL.pick(&mut c, if names { "NAMES" } else { "12A AND 12B" });
        page(
            &mut c,
            if names {
                "MnBlueNamesText"
            } else {
                "MnBlueNumbersText"
            },
        );
        settle(&mut c, "radio list");
        assert!(event(&c, date));
        assert!(event(&c, ROLL));
        assert_eq!(event(&c, NAMES), names);
        let mut flags = vec![ROLL];
        if names {
            flags.push(NAMES);
        }
        let mut c = setup("MnDuluthHarborWorkshop", (12, 8), &flags);
        talk(&mut c, GameButton::Up);
        page(
            &mut c,
            if names {
                "MnBlueLogNamesText"
            } else {
                "MnBlueLogNumbersText"
            },
        );
        settle(&mut c, "harbor readback");
    }
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_story_ellis_can_play_either_count_or_an_older_tape_without_changing_consent() {
    let (root, runtime) = load();
    for (source, opening, air) in [
        (vec![], "MnBlueTapeLegacyText", false),
        (vec![ROLL], "MnBlueTapeNumbersText", true),
        (vec![ROLL, NAMES], "MnBlueTapeNamesText", false),
    ] {
        let mut flags = vec![
            "EVENT_MN_ICE_CAPTIVE_RESCUED",
            "EVENT_MN_ICE_HOLDING_POWER_OFF",
            RESTORED,
        ];
        flags.extend(source);
        let mut c = enter("MnMinneapolis", HOUSE, (7, 6), &flags);
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnBlueTapeAskText");
        choice(&mut c, false);
        page(&mut c, "MnArcEllisAfterText");
        settle(&mut c, "skip the recording");
        assert!(!event(&c, TAPE));
        talk(&mut c, GameButton::Up);
        choice(&mut c, true);
        page(&mut c, opening);
        page(&mut c, "MnBlueTapeReedText");
        if air && actions::installed(&c, "MnBlueTapeMenu") {
            actions::TAPE.cancel(&mut c);
            settle(&mut c, "leave the tape undecided");
            assert!(!event(&c, TAPE) && !event(&c, AIRED));
            talk(&mut c, GameButton::Up);
            choice(&mut c, true);
        }
        actions::TAPE.pick(&mut c, if air { "BROADCAST" } else { "KEEP PRIVATE" });
        page(
            &mut c,
            if air {
                "MnBlueAirText"
            } else {
                "MnBluePrivateText"
            },
        );
        assert!(!event(&c, TAPE));
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        assert!(event(&c, TAPE));
        assert_eq!(event(&c, AIRED), air);
        let saved_flags = c.shell.shell.session().state().flags.clone();
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnBlueReplayText");
        choice(&mut c, true);
        page(&mut c, opening);
        page(&mut c, "MnBlueFinalText");
        settle(&mut c, "play to the end");
        assert_eq!(c.shell.shell.session().state().flags, saved_flags);
        walk(&mut c, runtime, (6, 4));
        talk(&mut c, GameButton::Up);
        page(
            &mut c,
            if air {
                "MnBlueJoAirText"
            } else {
                "MnBlueJoPrivateText"
            },
        );
        settle(&mut c, "Jo remembers");
    }
}

fn open_intake_gate(roll: &[&str], answer: bool) -> VisibleShellController {
    let (_, runtime) = load();
    let mut flags = vec!["EVENT_MN_ARC_LINK_SENT", "EVENT_MN_REED_BOUNDARY_DEFEATED"];
    flags.extend_from_slice(roll);
    let mut c = setup(INTAKE, (18, 18), &flags);
    for _ in 0..8 {
        press(&mut c, GameButton::Up);
        if c.snapshot().expect("arrival").ui.text_window_open {
            break;
        }
    }
    page(&mut c, "MnArcIntakeSeenText");
    choice(&mut c, answer);
    settle(&mut c, "exposure");
    at(&mut c, INTAKE, (19, 11));
    for tile in [(17, 12), (21, 20), (13, 12)] {
        walk(&mut c, runtime, tile);
        talk(&mut c, GameButton::Up);
        choice(&mut c, true);
        if tile != (13, 12) {
            settle(&mut c, "intake control");
        }
    }
    page(&mut c, "MnArcIntakeEscapeText");
    if answer {
        page(&mut c, "MnEchoesCurrentText");
    }
    c
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_story_both_roll_calls_return_to_the_intake_rescue() {
    for names in [false, true] {
        let roll: &[&str] = if names { &[ROLL, NAMES] } else { &[ROLL] };
        let mut c = open_intake_gate(roll, names);
        page(
            &mut c,
            if names {
                "MnBlueStairsNamesText"
            } else {
                "MnBlueStairsNumbersText"
            },
        );
        assert!(event(&c, "EVENT_MN_KETTLURK_RELEASED"));
        page(&mut c, "MnArcIntakeCrewText");
        page(&mut c, "MnArcIntakeDoneText");
        assert!(!event(&c, RESTORED));
        settle(&mut c, "finish the count");
        assert!(event(&c, RESTORED));
        assert!(event(&c, "EVENT_MN_VERDIGRIM_CONTAINED"));
        assert!(!event(&c, "EVENT_MN_VERDIGRIM_CAUGHT"));
    }
}

#[test]
#[ignore = "requires the Roll Call edition in CRYSTAL_KEEPSAKES_PACK"]
fn roll_call_officer_needs_the_reading_and_accepts_either_comparison() {
    const READING: &str = "EVENT_MN_HEADWATERS_READING";
    const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
    const NOTEBOOK: &str = "EVENT_MN_PRAIRIE_NOTEBOOK";
    let mut missing = setup("MnBemidji", (21, 20), &[]);
    talk(&mut missing, GameButton::Up);
    page(&mut missing, "MnBemidjiNeedReadingText");
    settle(&mut missing, "missing reading");
    assert!(!event(&missing, REPORT));

    for (light, reply, flags) in [
        (true, "MnRollLightText", vec![READING]),
        (false, "MnRollTraceText", vec![READING, NOTEBOOK]),
    ] {
        let mut c = setup("MnBemidji", (21, 20), &flags);
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnRollCompareAskText");
        choice(&mut c, light);
        page(&mut c, reply);
        page(&mut c, "MnBemidjiComparisonText");
        assert!(
            !event(&c, REPORT),
            "report follows the officer's comparison"
        );
        if flags.contains(&NOTEBOOK) {
            page(&mut c, "MnBemidjiNotebookMatchText");
        }
        page(&mut c, "MnBemidjiReportAfterText");
        assert!(event(&c, REPORT));
        settle(&mut c, "signed report");
    }
}

#[test]
#[ignore = "requires the Roll Call edition in CRYSTAL_KEEPSAKES_PACK"]
fn roll_call_guiding_iver_works_with_either_list_or_without_one() {
    let (root, runtime) = load();
    for (roll, stairs, tap) in [
        (vec![ROLL, NAMES], Some("MnBlueStairsNamesText"), false),
        (vec![ROLL], Some("MnBlueStairsNumbersText"), true),
        (vec![], None, false),
    ] {
        // The earlier reply to KETTLURK must not decide how to help IVER.
        let mut c = open_intake_gate(&roll, !tap);
        if let Some(label) = stairs {
            page(&mut c, label);
        }
        page(&mut c, "MnRollGuideAskText");
        assert!(event(&c, "EVENT_MN_KETTLURK_RELEASED"));
        choice(&mut c, tap);
        page(
            &mut c,
            if tap {
                "MnRollTapText"
            } else {
                "MnRollHandText"
            },
        );
        assert!(!event(&c, GUIDED) && !event(&c, TAPPED));
        page(&mut c, "MnArcIntakeCrewText");
        assert!(event(&c, GUIDED));
        assert_eq!(event(&c, TAPPED), tap);
        page(&mut c, "MnArcIntakeDoneText");
        assert!(!event(&c, RESTORED));
        let loaded = continue_save(root.clone(), runtime.clone(), &mut c);
        assert!(event(&loaded, RESTORED) && event(&loaded, GUIDED));
        assert!(event(&loaded, "EVENT_MN_VERDIGRIM_CONTAINED"));
        assert!(!event(&loaded, "EVENT_MN_VERDIGRIM_CAUGHT"));
        assert_eq!(event(&loaded, TAPPED), tap);
        assert_eq!(event(&loaded, ROLL), roll.contains(&ROLL));
        assert_eq!(event(&loaded, NAMES), roll.contains(&NAMES));
    }
}

// A search for the next prompt alone could skip a fabricated memory on an old save.
fn next_tape_passage(c: &mut VisibleShellController, from: &str, expected: &str) {
    for _ in 0..32 {
        press(c, GameButton::A);
        if let Some(text) = c.snapshot().expect("tape playback").ui.text
            && text.label != from
        {
            assert_eq!(text.label, expected, "after {from}");
            return;
        }
    }
    panic!("recording never advanced from {from} to {expected}");
}

#[test]
#[ignore = "requires the Roll Call edition in CRYSTAL_KEEPSAKES_PACK"]
fn roll_call_tape_recalls_the_rescue_on_first_play_and_replay() {
    const REED: &str = "MnBlueTapeReedText";
    for (memory, cue) in [
        (vec![ROLL, GUIDED, TAPPED], Some("MnRollTapeTapText")),
        (vec![ROLL, NAMES, GUIDED], Some("MnRollTapeHandText")),
        (vec![], None),
    ] {
        let mut flags = vec![
            "EVENT_MN_ICE_CAPTIVE_RESCUED",
            "EVENT_MN_ICE_HOLDING_POWER_OFF",
            RESTORED,
        ];
        flags.extend(memory);
        let mut c = enter("MnMinneapolis", HOUSE, (7, 6), &flags);
        for (ask, end, replay) in [
            ("MnBlueTapeAskText", actions::TAPE.label(&c), false),
            ("MnBlueReplayText", "MnBlueFinalText", true),
        ] {
            talk(&mut c, GameButton::Up);
            page(&mut c, ask);
            choice(&mut c, true);
            page(&mut c, REED);
            if let Some(label) = cue {
                next_tape_passage(&mut c, REED, label);
            }
            next_tape_passage(&mut c, cue.unwrap_or(REED), end);
            assert_eq!(event(&c, TAPE), replay);
            if !replay {
                actions::TAPE.pick(&mut c, "KEEP PRIVATE");
                page(&mut c, "MnBluePrivateText");
            }
            settle(&mut c, "private recording");
            assert!(event(&c, TAPE) && !event(&c, AIRED));
            assert_eq!(event(&c, GUIDED), cue.is_some());
        }
    }
}
