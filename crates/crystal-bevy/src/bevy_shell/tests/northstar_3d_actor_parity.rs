#![cfg(feature = "voxel-view")]
//! Native map checkpoints. The game controller is shared; changing the view
//! cannot mutate quests, battles, collision, inventory or event receipts.
use super::super::{
    BevyRuntimeShell, VisibleObjectSprite, install_world_actor_publication, visual_facing,
};
use super::{badge_trails, interior_life, menu_render_test_app};
use bevy::prelude::{App, ButtonInput, KeyCode, Visibility};
use crystal_core::random::RuntimeDividerSource;
use crystal_render_api::{
    VisualActorId, VisualPokemonDimensions, VisualSurfRider, VisualWorldFrame,
};
use crystal_voxel_view::VoxelViewSettings;

// Both apps receive the exact same native input/RTC and divider samples.
// A live app update advances timers, object movement, RNG, and script
// boundaries even without input; comparing snapshots four updates apart is
// not a renderer parity test.
fn parity_app(mut shell: BevyRuntimeShell) -> App {
    *shell.shell.session_mut().divider_mut_for_tests() = RuntimeDividerSource::replay(
        (0..8192u32).map(|n| (n.wrapping_mul(73).wrapping_add(19)) as u8),
    );
    let mut app = menu_render_test_app(shell);
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<VisualPokemonDimensions>()
        .init_resource::<VisualSurfRider>()
        .init_resource::<VoxelViewSettings>();
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
    install_world_actor_publication(&mut app);
    app
}

fn assert_parity(classic: &App, switched: &App, checkpoint: &str) {
    let a = classic.world().resource::<BevyRuntimeShell>();
    let b = switched.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        a.last_error, b.last_error,
        "{checkpoint}: controller error boundary"
    );
    assert!(a.last_error.is_none(), "{checkpoint}: {:?}", a.last_error);
    let sa = a.shell.session();
    let sb = b.shell.session();
    // No hash normalization, no exclusions of timers, RNG, scripts, camera-
    // independent state, inventory, event receipts or any other saved field.
    if sa.state() != sb.state() {
        let differing: Vec<_> = match (
            serde_json::to_value(sa.state()),
            serde_json::to_value(sb.state()),
        ) {
            (Ok(serde_json::Value::Object(a)), Ok(serde_json::Value::Object(b))) => a
                .keys()
                .chain(b.keys())
                .filter(|key| a.get(*key) != b.get(*key))
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect(),
            _ => vec!["authoritative state differs".into()],
        };
        panic!("{checkpoint}: canonical state divergence in {differing:?}");
    }
    assert_eq!(
        sa.divider_for_tests(),
        sb.divider_for_tests(),
        "{checkpoint}: native RNG consumption"
    );
    let a = a.shell.snapshot().unwrap();
    let b = b.shell.snapshot().unwrap();
    assert_eq!(
        a.state_checksum, b.state_checksum,
        "{checkpoint}: complete saved state checksum"
    );
    assert_eq!(a.overworld, b.overworld, "{checkpoint}: native overworld");
    assert_eq!(
        a.visible_object_slots, b.visible_object_slots,
        "{checkpoint}: native actors"
    );
    assert_eq!(
        a.visible_object_runtime_tiles, b.visible_object_runtime_tiles,
        "{checkpoint}: actor coordinates"
    );
    assert_eq!(
        a.visible_object_facings, b.visible_object_facings,
        "{checkpoint}: actor facings"
    );
    assert_eq!(a.ui, b.ui, "{checkpoint}: native dialogue/menu state");
}

fn update_pair(classic: &mut App, switched: &mut App, enabled: bool, checkpoint: &str) {
    switched
        .world_mut()
        .resource_mut::<VoxelViewSettings>()
        .enabled = enabled;
    for n in 0..2 {
        classic.update();
        switched.update();
        assert_parity(classic, switched, &format!("{checkpoint} update {n}"));
    }
    if !enabled {
        assert!(
            !switched.world().resource::<VisualWorldFrame>().active,
            "{checkpoint}: 2D must release 3D presentation"
        );
    }
}

