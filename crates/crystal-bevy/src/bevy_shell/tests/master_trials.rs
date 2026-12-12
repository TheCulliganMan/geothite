//! Independent fixtures at two trial stations and Varel's rematch desk.

use std::collections::BTreeSet;

use crystal_core::input::GameButton::{A, B, Down, Left, Right, Start};
use crystal_core::models::bag::{ITEM_POCKET_CAPACITY, MAX_ITEM_STACK};

use super::super::{FieldPackPocket, VisibleShellController, selected_vertical_menu};
use super::badge_trails::load;
use super::boundary_waters::answer;
use super::interior_life::fixture;
use super::northstar_progression_rewards::native_toss_first_pocket_item;
use super::r10_gallery::{continue_save, flags, press, settle, tile};

const ROCHESTER: &str = "MnRochesterGym";

// RefreshGates also restores the ordinary badge gates for these fixtures.
// Only the trial and challenge receipts belong to the station.
fn receipts(c: &VisibleShellController) -> BTreeSet<String> {
    flags(c)
        .0
        .into_iter()
        .filter(|event| {
            event.starts_with("EVENT_MN_GYM_")
                && (event.contains("_TRIAL_") || event.contains("_MASTER_"))
        })
        .collect()
}

fn prepare(
    runtime: &crystal_runtime::CrystalRuntime,
    c: &mut VisibleShellController,
    events: &[&str],
) {
    let room = c.snapshot().expect("trial room").overworld.map_name;
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for event in events {
        flags.set_event_flag(event, true).expect("trial fixture");
    }
    super::gym_puzzles::refresh(runtime, c, &room);
}

// Both stations are mounted on the wall immediately west of the fixture.
// Select by visible text so a reordered list cannot silently choose another row.
fn read_station(c: &mut VisibleShellController, mut choice: Option<&str>) -> String {
    let start = tile(c);
    press(c, Left);
    assert_eq!(tile(c), start);
    press(c, A);
    let mut reply = String::new();
    for _ in 0..64 {
        let snapshot = c.snapshot().expect("trial station");
        assert!(snapshot.battle.is_none());
        if let Some(menu) = snapshot.ui.menu.filter(|m| m.window_open) {
            let rows = selected_vertical_menu(&menu, &c.shell.menu_cursor).expect("trial choices");
            let options: Vec<_> = rows
                .options
                .iter()
                .map(|s| s.trim_start_matches(['>', ' ']))
                .collect();
            assert_eq!(options.len(), 5);
            assert_eq!(&options[3..], ["HINT", "LEAVE"]);
            let selection = choice.take().expect("unexpected repeat quiz");
            reply.clear();
            if selection == "B" {
                press(c, B);
                continue;
            }
            let row = options
                .iter()
                .position(|s| *s == selection)
                .unwrap_or_else(|| panic!("{selection} absent from {options:?}"));
            for _ in 0..row {
                press(c, Down);
            }
            assert_eq!(
                c.shell
                    .menu_cursor
                    .as_ref()
                    .expect("answer cursor")
                    .option_index,
                row
            );
            press(c, A);
            continue;
        }
        if let Some(text) = snapshot.ui.text {
            reply.push_str(&text.label);
            reply.push('\n');
        }
        if !snapshot.ui.text_window_open && !c.has_pending_script_work() {
            assert!(choice.is_none(), "missing trial menu: {reply}");
            assert_eq!(tile(c), start);
            return reply;
        }
        press(c, A);
    }
    panic!("station retained input: {reply}");
}

