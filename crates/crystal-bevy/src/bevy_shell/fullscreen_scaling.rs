/// A source texel is four logical units in the existing retro compositor.
/// Larger displays reveal terrain. Field windows choose their own integer
/// scale independently of this camera and the scroll buffer's dimensions.
fn fullscreen_pixels_per_world_unit(physical_size: Vec2, dpi: f32) -> f32 {
    let display = physical_size.max(Vec2::ONE);
    let available = Vec2::new(CLASSIC_SCROLL_WIDTH, CLASSIC_SCROLL_HEIGHT)
        - Vec2::splat(2.0 * f32::from(METATILE_WIDTH) * TILE_SIZE);
    let required = (display / available * 4.0).max_element().ceil().max(1.0);
    let fits_lcd = (display / Vec2::new(160.0, 144.0)).min_element();
    let preferred = (3.0 * dpi).round().max(required);
    let source_scale = if fits_lcd >= 1.0 {
        preferred.min(fits_lcd.floor())
    } else {
        fits_lcd
    };
    source_scale / (4.0 * dpi)
}

// Classic is the native default. The web canvas always owns one LCD.
const DESKTOP_LCD: bool = cfg!(all(feature = "standalone", not(target_arch = "wasm32")));

fn single_lcd(window: &Window, expanded: bool) -> bool {
    (DESKTOP_LCD && !expanded) || window.fit_canvas_to_parent
}

// The website sizes the canvas parent to exactly one 160 × 144 screen.
// Its backing store can round by a pixel at fractional device scale factors.
// Keep the projection, world, text and effects in the same logical rectangle.
#[cfg(feature = "voxel-view")]
fn fullscreen_view(window: &Window, physical: Vec2) -> (Vec2, f32) {
    // Modeled battle UI is measured against the full native window.
    field_view(window, physical, true)
}

fn field_view(window: &Window, physical: Vec2, expanded: bool) -> (Vec2, f32) {
    if single_lcd(window, expanded) {
        let lcd = Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT);
        return (lcd, (physical / lcd).min_element());
    }
    let dpi = window.scale_factor();
    let pixels_per_unit = fullscreen_pixels_per_world_unit(physical, dpi) * dpi;
    (physical / pixels_per_unit, pixels_per_unit)
}

// Keep the combat coordinates in the middle of a wider native-pixel scene.
// The two HUD roots move whole plates (including classic tile-based ones).
#[derive(Component)]
struct BattleFraming {
    size: UVec2,
    hud: [Entity; 2],
}

#[derive(Component)]
struct BattleHudRoot(usize);

fn expanded_battle_active(runtime: &BevyRuntimeShell) -> bool {
    runtime.visible_battle_transition.is_none()
        && !battle_move_learning::active(runtime)
        && !runtime.pokedex_menu_open
        && runtime.pending_name_input.is_none()
        && runtime.battle_switch_cursor.is_none()
        && runtime.battle_pack_target_mode.is_none()
        && !runtime.battle_party_summary_open
        && !runtime.battle_level_stats.front().is_some_and(|stats| stats.active)
        && runtime.bag_cursor.is_none()
        && runtime.ball_cursor.is_none()
        && runtime.key_item_cursor.is_none()
        && runtime.tmhm_cursor.is_none()
        && (runtime.battle_lcd_animation_active
            || runtime.battle_message_scene.as_ref().is_some_and(|s| s.battle.is_some()))
}

fn expanded_battle_size(physical: Vec2) -> UVec2 {
    let native = Vec2::new(160.0, 144.0);
    if physical.min_element() <= 0.0 || physical.x * native.y <= physical.y * native.x {
        return UVec2::ZERO;
    }
    let scale = fullscreen_art_size(native, physical, 1.0).x / native.x;
    // Symmetric overscan keeps the center aligned on odd window dimensions.
    // Bound the allocation even while dragging a window down to a thin strip.
    let size = (physical / (2.0 * scale)).ceil().as_uvec2() * 2;
    if size.x <= 160 || size.x > 1024 || size.y > 288 {
        UVec2::ZERO
    } else {
        size
    }
}

fn battle_hud_offsets(width: u32) -> [f32; 2] {
    // The original top plate starts 8 pixels in, the lower ends 3 pixels
    // from the right. Equalize those margins and cap travel on ultrawide.
    let travel = (width.saturating_sub(160) / 2).min(64);
    [-(travel as f32) * 4.0, travel.saturating_sub(5) as f32 * 4.0]
}

fn sync_fullscreen_scaling(
    field: Option<Res<ExpandedField>>,
    runtime: Option<Res<BevyRuntimeShell>>,
    mut framing: Query<&mut BattleFraming>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut cameras: Query<(&mut Projection, &mut Camera), With<MainCameraMarker>>,
    mut overlays: Query<&mut Sprite, Or<(With<ScreenFadeOverlay>, With<PoisonFlashOverlay>)>>,
    battle_canvas: Query<(), With<FixedBattleCanvasMarker>>,
    field_transition: Query<(), With<northstar_transition::Cel>>,
    #[cfg(feature = "voxel-view")] battle_view: Option<Res<crystal_voxel_view::BattleViewStatus>>,
    mut previous_camera: Local<Option<BattleCameraBackup>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let physical_size = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    if physical_size.min_element() <= 0.0 {
        return;
    }
    let expanded = field.is_some_and(|f| f.0);
    let (size, pixels_per_unit) = field_view(window, physical_size, expanded);
    let pixel_scale = pixels_per_unit / window.scale_factor();
    // Scaling the LCD parent doesn't clip its children. Scissor the final
    // pass after scanline offsets and shake, leaving the field reveal and
    // modeled battles free to use the full window.
    // The web canvas already clips every pass, including field transitions.
    let clip = (DESKTOP_LCD && !expanded)
        || (!single_lcd(window, expanded) && !battle_canvas.is_empty() && field_transition.is_empty());
    #[cfg(feature = "voxel-view")]
    let clip = clip && !battle_view.is_some_and(|status| status.active);
    let mut wide = false;
    if let Ok(mut frame) = framing.single_mut() {
        let extent = if clip && !single_lcd(window, expanded)
            && runtime.as_deref().is_some_and(expanded_battle_active)
        {
            expanded_battle_size(physical_size)
        } else {
            UVec2::ZERO
        };
        wide = extent != UVec2::ZERO;
        if frame.size != extent {
            frame.size = extent;
        }
    }
    let clip = clip && !wide;
    if let Ok((mut projection, mut camera)) = cameras.single_mut()
        && let Projection::Orthographic(ortho) = &*projection
    {
        if single_lcd(window, expanded) {
            if (!matches!(ortho.scaling_mode, bevy::camera::ScalingMode::Fixed { width, height }
                if width == size.x && height == size.y) || ortho.scale != 1.0)
                && let Projection::Orthographic(ortho) = &mut *projection
            {
                ortho.scaling_mode = bevy::camera::ScalingMode::Fixed {
                    width: size.x,
                    height: size.y,
                };
                ortho.scale = 1.0;
            }
        } else if (!matches!(ortho.scaling_mode, bevy::camera::ScalingMode::WindowSize)
            || ortho.scale != 1.0 / pixel_scale)
            && let Projection::Orthographic(ortho) = &mut *projection
        {
            ortho.scaling_mode = bevy::camera::ScalingMode::WindowSize;
            ortho.scale = 1.0 / pixel_scale;
        }
        if clip {
            previous_camera.get_or_insert_with(|| BattleCameraBackup {
                viewport: camera.viewport.take(),
                output: camera.output_mode,
            });
            let units = if DESKTOP_LCD && !expanded { 1.0 } else { pixels_per_unit };
            let viewport = fullscreen_battle_viewport(physical_size, units);
            if camera.viewport.as_ref().is_none_or(|current| {
                current.physical_position != viewport.physical_position
                    || current.physical_size != viewport.physical_size
                    || current.depth != viewport.depth
            }) {
                camera.viewport = Some(viewport);
            }
            if let bevy::camera::CameraOutputMode::Write { clear_color, .. } = camera.output_mode
                && !matches!(clear_color, bevy::camera::ClearColorConfig::Custom(c) if c == Color::BLACK)
                && let bevy::camera::CameraOutputMode::Write { clear_color, .. } = &mut camera.output_mode
            {
                *clear_color = bevy::camera::ClearColorConfig::Custom(Color::BLACK);
            }
        } else if let Some(previous) = previous_camera.take() {
            camera.viewport = previous.viewport;
            camera.output_mode = previous.output;
        }
    }
    for mut sprite in &mut overlays {
        if sprite.custom_size != Some(size) {
            sprite.custom_size = Some(size);
        }
    }
}

