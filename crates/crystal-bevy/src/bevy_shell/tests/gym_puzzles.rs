//! One station per fixture. Exercise native wall reads, menus, saved lamps
//! and collision changes in isolation with disposable saves.

use crystal_core::input::GameButton::{self, A, B, Down, Left, Right, Up};

use super::super::{VisibleShellController, mark_runtime_snapshot_dirty, selected_vertical_menu};
use super::badge_trails::load;
use super::interior_life::fixture;
use super::r10_gallery::{continue_save, flags, press, settle, tile};

pub(super) fn puzzle_gyms(runtime: &crystal_runtime::CrystalRuntime) -> bool {
    runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-puzzle-gyms-v1")
}

fn setup(
    runtime: &crystal_runtime::CrystalRuntime,
    c: &mut VisibleShellController,
    room: &str,
    slot: usize,
    earned: &[&str],
) {
    let state = c.shell.shell.session_mut().state_mut();
    for key in earned {
        state
            .flags
            .set_event_flag(&format!("EVENT_MN_GYM_{slot}_{key}"), true)
            .expect("fixture switch");
    }
    refresh(runtime, c, room);
}

// Match an actual arrival after seeding progress. The callback also sets
// the rail and bridge flags that Continue reconstructs from those wins.
pub(super) fn refresh(
    runtime: &crystal_runtime::CrystalRuntime,
    c: &mut VisibleShellController,
    room: &str,
) {
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    runtime
        .data()
        .apply_map_setup_callbacks(state, world, room, "MAPSETUP_DOOR")
        .expect("Gym callback");
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(2).expect("room setup");
}

fn touch(c: &mut VisibleShellController, facing: GameButton) {
    let original = tile(c);
    press(c, facing);
    assert_eq!(tile(c), original);
    press(c, A);
}

#[test]
#[ignore = "requires Puzzle Gyms in MN_BADGE_TRAILS_PACK"]
fn wall_switches_refresh_the_actual_floor_and_survive_continue() {
    let (root, runtime) = load();
    const FIRST: &str = "TRAINER_1_DEFEATED";
    const SECOND: &str = "TRAINER_2_DEFEATED";
    for (slot, map, at, facing, prior, key, block, target) in [
        (
            1,
            "MnRochesterGym",
            (1, 4),
            Left,
            &[FIRST, "CLOCK"][..],
            "LAP",
            (4, 3),
            19,
        ),
        (
            3,
            "MnMinneapolisGym",
            (2, 7),
            Left,
            &[FIRST, SECOND, "ISOLATED", "V2_EAST_FEED_ON"],
            "LINKED",
            (2, 2),
            12,
        ),
        (
            4,
            "MnStPaulGym",
            (11, 15),
            Left,
            &[FIRST, "DIE", "BLANK"],
            "MINTED",
            (7, 3),
            15,
        ),
        (
            5,
            "MnStCloudGym",
            (16, 10),
            Right,
            &[FIRST, "V2_RELAY_EAST"],
            "CROSSED",
            (4, 1),
            2,
        ),
        (
            6,
            "MnBrainerdGym",
            (2, 9),
            Left,
            &[SECOND],
            "LOW_TIDE",
            (4, 3),
            36,
        ),
        (
            7,
            "MnBemidjiGym",
            (2, 10),
            Left,
            &[FIRST, SECOND, "SUN", "STAR"],
            "BLOOM",
            (3, 6),
            1,
        ),
        (8, "MnDuluthGym", (9, 16), Up, &[FIRST], "BEACON", (5, 5), 1),
    ] {
        let mut c = fixture(&root, &runtime, map, at);
        setup(&runtime, &mut c, map, slot, prior);
        if slot == 8 {
            super::winona::travel(&mut c, Up, map, (9, 12));
        }
        let changed = |c: &VisibleShellController| {
            let state = c.shell.shell.session().state();
            state.map_block_overrides[map].get(&block).copied()
        };
        assert_ne!(changed(&c), Some(target), "{map} initially closed");
        touch(&mut c, facing);
        settle(&mut c, map);
        let saved = continue_save(root.clone(), runtime.clone(), &mut c);
        for controller in [&c, &saved] {
            let events = flags(controller).0;
            assert!(
                events.contains(&format!("EVENT_MN_GYM_{slot}_{key}")),
                "{map}"
            );
            assert!(!events.iter().any(|name| name.contains("_TRIAL_")), "{map}");
            assert_eq!(changed(controller), Some(target), "{map}");
        }
    }
}

pub(super) fn load_basket(
    c: &mut VisibleShellController,
    facing: GameButton,
    selection: Option<&str>,
) {
    touch(c, facing);
    for _ in 0..12 {
        let snapshot = c.snapshot().expect("basket");
        if let Some(menu) = snapshot.ui.menu.filter(|m| m.window_open) {
            let rows = selected_vertical_menu(&menu, &c.shell.menu_cursor).expect("basket options");
            let options: Vec<_> = rows
                .options
                .iter()
                .map(|s| s.trim_start_matches(['>', ' ']))
                .collect();
            if facing == Left {
                assert_eq!(options, ["ONE STONE", "THREE STONES"]);
            } else {
                assert_eq!(options, ["TWO STONES", "THREE STONES", "FOUR STONES"]);
            }
            if let Some(weight) = selection {
                let row = options
                    .iter()
                    .position(|s| *s == weight)
                    .expect("stone count");
                for _ in 0..row {
                    press(c, Down);
                }
                assert_eq!(
                    c.shell
                        .menu_cursor
                        .as_ref()
                        .expect("basket cursor")
                        .option_index,
                    row
                );
                press(c, A);
            } else {
                press(c, B);
            }
            settle(c, "quarry weight");
            return;
        }
        assert!(snapshot.ui.text_window_open, "missing basket prompt");
        press(c, A);
    }
    panic!("basket did not offer any weights");
}

#[test]
#[ignore = "requires Puzzle Gyms in MN_BADGE_TRAILS_PACK"]
fn quarry_basket_cancels_retries_and_accepts_both_counterweights() {
    let (root, runtime) = load();
    let map = "MnMankatoGym";
    for heavy in [false, true] {
        let mut c = fixture(&root, &runtime, map, (14, 9));
        let mut events = vec!["TRAINER_1_DEFEATED", "TRAINER_2_DEFEATED", "LOADED"];
        if heavy {
            events.push("HEAVY");
        }
        setup(&runtime, &mut c, map, 2, &events);
        let correct = if heavy { "TWO STONES" } else { "FOUR STONES" };
        for selection in [None, Some("THREE STONES"), Some(correct)] {
            load_basket(&mut c, Right, selection);
            for event in ["EVENT_MN_GYM_2_BALANCED", "EVENT_MN_GYM_2_COURT_OPEN"] {
                assert_eq!(
                    flags(&c).0.contains(event),
                    selection == Some(correct),
                    "{event}"
                );
            }
        }
    }
}
