//! Each fixture enters one scene at the transition between dialogue and travel.

use crystal_assets::northstar_friend::STOPS;
use crystal_core::world::collision::{self, permissions};
use crystal_core::world::map::{Direction, TilePosition};

use super::super::{
    BevyRuntimeShell, WALK_FRAME_HOLD_TICKS, advance_visible_script_movement,
    advance_visible_script_until_player_boundary, advance_visible_walk_timers,
    arm_visible_active_script_cursor, mark_runtime_snapshot_dirty,
};
use super::{interior_life, winona};

fn run_walk(
    shell: &mut BevyRuntimeShell,
    actor: &str,
    script: &str,
    index: usize,
    start: TilePosition,
    end: TilePosition,
) {
    let player = shell.shell.session().overworld().player.tile;
    arm_visible_active_script_cursor(shell, script, index);
    advance_visible_script_until_player_boundary(shell).expect("enter movement");
    let mut position = start;
    let mut ticks = 0_usize;
    let duration = usize::from(WALK_FRAME_HOLD_TICKS);
    while let Some(scene) = &shell.visible_script_movement_scene {
        assert!(ticks < 32 * duration, "walk never finished in {script}");
        let world = shell.shell.session().overworld();
        assert_eq!(scene.overworld.tile, player);
        assert!(
            scene
                .visible_objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some(actor)),
            "missing walker {actor}"
        );
        let (id, from) = shell.trainer_walk_from.as_ref().expect("NPC stride");
        assert_eq!(id, actor);
        assert_eq!(shell.object_walk_total_ticks, WALK_FRAME_HOLD_TICKS);
        assert_eq!(
            usize::from(shell.object_walk_frame_ticks),
            duration - ticks % duration
        );
        let to = scene.visible_object_runtime_tiles[actor];
        if shell.object_walk_frame_ticks == WALK_FRAME_HOLD_TICKS {
            assert_eq!(*from, position, "discontinuous stride in {script}");
            assert_eq!(from.moved(scene.visible_object_facings[actor]), to);
            assert_ne!(to, player, "{actor} crossed the player");
            assert!(
                !world.objects.iter().any(|o| {
                    o.object_identifier.as_deref() != Some(actor)
                        && (o.x as i16, o.y as i16) == (to.x, to.y)
                }),
                "{actor} crossed another actor at {to:?}"
            );
            let sample = collision::sample_collision(&world.map, &world.tileset, to)
                .expect("step inside map");
            assert!(
                matches!(
                    sample.permission,
                    permissions::FLOOR | permissions::TALL_GRASS
                ) || (to == end && collision::is_warp_permission(sample.permission)),
                "{script} crosses {sample:?}"
            );
            position = to;
        }
        assert_eq!(position, to);
        ticks += 1;
        advance_visible_walk_timers(shell, 1);
        advance_visible_script_movement(shell).expect("advance walk and resume script");
    }
    assert!(ticks >= 2 * duration, "missing walk in {script}");
    assert_eq!(position, end);
    assert_eq!(shell.shell.session().overworld().player.tile, player);
    assert!(shell.trainer_walk_from.is_none() && shell.visible_script_movement.is_none());
}

