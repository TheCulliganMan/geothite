/// No campaign, save slot or gameplay systems. Only the naming controller
/// changes the fixture, and the production compositor owns the retained LCD.
#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK"]
fn northstar_name_entry_uses_live_draft_and_shared_keyboard() -> Result<()> {
    use crystal_core::models::Dv;

    let (root, runtime) = northstar_opening_test_runtime();
    let spawn_identifier = runtime.title_new_game_spawn_identifier()?;
    let mut shell = initialize_bevy_runtime_shell(
        root,
        runtime,
        BevyShellStart::Title {
            spawn_identifier,
            save_path: None,
        },
        BevyShellConfig::default(),
    )?;
    shell.splash_screen = None;
    shell.intro_screen = None;
    shell.intro_display_screen = None;
    shell.title_menu = None;
    shell.new_game_pre_overworld = true;
    open_visible_gender_selection(&mut shell)?;
    player_creator::press(&mut shell, GameButton::A)?;
    tick_visible_gender_selection(&mut shell)?;
    assert!(shell.pending_name_input.is_some());
    let mut app = App::new();
    app.insert_resource(shell)
        .init_resource::<Assets<Image>>()
        .init_resource::<RenderedViewport>()
        .init_resource::<RenderedTilesetArt>()
        .add_systems(Update, render_playfield);
    #[cfg(feature = "fullscreen-scaling")]
    {
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(1920, 1080).with_scale_factor_override(1.0),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        app.add_systems(Startup, setup_fullscreen_scene)
            .add_systems(PostUpdate, sync_fullscreen_scene_layout);
    }

    let render = |app: &mut App, name: &str| {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None, "{name}");
        review_northstar_presented_frame(app, name);
        let art = app.world().resource::<RenderedTilesetArt>();
        let frame = art.intro_presented_surface.as_ref().expect("name LCD");
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&frame.handle).expect("retained texture");
        let data = image.data.as_ref().expect("naming pixels");
        assert_eq!(data.len(), 160 * 144 * 4);
        assert!(data.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
        (frame.handle.id(), data.clone())
    };
    let press = |app: &mut App, key| {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        apply_visible_name_input_smoke_key(&mut shell, key);
        assert_eq!(shell.last_error, None);
    };
    let (handle, empty) = render(&mut app, "trainer-empty");
    #[cfg(feature = "fullscreen-scaling")]
    for (width, height) in [(1920, 1080), (320, 568), (568, 320)] {
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)?
            .resolution
            .set_physical_resolution(width, height);
        app.update();
        let world = app.world_mut();
        let sprite = world
            .query_filtered::<&Sprite, With<VisibleIntroSurface>>()
            .single(world)?;
        let display = Vec2::new(width as f32, height as f32);
        let scale = fullscreen_pixels_per_world_unit(display, 1.);
        let size = sprite.custom_size.expect("name keyboard LCD");
        assert_eq!(size, fullscreen_modal_size(display / scale, scale));
        assert!(sprite.rect.is_none());
    }
    #[cfg(feature = "voxel-view")]
    {
        app.insert_resource(crystal_voxel_view::VoxelViewSettings {
            enabled: true,
            ..Default::default()
        });
        let (modeled_handle, modeled) = render(&mut app, "trainer-3d");
        assert_eq!(modeled_handle, handle);
        assert!(modeled == empty);
    }
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::KeyZ);
    let (_, required) = render(&mut app, "trainer-required");
    assert_ne!(empty, required);
    press(&mut app, KeyCode::KeyX);
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        assert!(shell.pending_gender_selection.is_some());
        player_creator::press(&mut shell, GameButton::A)?;
        tick_visible_gender_selection(&mut shell)?;
    }
    assert!(render(&mut app, "trainer-back").1 == empty);
    // Row 2 ends at Z. The last column jumps directly from R to END.
    for (key, row, col) in [
        (KeyCode::ArrowLeft, 0, 8),
        (KeyCode::ArrowDown, 1, 8),
        (KeyCode::ArrowDown, 4, 8),
        (KeyCode::ArrowUp, 1, 8),
        (KeyCode::ArrowLeft, 1, 7),
        (KeyCode::ArrowDown, 2, 7),
        (KeyCode::ArrowRight, 2, 0),
        (KeyCode::ArrowUp, 1, 0),
        (KeyCode::ArrowUp, 0, 0),
    ] {
        press(&mut app, key);
        let shell = app.world().resource::<BevyRuntimeShell>();
        let input = shell.pending_name_input.as_ref().expect("draft");
        assert_eq!((input.cursor_row, input.cursor_column), (row, col));
    }
    press(&mut app, KeyCode::KeyZ);
    press(&mut app, KeyCode::ShiftRight);
    press(&mut app, KeyCode::ArrowRight);
    press(&mut app, KeyCode::KeyZ);
    let (edited_handle, edited) = render(&mut app, "trainer-lower");
    assert_eq!(edited_handle, handle);
    let observation = webmcp_observation(app.world().resource::<BevyRuntimeShell>(), None)?;
    assert_eq!(observation["status"]["screen"], "naming");
    let text = &observation["observe"]["rendered_text"];
    assert_eq!(text[1], "Ab_____  2/7");
    assert!(text[2].as_str().expect("first row").contains("▶b◀"));
    let preview = (3, 18, 57, 108);
    assert_eq!(
        northstar_title_region(&empty, preview),
        northstar_title_region(&edited, preview)
    );
    let keys = (65, 55, 90, 56);
    assert_ne!(
        northstar_title_region(&empty, keys),
        northstar_title_region(&edited, keys)
    );
    assert_eq!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .pending_name_input
            .as_ref()
            .expect("draft")
            .value,
        "Ab"
    );
    press(&mut app, KeyCode::KeyX);
    for _ in 0..6 {
        press(&mut app, KeyCode::ArrowRight);
        press(&mut app, KeyCode::KeyZ);
    }
    let (_, full) = render(&mut app, "trainer-full");
    let shell = app.world().resource::<BevyRuntimeShell>();
    let input = shell.pending_name_input.as_ref().expect("full draft");
    assert_eq!(input.value, "Acdefgh");
    assert_eq!((input.cursor_row, input.cursor_column), (4, 8));
    assert!(shell.shell.session().state().player_name.is_empty());
    app.world_mut()
        .resource_mut::<BevyRuntimeShell>()
        .lcd_animation_frame += 4;
    assert!(render(&mut app, "trainer-idle").1 == full);
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::KeyZ);
    let _ = render(&mut app, "trainer-limit");
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        shell.pending_name_input.as_ref().expect("full draft").value,
        "Acdefgh"
    );
    // Switching back to capitals from the lower-case ']' should select
    // the last real punctuation key instead of an empty cell.
    for key in [
        KeyCode::ArrowLeft,
        KeyCode::ArrowLeft,
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::ShiftRight,
    ] {
        press(&mut app, key);
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    let input = shell.pending_name_input.as_ref().expect("punctuation");
    assert_eq!((input.cursor_row, input.cursor_column), (3, 5));
    assert_eq!(input.case, NameInputCase::Upper);

    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    shell.pending_player_name_return = None;
    shell.new_game_pre_overworld = false;
    shell.shell.add_party_pokemon(
        "KINDLIT",
        5,
        None,
        None,
        "JO",
        1,
        Dv::from_non_hp(10, 10, 10, 10),
    )?;
    for (label, value, max_length, row, column, name) in [
        ("BOX NAME?", "Spruce", 8, 4, 4, "box-delete"),
        ("RIVAL'S NAME?", "", 7, 4, 1, "rival-case"),
        ("POKéMON'S NAME?", "Ember", 10, 2, 4, "nickname"),
        ("POKéMON'S NAME?", "Lakeside!!", 10, 4, 8, "nickname-full"),
    ] {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        shell.pending_name_input = Some(PendingNameInput {
            label: label.into(),
            value: value.into(),
            max_length,
            cursor_row: row,
            cursor_column: column,
            case: if row == 4 {
                NameInputCase::Upper
            } else {
                NameInputCase::Lower
            },
        });
        mark_runtime_snapshot_dirty(&mut shell);
        let (field_handle, pixels) = render(&mut app, name);
        assert_eq!(field_handle, handle);
        let selected = if row == 4 {
            (8 + column / 3 * 48, 111, 46, 16)
        } else {
            (8 + column * 16, 46 + row * 16, 15, 15)
        };
        assert!(
            northstar_title_region(&pixels, selected)
                .as_chunks::<4>()
                .0
                .iter()
                .any(|rgba| rgba[..3] == northstar_lcd::GOLD)
        );
        if label == "POKéMON'S NAME?" {
            let shell = app.world().resource::<BevyRuntimeShell>();
            let input = shell.pending_name_input.as_ref().expect("nickname");
            assert!(visible_name_entry_pokemon_art(shell, input)?.is_some());
        }
    }
    Ok(())
}