#[cfg(test)]
mod fullscreen_scaling_tests {
    use super::*;

    #[test]
    fn expanded_battle_retains_the_center_and_bounds_the_hud() {
        for (width, height, extent, shift) in [
            (1280., 720., UVec2::new(256, 144), 48.),
            (1920., 1080., UVec2::new(276, 156), 58.),
            (3440., 1440., UVec2::new(344, 144), 64.),
            (800., 720., UVec2::ZERO, 0.),
            (720., 1280., UVec2::ZERO, 0.),
        ] {
            let size = expanded_battle_size(Vec2::new(width, height));
            assert_eq!(size, extent);
            assert_eq!(battle_hud_offsets(size.x), [-shift * 4., (shift - 5.0_f32).max(0.) * 4.]);
        }
    }

    #[test]
    fn regional_battle_transition_owns_screen_after_the_last_walk() {
        assert!(!regional_transition_owns_screen(true, true, true));
        assert!(regional_transition_owns_screen(true, true, false));
        assert!(!regional_transition_owns_screen(true, false, false));
        assert!(!regional_transition_owns_screen(false, true, false));
        assert!(BATTLE_TRANSITION_BASE_Z > PRESENTED_FULLSCREEN_BASE_Z - 0.01);
        assert!(BATTLE_TRANSITION_BASE_Z < 2.4);
    }

