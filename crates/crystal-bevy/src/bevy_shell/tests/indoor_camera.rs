use bevy::prelude::{
    ButtonInput, KeyCode, PostUpdate, Startup, Transform, Vec2, Window, With, Without,
};
use bevy::window::{PrimaryWindow, WindowResolution};

use super::super::{
    BevyRuntimeShell, FullscreenWorldRoot, PlayerMarker, PlayfieldPriorityTile, PlayfieldTile,
    RenderedViewport, TILE_SIZE, WALK_FRAME_HOLD_TICKS, setup_fullscreen_scene,
    sync_fullscreen_world_layout,
};
use super::{integrated_shell_test_app, interior_life, winona};

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn held_steps_stop_scrolling_at_both_edges_of_nelson_farm() {
    // The debug renderer exceeds the Windows test thread's default stack.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(check_farmhouse_walk)
        .expect("spawn farmhouse renderer")
        .join()
        .expect("farmhouse camera regression");
}

fn check_farmhouse_walk() {
    let (root, runtime) = winona::load();
    let room = interior_life::fixture(&root, &runtime, "MnR01Farmhouse", (4, 8));
    let mut app = integrated_shell_test_app(room.shell);
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(1920, 1080).with_scale_factor_override(1.0),
            ..Default::default()
        },
        PrimaryWindow,
    ));
    app.add_systems(Startup, setup_fullscreen_scene)
        .add_systems(PostUpdate, sync_fullscreen_world_layout);
    app.update();
    app.update();
    let mut last_x = 0.0;
    let mut fixed_x = None;
    let mut initial_player_x = None;
    for (key, end, direction) in [(KeyCode::ArrowRight, 9, 1.0), (KeyCode::ArrowLeft, 3, -1.0)] {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        let mut landed = false;
        for _ in 0..90 {
            app.update();
            let world = app.world_mut();
            let base = world
                .query_filtered::<&Transform, (With<PlayfieldTile>, Without<PlayfieldPriorityTile>)>()
                .single(world)
                .expect("base map")
                .translation
                .truncate();
            let priority = world
                .query_filtered::<&Transform, With<PlayfieldPriorityTile>>()
                .single(world)
                .expect("priority map")
                .translation
                .truncate();
            let player = world
                .query_filtered::<&Transform, With<PlayerMarker>>()
                .single(world)
                .expect("player")
                .translation
                .truncate();
            let root = world
                .query_filtered::<&Transform, With<FullscreenWorldRoot>>()
                .single(world)
                .expect("room root");
            if super::super::DESKTOP_LCD {
                assert_eq!(root.scale.x, 1.0);
            } else {
                assert!(root.scale.x > 1.0);
            }
            let shell = world.resource::<BevyRuntimeShell>();
            assert_eq!(shell.last_error, None);
            let tile = shell.shell.session().overworld().player.tile;
            let ticks = shell.player_walk_frame_ticks;
            let rendered = world.resource::<RenderedViewport>();
            let (x, _) = rendered.viewport_origin.expect("room viewport");
            assert_eq!(priority, base);
            assert_eq!(base.y, 0.0);
            // The viewport scrolls locally. The fullscreen parent keeps the
            // same point in the room fixed on screen while the whole map fits.
            let map_x = base.x - f32::from(x) * TILE_SIZE;
            let screen_x = root.translation.x + root.scale.x * map_x;
            if super::super::DESKTOP_LCD {
                assert_eq!(screen_x, map_x, "the view follows LCD scrolling");
            } else {
                assert_eq!(
                    screen_x,
                    *fixed_x.get_or_insert(screen_x),
                    "{key:?} at {tile:?}"
                );
            }
            let start = *initial_player_x.get_or_insert(player.x - map_x);
            let advance = direction * (last_x - map_x);
            assert!(
                (0.0..=2.0 * TILE_SIZE / f32::from(WALK_FRAME_HOLD_TICKS)).contains(&advance),
                "{key:?} at {tile:?} moved the room from {last_x} to {map_x}"
            );
            last_x = map_x;
            if (direction > 0.0 && tile.x > 7) || (direction < 0.0 && tile.x < 5) {
                assert_eq!(base, Vec2::ZERO, "clamped at {tile:?}");
            }
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            if tile.x == end {
                keys.release(key);
                if ticks == 0 {
                    assert_eq!(
                        player.x - map_x - start,
                        f32::from(end - 4) * 2.0 * TILE_SIZE
                    );
                    landed = true;
                    break;
                }
            }
        }
        assert!(landed, "never reached x={end}");
    }
}
