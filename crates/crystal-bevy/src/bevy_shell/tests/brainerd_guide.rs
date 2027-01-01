//! Check the Brainerd guide, the shore victories and the leader's gate.
use std::path::Path;

use bevy::prelude::{Assets, Entity, Image, Mut, With};
use crystal_core::input::GameButton;

use super::super::{
    BevyRuntimeShell, DialogGlyphMarker, RuntimeBadgeRegion, VisibleShellController,
    mark_runtime_snapshot_dirty, visible_field_dialog_pages,
};
use super::badge_trails::load;
use super::duluth_story::press;
use super::interior_life::fixture;
use super::northstar_dialogue::canonical_pages;
use super::r10_gallery::settle;
use super::winona::{at, travel};
use super::{menu_render_test_app, pokemon_overworld_context_canvas_scaled};

const ROOM: &str = "MnBrainerdGym";

#[test]
#[ignore = "requires Halls in MN_BADGE_TRAILS_PACK"]
fn the_shallows_open_only_after_both_shore_wins() {
    let (root, runtime) = load();
    for (west, east) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut c = fixture(&root, &runtime, ROOM, (8, 12));
        let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
        for (trainer, won) in [(1, west), (2, east)] {
            state
                .flags
                .set_event_flag(&format!("EVENT_MN_GYM_6_TRAINER_{trainer}_DEFEATED"), won)
                .expect("shore receipt");
        }
        runtime
            .data()
            .apply_map_setup_callbacks(state, world, ROOM, "MAPSETUP_DOOR")
            .expect("restore Brainerd's crossings");
        assert_eq!(
            state
                .flags
                .is_event_flag_set("EVENT_MN_GYM_6_COURT_OPEN")
                .expect("lake court"),
            west && east
        );
        let crossing = state
            .map_block_overrides
            .get(ROOM)
            .and_then(|blocks| blocks.get(&(4, 3)));
        assert_eq!(crossing == Some(&36), west && east);
    }
}

#[test]
#[ignore = "requires Halls in MN_BADGE_TRAILS_PACK"]
fn sivren_checks_each_shore_even_when_the_previous_court_flag_is_stale() {
    let (root, runtime) = load();
    const OPEN: &str = "EVENT_MN_GYM_6_COURT_OPEN";
    for (wind, west, east, label) in [
        (false, true, true, "MnBrainerdGymRequirementsText"),
        (true, false, false, "MnBrainerdGymCourtRequirementsText"),
        (true, true, false, "MnBrainerdGymCourtRequirementsText"),
        (true, false, true, "MnBrainerdGymCourtRequirementsText"),
        (true, true, true, "MnBrainerdGymLeaderSeenText"),
    ] {
        let mut c = fixture(&root, &runtime, ROOM, (8, 3));
        if wind {
            c.shell
                .shell
                .award_badge(RuntimeBadgeRegion::Johto, 4)
                .expect("Wind Badge");
        }
        let flags = &mut c.shell.shell.session_mut().state_mut().flags;
        let qualified = west && east;
        flags.set_event_flag(OPEN, !qualified).expect("old gate");
        for (shore, won) in [(1, west), (2, east)] {
            flags
                .set_event_flag(&format!("EVENT_MN_GYM_6_TRAINER_{shore}_DEFEATED"), won)
                .expect("shore win");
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
    capture_at(controller, directory, name, 4)
}

pub(super) fn capture_at(
    controller: VisibleShellController,
    directory: Option<&Path>,
    name: &str,
    divisor: u32,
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
            pokemon_overworld_context_canvas_scaled(world, &images, divisor)
        });
    assert_eq!(lcd.dimensions(), (640 / divisor, 576 / divisor));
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
#[ignore = "requires Halls in MN_BADGE_TRAILS_PACK"]
fn badge_battles_brainerd_guide_pages_follow_the_lake_journey() {
    let (root, runtime) = load();
    let output = std::env::var_os("MN_BADGE_BATTLES_GUIDE_FRAMES").map(std::path::PathBuf::from);
    let object = runtime.data().maps[ROOM]
        .objects
        .iter()
        .find(|o| o.script == "MnBrainerdGymGuide")
        .expect("gym guide");
    assert_eq!((object.x, object.y), (6, 11));

    type Visit = (
        usize,
        &'static [&'static str],
        &'static str,
        &'static [&'static str],
    );
    let scenarios: [Visit; 6] = [
        (
            5,
            &[],
            "MnBrainerdGymGuideText",
            &["sivren", "water", "grass", "bankmaw", "reedraft", "route 7"],
        ),
        (
            5,
            &["EVENT_MN_GYM_6_TRAINER_1_DEFEATED"],
            "MnBrainerdShoreEastText",
            &["bankmaw", "ground", "electric", "grass"],
        ),
        (
            5,
            &["EVENT_MN_GYM_6_TRAINER_2_DEFEATED"],
            "MnBrainerdShoreWestText",
            &["torrout", "rain", "water"],
        ),
        (
            6,
            &["EVENT_MN_GYM_6_DEFEATED"],
            "MnBrainerdGymGuideAfterBadgeText",
            &["ranger", "fishing pier", "badge", "grass", "bug"],
        ),
        (
            6,
            &["EVENT_MN_GYM_6_DEFEATED", "EVENT_MN_BRAINERD_REPORT"],
            "MnBrainerdGymGuideAfterReportText",
            &["flying", "torrout", "hatchrush"],
        ),
        (
            8,
            &[
                "EVENT_MN_GYM_6_DEFEATED",
                "EVENT_MN_BRAINERD_REPORT",
                "EVENT_MN_LEAGUE_CHAMPION",
            ],
            "MnBrainerdGymCircuitIntroText",
            &["paddarray", "ground", "rematches"],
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
        let first_visit = events.is_empty();
        if first_visit {
            c = capture(c, output.as_deref(), "brainerd-gym-entrance.png");
        }
        travel(&mut c, GameButton::Left, ROOM, (6, 12));
        press(&mut c, GameButton::Up);
        at(&mut c, ROOM, (6, 12));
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
            if first_visit && index >= 2 {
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