    #[test]
    #[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK"]
    fn regional_transition_hides_expanded_world_and_retains_the_lcd() {
        let path = PathBuf::from(
            std::env::var_os("CRYSTAL_NORTHSTAR_TITLE_PACK").expect("Northstar pack"),
        );
        let root = AssetRoot::new(path.parent().expect("pack parent"));
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&path)
            .expect("verified pack");
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("runtime");
        let spawn_identifier = runtime.title_new_game_spawn_identifier().expect("spawn");
        let mut shell = initialize_bevy_runtime_shell(
            root,
            runtime,
            BevyShellStart::Title { spawn_identifier, save_path: None },
            BevyShellConfig::default(),
        ).expect("shell");
        shell.visible_battle_transition = Some(VisibleBattleTransition {
            frame: 30,
            stronger_enemy: false,
            cave_environment: false,
            trainer_battle: false,
        });
        let mut app = App::new();
        app.insert_resource(shell)
            .insert_resource(RenderedViewport::default())
            .insert_resource(RuntimeTickTimer::new(f64::from(GAME_TICK_SECONDS)))
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup_fullscreen_scene)
            .add_systems(PostUpdate, (sync_fullscreen_scene_layout, sync_fullscreen_world_layout).chain());
        app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
        let terrain = app.world_mut().spawn((PlayfieldTile, Transform::default(), Visibility::default())).id();
        let transition = app.world_mut().spawn((BattleCommandMarker, BattleTransitionMarker,
            Transform::default(), Visibility::default())).id();
        app.update();
        app.update();
        let world = app.world_mut();
        let (field_root, field_visibility) = world.query_filtered::<(Entity, &Visibility), With<FullscreenWorldRoot>>()
            .single(world).expect("field root");
        assert_eq!(*field_visibility, Visibility::Hidden);
        assert_eq!(world.get::<ChildOf>(terrain).map(ChildOf::parent), Some(field_root));
        let (modal_root, modal_visibility) = world.query_filtered::<(Entity, &Visibility), With<FullscreenModalRoot>>()
            .single(world).expect("modal root");
        assert_eq!(*modal_visibility, Visibility::Inherited);
        assert_eq!(world.get::<ChildOf>(transition).map(ChildOf::parent), Some(modal_root));
        let (backdrop, visibility) = world.query_filtered::<(&Sprite, &Visibility), With<FullscreenSceneBackdrop>>()
            .single(world).expect("outer backdrop");
        assert_eq!(*visibility, Visibility::Inherited);
        assert_eq!(backdrop.color, Color::BLACK);
        world.resource_mut::<BevyRuntimeShell>().visible_battle_transition = None;
        app.update();
        let world = app.world_mut();
        assert_eq!(*world.query_filtered::<&Visibility, With<FullscreenWorldRoot>>()
            .single(world).expect("restored field root"), Visibility::Inherited);
    }

    #[test]
    fn fullscreen_desktop_reveals_world_at_whole_pixel_scale() {
        for dpi in [1.0, 2.0] {
            let scale = fullscreen_pixels_per_world_unit(Vec2::new(1920.0, 1080.0) * dpi, dpi);
            assert_eq!(640.0 * scale, 480.0);
            assert_eq!(4.0 * scale * dpi, (4.0 * scale * dpi).round());
            assert!(1920.0 / scale > PLAYFIELD_WIDTH * 3.0);
        }
    }

    #[test]
    fn fullscreen_resize_preserves_ui_and_scroll_margin() {
        for (width, height) in [
            (320.0, 568.0),
            (640.0, 576.0),
            (1280.0, 800.0),
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (1920.0, 1200.0),
            (2560.0, 1440.0),
            (3840.0, 2160.0),
            (7680.0, 4320.0),
        ] {
            let display = Vec2::new(width, height);
            let scale = fullscreen_pixels_per_world_unit(display, 1.0);
            let view = display / scale;
            assert!(view.x >= PLAYFIELD_WIDTH && view.y >= PLAYFIELD_HEIGHT);
            assert!(view.x <= CLASSIC_SCROLL_WIDTH - 2.0 * f32::from(METATILE_WIDTH) * TILE_SIZE);
            assert!(view.y <= CLASSIC_SCROLL_HEIGHT - 2.0 * f32::from(METATILE_WIDTH) * TILE_SIZE);
            assert_eq!(4.0 * scale, (4.0 * scale).round());
        }
    }

    #[test]
    fn fullscreen_room_zoom_preserves_whole_physical_texels() {
        for dpi in [1.0, 1.25, 2.0, 3.0] {
            let physical = Vec2::new(1920.0, 1080.0) * dpi;
            let pixels_per_unit = fullscreen_pixels_per_world_unit(physical, dpi) * dpi;
            let view = physical / pixels_per_unit;
            let layout = ExpandedLayout::new(physical, pixels_per_unit);
            let zoom = layout.room_zoom(view, Vec2::new(640.0, 576.0)).expect("room fits");
            let physical_texel = 4.0 * pixels_per_unit * zoom;
            assert!(
                (physical_texel - physical_texel.round()).abs() < 0.0001,
                "room zoom produces uneven texels at DPI {dpi}: {physical_texel}"
            );
        }
    }

    #[test]
    fn fullscreen_modal_preserves_the_complete_lcd_at_every_aspect_ratio() {
        for physical in [Vec2::new(320.0, 568.0), Vec2::new(1280.0, 800.0), Vec2::new(1280.0, 720.0), Vec2::new(1920.0, 1080.0), Vec2::new(1920.0, 1200.0), Vec2::new(3440.0, 1440.0)] {
            let pixels_per_unit = fullscreen_pixels_per_world_unit(physical, 1.0);
            let view = physical / pixels_per_unit;
            let size = fullscreen_modal_size(view, pixels_per_unit);
            assert!(size.x <= view.x && size.y <= view.y);
            assert!((size.x / size.y - 160.0 / 144.0).abs() < 0.0001);
            let texel = size.x * pixels_per_unit / 160.0;
            assert!((texel - texel.round()).abs() < 0.0001);
        }
    }

    #[test]
    fn fullscreen_battle_fills_an_exact_lcd_viewport_after_projection_round_trip() {
        for physical in [Vec2::new(640.0, 576.0), Vec2::new(1280.0, 1152.0)] {
            let pixels_per_unit = fullscreen_pixels_per_world_unit(physical, 1.0);
            let view = physical / pixels_per_unit;
            let size = fullscreen_modal_size(view, pixels_per_unit);
            assert!(
                (size * pixels_per_unit - physical).length() < 0.001,
                "integer LCD fits must not lose a complete source-pixel scale: {size:?}"
            );
        }
        let almost = fullscreen_art_size(Vec2::new(160.0, 144.0), Vec2::new(639.0, 575.0), 1.0);
        assert_eq!(
            almost,
            Vec2::new(480.0, 432.0),
            "a real fractional fit must still round down"
        );
    }

    #[test]
    fn fullscreen_multiplayer_players_beyond_original_lcd_have_positions() {
        assert!(runtime_tile_playfield_position(TilePosition::new(20, 10), 0, 0).is_some());
    }

    #[test]
    fn fullscreen_actor_depth_orders_rows_beyond_the_lcd_below_roofs() {
        let north = overworld_entity_depth(TilePosition::new(8, 20), None, (0, 0));
        let south = overworld_entity_depth(TilePosition::new(8, 25), None, (0, 0));
        assert!(north < south);
        assert!(north > 0.9 && south < 2.4);
    }

    #[test]
    fn fullscreen_resize_updates_camera_and_whole_screen_effects() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, setup_shell_view)
            .add_systems(Update, sync_fullscreen_scaling);
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(1920, 1080).with_scale_factor_override(1.0),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        app.update();
        let world = app.world_mut();
        let projection = world
            .query_filtered::<&Projection, With<MainCameraMarker>>()
            .single(world).unwrap();
        let Projection::Orthographic(projection) = projection else { panic!("2D orthographic camera"); };
        if DESKTOP_LCD {
            assert!(matches!(projection.scaling_mode,
                bevy::camera::ScalingMode::Fixed { width: 640.0, height: 576.0 }));
            assert_eq!(projection.scale, 1.0);
            let overlay = world.query_filtered::<&Sprite, With<ScreenFadeOverlay>>()
                .single(world).expect("fade");
            assert_eq!(overlay.custom_size, Some(Vec2::new(640.0, 576.0)));
            return;
        }
        assert!(matches!(projection.scaling_mode,
            bevy::camera::ScalingMode::WindowSize));
        assert_eq!(projection.scale, 1.0 / 0.75);
        let overlay = world
            .query_filtered::<&Sprite, With<ScreenFadeOverlay>>()
            .single(world).unwrap();
        assert_eq!(overlay.custom_size, Some(Vec2::new(2560.0, 1440.0)));
    }
}

#[derive(Component)]
struct FullscreenSceneBackdrop;
#[derive(Component)]
struct FullscreenBootDialogue;

#[derive(Component)]
enum FullscreenTitlePiece {
    Artwork,
    Clock,
}

fn setup_fullscreen_scene(mut commands: Commands) {
    commands.spawn(((Transform::default(), Visibility::default()), FullscreenWorldRoot));
    commands.spawn(((Transform::default(), Visibility::default()), FullscreenDialogRoot));
    let modal = commands.spawn((Transform::default(), Visibility::default(), FullscreenModalRoot)).id();
    let hud = [0, 1].map(|side| {
        commands.spawn((
            Transform::default(), Visibility::Inherited, BattleHudRoot(side), ChildOf(modal),
        )).id()
    });
    commands.spawn((
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 2.69),
        Visibility::Hidden,
        BattleFraming { size: UVec2::ZERO, hud },
        ChildOf(modal),
    ));
    commands.spawn((Transform::default(), Visibility::default(), FullscreenStartRoot));
    commands.spawn((
        (Sprite::default(),
Visibility::Hidden,
Transform::from_xyz(0.0, 0.0, 5.8),),
        FullscreenBootDialogue,
    ));
    commands.spawn((
        (Sprite::default(),
Transform::from_xyz(0.0, 0.0, PRESENTED_FULLSCREEN_BASE_Z - 0.01),
Visibility::Hidden,),
        FullscreenSceneBackdrop,
    ));
}