#[test]
#[ignore = "requires the photography campaign in CRYSTAL_WINONA_TEST_PACK"]
fn departures_walk_around_each_approach_before_removal() {
    use Direction::{Down, Left, Right, Up};

    let (root, runtime) = winona::load();
    for (actor, script, exit) in [
        (STOPS[0].actor, "MnJosieTrailPlan", (49, 15)),
        (STOPS[1].actor, STOPS[1].actor, (5, 9)),
        (STOPS[2].actor, "MnJosieFarmVictory", (18, 17)),
        (STOPS[3].actor, "MnJosiePrairieVictory", (20, 24)),
        (STOPS[4].actor, "MnJosieLakeVictory", (51, 23)),
        (STOPS[5].actor, "MnJosieHarborVictory", (39, 51)),
        (STOPS[6].actor, "MnJosieLeagueVictory", (25, 13)),
        ("MN_ARC_SP_REED", "MnArcSPBattle", (17, 23)),
    ] {
        let stop = STOPS.iter().position(|s| s.actor == actor);
        let room = runtime
            .data()
            .maps
            .values()
            .find(|m| m.scripts.contains_key(script))
            .expect("installed scene");
        let npc = room
            .objects
            .iter()
            .find(|o| o.object_identifier.as_deref() == Some(actor))
            .expect("actor");
        let start = TilePosition::new(npc.x as i16, npc.y as i16);
        let index = room.scripts[script]
            .as_array()
            .expect("script")
            .iter()
            .position(|row| row["command"] == "scall" && row["args"][0] == format!("{script}Leave"))
            .expect("walk in the scene itself");
        let mut approaches = vec![
            start.moved(Down),
            start.moved(Left),
            start.moved(Up),
            start.moved(Right),
        ];
        if stop == Some(0) {
            approaches.push(start.moved(Down).moved(Down));
        } else if stop.is_none() {
            // Mina can also initiate Reed's battle from any adjacent tile.
            let mina = TilePosition::new(18, 16);
            approaches.extend([Down, Left, Up, Right].map(|d| mina.moved(d)));
        }
        let mut tested = 0;
        for tile in approaches {
            if interior_life::collision(&runtime, room, (tile.x, tile.y)) != Some("FLOOR") {
                continue;
            }
            tested += 1;
            let mut c = interior_life::fixture(&root, &runtime, &room.id, (tile.x, tile.y));
            let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
            if let Some(stop) = stop {
                for prior in &STOPS[..stop] {
                    state
                        .flags
                        .set_event_flag(prior.done, true)
                        .expect("prior stop");
                }
            } else {
                state
                    .flags
                    .set_event_flag("EVENT_MN_COURIER_DEFEATED", true)
                    .expect("depot");
            }
            runtime
                .data()
                .apply_map_setup_callbacks(state, world, &room.id, "MAPSETUP_WARP")
                .expect("place cast");
            mark_runtime_snapshot_dirty(&mut c.shell);
            run_walk(
                &mut c.shell,
                actor,
                script,
                index,
                start,
                TilePosition::new(exit.0, exit.1),
            );
            let after = c.snapshot().expect("arrival");
            assert!(
                !after
                    .visible_objects
                    .iter()
                    .any(|o| o.object_identifier.as_deref() == Some(actor))
            );
            if stop.is_some() {
                assert!(!c.has_pending_script_work());
            } else {
                assert!(
                    after.ui.text.is_some(),
                    "Mina must resume after Reed leaves"
                );
            }
        }
        assert!(tested >= 2, "missing conversation approaches for {script}");
    }
}