#[test]
#[ignore = "requires a Masters edition in MN_BADGE_TRAILS_PACK"]
fn rochester_trial_retries_and_remembers_the_lit_station_after_continue() {
    let (root, runtime) = load();
    let mut locked = fixture(&root, &runtime, ROCHESTER, (9, 15));
    let before_badge = read_station(&mut locked, None);
    if super::gym_puzzles::puzzle_gyms(&runtime) {
        assert!(before_badge.contains("PuzzleStartText"));
        assert!(flags(&locked).0.contains("EVENT_MN_GYM_1_CLOCK"));
        assert!(receipts(&locked).is_empty());
    } else {
        assert!(before_badge.contains("TrialLockedText"));
    }
    let mut c = fixture(&root, &runtime, ROCHESTER, (9, 15));
    prepare(
        &runtime,
        &mut c,
        &["EVENT_MN_GYM_1_DEFEATED", "EVENT_MN_GYM_1_COURT_OPEN"],
    );
    let mut expected = receipts(&c);
    let bag = c.snapshot().expect("initial inventory").bag;
    for choice in ["B", "LEAVE", "HINT", "ANTIDOTE"] {
        let reply = read_station(&mut c, Some(choice));
        assert_eq!(
            reply.contains("Trial1HintText"),
            matches!(choice, "HINT" | "ANTIDOTE"),
            "{choice}: {reply}"
        );
        assert_eq!(receipts(&c), expected);
        assert_eq!(c.snapshot().expect("no early reward").bag, bag);
    }
    assert!(read_station(&mut c, Some("POTION")).contains("Trial1RightText"));
    expected.insert("EVENT_MN_GYM_1_TRIAL_1".into());
    assert_eq!(receipts(&c), expected);
    let room = &runtime.data().maps[ROCHESTER];
    let dark = room.blocks[7 * usize::from(room.attributes.width) + 4];
    let lit = c.shell.shell.session().state().map_block_overrides[ROCHESTER][&(4, 7)];
    assert_ne!(dark, lit);
    let mut c = continue_save(root, runtime, &mut c);
    let state = c.shell.shell.session().state();
    assert_eq!(state.map_block_overrides[ROCHESTER][&(4, 7)], lit);
    assert!(read_station(&mut c, None).contains("Trial2FindText"));
    assert_eq!(receipts(&c), expected);
    assert_eq!(c.snapshot().expect("no duplicate reward").bag, bag);
    press(&mut c, Start);
    assert!(c.shell.start_menu_cursor.is_some());
}

#[test]
#[ignore = "requires a Masters edition in MN_BADGE_TRAILS_PACK"]
fn mankato_third_lesson_keeps_the_prize_claimable_with_a_full_pack() {
    let (root, runtime) = load();
    // Mankato's order is 2, 3, 1. Its first physical station is the final quiz.
    let mut c = fixture(&root, &runtime, "MnMankatoGym", (6, 18));
    let bag = &mut c.shell.shell.session_mut().state_mut().bag;
    assert!(
        bag.add_item(&runtime.data().items["POTION"], 1)
            .expect("tossable item")
    );
    for _ in 1..ITEM_POCKET_CAPACITY {
        assert!(
            bag.add_item(&runtime.data().items["REPEL"], MAX_ITEM_STACK)
                .expect("fill pocket")
        );
    }
    prepare(
        &runtime,
        &mut c,
        &[
            "EVENT_MN_GYM_2_DEFEATED",
            "EVENT_MN_GYM_2_COURT_OPEN",
            "EVENT_MN_GYM_2_TRIAL_1",
            "EVENT_MN_GYM_2_TRIAL_2",
        ],
    );
    let full = c.snapshot().expect("full pocket").bag;
    assert_eq!(full.items.len(), ITEM_POCKET_CAPACITY);
    let mut expected = receipts(&c);
    assert!(read_station(&mut c, Some("GRASS")).contains("TrialFullText"));
    expected.insert("EVENT_MN_GYM_2_TRIAL_3".into());
    assert_eq!(receipts(&c), expected);
    assert_eq!(c.snapshot().expect("held reward").bag, full);
    let mut c = continue_save(root.clone(), runtime.clone(), &mut c);
    native_toss_first_pocket_item(&mut c, &FieldPackPocket::Items);
    for _ in 0..8 {
        press(&mut c, B);
    }
    assert!(read_station(&mut c, None).contains("TrialGiftText"));
    expected.insert("EVENT_MN_GYM_2_TRIAL_GIFT".into());
    assert_eq!(receipts(&c), expected);
    let mut c = continue_save(root, runtime.clone(), &mut c);
    assert!(read_station(&mut c, None).contains("TrialReturnText"));
    assert_eq!(receipts(&c), expected);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&runtime.data().items["HARD_STONE"]),
        1
    );
}

