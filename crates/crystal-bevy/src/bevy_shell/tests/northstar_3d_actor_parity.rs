#![cfg(feature = "voxel-view")]
//! Native map checkpoints. The game controller is shared; changing the view
//! cannot mutate quests, battles, collision, inventory or event receipts.
use super::super::{
    BevyRuntimeShell, VisibleObjectSprite, install_world_actor_publication, visual_facing,
};
use super::{badge_trails, interior_life, menu_render_test_app};
use bevy::prelude::{App, Visibility};
use crystal_core::input::GameButton;
use crystal_render_api::{
    VisualActorId, VisualPokemonDimensions, VisualSurfRider, VisualWorldFrame,
};
use crystal_voxel_view::VoxelViewSettings;

fn update(app: &mut App, enabled: bool) {
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = enabled;
    app.update();
    app.update();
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
        ("MnStateFairgrounds", (59, 11)),
    ] {
        let fixture = interior_life::fixture_at_tile(&root, &runtime, map, tile);
        let mut app = menu_render_test_app(fixture.shell);
        app.init_resource::<VisualWorldFrame>()
            .init_resource::<VisualPokemonDimensions>()
            .init_resource::<VisualSurfRider>()
            .init_resource::<VoxelViewSettings>();
        install_world_actor_publication(&mut app);
        update(&mut app, false);
        let before = app
            .world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap();
        let classic = {
            let world = app.world_mut();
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
        update(&mut app, true);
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
        update(&mut app, false);
        let after = app
            .world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .unwrap();
        assert_eq!(
            before.state_checksum, after.state_checksum,
            "{map}: presentation-only toggle"
        );
        assert_eq!(before.overworld.tile, after.overworld.tile);
        assert_eq!(before.overworld.facing, after.overworld.facing);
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
    // Arlo's wheelwright invitation; local placement, actual native A input.
    let mut fixture = interior_life::fixture(&root, &runtime, "MnGrandRapidsLoggingMuseum", (6, 5));
    fixture.press(GameButton::Up).unwrap();
    fixture.wait_frames(1).unwrap();
    fixture.press(GameButton::A).unwrap();
    fixture.wait_frames(1).unwrap();
    let before = fixture.snapshot().unwrap();
    assert!(before.ui.text_window_open, "Arlo's real dialogue");
    let mut app = menu_render_test_app(fixture.shell);
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<VisualPokemonDimensions>()
        .init_resource::<VisualSurfRider>()
        .init_resource::<VoxelViewSettings>();
    install_world_actor_publication(&mut app);
    update(&mut app, false);
    let before = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()
        .unwrap();
    assert!(before.ui.text_window_open);
    update(&mut app, true);
    update(&mut app, false);
    let after = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()
        .unwrap();
    assert!(after.ui.text_window_open);
    assert_eq!(before.state_checksum, after.state_checksum);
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