fn spawn_fullscreen_title_artwork(
    commands: &mut Commands,
    runtime_shell: &BevyRuntimeShell,
    title: &TitleMenu,
    menu: &SpriteFrame,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    if northstar_opening::enabled(&runtime_shell.runtime) {
        // Northstar already includes its artwork and clock in the menu LCD.
        return Ok(());
    }
    let art = title_screen_frame_for_art(
        rendered_art,
        &runtime_shell.asset_root,
        title,
        images,
    )
        .context("fullscreen menu requires the native title artwork")?;
    commands.spawn((
        (Sprite { image: art.handle, ..Sprite::default() },
Transform::from_xyz(0.0, 0.0, PRESENTED_FULLSCREEN_BASE_Z),),
        TitleScreenMarker,
        FullscreenTitlePiece::Artwork,
    ));
    if title_continue_save_path(runtime_shell, title).is_some() {
        commands.spawn((
            (Sprite { image: menu.handle.clone(), ..Sprite::default() },
Transform::from_xyz(0.0, 0.0, PRESENTED_FULLSCREEN_BASE_Z + 0.01),),
            TitleScreenMarker,
            FullscreenTitlePiece::Clock,
        ));
    }
    Ok(())
}

fn fullscreen_art_size(native: Vec2, available: Vec2, physical_pixels_per_unit: f32) -> Vec2 {
    let fit = (available.max(Vec2::ONE) / native).min_element() * physical_pixels_per_unit;
    // Projection's world/physical round trip can turn exactly four source
    // pixels into 3.9999998. Absorb only floating-point error before flooring.
    let pixels = if fit >= 1.0 {
        (fit + 4.0 * f32::EPSILON * fit).floor()
    } else {
        fit
    };
    native * pixels / physical_pixels_per_unit
}

struct FullscreenTitleLayout {
    art: Rect,
    menu: Vec2,
    clock: Vec2,
}

fn fullscreen_title_layout(
    view: Vec2,
    menu_size: Vec2,
    clock_height: f32,
) -> FullscreenTitleLayout {
    let padding = view.min_element() * 0.025;
    let gap = padding;
    let clock_space = if clock_height > 0.0 {
        clock_height + gap
    } else {
        0.0
    };
    if view.x > view.y * 1.35 && view.x > menu_size.x + 640.0 + padding * 3.0 {
        let right = view.x * 0.5 - padding;
        let column_width = if clock_height > 0.0 {
            menu_size.x.max(640.0)
        } else {
            menu_size.x
        };
        FullscreenTitleLayout {
            art: Rect::from_corners(
                Vec2::new(-view.x * 0.5, -view.y * 0.5 + padding),
                Vec2::new(right - column_width - gap, view.y * 0.5 - padding),
            ),
            menu: Vec2::new(right - menu_size.x * 0.5, 0.0),
            clock: Vec2::new(right - 320.0, -view.y * 0.5 + padding + clock_height * 0.5),
        }
    } else {
        let menu_y = -view.y * 0.5 + padding + clock_space + menu_size.y * 0.5;
        FullscreenTitleLayout {
            art: Rect::from_corners(
                Vec2::new(-view.x * 0.5, menu_y + menu_size.y * 0.5 + gap),
                Vec2::new(view.x * 0.5, view.y * 0.5 - padding),
            ),
            menu: Vec2::new(0.0, menu_y),
            clock: Vec2::new(0.0, -view.y * 0.5 + padding + clock_height * 0.5),
        }
    }
}