fn decline(c: &mut VisibleShellController, expected: &str) {
    for _ in 0..48 {
        let snapshot = c.snapshot().expect("leader offer");
        assert!(snapshot.battle.is_none());
        if let Some(question) = snapshot.ui.pending_yes_no {
            assert_eq!(question.source_script, expected);
            answer(c, false);
            return;
        }
        assert!(
            snapshot.ui.text_window_open || c.has_pending_script_work(),
            "lost {expected}"
        );
        press(c, A);
    }
    panic!("missing leader choice {expected}");
}

#[test]
#[ignore = "requires a Masters edition in MN_BADGE_TRAILS_PACK"]
fn declining_varels_master_offer_keeps_the_regular_rematch_available() {
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, ROCHESTER, (11, 6));
    prepare(
        &runtime,
        &mut c,
        &[
            "EVENT_MN_GYM_1_DEFEATED",
            "EVENT_MN_GYM_1_TM_RECEIVED",
            "EVENT_MN_GYM_1_TRAINER_1_DEFEATED",
            "EVENT_MN_GYM_1_TRAINER_2_DEFEATED",
            "EVENT_MN_LEAGUE_CHAMPION",
            "EVENT_MN_GYM_1_REMATCH_WON",
            "EVENT_MN_GYM_1_REMATCH_GIFT",
            "EVENT_MN_GYM_1_TRIAL_1",
            "EVENT_MN_GYM_1_TRIAL_2",
            "EVENT_MN_GYM_1_TRIAL_3",
        ],
    );
    let before = flags(&c);
    press(&mut c, Right);
    press(&mut c, A);
    decline(&mut c, "MnRochesterGymMasterOffer");
    decline(&mut c, "MnRochesterGymRematchOffer");
    settle(&mut c, "declined both battles");
    assert_eq!(flags(&c), before);
    press(&mut c, Start);
    assert!(c.shell.start_menu_cursor.is_some());
}

#[test]
#[ignore = "requires a Masters edition in MN_BADGE_TRAILS_PACK"]
fn a_station_awards_the_master_ball_only_once_after_all_eight_wins() {
    let (root, runtime) = load();
    for (wins, items_full) in [(7, false), (8, false), (7, true), (8, true)] {
        let mut c = fixture(&root, &runtime, ROCHESTER, (9, 15));
        let state = c.shell.shell.session_mut().state_mut();
        if items_full {
            for _ in 0..ITEM_POCKET_CAPACITY {
                assert!(
                    state
                        .bag
                        .add_item(&runtime.data().items["REPEL"], MAX_ITEM_STACK)
                        .expect("full Items pocket")
                );
            }
        } else {
            state
                .flags
                .set_event_flag("EVENT_MN_GYM_1_TRIAL_GIFT", true)
                .expect("claimed held item");
        }
        let events = &mut state.flags;
        for n in 1..=wins {
            events
                .set_event_flag(&format!("EVENT_MN_GYM_{n}_MASTER_WON"), true)
                .expect("isolated master win");
        }
        prepare(
            &runtime,
            &mut c,
            &[
                "EVENT_MN_GYM_1_DEFEATED",
                "EVENT_MN_GYM_1_COURT_OPEN",
                "EVENT_MN_GYM_1_TRIAL_1",
                "EVENT_MN_GYM_1_TRIAL_2",
                "EVENT_MN_GYM_1_TRIAL_3",
            ],
        );
        let mut expected = flags(&c);
        if wins == 8 {
            expected.0.insert("EVENT_MN_GYM_MASTER_PRIZE".into());
        }
        let reply = read_station(&mut c, None);
        assert_eq!(reply.contains("MasterPrizeText"), wins == 8, "{reply}");
        assert_eq!(reply.contains("TrialFullText"), items_full, "{reply}");
        assert_eq!(flags(&c), expected);
        let mut c = continue_save(root.clone(), runtime.clone(), &mut c);
        let again = read_station(&mut c, None);
        assert!(again.contains(if items_full {
            "TrialFullText"
        } else {
            "MasterAfterText"
        }));
        assert_eq!(flags(&c), expected);
        assert_eq!(
            c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&runtime.data().items["MASTER_BALL"]),
            u16::from(wins == 8)
        );
    }
}