fn press_pair(classic: &mut App, switched: &mut App, key: KeyCode) {
    for app in [&mut *classic, &mut *switched] {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
    }
    update_pair(classic, switched, false, "same native held key");
    for app in [&mut *classic, &mut *switched] {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(key);
    }
    update_pair(classic, switched, false, "same native key release");
}
#[test]
#[ignore = "current Northstar external pack via MN_BADGE_TRAILS_PACK"]
fn northstar_native_2d_3d_actor_identity_and_state_parity() {
    let (root, runtime) = badge_trails::load();
    let mut wards = 0;
    let mut civilians = 0;
    for (map, tile) in [
        ("MnR01C00R00", (40, 26)),
        ("MnR09C00R00", (7, 38)),
        ("MnGrandRapidsLoggingMuseum", (6, 5)),
        ("MnStateFairgrounds", (8, 26)), // Verified native Fair Wheel walkway, not blocked vendor footprint.
    ] {
        let mut classic_app =
            parity_app(interior_life::fixture_at_tile(&root, &runtime, map, tile).shell);
        let mut app = parity_app(interior_life::fixture_at_tile(&root, &runtime, map, tile).shell);
        assert_parity(&classic_app, &app, map);
        update_pair(&mut classic_app, &mut app, false, map);
        update_pair(&mut classic_app, &mut app, true, map);
        let classic = {
            let world = classic_app.world_mut();
            world
                .query::<(&VisibleObjectSprite, &Visibility)>()
                .iter(world)
                .filter(|(_, v)| **v != Visibility::Hidden)
                .map(|(actor, _)| {
                    (
                        actor.object_index,
                        actor.source_id.clone(),
                        actor.field_design.map(|d| d.source),
                        actor.world_facing,
                    )
                })
                .collect::<Vec<_>>()
        };
        let frame = app.world().resource::<VisualWorldFrame>();
        assert!(
            frame.active && frame.validate().is_ok(),
            "{map}: native world frame"
        );
        assert!(frame.actors.iter().any(|a| a.id == VisualActorId::Player));
        for (index, source, design, facing) in classic {
            let Some(published) = frame
                .actors
                .iter()
                .find(|a| a.id == VisualActorId::Object(index as u32))
            else {
                continue;
            };
            assert_eq!(published.source_id, source);
            assert_eq!(published.facing, Some(visual_facing(facing)));
            if let Some(design) = design {
                assert_eq!(published.source_id.as_ref(), design);
                assert!(
                    crystal_voxel_view::authored_actor_source(design).is_some(),
                    "{map}/{design}"
                );
                if design.starts_with("mn_local_")
                    || design.contains("_wardrobe_")
                    || design.starts_with("mn_duty_")
                {
                    civilians += 1;
                }
            }
            if source.starts_with("mn_var_") {
                assert_eq!(
                    crystal_voxel_view::authored_actor_source(&source),
                    Some(source.as_ref())
                );
                assert!(crystal_voxel_view::has_modeled_battle_trainer(&source));
                wards += 1;
            }
        }
        update_pair(&mut classic_app, &mut app, false, map);
    }
    assert!(wards >= 2, "must cover native road/miner wardrobes");
    assert!(
        civilians >= 2,
        "must cover the actual differentiated fair and museum residents"
    );
}

#[test]
#[ignore = "current Northstar external pack via MN_BADGE_TRAILS_PACK"]
fn northstar_open_quest_dialogue_survives_2d_3d_switch() {
    let (root, runtime) = badge_trails::load();
    // Arlo's real wheelwright invitation through the graphical input owner.
    // The reference controller remains 2D throughout, with no story flags or
    // script state injected, and the candidate toggles actual publications.
    let map = "MnGrandRapidsLoggingMuseum";
    let mut classic = parity_app(interior_life::fixture(&root, &runtime, map, (6, 5)).shell);
    let mut app = parity_app(interior_life::fixture(&root, &runtime, map, (6, 5)).shell);
    assert_parity(&classic, &app, "museum setup");
    update_pair(&mut classic, &mut app, false, "museum initial update");
    press_pair(&mut classic, &mut app, KeyCode::ArrowUp);
    press_pair(&mut classic, &mut app, KeyCode::KeyZ);
    for _ in 0..16 {
        if app
            .world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap()
            .ui
            .text_window_open
        {
            break;
        }
        update_pair(&mut classic, &mut app, false, "museum waiting for dialogue");
    }
    let before = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()
        .unwrap();
    assert!(before.ui.text_window_open, "Arlo's real dialogue");
    update_pair(&mut classic, &mut app, true, "open dialogue 3D");
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap()
            .ui
            .text_window_open
    );
    update_pair(&mut classic, &mut app, false, "open dialogue back to 2D");
    let after = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()
        .unwrap();
    assert!(
        after.ui.text_window_open,
        "dialogue stays open in both views"
    );
    assert_eq!(before.overworld.tile, after.overworld.tile);
}

#[test]
fn six_family_skin_choices_use_the_same_authored_mom_model() {
    let d = crystal_render_api::northstar_cast::find("mn_resident_mom").unwrap();
    for skin in 0..6 {
        let appearance = crystal_core::player_appearance::PlayerAppearance {
            skin,
            ..Default::default()
        };
        let ramp = appearance.skin_colors();
        let look = super::super::northstar_field::Look::Person {
            design: d,
            skin: Some(ramp),
        };
        let source = look.model_source().unwrap();
        let model = crystal_render_api::northstar_cast::FAMILY_MOM_LOOKS
            .iter()
            .find(|m| m.source == source)
            .unwrap();
        assert_eq!(model.skin, ramp[1]);
        assert_eq!(
            crystal_voxel_view::authored_actor_source(source),
            Some(source)
        );
    }
}