// The LCD presenter remains the source of truth for pixels and input. Only its
// display rectangle changes: title choices and the save clock become separate
// native-size panels, while artwork receives the remaining viewport space.
fn sync_fullscreen_scene_layout(
    field: Option<Res<ExpandedField>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    runtime: Res<BevyRuntimeShell>,
    rendered: Res<RenderedViewport>,
    #[cfg(feature = "voxel-view")] battle_view: Option<Res<crystal_voxel_view::BattleViewStatus>>,
    mut pieces: ParamSet<(
        Query<(&mut Sprite, &mut Transform), With<VisibleIntroSurface>>,
        Query<(
            &FullscreenTitlePiece,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        )>,
        Query<(&mut Sprite, &mut Visibility), With<FullscreenSceneBackdrop>>,
        Query<
            (
                &mut Sprite,
                &mut Transform,
                &mut Visibility,
            ),
            With<FullscreenBootDialogue>,
        >,
    )>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    if physical.min_element() <= 0.0 {
        return;
    }
    let expanded = field.is_some_and(|f| f.0);
    let (view, pixels_per_unit) = field_view(window, physical, expanded);
    let northstar = northstar_opening::enabled(&runtime.runtime);
    let title_menu = runtime.title_menu.as_ref().filter(|title| {
        !northstar && visible_title_main_menu_active(title)
            && !runtime.options_menu_open
            && runtime.visible_continue_screen.is_none()
    });
    let naming = runtime
        .pending_name_choice
        .as_ref()
        .filter(|choice| choice.player_phase == Some(VisiblePlayerNameChoicePhase::Menu));
    let mut boot_dialogue = None;
    let modal_active = fullscreen_modal_active(&runtime, &rendered);
    // Partial PC/Mart windows retain the room behind them. The fullscreen
    // backdrop sits above terrain, so reserve it for opaque LCD screens.
    #[cfg(feature = "voxel-view")]
    let modeled_battle_active = battle_view.is_some_and(|status| status.active);
    #[cfg(not(feature = "voxel-view"))]
    let modeled_battle_active = false;
    // The modeled battle camera already supplies the complete backdrop. An
    // opaque LCD backing here would cover both its sky and arena geometry.
    let mut background =
        (modal_active && !fullscreen_field_panel_active(&runtime) && !modeled_battle_active)
            .then_some(Color::BLACK);
    let mut layout = None;
    {
        let mut presenters = pieces.p0();
        if let Ok((mut sprite, mut transform)) = presenters.single_mut() {
            let lcd_size = Some(Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT));
            if sprite.rect.is_some() || sprite.custom_size != lcd_size {
                sprite.rect = None;
                sprite.custom_size = lcd_size;
            }
            if transform.translation.x != 0.0 || transform.translation.y != 0.0 {
                transform.translation.x = 0.0;
                transform.translation.y = 0.0;
            }
            // The original LCD already contains the art, dialogue and menu.
            if rendered.title_active && !single_lcd(window, expanded) {
                // Keep the frame independent of the first pixel of the current LCD.
                background = Some(Color::BLACK);
                if let Some(choice) = naming {
                    if let Some(menu) = choice.player_menu.as_ref() {
                        let menu_size = Vec2::new(
                            (menu.right - menu.left + 1) as f32,
                            (menu.bottom - menu.top + 1) as f32,
                        ) * TILE_SIZE;
                        let positions =
                            fullscreen_title_layout(view - Vec2::new(0.0, 224.0), menu_size, 0.0);
                        let x = (6 + usize::from(
                            choice.motion_step.min(menu.motion_steps.saturating_sub(1)),
                        )) as f32
                            * 8.0;
                        sprite.rect = Some(Rect::from_corners(
                            Vec2::new(x, 32.0),
                            Vec2::new(x + 56.0, 88.0),
                        ));
                        sprite.custom_size = Some(fullscreen_art_size(
                            Vec2::splat(56.0),
                            positions.art.size(),
                            pixels_per_unit,
                        ));
                        transform.translation.x = positions.art.center().x;
                        transform.translation.y = positions.art.center().y + 112.0;
                        boot_dialogue = Some(sprite.image.clone());
                    }
                } else if let Some(title) = title_menu {
                    let rect = Rect::from_corners(
                        Vec2::new(title.main_menu.left as f32, title.main_menu.top as f32)
                            * SOURCE_TILE_SIZE as f32,
                        Vec2::new(
                            (title.main_menu.right + 1) as f32,
                            (title.main_menu.bottom + 1) as f32,
                        ) * SOURCE_TILE_SIZE as f32,
                    );
                    let menu_size = rect.size() * 4.0;
                    let clock_height = if title_continue_save_path(&runtime, title).is_some() {
                        128.0
                    } else {
                        0.0
                    };
                    let positions = fullscreen_title_layout(view, menu_size, clock_height);
                    sprite.rect = Some(rect);
                    sprite.custom_size = Some(menu_size);
                    transform.translation.x = positions.menu.x;
                    transform.translation.y = positions.menu.y;
                    background = Some(Color::BLACK);
                    layout = Some(positions);
                } else if runtime.intro_screen.is_some()
                    || (northstar && (runtime.title_menu.is_some() || runtime.pending_oak_intro.is_some()))
                    // Keep the same integer LCD scale across the editor,
                    // its keyboard and the return to an unfinished design.
                    || player_creator::active(&runtime)
                    || matches!(runtime.pending_player_name_return, Some(PlayerNameReturn::Creator(_)))
                    || runtime
                        .title_menu
                        .as_ref()
                        .is_some_and(|title| !visible_title_main_menu_active(title))
                {
                    sprite.custom_size = Some(fullscreen_art_size(
                        Vec2::new(160.0, 144.0),
                        view,
                        pixels_per_unit,
                    ));
                }
            }
        }
    }
    for (kind, mut sprite, mut transform, mut visibility) in &mut pieces.p1() {
        *visibility = if layout.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let Some(layout) = layout.as_ref() else {
            continue;
        };
        let center = match kind {
            FullscreenTitlePiece::Artwork => {
                sprite.custom_size = Some(fullscreen_art_size(
                    Vec2::new(160.0, 144.0),
                    layout.art.size(),
                    pixels_per_unit,
                ));
                layout.art.center()
            }
            FullscreenTitlePiece::Clock => {
                sprite.rect = Some(Rect::from_corners(
                    Vec2::new(0.0, 112.0),
                    Vec2::new(160.0, 144.0),
                ));
                sprite.custom_size = Some(Vec2::new(640.0, 128.0));
                layout.clock
            }
        };
        transform.translation.x = center.x;
        transform.translation.y = center.y;
    }
    for (mut sprite, mut transform, mut visibility) in &mut pieces.p3() {
        visibility.set_if_neq(if boot_dialogue.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(handle) = boot_dialogue.as_ref() {
            sprite.image = handle.clone();
            sprite.rect = Some(Rect::from_corners(
                Vec2::new(0.0, 96.0),
                Vec2::new(160.0, 144.0),
            ));
            sprite.custom_size = Some(Vec2::new(640.0, 192.0));
            transform.translation.y = -view.y * 0.5 + 112.0;
        }
    }
    for (mut sprite, mut visibility) in &mut pieces.p2() {
        visibility.set_if_neq(if background.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(color) = background
            && (sprite.color != color || sprite.custom_size != Some(view))
        {
            sprite.color = color;
            sprite.custom_size = Some(view);
        }
    }
}

#[cfg(test)]
mod responsive_world_tests {
    use super::*;

    #[test]
    fn expanded_field_anchors_the_original_lcd_on_whole_pixels() {
        for physical in [
            Vec2::new(160., 144.), Vec2::new(320., 568.), Vec2::new(800., 1000.),
            Vec2::new(1280., 720.), Vec2::new(1365., 767.), Vec2::new(1920., 1080.),
            Vec2::new(3440., 1440.), Vec2::new(3840., 2160.),
        ] {
            for dpi in [1., 1.25, 2.] {
                let unit = fullscreen_pixels_per_world_unit(physical, dpi) * dpi;
                let layout = ExpandedLayout::new(physical, unit);
                let pixel = layout.dialogue.scale.x * unit * 4.;
                assert!((pixel - pixel.round()).abs() < 0.001);
                assert_eq!(layout.start.scale, layout.dialogue.scale);
                let spare = physical - Vec2::new(160., 144.) * pixel.round();
                let inset = (spare * 0.5).floor().min(Vec2::splat(pixel.round() * 4.));
                let origin = |frame: Transform| {
                    spare * 0.5 + frame.translation.truncate() * Vec2::new(unit, -unit)
                };
                let dialogue = origin(layout.dialogue);
                let start = origin(layout.start);
                assert!((dialogue.x - (spare.x * 0.5).floor()).abs() < 0.001);
                assert!((spare.y - dialogue.y - inset.y).abs() < 0.001);
                assert!((spare.x - start.x - inset.x).abs() < 0.001);
                assert!((start.y - inset.y).abs() < 0.001);
            }
        }
    }

    #[test]
    fn expanded_choices_share_the_yes_no_anchor_and_keep_long_lists_intact() {
        let mut art = RenderedTilesetArt::default();
        assert_eq!(art.choice_origin(2., 1., 8., 9.), (2., 1.));
        art.expanded_choices = true;
        for (width, height) in [(6., 5.), (8., 9.), (14., 8.), (20., 12.)] {
            let (left, top) = art.choice_origin(0., 0., width, height);
            assert_eq!(left + width, FIELD_YES_NO_LEFT_TILE + FIELD_YES_NO_WIDTH_TILES);
            assert_eq!(top + height, FIELD_YES_NO_TOP_TILE + FIELD_YES_NO_HEIGHT_TILES);
            assert_eq!(top + height, FIELD_TEXT_BOX_TOP_TILE);
        }
        assert_eq!(art.choice_origin(2., 0., 18., 16.), (2., 0.));
    }

    #[test]
    fn expanded_room_zoom_is_capped_and_independent_of_the_speaker() {
        let physical = Vec2::new(1920., 1080.);
        let view = physical / 0.75;
        let layout = ExpandedLayout::new(physical, 0.75);
        assert_eq!(layout.room_zoom(view, Vec2::splat(256.)), Some(2.));
        assert_eq!(layout.room_zoom(view, Vec2::splat(4000.)), None);
        let room = Vec2::new(640., 576.);
        let zoom = layout.room_zoom(view, room).expect("room fits");
        let speakers = Rect::from_corners(Vec2::new(210., -350.), Vec2::new(290., -270.));
        let prompt = layout.clear_speakers(physical, speakers, |_| false);
        assert_eq!(layout.dialogue.scale.x * 3., 4.);
        assert_eq!(prompt.scale.x * 3., 3.);
        assert_eq!(layout.room_zoom(view, room), Some(zoom));
    }
}

#[derive(Component)]
struct FullscreenWorldRoot;
#[derive(Component)]
struct FullscreenDialogRoot;
#[derive(Component)]
struct FullscreenModalRoot;
#[derive(Component)]
struct FullscreenStartRoot;

fn fullscreen_modal_active(runtime: &BevyRuntimeShell, rendered: &RenderedViewport) -> bool {
    !rendered.title_active
        && (retained_field_fullscreen_active(runtime)
            || fullscreen_field_panel_active(runtime)
            || fullscreen_battle_active(runtime))
}

fn fullscreen_battle_active(runtime: &BevyRuntimeShell) -> bool {
    battle_move_learning::active(runtime)
        || fullscreen_regional_battle_transition(runtime)
        || (runtime.visible_battle_transition.is_none()
        && (safari_visible::battle_active(runtime)
            || runtime.battle_lcd_animation_active
            || runtime.battle_message_scene.as_ref().is_some_and(|scene| scene.battle.is_some())))
}

fn fullscreen_regional_battle_transition(runtime: &BevyRuntimeShell) -> bool {
    // Northstar draws over the expanded field until the battle canvas takes over.
    if northstar_transition::uses_field(runtime) {
        return false;
    }
    regional_transition_owns_screen(
        runtime.runtime.data().maps.keys().any(|id| id.starts_with("Mn")),
        runtime.visible_battle_transition.is_some(),
        matches!(
            runtime.pending_overworld_step_boundary,
            Some(PendingOverworldStepBoundary::WildBattle)
        ),
    )
}

fn regional_transition_owns_screen(regional: bool, transition: bool, walking: bool) -> bool {
    regional && transition && !walking
}

fn fullscreen_field_panel_active(runtime: &BevyRuntimeShell) -> bool {
    // A retained battle (including post-capture rewards) owns the entire LCD.
    // A stale field panel must not reveal the world around that presentation.
    runtime.pending_name_input.is_none()
        && !fullscreen_battle_active(runtime)
        && (northstar_shop::bakery_active(runtime)
        || runtime.pc_hub_session_open
        || runtime.bill_pc_session_open
        || runtime.player_pc_action_cursor.is_some()
        || ((runtime.mailbox_cursor.is_some() || runtime.decoration_menu.is_some())
            && runtime.shell.session().overworld().map.name.starts_with("Mn"))
        // The clerk's top menu overlays the room; inventory submenus own the LCD.
        || (runtime.shell.session().state().script_runtime.pending_shop.is_some()
            && runtime.shop_top_cursor.is_some()))
}

fn fullscreen_modal_size(view: Vec2, pixels_per_unit: f32) -> Vec2 {
    fullscreen_art_size(
        Vec2::new(160.0, 144.0),
        view,
        pixels_per_unit,
    )
}

struct BattleCameraBackup {
    viewport: Option<bevy::camera::Viewport>,
    output: bevy::camera::CameraOutputMode,
}

fn fullscreen_battle_viewport(physical: Vec2, pixels_per_unit: f32) -> bevy::camera::Viewport {
    let lcd = fullscreen_modal_size(physical / pixels_per_unit, pixels_per_unit);
    let size = (lcd * pixels_per_unit)
        .round()
        .clamp(Vec2::ONE, physical)
        .as_uvec2();
    bevy::camera::Viewport {
        physical_position: (physical.as_uvec2() - size) / 2,
        physical_size: size,
        ..default()
    }
}

/// Position whole native windows in physical pixels. Their children retain
/// the source tile coordinates, including the cursor and the printer arrow.
struct ExpandedLayout {
    dialogue: Transform,
    start: Transform,
    pixels_per_unit: f32,
}

impl ExpandedLayout {
    fn new(physical: Vec2, pixels_per_unit: f32) -> Self {
        let lcd = Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT);
        // A 48px textbox occupies roughly 18% of the display height. Always
        // leave room for an entire LCD of attached panels, even in portrait.
        let fit = (physical / (lcd / 4.0)).min_element();
        let preferred = (physical.y / 270.0).round().max(1.0);
        let pixels = preferred.min(if fit < 1.0 { fit } else { fit.floor() });
        Self::at_scale(physical, pixels_per_unit, pixels)
    }

    fn at_scale(physical: Vec2, pixels_per_unit: f32, pixels: f32) -> Self {
        let lcd = Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT);
        let zoom = pixels / (4.0 * pixels_per_unit);
        let spare = (physical - lcd * (pixels / 4.0)).max(Vec2::ZERO);
        let inset = (spare * 0.5).floor().min(Vec2::splat((4.0 * pixels).round()));
        let at = |origin: Vec2| Transform {
            translation: ((origin - spare * 0.5) * Vec2::new(1.0, -1.0) / pixels_per_unit)
                .extend(0.0),
            scale: Vec3::new(zoom, zoom, 1.0),
            ..Transform::IDENTITY
        };
        Self {
            dialogue: at(Vec2::new((spare.x * 0.5).floor(), spare.y - inset.y)),
            start: at(Vec2::new(spare.x - inset.x, inset.y)),
            pixels_per_unit,
        }
    }

    /// Leave the camera alone even when talking near the bottom of a room.
    /// Reserve YES/NO from the first page so revealing it can't resize speech.
    fn clear_speakers(
        &self,
        physical: Vec2,
        speakers: Rect,
        overlaps_art: impl Fn(&Transform) -> bool,
    ) -> Transform {
        let mut dialogue = self.dialogue;
        let mut pixels = (4.0 * self.pixels_per_unit * dialogue.scale.x).round();
        let choice_size = Vec2::new(FIELD_YES_NO_WIDTH_TILES, FIELD_YES_NO_HEIGHT_TILES) * TILE_SIZE;
        let choice_pos = field_window_center(
            FIELD_YES_NO_LEFT_TILE, FIELD_YES_NO_TOP_TILE,
            FIELD_YES_NO_WIDTH_TILES, FIELD_YES_NO_HEIGHT_TILES,
        );
        while pixels > 1.0 {
            if !field_overlap(&dialogue, speakers, Vec2::from(choice_pos), choice_size)
                && !overlaps_art(&dialogue)
            {
                break;
            }
            pixels -= 1.0;
            dialogue = Self::at_scale(physical, self.pixels_per_unit, pixels).dialogue;
        }
        dialogue
    }

    /// Keep the same centered room throughout a conversation. Reserve the
    /// textbox's footprint even while walking and never magnify beyond 2x.
    /// Maps that don't fit at terrain scale keep their normal scrolling.
    fn room_zoom(&self, view: Vec2, map: Vec2) -> Option<f32> {
        if !map.cmpgt(Vec2::ZERO).all() || !map.cmple(view).all() {
            return None;
        }
        // Two source pixels between the bottom of the room and the frame.
        let gap = (TILE_SIZE / 4.0) * self.dialogue.scale.x;
        let top = self.dialogue.translation.y
            + (FIELD_TEXT_BOX_HEIGHT_TILES * TILE_SIZE - PLAYFIELD_HEIGHT * 0.5)
                * self.dialogue.scale.y;
        let available = Vec2::new(view.x - 2.0 * gap, -2.0 * (top + gap));
        let fit = (available / map).min_element().clamp(1.0, 2.0);
        let texel = 4.0 * self.pixels_per_unit;
        Some(((fit * texel + 0.0001).floor() / texel).max(1.0))
    }
}

