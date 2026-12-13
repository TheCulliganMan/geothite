//! The website fits the drawing buffer to a single 10:9 canvas parent.
use bevy::camera::ScalingMode;
use bevy::prelude::{
    App, Camera, ChildOf, Entity, IntoScheduleConfigs, MinimalPlugins, Or, PostUpdate, Projection,
    Sprite, Startup, Transform, Vec2, Window, With,
};
use bevy::window::{PrimaryWindow, WindowResolution};
use crystal_core::input::GameButton;

use super::super::{
    FixedBattleCanvasMarker, FullscreenDialogRoot, FullscreenModalRoot, FullscreenWorldRoot,
    MainCameraMarker, PoisonFlashOverlay, SceneDialogMarker, ScreenFadeOverlay,
    setup_fullscreen_scene, setup_shell_view, sync_fullscreen_scaling,
    sync_fullscreen_scene_layout, sync_fullscreen_world_layout,
};
use super::winona::{load, press};
use super::{integrated_shell_test_app, interior_life, northstar_ice_lair};

fn browser_window() -> Window {
    Window {
        fit_canvas_to_parent: true,
        resolution: WindowResolution::new(1600, 1440),
        ..Default::default()
    }
}

#[test]
fn browser_lcd_keeps_camera_and_flashes_together_across_resizes() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Startup, setup_shell_view)
        .add_systems(PostUpdate, sync_fullscreen_scaling);
    let window = app
        .world_mut()
        .spawn((browser_window(), PrimaryWindow))
        .id();
    for (width, height, dpi) in [(1600, 1440, 1.0), (383, 345, 1.25), (960, 864, 3.0)] {
        app.world_mut()
            .get_mut::<Window>(window)
            .expect("browser")
            .resolution = WindowResolution::new(width, height).with_scale_factor_override(dpi);
        let battle = app.world_mut().spawn(FixedBattleCanvasMarker).id();
        for in_battle in [true, false] {
            if !in_battle {
                app.world_mut().despawn(battle);
            }
            app.update();
            let world = app.world_mut();
            let (camera, projection) = world
                .query_filtered::<(&Camera, &Projection), With<MainCameraMarker>>()
                .single(world)
                .expect("main camera");
            if super::super::DESKTOP_LCD {
                let viewport = camera.viewport.as_ref().expect("desktop LCD");
                let scale = (width / 160).min(height / 144);
                assert_eq!(
                    viewport.physical_size.to_array(),
                    [160 * scale, 144 * scale]
                );
            } else {
                assert!(
                    camera.viewport.is_none(),
                    "use the full web canvas even in battle"
                );
            }
            let Projection::Orthographic(ortho) = projection else {
                panic!("the LCD needs an orthographic projection");
            };
            assert!(matches!(
                ortho.scaling_mode,
                ScalingMode::Fixed {
                    width: 640.,
                    height: 576.
                }
            ));
            assert_eq!(ortho.scale, 1.0);
            let mut effects = world
                .query_filtered::<&Sprite, Or<(With<ScreenFadeOverlay>, With<PoisonFlashOverlay>)>>(
                );
            assert_eq!(effects.iter(world).count(), 2);
            for sprite in effects.iter(world) {
                assert_eq!(sprite.custom_size, Some(Vec2::new(640., 576.)));
            }
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the illustrated home dialogue"]
fn browser_lcd_places_the_boot_picture_directly_above_moms_text() {
    let (root, runtime) = load();
    let mut controller = interior_life::fixture(&root, &runtime, "MnWinonaHome1F", (6, 5));
    press(&mut controller, GameButton::Down);
    northstar_ice_lair::page(&mut controller, "MnWHomeIntroText");
    // The boot now appears when Mom reaches for the lace.
    for _ in 0..16 {
        if controller
            .snapshot()
            .expect("home")
            .ui
            .text
            .and_then(|text| text.asm_text)
            .is_some_and(|line| line.contains("boot"))
        {
            break;
        }
        press(&mut controller, GameButton::A);
    }
    let mut app = integrated_shell_test_app(controller.shell);
    app.world_mut().spawn((browser_window(), PrimaryWindow));
    app.add_systems(Startup, setup_fullscreen_scene)
        .add_systems(
            PostUpdate,
            (
                sync_fullscreen_scaling,
                sync_fullscreen_scene_layout,
                sync_fullscreen_world_layout,
            )
                .chain(),
        );
    app.update();
    app.update();
    let world = app.world_mut();
    let mut roots = world.query_filtered::<(&Transform, Option<&FullscreenWorldRoot>), Or<(
        With<FullscreenWorldRoot>,
        With<FullscreenDialogRoot>,
        With<FullscreenModalRoot>,
    )>>();
    assert_eq!(roots.iter(world).count(), 3);
    for (transform, room) in roots.iter(world) {
        // Home 1F is 128 pixels tall. Only its desktop terrain receives
        // the eight-pixel inset, never the artwork, controls or text.
        let expected = if super::super::DESKTOP_LCD && room.is_some() {
            Transform::from_xyz(0., -32., 0.)
        } else {
            Transform::IDENTITY
        };
        assert_eq!(*transform, expected);
    }
    let dialog = world
        .query_filtered::<Entity, With<FullscreenDialogRoot>>()
        .single(world)
        .expect("shared dialog root");
    let illustration = world
        .query::<&super::super::northstar_cast::Illustration>()
        .single(world)
        .expect("one subject");
    assert_eq!(
        *illustration,
        super::super::northstar_cast::Illustration::Memory(0)
    );
    let mut picture = false;
    let mut text = false;
    let mut sprites =
        world.query_filtered::<(&Sprite, &Transform, &ChildOf), With<SceneDialogMarker>>();
    for (sprite, transform, parent) in sprites.iter(world) {
        assert_eq!(parent.parent(), dialog);
        let position = transform.translation;
        if sprite.custom_size == Some(Vec2::new(640., 384.)) {
            assert_eq!(position.truncate(), Vec2::new(0., 96.));
            picture = true;
        } else if position.z >= 4.2 && position.y < -96. {
            text = true;
        }
    }
    assert!(
        picture && text,
        "the actual picture and text must both be drawn"
    );
}
