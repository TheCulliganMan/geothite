//! Meet the optional guide from the entrance on four visits to Brainerd's Gym.
use std::path::Path;

use bevy::prelude::{Assets, Entity, Image, Mut, With};
use crystal_core::input::GameButton;

use super::super::{
    BevyRuntimeShell, DialogGlyphMarker, RuntimeBadgeRegion, VisibleShellController,
    mark_runtime_snapshot_dirty, visible_field_dialog_pages,
};
use super::badge_trails::load;
use super::duluth_story::press;
use super::gym_walk_beach::has_tide_locks;
use super::interior_life::fixture;
use super::northstar_dialogue::canonical_pages;
use super::r10_gallery::settle;
use super::winona::{at, travel};
use super::{menu_render_test_app, pokemon_overworld_context_canvas_scaled};

const ROOM: &str = "MnBrainerdGym";

#[test]
#[ignore = "requires a Brainerd Gym in MN_BADGE_TRAILS_PACK"]
fn opposite_buoy_lowers_the_ford_without_granting_a_trial() {
    let (root, runtime) = load();
    if !has_tide_locks(&runtime) {
        return;
    }
    for (at, facing, bank, receiver, sender) in [
        ((15, 6), GameButton::Right, "East", "EAST_LOCK", 1),
        ((2, 9), GameButton::Left, "West", "WEST_LOCK", 2),
    ] {
        for trainer in [1, 2] {
            let mut c = fixture(&root, &runtime, ROOM, at);
            let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
            state
                .flags
                .set_event_flag(&format!("EVENT_MN_GYM_6_TRAINER_{trainer}_DEFEATED"), true)
                .expect("one buoy");
            runtime
                .data()
                .apply_map_setup_callbacks(state, world, ROOM, "MAPSETUP_DOOR")
                .expect("check both shores on entry");
            mark_runtime_snapshot_dirty(&mut c.shell);
            c.wait_frames(2).expect("shore arrival");
            press(&mut c, facing);
            press(&mut c, GameButton::A);
            let matched = trainer == sender;
            let guard = if matched { "" } else { "Need" };
            let snapshot = c.snapshot().expect("wall response");
            assert_eq!(
                snapshot.ui.text.expect("buoy reply").label,
                format!("{ROOM}Puzzle{guard}{bank}Text")
            );
            settle(&mut c, "shore signal");
            let state = c.shell.shell.session().state();
            for key in [receiver, "LOW_TIDE", "COURT_OPEN", "TRIAL_1"] {
                assert_eq!(
                    state
                        .flags
                        .is_event_flag_set(&format!("EVENT_MN_GYM_6_{key}"))
                        .expect("shore receipt"),
                    matched && key != "TRIAL_1",
                    "{bank}/{trainer}/{key}"
                );
            }
            let crossing = state
                .map_block_overrides
                .get(ROOM)
                .and_then(|m| m.get(&(4, 3)));
            assert_eq!(crossing == Some(&36), matched);
        }
    }
}

#[test]
#[ignore = "requires the Gym edition in MN_BADGE_TRAILS_PACK"]
fn sivren_checks_each_shore_even_when_the_previous_court_flag_is_stale() {
    let (root, runtime) = load();
    const OPEN: &str = "EVENT_MN_GYM_6_COURT_OPEN";
    let mut visits = vec![
        (false, 1, true, "MnBrainerdGymRequirementsText"),
        (true, 0, false, "MnBrainerdGymCourtRequirementsText"),
        (true, 1, true, "MnBrainerdGymLeaderSeenText"),
        (true, 2, true, "MnBrainerdGymLeaderSeenText"),
    ];
    if has_tide_locks(&runtime) {
        // Paddling to the sandbar before returning the signal must not
        // bypass either shore's lock, even when an old save says OPEN.
        for shore in [1, 2] {
            visits.push((true, shore, false, "MnBrainerdGymCourtRequirementsText"));
        }
    }
    for (wind, shore, qualified, label) in visits {
        let mut c = fixture(&root, &runtime, ROOM, (8, 4));
        if wind {
            c.shell
                .shell
                .award_badge(RuntimeBadgeRegion::Johto, 4)
                .expect("Wind Badge");
        }
        let flags = &mut c.shell.shell.session_mut().state_mut().flags;
        flags.set_event_flag(OPEN, !qualified).expect("old gate");
        if shore != 0 {
            flags
                .set_event_flag(&format!("EVENT_MN_GYM_6_TRAINER_{shore}_DEFEATED"), true)
                .expect("shore win");
        }
        if qualified && has_tide_locks(&runtime) {
            let lock = if shore == 1 {
                "EVENT_MN_GYM_6_EAST_LOCK"
            } else {
                "EVENT_MN_GYM_6_WEST_LOCK"
            };
            flags
                .set_event_flag(lock, true)
                .expect("opposite bank signal");
            flags
                .set_event_flag("EVENT_MN_GYM_6_LOW_TIDE", true)
                .expect("ford drained");
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        press(&mut c, GameButton::Up);
        press(&mut c, GameButton::A);
        let snapshot = c.snapshot().expect("Sivren's reply");
        assert_eq!(snapshot.ui.text.expect("first page").label, label);
        let raw = c.shell.shell.presentation_snapshot().expect("dialogue");
        assert_eq!(
            visible_field_dialog_pages(&raw, &c.shell).expect("all pages"),
            canonical_pages(&runtime, ROOM, label)
        );
        let flags = &c.shell.shell.session().state().flags;
        assert_eq!(flags.is_event_flag_set(OPEN).expect("new gate"), qualified);
        assert!(
            !flags
                .is_event_flag_set("EVENT_MN_GYM_6_DEFEATED")
                .expect("badge")
        );
    }
}

pub(super) fn capture(
    controller: VisibleShellController,
    directory: Option<&Path>,
    name: &str,
) -> VisibleShellController {
    let Some(directory) = directory else {
        return controller;
    };
    let dialogue = controller
        .shell
        .shell
        .presentation_snapshot()
        .expect("capture state")
        .ui
        .text_window_open;
    let mut app = menu_render_test_app(controller.shell);
    app.update();
    app.update();
    if dialogue {
        let mut glyphs = app
            .world_mut()
            .query_filtered::<Entity, With<DialogGlyphMarker>>();
        assert!(
            glyphs.iter(app.world()).next().is_some(),
            "visible hint characters"
        );
    }
    let lcd = app
        .world_mut()
        .resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 4)
        });
    assert_eq!(lcd.dimensions(), (160, 144));
    std::fs::create_dir_all(directory).expect("native camera capture directory");
    lcd.save(directory.join(name)).expect("save native camera");
    VisibleShellController {
        shell: app
            .world_mut()
            .remove_resource::<BevyRuntimeShell>()
            .expect("return the rendered shell"),
    }
}