#[test]
#[ignore = "requires the photography campaign in CRYSTAL_WINONA_TEST_PACK"]
fn arrivals_walk_in_and_the_keeper_walks_back_to_camp() {
    let (root, runtime) = winona::load();
    let depot = "MnStPaulUnionDepot";
    let mut c = interior_life::fixture(&root, &runtime, depot, (19, 16));
    let courier = "MN_ST_PAUL_DEPOT_COURIER";
    let source = runtime.data().maps[depot].scripts[courier]
        .as_array()
        .expect("courier");
    let index = source
        .iter()
        .position(|row| row["args"][0] == "MnDepotReedArrives")
        .expect("courier handoff");
    run_walk(
        &mut c.shell,
        "MN_ARC_SP_REED",
        courier,
        index,
        TilePosition::new(17, 23),
        TilePosition::new(22, 17),
    );
    let after = c.snapshot().expect("courier dialogue");
    assert_eq!(
        after.visible_object_runtime_tiles["MN_ARC_SP_REED"],
        TilePosition::new(22, 17)
    );
    assert!(after.ui.text.is_some());

    let mut c = interior_life::fixture(&root, &runtime, "MnTallTaleTrail", (29, 17));
    let actor = "MN_TALE_BUNJANT";
    let camp = TilePosition::new(30, 8);
    let log = TilePosition::new(29, 15);
    run_walk(&mut c.shell, actor, "MnTaleKeeperAtLog", 0, camp, log);
    assert_eq!(
        c.snapshot().expect("at log").visible_object_runtime_tiles[actor],
        log
    );
    run_walk(
        &mut c.shell,
        actor,
        "MnTaleKeeperReturnsToCamp",
        0,
        log,
        camp,
    );
    assert!(!c.has_pending_script_work());
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires the photography campaign in CRYSTAL_WINONA_TEST_PACK"]
fn farmhouse_turns_and_steps_reach_both_renderers() {
    use bevy::prelude::{Sprite, Transform};
    use crystal_render_api::{
        VisualActorId, VisualPokemonDimensions, VisualSurfRider, VisualWorldFrame,
    };
    use crystal_voxel_view::VoxelViewSettings;

    use super::super::{
        RENDER_TILES_PER_RUNTIME_TILE, TILE_SIZE, VisibleObjectSprite,
        install_world_actor_publication,
    };
    use super::{menu_render_test_app, update_slow_npc_frame};

    let (root, runtime) = winona::load();
    let room = "MnR01Farmhouse";
    let actor = STOPS[1].actor;
    let mut c = interior_life::fixture(&root, &runtime, room, (8, 5));
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    state
        .flags
        .set_event_flag(STOPS[0].done, true)
        .expect("met on trail");
    runtime
        .data()
        .apply_map_setup_callbacks(state, world, room, "MAPSETUP_WARP")
        .expect("place Josie");
    mark_runtime_snapshot_dirty(&mut c.shell);
    let mut app = menu_render_test_app(c.shell);
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<VisualPokemonDimensions>()
        .init_resource::<VisualSurfRider>()
        .init_resource::<VoxelViewSettings>();
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
    install_world_actor_publication(&mut app);
    app.update();
    app.update();
    let index = runtime.data().maps[room].scripts[actor]
        .as_array()
        .expect("conversation")
        .iter()
        .position(|row| row["command"] == "setevent" && row["args"][0] == STOPS[1].done)
        .expect("end of visit");
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    arm_visible_active_script_cursor(&mut shell, actor, index);
    advance_visible_script_until_player_boundary(&mut shell).expect("begin departure");
    let mut positions = Vec::new();
    let mut walking = false;
    let mut standing = false;
    for _ in 0..=8 * WALK_FRAME_HOLD_TICKS {
        let world = app.world_mut();
        let Some((object, transform, sprite)) = world
            .query::<(&VisibleObjectSprite, &Transform, &Sprite)>()
            .iter(world)
            .find(|(o, _, _)| o.object_identifier.as_deref() == Some(actor))
        else {
            break;
        };
        let frame = world.resource::<VisualWorldFrame>();
        let id = VisualActorId::Object(object.object_index as u32);
        let published = frame.actors.iter().find(|a| a.id == id).expect("3D actor");
        // The stationary player keeps the same camera throughout. 3D uses
        // anchored map coordinates, the classic sprite is viewport-relative.
        assert_eq!(
            transform.translation.truncate(),
            published.center - frame.view_center
        );
        standing |= sprite.image == object.standing;
        walking |=
            object.walking.as_ref() == Some(&sprite.image) && sprite.image != object.standing;
        positions.push(published.center);
        update_slow_npc_frame(&mut app);
    }
    assert!(
        walking && standing,
        "both walking and standing poses must be shown"
    );
    assert_eq!(
        positions.len(),
        8 * usize::from(WALK_FRAME_HOLD_TICKS),
        "{positions:?}"
    );
    let delta =
        TILE_SIZE * f32::from(RENDER_TILES_PER_RUNTIME_TILE) / f32::from(WALK_FRAME_HOLD_TICKS);
    for pair in positions.windows(2) {
        assert!(
            (pair[0].distance(pair[1]) - delta).abs() < 0.001,
            "jump at {pair:?}"
        );
    }
}
