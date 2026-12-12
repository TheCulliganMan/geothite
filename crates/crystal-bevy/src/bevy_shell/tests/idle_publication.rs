//! Check the published roster and Bevy change ticks at the resource boundary.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{IVec2, ResMut, UVec2, Vec2, World};
use crystal_render_api::{VisualActor, VisualActorId, VisualTerraceDatum, VisualWorldFrame};
use std::sync::Arc;

use super::super::{
    clear_published_visual_world, clear_visible_surf_mount, publish_retained_pose,
    same_visual_terrace,
};

fn actor(id: VisualActorId) -> VisualActor {
    VisualActor {
        id,
        source_id: "fixture".into(),
        model_palette: None,
        texture: Default::default(),
        center: Vec2::ZERO,
        size: Vec2::splat(16.),
        flip_x: false,
        above_priority: false,
        facing: None,
    }
}

#[test]
#[ignore = "requires a Minnesota pack in MN_BADGE_TRAILS_PACK"]
fn party_roster_stays_off_the_map_in_both_views() -> anyhow::Result<()> {
    use bevy::prelude::{App, Sprite};
    use crystal_core::models::Dv;
    use crystal_render_api::{VisualPokemonDimensions, VisualSurfRider};
    use crystal_voxel_view::VoxelViewSettings;

    use super::super::{
        BevyRuntimeShell, TILE_SIZE, execute_visible_contextual_field_move,
        install_world_actor_publication, mark_runtime_snapshot_dirty,
    };
    use super::{badge_trails, interior_life, menu_render_test_app};

    let (root, runtime) = badge_trails::load();
    let fixture = interior_life::fixture(&root, &runtime, "MnRochesterGym", (13, 15));
    let mut app = menu_render_test_app(fixture.shell);
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<VisualPokemonDimensions>()
        .init_resource::<VisualSurfRider>()
        .init_resource::<VoxelViewSettings>();
    install_world_actor_publication(&mut app);

    // Compare the classic one-tile sprites and the modeled actors on the
    // same patch of floor, including a switch back from the classic view.
    let roster = |app: &mut App| {
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        app.update();
        let world = app.world_mut();
        let sprites = world
            .query::<&Sprite>()
            .iter(world)
            .filter(|sprite| sprite.custom_size == Some(Vec2::splat(TILE_SIZE * 2.0)))
            .count();
        assert!(sprites > 0);
        world.resource_mut::<VoxelViewSettings>().enabled = true;
        app.update();
        app.update();
        let frame = app.world().resource::<VisualWorldFrame>();
        assert!(frame.active);
        let actors = frame
            .actors
            .iter()
            .map(|actor| actor.id)
            .collect::<Vec<_>>();
        assert!(actors.contains(&VisualActorId::Player));
        (sprites, actors)
    };
    let before = roster(&mut app);
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        let trainer = shell.shell.snapshot()?.trainer;
        shell.shell.add_party_pokemon(
            "CROOKIT",
            15,
            None,
            None,
            "TEST",
            trainer.player_id,
            Dv::default(),
        )?;
        mark_runtime_snapshot_dirty(&mut shell);
    }
    assert_eq!(roster(&mut app), before);
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    assert_eq!(
        shell.shell.snapshot()?.party.slots[0].pokemon.species.id,
        "CROOKIT"
    );
    assert!(!execute_visible_contextual_field_move(&mut shell)?);
    assert!(shell.field_notice.is_none());
    Ok(())
}

#[test]
fn retained_camera_and_remote_movement_publish_only_their_changes() {
    let mut world = World::new();
    let roster = vec![
        actor(VisualActorId::Player),
        actor(VisualActorId::RemotePlayer(7)),
        actor(VisualActorId::Object(3)),
    ];
    let original = roster.as_ptr();
    world.insert_resource(VisualWorldFrame {
        active: true,
        actors: roster,
        terrain_revision: 17,
        ..Default::default()
    });
    for (camera, remote, changed) in [
        (Vec2::ZERO, Vec2::ZERO, false),
        (Vec2::X, Vec2::ZERO, true),
        (Vec2::X, Vec2::Y, true),
        (Vec2::X, Vec2::Y, false),
    ] {
        world.clear_trackers();
        world
            .run_system_once(move |mut frame: ResMut<VisualWorldFrame>| {
                let mut next = frame.actors.clone();
                next[1].center = remote;
                publish_retained_pose(&mut frame, Vec2::ZERO, camera, &mut next);
                assert!(
                    next.is_empty(),
                    "the spare roster released all actor handles"
                );
                assert!(next.capacity() >= 3);
            })
            .expect("publish retained pose");
        assert_eq!(world.is_resource_changed::<VisualWorldFrame>(), changed);
        let frame = world.resource::<VisualWorldFrame>();
        assert_eq!(frame.terrain_revision, 17);
        assert_eq!(frame.view_center, camera);
        assert_eq!(frame.actors[1].center, remote);
        assert_eq!(frame.actors[2].id, VisualActorId::Object(3));
        if remote == Vec2::ZERO {
            assert_eq!(frame.actors.as_ptr(), original);
        }
    }
}

#[test]
fn retained_terrace_checks_replacements_and_new_corner_heights() {
    let datum = Arc::new(VisualTerraceDatum {
        origin: IVec2::ZERO,
        size: UVec2::ONE,
        levels: Arc::from([[1.; 4]]),
        water_barriers: Arc::from([]),
        walkable_mineral: Arc::from([]),
        open_water: None,
    });
    let shared = Arc::clone(&datum);
    assert!(same_visual_terrace(Some(&datum), Some(&shared)));
    let mut replacement = Arc::new((*datum).clone());
    assert!(same_visual_terrace(Some(&datum), Some(&replacement)));
    Arc::make_mut(&mut replacement).levels = Arc::from([[1., 1., 2., 1.]]);
    assert!(!same_visual_terrace(Some(&datum), Some(&replacement)));
    assert!(!same_visual_terrace(Some(&datum), None));
    assert!(!same_visual_terrace(None, Some(&datum)));
    assert!(same_visual_terrace(None, None));
}

#[test]
fn dismount_marks_the_frame_only_once() {
    let mut world = World::new();
    let player = actor(VisualActorId::Player);
    let object = actor(VisualActorId::Object(3));
    world.insert_resource(VisualWorldFrame {
        active: true,
        actors: vec![
            player.clone(),
            actor(VisualActorId::SurfMount),
            object.clone(),
        ],
        ..Default::default()
    });
    for expected_change in [true, false, false] {
        world.clear_trackers();
        world
            .run_system_once(|mut frame: ResMut<VisualWorldFrame>| {
                clear_visible_surf_mount(&mut frame);
            })
            .expect("the world frame is present");
        assert_eq!(
            world.is_resource_changed::<VisualWorldFrame>(),
            expected_change
        );
    }
    assert_eq!(
        world.resource::<VisualWorldFrame>().actors,
        [player, object]
    );
}

#[test]
fn hiding_the_world_marks_only_the_transition() {
    let mut world = World::new();
    world.insert_resource(VisualWorldFrame {
        active: true,
        actors: vec![actor(VisualActorId::Player)],
        ..Default::default()
    });
    for expected_change in [true, false] {
        world.clear_trackers();
        world
            .run_system_once(|mut frame: ResMut<VisualWorldFrame>| {
                clear_published_visual_world(&mut frame);
            })
            .expect("the world frame is present");
        assert_eq!(
            world.is_resource_changed::<VisualWorldFrame>(),
            expected_change
        );
    }
    let hidden = world.resource::<VisualWorldFrame>();
    assert!(!hidden.active && hidden.actors.is_empty());
}