#[test]
#[ignore = "requires a Badge Battles edition in MN_BADGE_TRAILS_PACK"]
fn badge_battles_brainerd_guide_pages_follow_the_lake_journey() {
    let (root, runtime) = load();
    let output = std::env::var_os("MN_BADGE_BATTLES_GUIDE_FRAMES").map(std::path::PathBuf::from);
    let object = runtime.data().maps[ROOM]
        .objects
        .iter()
        .find(|o| o.script == "MnBrainerdGymGuide")
        .expect("gym guide");
    assert_eq!((object.x, object.y), (7, 11));

    type Visit = (
        usize,
        &'static [&'static str],
        &'static str,
        &'static [&'static str],
    );
    let scenarios: [Visit; 4] = [
        (
            5,
            &[],
            "MnBrainerdGymGuideText",
            if has_tide_locks(&runtime) {
                &[
                    "buoy",
                    "lorla west",
                    "east star",
                    "bravel east",
                    "west moon",
                    "heal your team",
                ]
            } else {
                &[
                    "sand",
                    "sivren",
                    "canoe",
                    "dark pools",
                    "reedraft drains bankmaw's hp",
                    "east of town",
                    "day",
                ]
            },
        ),
        (
            6,
            &["EVENT_MN_GYM_6_DEFEATED"],
            "MnBrainerdGymGuideAfterBadgeText",
            &["ranger", "badge", "fishing pier"],
        ),
        (
            6,
            &["EVENT_MN_GYM_6_DEFEATED", "EVENT_MN_BRAINERD_REPORT"],
            "MnBrainerdGymGuideAfterReportText",
            &["north", "leech lake trail"],
        ),
        (
            8,
            &[
                "EVENT_MN_GYM_6_DEFEATED",
                "EVENT_MN_BRAINERD_REPORT",
                "EVENT_MN_LEAGUE_CHAMPION",
            ],
            "MnBrainerdGymCircuitIntroText",
            &["leader", "need"],
        ),
    ];
    for (badges, events, label, required_details) in scenarios {
        let pages = canonical_pages(&runtime, ROOM, label);
        let speech = pages.join(" ").replace('\n', " ").to_ascii_lowercase();
        for detail in required_details {
            assert!(
                speech.contains(detail),
                "{label} must retain the journey detail {detail:?}: {speech}"
            );
        }
        let mut c = fixture(&root, &runtime, ROOM, (8, 12));
        for slot in 0..badges {
            c.shell
                .shell
                .award_badge(RuntimeBadgeRegion::Johto, slot)
                .expect("fixture badge");
        }
        for flag in events {
            c.shell
                .shell
                .session_mut()
                .state_mut()
                .flags
                .set_event_flag(flag, true)
                .expect("fixture milestone");
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        let before_badge = badges == 5;
        if before_badge {
            c = capture(c, output.as_deref(), "brainerd-gym-entrance.png");
        }
        travel(&mut c, GameButton::Left, ROOM, (7, 12));
        press(&mut c, GameButton::Up);
        at(&mut c, ROOM, (7, 12));
        press(&mut c, GameButton::A);
        let raw = c
            .shell
            .shell
            .presentation_snapshot()
            .expect("guide opens text");
        let program = visible_field_dialog_pages(&raw, &c.shell).expect("guide's native pages");
        assert_eq!(
            program, pages,
            "{label} page count, line breaks and wording"
        );
        for (index, words) in pages.iter().enumerate() {
            let snapshot = c.snapshot().expect("reached a guide page");
            let text = snapshot.ui.text.expect("guide still speaking");
            assert_eq!(text.label, label);
            assert_eq!(text.asm_text.as_deref(), Some(words.as_str()));
            if before_badge && index >= 2 {
                c = capture(
                    c,
                    output.as_deref(),
                    &format!("brainerd-hint-{}.png", index - 1),
                );
            }
            press(&mut c, GameButton::A);
        }
        if badges == 8 {
            // The next real page lists an unbeaten rematch, so the Champion
            // conversation retains ownership beyond its introductory pages.
            let next = c.snapshot().expect("first rematch entry");
            assert_eq!(
                next.ui.text.expect("missing gym").label,
                "MnBrainerdGymCircuitMissing1Text"
            );
        }
        settle(&mut c, "finish the optional guide conversation");
        travel(&mut c, GameButton::Right, ROOM, (8, 12));
        assert!(
            c.snapshot()
                .expect("player back on the main path")
                .battle
                .is_none()
        );
    }
}