fn field_overlap(parent: &Transform, speakers: Rect, center: Vec2, size: Vec2) -> bool {
    let half = size * 0.5 * parent.scale.truncate();
    let center = parent.translation.truncate() + center * parent.scale.truncate();
    (center + half).cmpgt(speakers.min).all() && (center - half).cmplt(speakers.max).all()
}

// Modeled scenes retain their own side docking and camera framing.
#[cfg(feature = "voxel-view")]
fn modeled_dialogue_offset(view: Vec2) -> Vec3 {
    let spare = (view - Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)) * 0.5;
    let offset = (spare - Vec2::splat(16.0)).max(Vec2::ZERO);
    let side = view.x >= PLAYFIELD_WIDTH * 2.0 + 96.0 && view.x >= view.y * 1.5;
    Vec3::new(if side { offset.x } else { 0.0 }, -offset.y, 0.0)
}

fn sync_fullscreen_world_layout(
    field: Option<Res<ExpandedField>>,
    mut commands: Commands,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    runtime: Res<BevyRuntimeShell>,
    rendered: Res<RenderedViewport>,
    timer: Res<RuntimeTickTimer>,
    mut roots: Query<
        (
            &mut Transform,
            &mut Visibility,
            Option<&FullscreenWorldRoot>,
            Option<&FullscreenModalRoot>,
            Option<&FullscreenStartRoot>,
            Option<&BattleHudRoot>,
        ),
        (
            Without<SceneDialogMarker>,
            Without<BattleHudMarker>,
            Or<(
                With<FullscreenWorldRoot>, With<FullscreenDialogRoot>,
                With<FullscreenModalRoot>, With<FullscreenStartRoot>,
                With<BattleHudRoot>,
            )>,
        ),
    >,
    world_root: Query<Entity, With<FullscreenWorldRoot>>,
    dialog_root: Query<Entity, With<FullscreenDialogRoot>>,
    modal_root: Query<Entity, With<FullscreenModalRoot>>,
    modal_entities: Query<
        (
            Entity, Option<&ChildOf>, Option<&SceneDialogMarker>,
            Option<&FieldCommandMarker>, Option<&MapNameSignMarker>,
        ),
        Or<(
            With<FieldCommandMarker>, With<VisibleIntroSurface>, With<SceneDialogMarker>,
            With<BattleBattlerMarker>, With<BattleHudMarker>, With<BattleCommandMarker>,
            With<BattleWindowFrameMarker>,
        )>,
    >,
    world_entities: Query<
        (Entity, Option<&ChildOf>),
        Or<(
            With<PlayfieldTile>,
            With<PlayerMarker>,
            With<party_follower::Companion>,
            With<field_life::ground::Piece>,
            With<MultiplayerGhost>,
            With<ObjectMarker>,
            With<JumpShadowMarker>,
            With<GrassRustleMarker>,
            With<minnesota_grass_priority::ForegroundPiece>,
            With<HealMachineWorldSprite>,
        )>,
    >,
    start_root: Query<Entity, With<FullscreenStartRoot>>,
    dialog_art: Query<(&Transform, &Sprite), With<SceneDialogMarker>>,
    battle: (Query<&BattleFraming>, Query<&Transform, With<BattleHudMarker>>),
    #[cfg(feature = "voxel-view")] voxel: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    let (Ok(window), Ok(world_root), Ok(dialog_root), Ok(modal_root), Ok(start_root)) = (
        windows.single(),
        world_root.single(),
        dialog_root.single(),
        modal_root.single(),
        start_root.single(),
    ) else {
        return;
    };
    let modal_active = fullscreen_modal_active(&runtime, &rendered);
    let field_panel_active = !rendered.title_active && fullscreen_field_panel_active(&runtime);
    for (entity, parent) in &world_entities {
        if !(modal_active && modal_entities.get(entity).is_ok())
            && parent.map(ChildOf::parent) != Some(world_root) {
            commands.entity(entity).insert(ChildOf(world_root));
        }
    }
    let physical = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    if physical.min_element() <= 0.0 {
        return;
    }
    let expanded = field.is_some_and(|f| f.0);
    let (view, pixels_per_unit) = field_view(window, physical, expanded);
    let active = !single_lcd(window, expanded) && !rendered.title_active && rendered.map_name.is_some();
    #[cfg(feature = "voxel-view")]
    let modeled = voxel.is_some_and(|settings| settings.enabled) && !rendered.classic_field_visible;
    #[cfg(not(feature = "voxel-view"))]
    let modeled = false;
    let layout = (active && !modeled).then(|| ExpandedLayout::new(physical, pixels_per_unit));
    let start_open = layout.is_some() && runtime.start_menu_cursor.is_some();
    let options_open = layout.is_some() && runtime.options_menu_open;
    let field_choice = layout.is_some()
        && (runtime.visible_buena_password.is_some()
            || runtime.visible_battle_tower_challenge_menu.is_some());
    // A complete LCD menu owns its presenter and every overlaid glyph/sprite.
    // Applying one parent transform keeps OAM coordinates and text aligned.
    // The retained presenter must be detached again when field ownership returns.
    let frame = battle.0.single().ok().filter(|f| modal_active && f.size != UVec2::ZERO);
    let shake = visible_move_screen_offset(runtime.visible_move_animations.front());
    let mut erased = [false; 2];
    for (entity, parent, scene_dialog, field_command, sign) in &modal_entities {
        let desired = if modal_active {
            if let Some(frame) = frame && let Ok(piece) = battle.1.get(entity) {
                let pos = piece.translation - shake;
                let side = usize::from(pos.y < PLAYFIELD_TOP - 5.0 * TILE_SIZE);
                // A native eraser samples the fixed center. Hide the entire
                // plate instead of painting that crop over unrelated terrain.
                erased[side] |= pos.z == BATTLE_HUD_CLEAR_Z;
                Some(frame.hud[side])
            } else {
                Some(modal_root)
            }
        } else if world_entities.get(entity).is_ok() {
            Some(world_root)
        } else if scene_dialog.is_some() || (field_choice && field_command.is_some() && sign.is_none()) {
            Some(dialog_root)
        } else if field_command.is_some() && sign.is_none() && (start_open || options_open) {
            Some(start_root)
        } else {
            None
        };
        if parent.map(ChildOf::parent) != desired {
            if let Some(root) = desired {
                commands.entity(entity).insert(ChildOf(root));
            } else if parent.is_some_and(|p| {
                [modal_root, start_root, dialog_root].contains(&p.parent())
                    || battle.0.single().is_ok_and(|f| f.hud.contains(&p.parent()))
            }) {
                commands.entity(entity).remove::<ChildOf>();
            }
        }
    }
    let mut world_transform = Transform::IDENTITY;
    let mut dialog_transform = Transform::IDENTITY;
    if DESKTOP_LCD && !expanded && !rendered.title_active && !modal_active
        && let Some((width, height)) = rendered.map_name.as_deref()
            .and_then(|name| runtime.runtime.data().saved_map_tile_bounds(name))
    {
        // A small room starts at the LCD's upper left. Center its unused
        // tiles without panning the room when a dialogue opens.
        let map = Vec2::new(width as f32, height as f32) * (TILE_SIZE * 2.0);
        let inset = (view - map).max(Vec2::ZERO) * 0.5;
        world_transform.translation = Vec3::new(inset.x, -inset.y, 0.0);
    }
    #[cfg(feature = "voxel-view")]
    if active && modeled {
        dialog_transform.translation = modeled_dialogue_offset(view);
    }
    if let Some(layout) = &layout {
        dialog_transform = layout.dialogue;
        if let Some((width, height)) = rendered.map_name.as_deref()
            .and_then(|name| runtime.runtime.data().saved_map_tile_bounds(name))
            && let Some((x, y)) = rendered.viewport_origin
        {
            let map = Vec2::new(width as f32, height as f32) * (TILE_SIZE * 2.0);
            let offset = visible_overworld_camera_offset(&rendered, &runtime, timer.presentation_subframe());
            if let Some(zoom) = layout.room_zoom(view, map) {
                let map_center = Vec2::new(
                    PLAYFIELD_LEFT + map.x * 0.5 - x as f32 * TILE_SIZE,
                    PLAYFIELD_TOP - map.y * 0.5 + y as f32 * TILE_SIZE,
                ) + offset;
                world_transform.scale = Vec3::new(zoom, zoom, 1.0);
                world_transform.translation = (-map_center * zoom).extend(0.0);
            }
            if !modal_active && !dialog_art.is_empty()
                && let Some(tile) = rendered.tile
                && let Some((px, py)) = runtime_tile_playfield_position(tile, x, y)
            {
                // The facing cell includes the other end of an ordinary interaction.
                let (dx, dy) = runtime.shell.session().overworld().player.facing.delta();
                let player = Vec2::new(px, py) + Vec2::new(0.5, -0.5) * TILE_SIZE + offset;
                let other = player + Vec2::new(f32::from(dx), -f32::from(dy)) * (2.0 * TILE_SIZE);
                let half = Vec2::splat(TILE_SIZE);
                let screen = |p: Vec2| world_transform.transform_point(p.extend(0.0)).truncate();
                let speakers = Rect::from_corners(
                    screen(player.min(other) - half),
                    screen(player.max(other) + half),
                );
                dialog_transform = layout.clear_speakers(physical, speakers, |parent| {
                    dialog_art.iter().any(|(pose, sprite)| {
                        sprite.custom_size.is_some_and(|size| {
                            field_overlap(parent, speakers, pose.translation.truncate(),
                                size * pose.scale.truncate().abs())
                        })
                    })
                });
            }
        }
    }
    if !single_lcd(window, expanded) && let Some(menu) = runtime
        .pending_name_choice
        .as_ref()
        .filter(|choice| choice.player_phase == Some(VisiblePlayerNameChoicePhase::Menu))
        .and_then(|choice| choice.player_menu.as_ref())
    {
        let size = Vec2::new(
            (menu.right - menu.left + 1) as f32,
            (menu.bottom - menu.top + 1) as f32,
        ) * TILE_SIZE;
        let position = fullscreen_title_layout(view - Vec2::new(0.0, 224.0), size, 0.0).menu
            + Vec2::new(0.0, 112.0);
        let (x, y) = field_window_center(
            menu.left as f32,
            menu.top as f32,
            size.x / TILE_SIZE,
            size.y / TILE_SIZE,
        );
        dialog_transform.translation = (position - Vec2::new(x, y)).extend(0.0);
    }
    let mut modal_transform = if single_lcd(window, expanded) {
        Transform::IDENTITY
    } else {
        let zoom = fullscreen_modal_size(view, pixels_per_unit).x / PLAYFIELD_WIDTH;
        Transform::from_scale(Vec3::new(zoom, zoom, 1.0))
    };
    // Partial PC/Mart windows keep the live room underneath. Northstar's
    // composed screens and the item lists already occupy a complete LCD.
    if field_panel_active {
        if layout.is_none() {
            world_transform = modal_transform;
        } else if !retained_field_fullscreen_active(&runtime)
            && !runtime.shell.session().overworld().map.name.starts_with("Mn")
            && (runtime.shop_top_cursor.is_some()
                || runtime.pc_hub_cursor.is_some()
                || runtime.pc_notice.is_some())
        {
            modal_transform = dialog_transform;
        }
    }
    // Unchanged roots should not trigger propagation through their sprite trees.
    for (mut transform, mut visibility, world, modal, start, hud) in &mut roots {
        if let Some(BattleHudRoot(side)) = hud {
            let x = frame.map_or(0.0, |f| battle_hud_offsets(f.size.x)[*side]);
            transform.set_if_neq(Transform::from_xyz(x, 0.0, 0.0));
            visibility.set_if_neq(if erased[*side] {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            continue;
        }
        transform.set_if_neq(if modal.is_some() {
            modal_transform
        } else if world.is_some() {
            world_transform
        } else if start.is_some() {
            layout.as_ref().filter(|_| start_open).map_or(modal_transform, |l| l.start)
        } else {
            dialog_transform
        });
        let visible = modal.is_some() == modal_active || (world.is_some() && field_panel_active);
        visibility.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
