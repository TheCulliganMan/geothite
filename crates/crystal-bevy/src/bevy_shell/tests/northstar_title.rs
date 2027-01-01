#[test]
fn northstar_client_clock_selection_preserves_other_pack_policy() {
    assert!(!requires_native_server_clock(true, true));
    assert!(!requires_native_server_clock(false, true));
    assert!(requires_native_server_clock(true, false));
    assert!(!requires_native_server_clock(false, false));
}

/// Read-only samples of the production renderer. There are no input,
/// controller, audio or gameplay systems in this app.
#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK pointing to Keepsakes or later"]
fn northstar_modeled_opening_surfaces() {
    use crystal_voxel_view::VoxelViewSettings;
    let (root, runtime) = northstar_opening_test_runtime();
    assert!(keepsakes_movie::enabled(&runtime));
    let spawn = runtime.title_new_game_spawn_identifier().expect("spawn");
    let mut shell = initialize_bevy_runtime_shell(
        root,
        runtime,
        BevyShellStart::Title {
            spawn_identifier: spawn,
            save_path: None,
        },
        BevyShellConfig::default(),
    )
    .expect("title shell");
    let mut app = App::new();
    let title_source = crate::open_runtime_image(
        shell
            .asset_root
            .runtime_assets()
            .join("gfx/title/northstar.png"),
    )
    .expect("pack title")
    .to_rgba8();
    let expected_prompt = northstar_title_region(&title_source, (47, 133, 67, 7));
    let stage = northstar_title_scene::Scene::new(title_source, northstar_volume::View::Modeled)
        .expect("modeled stage");
    // Sample the full loop, including the wrap. A whole joint jumping by
    // multiple native pixels previously displaced over 1,700 bright pixels
    // at once. Compare visible channel changes as well as raw motion.
    let mut previous = stage.compose(659);
    let mut peak = 0;
    for tick in 180..660 {
        let next = stage.compose(tick);
        let changed = next
            .pixels()
            .zip(previous.pixels())
            .filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) >= 24))
            .count();
        assert!(changed < 1100, "discontinuous movement at tick {tick}");
        assert!(
            northstar_changed_pixels(&previous, &next) > 100,
            "stalled at {tick}"
        );
        peak = peak.max(changed);
        previous = next;
    }
    assert!(peak > 100, "the pose and material highlights both move");
    let movie = keepsakes_movie::Movie::load(&shell.asset_root, northstar_volume::View::Modeled)
        .expect("movie");
    assert_eq!(keepsakes_movie::FRAMES, 2060);
    // Bracket every cut and sample motion within each scene. The three
    // Winona jumps crest at ticks 328, 372 and 416.
    for checkpoints in [
        [20, 45, 65, 100, 122, 147, 159],
        [160, 205, 290, 328, 372, 416, 479],
        [480, 527, 583, 633, 680, 749, 799],
        [800, 847, 903, 953, 1000, 1069, 1119],
        [1120, 1167, 1223, 1273, 1320, 1389, 1439],
        [1440, 1490, 1544, 1560, 1620, 1696, 1759],
        [1760, 1814, 1841, 1900, 1960, 2012, 2059],
    ] {
        let mut distinct = BTreeSet::new();
        for tick in checkpoints {
            let frame = movie.frame(tick);
            assert!(frame.pixels().all(|p| p[3] == 255));
            assert!(
                frame.pixels().filter(|p| p[1] > 120).count() > 100,
                "dark frame at tick {tick}"
            );
            // Keep the shadow at depth as well as the bright waterline.
            if (1544..=1620).contains(&tick) {
                assert!(
                    frame.pixels().filter(|p| p[1] < 45).count() > 1000,
                    "lost underwater contrast at tick {tick}"
                );
            }
            if tick == keepsakes_movie::FRAMES - 1 {
                assert_eq!(frame, stage.landing());
            }
            if let Some(directory) = std::env::var_os("CRYSTAL_NORTHSTAR_REVIEW_DIR") {
                std::fs::create_dir_all(&directory).expect("review directory");
                frame
                    .save(PathBuf::from(directory).join(format!("3d-movie-{tick}.png")))
                    .expect("movie image");
            }
            assert!(distinct.insert(frame.into_raw()), "repeated pose at {tick}");
        }
    }
    shell.intro_screen = None;
    shell.intro_display_screen = None;
    shell.splash_screen = None;
    shell.title_menu.as_mut().expect("title").northstar_opening =
        Some(northstar_opening::Opening::new(true));
    app.insert_resource(shell)
        .insert_resource(VoxelViewSettings {
            enabled: true,
            ..Default::default()
        })
        .init_resource::<Assets<Image>>()
        .init_resource::<RenderedViewport>()
        .init_resource::<RenderedTilesetArt>()
        .add_systems(Update, render_playfield);
    let capture = |app: &mut App, label: &str| {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        if shell.title_menu.is_some() {
            // Reading the LCD alone would miss a portrait drawn over Kettlurk.
            let world = app.world_mut();
            let mut portraits =
                world.query_filtered::<&menu_pokemon::Portrait, With<TitleScreenMarker>>();
            assert!(
                portraits.iter(world).next().is_none(),
                "{label} should show Kettlurk only in the 2D title artwork"
            );
        }
        review_northstar_presented_frame(app, label);
        let art = app.world().resource::<RenderedTilesetArt>();
        let id = art
            .intro_presented_surface
            .as_ref()
            .expect("retained LCD")
            .handle
            .id();
        let pixels = app
            .world()
            .resource::<Assets<Image>>()
            .get(id)
            .expect("LCD")
            .data
            .clone()
            .expect("pixels");
        assert!(pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        (id, pixels)
    };
    let initial = capture(&mut app, "3d-title");
    assert!(
        initial.1 == stage.compose(northstar_opening::REVEAL_FRAMES).into_raw(),
        "the 3D client must retain the complete 2D title frame"
    );
    assert_eq!(initial, capture(&mut app, "3d-still"));
    assert_eq!(
        northstar_title_region(&initial.1, (47, 133, 67, 7)),
        expected_prompt
    );
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
    let classic = capture(&mut app, "classic-title");
    assert_eq!(initial.0, classic.0, "stable surface on view switch");
    assert_eq!(
        initial.1, classic.1,
        "the title is independent of the field view"
    );
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
    assert_eq!(initial, capture(&mut app, "3d-title-return"));
    let mut previous = initial.1;
    for frame in 181..=185 {
        let opening = northstar_opening::Opening {
            frame,
            reduced_motion: false,
        };
        app.world_mut()
            .resource_mut::<BevyRuntimeShell>()
            .title_menu
            .as_mut()
            .expect("title")
            .northstar_opening = Some(opening);
        let (id, pixels) = capture(&mut app, &format!("3d-title-{frame}"));
        assert_eq!(id, initial.0);
        assert!(northstar_changed_pixels(&previous, &pixels) > 100);
        previous = pixels;
    }
    // Check both graphics modes at the same tick. Even the first menu frame
    // must retain the title's lettering, hero and sky above the choices.
    startup_policy::open_main_menu(&mut app.world_mut().resource_mut::<BevyRuntimeShell>())
        .expect("open native menu");
    let (id, menu) = capture(&mut app, "3d-menu");
    assert_eq!(id, initial.0);
    assert_eq!(menu[..92 * 640], previous[..92 * 640]);
    assert_ne!(menu[129 * 640..], previous[129 * 640..]);
    let count = app.world().resource::<Assets<Image>>().len();
    for _ in 0..32 {
        tick_visible_title_screen_state(&mut app.world_mut().resource_mut::<BevyRuntimeShell>());
        app.update();
    }
    let (id, moved) = capture(&mut app, "3d-menu-idle");
    assert_eq!(id, initial.0);
    assert_eq!(app.world().resource::<Assets<Image>>().len(), count);
    assert!(moved[..92 * 640] == stage.compose(217).as_raw()[..92 * 640]);
    assert!(northstar_changed_pixels(&menu, &moved) > 100);
    let choices = (31, 95, 98, 30);
    assert_eq!(
        northstar_title_region(&menu, choices),
        northstar_title_region(&moved, choices),
        "the cursor and text stay still while the scene moves"
    );
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
    let (_, flat_menu) = capture(&mut app, "classic-menu");
    assert_eq!(flat_menu[..92 * 640], moved[..92 * 640]);
    assert_eq!(
        northstar_title_region(&flat_menu, choices),
        northstar_title_region(&moved, choices)
    );
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
    for (index, sprite) in ["battle-trainer:mn_prof_tamarack", "JIGLET", "PLAYER"]
        .into_iter()
        .enumerate()
    {
        let mut intro = empty_visible_oak_intro_sequence(VisibleOakIntroMode::Intro);
        intro.current_sprite = Some(sprite.into());
        intro.scene_phase = VisibleOakIntroPhase::Text;
        intro.current_text = "WINONA".into();
        intro.visible_chars = 6;
        {
            let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
            shell.title_menu = None;
            shell.pending_oak_intro = Some(intro);
        }
        let (id, pixels) = capture(&mut app, &format!("3d-welcome-{index}"));
        assert_eq!(initial.0, id);
        let text = 160 * 96 * 4;
        app.world_mut()
            .resource_mut::<BevyRuntimeShell>()
            .pending_oak_intro
            .as_mut()
            .expect("welcome fixture")
            .blink_timer = 15;
        let (_, moved) = capture(&mut app, &format!("3d-welcome-turn-{index}"));
        assert_eq!(pixels[text..], moved[text..], "no motion over dialogue");
        if northstar_opening::prefers_reduced_motion() {
            assert_eq!(pixels, moved);
        } else {
            assert!(northstar_changed_pixels(&pixels[..text], &moved[..text]) > 10);
        }
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        let (_, flat) = capture(&mut app, &format!("classic-welcome-{index}"));
        assert_eq!(pixels[text..], flat[text..], "preserve dialogue window");
        // The customized player shares the backdrop in both views.
        // Compare the portrait itself instead of counting background pixels.
        let face = (48, 16, 64, 72);
        let modeled = northstar_title_region(&moved, face);
        let classic = northstar_title_region(&flat, face);
        assert!(
            northstar_changed_pixels(&modeled, &classic) > 100,
            "{sprite}"
        );
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
    }
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK with Tamarack"]
fn northstar_new_game_and_credits_music() -> Result<()> {
    fn queued_music(shell: &BevyRuntimeShell) -> Vec<&str> {
        shell
            .pending_audio
            .iter()
            .filter(|command| command.kind == ModpackAudioKind::Music)
            .map(|command| {
                let id = command.audio_id.as_str();
                if matches!(
                    id,
                    "MUSIC_MN_FIRST_PAGE" | "MUSIC_MN_PROFESSOR" | "MUSIC_MN_LONG_WAY_HOME"
                ) {
                    assert!(command.looped, "missing pack loop for {id}");
                }
                id
            })
            .collect()
    }

    let (root, runtime) = northstar_opening_test_runtime();
    let creator = runtime.audio().contains_music("MUSIC_MN_FIRST_PAGE");
    let professor = if runtime.audio().contains_music("MUSIC_MN_PROFESSOR") {
        "MUSIC_MN_PROFESSOR"
    } else {
        "MUSIC_ROUTE_30"
    };
    let credits = if runtime.audio().contains_music("MUSIC_MN_LONG_WAY_HOME") {
        "MUSIC_MN_LONG_WAY_HOME"
    } else {
        "MUSIC_CREDITS"
    };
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
    // Exercise the real New Game reset without a movie, device or save slot.
    shell.intro_screen = None;
    shell.intro_display_screen = None;
    shell.splash_screen = None;
    startup_policy::open_main_menu(&mut shell)?;
    if creator {
        assert_eq!(shell.active_music.as_deref(), Some("MUSIC_MN_FIELD_NOTES"));
    }
    select_visible_title_menu_option(&mut shell)?;
    assert!(shell.pending_gender_selection.is_some());
    assert!(shell.pending_full_audio_reset);
    let creation_music = creator.then_some("MUSIC_MN_FIRST_PAGE");
    assert_eq!(shell.active_music.as_deref(), creation_music);
    assert_eq!(queued_music(&shell), creation_music.as_slice());
    clear_pending_music_commands(&mut shell.pending_audio);
    shell.pending_music_stop = false;
    shell.pending_full_audio_reset = false;

    complete_visible_smoke_gender_if_needed(&mut shell)?;
    queue_visible_current_music(&mut shell)?;
    return_to_player_creator(&mut shell)?;
    queue_visible_current_music(&mut shell)?;
    complete_visible_smoke_gender_if_needed(&mut shell)?;
    queue_visible_current_music(&mut shell)?;
    assert_eq!(shell.active_music.as_deref(), creation_music);
    assert!(!shell.pending_music_stop && queued_music(&shell).is_empty());
    append_visible_player_name_char(&mut shell, 'A')?;
    confirm_visible_player_name_input(&mut shell)?;
    assert!(shell.pending_oak_intro.is_some());
    queue_visible_current_music(&mut shell)?;
    assert_eq!(shell.active_music.as_deref(), Some(professor));
    assert_eq!(queued_music(&shell), [professor]);
    assert!(shell.pending_music_stop);
    clear_pending_music_commands(&mut shell.pending_audio);
    complete_visible_smoke_oak_intro_if_needed(&mut shell)?;
    assert_eq!(shell.shell.current_map_name(), "MnWinonaHome2F");
    let bedroom = shell.shell.current_music_id().expect("bedroom music");
    assert_eq!(shell.active_music.as_deref(), Some(bedroom));
    assert_eq!(queued_music(&shell), [bedroom]);

    // Enter the credits directly and retain their one-frame stop before music.
    open_visible_credits_screen(&mut shell, false)?;
    for _ in 0..160 {
        tick_visible_credits_screen(&mut shell);
        if shell.active_music.as_deref() == Some("MUSIC_NONE") {
            break;
        }
    }
    assert_eq!(shell.active_music.as_deref(), Some("MUSIC_NONE"));
    tick_visible_credits_screen(&mut shell);
    assert_eq!(shell.active_music.as_deref(), Some(credits));
    assert_eq!(queued_music(&shell), [credits]);
    assert!(shell.pending_full_audio_reset);
    if creator {
        let end = shell.credits_screen.as_mut().expect("open credit sequence");
        end.program.ops = vec![VisibleCreditsOp::TheEnd, VisibleCreditsOp::End];
        end.script_index = 0;
        end.timer = 0;
        end.jumptable_index &= 0xf0;
        tick_visible_credits_screen(&mut shell);
        let fade = shell.music_fade.as_ref().expect("end card music");
        assert_eq!(fade.target_music, "MUSIC_MN_PORCH_LIGHT");
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK pointing to Ice-Out"]
fn northstar_reed_challenges_return_to_the_field() -> Result<()> {
    let (root, runtime) = northstar_opening_test_runtime();
    let mut visited = 0;
    for (name, map) in &runtime.data().maps {
        for battle in &map.scripted_trainer_battles {
            if !battle.request.trainer_id.starts_with("MN_REED_") {
                continue;
            }
            let floor = (0..map.attributes.height as i16 * 2)
                .flat_map(|y| (0..map.attributes.width as i16 * 2).map(move |x| (x, y)))
                .find(|&p| interior_life::collision(&runtime, map, p) == Some("FLOOR"))
                .expect("interior floor");
            let mut shell = interior_life::fixture(&root, &runtime, name, floor).shell;
            let text = map
                .script_text_commands
                .iter()
                .find(|line| {
                    line.source_script == battle.source_script
                        && line.command_index < battle.loadtrainer_command_index
                        && line.text_label.is_some()
                })
                .expect("challenge dialogue");
            let background = shell.shell.current_music_id().map(str::to_owned);
            let script = &mut shell.shell.session_mut().state_mut().script_runtime;
            script.text_window_open = true;
            script.active_text_label.clone_from(&text.text_label);
            if name == "MnWinonaFieldStation" {
                shell.shell.session_mut().overworld_mut().shown_object_identifiers.insert("MN_NSE_REED".into());
            }
            queue_visible_current_music(&mut shell)?;
            assert_eq!(
                shell.active_music.as_deref(),
                Some("MUSIC_MN_REED"),
                "{name}"
            );
            clear_pending_music_commands(&mut shell.pending_audio);
            queue_visible_current_music(&mut shell)?;
            assert!(!pending_music_command_is(
                &shell.pending_audio,
                "MUSIC_MN_REED"
            ));
            let script = &mut shell.shell.session_mut().state_mut().script_runtime;
            script.text_window_open = false;
            script.active_text_label = None;
            if name == "MnWinonaFieldStation" {
                queue_visible_current_music(&mut shell)?;
                assert_eq!(shell.active_music.as_deref(), Some("MUSIC_MN_REED"));
                shell.shell.session_mut().overworld_mut().shown_object_identifiers.remove("MN_NSE_REED");
            }
            queue_visible_current_music(&mut shell)?;
            assert_eq!(shell.active_music, background, "{name}");
            visited += 1;
        }
    }
    assert_eq!(visited, 7);
    Ok(())
}

// Opt-in review through the production keyboard schedule and native compositor.
#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK and optional CRYSTAL_NORTHSTAR_REVIEW_DIR"]
fn northstar_title_and_tamarack_opening() {
    let path = PathBuf::from(
        std::env::var_os("CRYSTAL_NORTHSTAR_TITLE_PACK").expect("revised Minnesota pack"),
    );
    let root = AssetRoot::new(path.parent().expect("pack parent"));
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&path)
        .expect("verified revised pack");
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("runtime");
    assert!(
        runtime.data().uses_host_clock(),
        "Northstar uses the host clock"
    );
    assert_eq!(
        select_native_rtc_source(
            requires_native_server_clock(
                runtime.data().server_clock,
                startup_policy::is_minnesota(&runtime),
            ),
            NativeRtcSource::system_local(),
        )
        .expect("Northstar selects the local clock"),
        NativeRtcSource::SystemLocal,
    );
    let spawn_identifier = runtime
        .title_new_game_spawn_identifier()
        .expect("regional spawn");
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        runtime.clone(),
        BevyShellStart::Title {
            spawn_identifier,
            save_path: None,
        },
        BevyShellConfig::default(),
    )
    .expect("production title");
    let mut app = integrated_shell_test_app(shell);
    let mut images = Assets::<Image>::default();
    enter_northstar_menu_after_sequence(&mut app, &mut images);
    {
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert!(shell.splash_screen.is_none(), "source splash completed");
        assert!(shell.intro_screen.is_none(), "source movie completed");
        assert!(visible_title_main_menu_ready(
            shell.title_menu.as_ref().expect("game menu")
        ));
        if !northstar_opening::enabled(&shell.runtime) {
            assert!(shell.pending_audio.iter().all(|command| {
                !matches!(
                    command.audio_id.as_str(),
                    "MUSIC_TITLE" | "SFX_TITLE_SCREEN_ENTRANCE"
                )
            }));
        }
    }
    // B can return to the revised title, but must never replay its sequence.
    northstar_wait(&mut app, 4096);
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
    northstar_wait(&mut app, 32);
    if app
        .world()
        .resource::<BevyRuntimeShell>()
        .title_menu
        .as_ref()
        .is_some_and(|title| title.northstar_opening.is_some())
    {
        assert!(
            app.world()
                .resource::<BevyRuntimeShell>()
                .intro_screen
                .is_none()
        );
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
        northstar_wait(&mut app, 32);
    }
    {
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert!(shell.intro_screen.is_none() && shell.splash_screen.is_none());
        assert!(visible_title_main_menu_ready(
            shell.title_menu.as_ref().expect("retained game menu")
        ));
    }
    let mut art = RenderedTilesetArt::default();
    {
        let shell = app.world().resource::<BevyRuntimeShell>();
        let frame = load_visible_title_main_menu_frame(
            shell,
            shell.title_menu.as_ref().expect("menu"),
            &mut art,
            &mut images,
        )
        .expect("menu frame");
        review_northstar_frame(&images, &frame, "00-main-menu");
    }
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    let mut pages = BTreeSet::new();
    let mut sprites = BTreeSet::new();
    let mut capture = 1;
    let mut picked_name = false;
    for _ in 0..128 {
        northstar_wait(&mut app, 96);
        let (naming, complete) = {
            let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
            assert_eq!(shell.last_error, None);
            assert!(shell.pending_name_choice.is_none(), "no Crystal presets");
            assert!(
                shell.pending_time_set.is_none(),
                "Northstar must not ask players to set the clock"
            );
            // MinimalPlugins has no audio device. Acknowledge the same cry
            // completion fence after the scheduled presentation has waited.
            if shell.pending_oak_intro.as_ref().is_some_and(|intro| {
                intro.scene_phase == VisibleOakIntroPhase::Cry && intro.wooper_cry_queued
            }) {
                shell
                    .pending_audio
                    .retain(|command| matches!(command.kind, ModpackAudioKind::Music));
                shell.active_transient_kind = None;
                shell.transient_audio_playing = false;
            }
            if let Some(clock) = &shell.pending_time_set {
                let text = format_time_set_dialog(clock);
                let key = format!("clock:{:?}:{text}", clock.phase);
                if pages.insert(key) {
                    let frame = load_time_set_frame(&shell.asset_root, clock, &mut images)
                        .expect("clock frame");
                    review_northstar_frame(&images, &frame, &format!("{capture:02}-clock"));
                    capture += 1;
                }
            }
            if let Some(intro) = &shell.pending_oak_intro {
                assert!(picked_name, "the creator must finish before the welcome");
                let text = visible_oak_intro_visible_dialog(intro);
                assert!(!text.contains("OAK"), "no Oak speech: {text}");
                assert!(!text.to_ascii_lowercase().contains("your name"));
                if let Some(sprite) = &intro.current_sprite {
                    sprites.insert(sprite.clone());
                }
                if !text.is_empty() && intro.waiting_for_input && pages.insert(text.clone()) {
                    let frame = load_oak_intro_screen_frame(
                        &shell.asset_root,
                        intro,
                        &shell.shell.snapshot().expect("trainer").trainer,
                        &mut art,
                        &mut images,
                    )
                    .expect("welcome frame");
                    review_northstar_frame(&images, &frame, &format!("{capture:02}-welcome"));
                    capture += 1;
                    println!("WELCOME {}", text.replace('\n', " / "));
                }
            }
            (
                shell.pending_name_input.is_some(),
                shell.title_menu.is_none()
                    && shell.pending_gender_selection.is_none()
                    && shell.pending_time_set.is_none()
                    && shell.pending_oak_intro.is_none()
                    && shell.pending_name_choice.is_none()
                    && shell.pending_name_input.is_none(),
            )
        };
        if complete {
            break;
        }
        if naming {
            assert!(!picked_name, "only one name entry");
            type_northstar_trainer_name(&mut app);
            picked_name = true;
        }
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    }
    assert!(
        pages.iter().any(|p| p.contains("TAMARACK")),
        "professor introduced"
    );
    assert!(
        pages.iter().any(|p| p.contains("WINONA")),
        "regional departure"
    );
    assert!(sprites.contains("battle-trainer:mn_prof_tamarack"));
    assert!(sprites.contains("JIGLET"));
    assert!(!sprites.contains("OAK") && !sprites.contains("WOOPER"));
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(shell.pending_oak_intro.is_none() && shell.pending_name_choice.is_none());
    let snapshot = shell.shell.snapshot().expect("first map");
    assert_eq!(snapshot.overworld.map_name, "MnWinonaHome2F");
    assert_eq!(snapshot.trainer.player_name, "Ari");
    assert!(snapshot.trainer.player_appearance.is_some());
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::Enter);
    assert!(
        !visible_start_menu_entries(app.world().resource::<BevyRuntimeShell>())
            .expect("Start entries")
            .is_empty()
    );
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK pointing to any completed Minnesota pack"]
fn minnesota_direct_menu_preserves_continue() {
    let path =
        PathBuf::from(std::env::var_os("CRYSTAL_NORTHSTAR_TITLE_PACK").expect("Minnesota pack"));
    let root = AssetRoot::new(path.parent().expect("pack parent"));
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&path)
        .expect("verified Minnesota pack");
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("runtime");
    let spawn_identifier = runtime
        .title_new_game_spawn_identifier()
        .expect("regional spawn");
    let save_path = std::env::temp_dir().join(format!(
        "minnesota-direct-menu-{}.crystalsave",
        uuid::Uuid::new_v4()
    ));
    let mut controller =
        VisibleShellController::new_game(root.clone(), runtime.clone(), "REED", None)
            .expect("new regional game");
    let saved = controller.snapshot().expect("saved position");
    {
        let time = &mut controller.shell.shell.session_mut().state_mut().time;
        time.set_manual_time(
            GameDate::new(2000, 1, 1),
            12,
            0,
            0,
            ClockTime::new(3, 7, 30, 0),
        );
        time.rtc_status_flags = crate::core::systems::time::RTC_RESET;
    }
    controller.save(&save_path).expect("save regional game");
    let resumed_controller =
        VisibleShellController::load_save(root.clone(), runtime.clone(), save_path.clone(), None)
            .expect("terminal resumes an old regional clock");
    let clock = &resumed_controller.shell.shell.session().state().time;
    let local = NativeRtcSource::system_local().sample();
    assert_eq!(clock.current_date, local.date);
    assert_eq!(clock.registers.hours, local.hour);
    assert_eq!(clock.start_time, ClockTime::default());
    let shell = initialize_bevy_runtime_shell(
        root,
        runtime,
        BevyShellStart::Title {
            spawn_identifier,
            save_path: Some(save_path.clone()),
        },
        BevyShellConfig::default(),
    )
    .expect("direct game menu");
    let mut app = integrated_shell_test_app(shell);
    let mut images = Assets::<Image>::default();
    let mut art = RenderedTilesetArt::default();
    enter_northstar_menu_after_sequence(&mut app, &mut images);
    {
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert!(shell.intro_screen.is_none() && shell.splash_screen.is_none());
        let title = shell.title_menu.as_ref().expect("game menu");
        let frame = load_visible_title_main_menu_frame(shell, title, &mut art, &mut images)
            .expect("continue menu");
        review_northstar_frame(&images, &frame, "menu-with-save");
        assert!(visible_title_main_menu_ready(title));
        assert!(
            visible_title_menu_entries(shell, title)
                .expect("menu entries")
                .iter()
                .any(|entry| entry.contains("CONTINUE"))
        );
    }
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    northstar_wait(&mut app, 32);
    {
        let shell = app.world().resource::<BevyRuntimeShell>();
        let save = shell
            .visible_continue_screen
            .as_ref()
            .expect("continue summary");
        let frame = load_visible_continue_screen_frame(shell, save, &mut art, &mut images)
            .expect("save summary");
        review_northstar_frame(&images, &frame, "save-summary");
    }
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .visible_continue_screen
            .is_some()
    );
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .title_menu
            .as_ref()
            .is_some_and(visible_title_main_menu_ready)
    );
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    northstar_wait(&mut app, 32);
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    northstar_wait(&mut app, 32);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None);
    assert!(shell.title_menu.is_none());
    let resumed = shell.shell.snapshot().expect("resumed game");
    assert_eq!(resumed.trainer.player_name, "REED");
    assert_eq!(resumed.overworld.map_name, saved.overworld.map_name);
    assert_eq!(resumed.overworld.tile, saved.overworld.tile);
    assert!(shell.pending_time_set.is_none());
    let clock = &shell.shell.session().state().time;
    let sample = native_rtc_source_for_test().sample();
    assert_eq!(clock.current_date, sample.date);
    assert_eq!(clock.registers.hours, sample.hour);
    assert_eq!(clock.start_time, ClockTime::default());
    std::fs::remove_file(save_path).expect("remove test save");
}

fn northstar_wait(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

fn review_northstar_frame(images: &Assets<Image>, frame: &SpriteFrame, name: &str) {
    let Some(directory) = std::env::var_os("CRYSTAL_NORTHSTAR_REVIEW_DIR") else {
        return;
    };
    let directory = PathBuf::from(directory);
    std::fs::create_dir_all(&directory).expect("review directory");
    let source = images.get(&frame.handle).expect("CPU image");
    let size = source.texture_descriptor.size;
    image::RgbaImage::from_raw(
        size.width,
        size.height,
        source.data.clone().expect("pixels"),
    )
    .expect("native frame")
    .save(directory.join(format!("{name}.png")))
    .expect("review image");
}

fn enter_northstar_menu_after_sequence(app: &mut App, images: &mut Assets<Image>) {
    let shell = app.world().resource::<BevyRuntimeShell>();
    if !northstar_opening::enabled(&shell.runtime) {
        return;
    }
    let before = shell.shell.snapshot().expect("untouched opening state");
    let mut scenes = BTreeSet::new();
    let mut captured = BTreeSet::new();
    let mut heard_opening = false;
    let regional = keepsakes_movie::enabled(&shell.runtime);
    let opening_music = if regional {
        KEEPSAKES_OPENING_MUSIC
    } else {
        "MUSIC_CRYSTAL_OPENING"
    };
    let expected = regional.then(|| {
        keepsakes_movie::Movie::load(&shell.asset_root, northstar_volume::View::Classic)
            .expect("Northstar movie")
    });
    let mut ticks = BTreeSet::new();
    assert_eq!(shell.splash_screen.is_some(), !regional);
    assert!(shell.intro_screen.is_some());
    for _ in 0..8000 {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(
            shell.last_error, None,
            "original source movie remains playable"
        );
        heard_opening |= shell.active_music.as_deref() == Some(opening_music);
        if let Some(intro) = &shell.intro_screen {
            if let Some(movie) = &expected {
                assert!(shell.splash_screen.is_none());
                let tick = shell
                    .intro_display_screen
                    .as_ref()
                    .and_then(|i| i.keepsakes_frame)
                    .expect("regional film clock");
                assert!(ticks.insert(tick));
                assert_eq!(shell.active_music.as_deref(), Some(opening_music));
                if tick == 0 {
                    let score = shell
                        .audio_source_cache
                        .iter()
                        .find(|(key, _)| key.audio_id == opening_music)
                        .map(|(_, pcm)| pcm)
                        .expect("Minnesota score ready with the first frame");
                    assert_eq!(score.format.channels, 2);
                    assert_eq!(
                        keepsakes_movie::FRAMES + northstar_opening::REVEAL_FRAMES,
                        2240
                    );
                    assert!(score.samples.iter().any(|s| *s != 0));
                    if shell.runtime.title_music_id().unwrap() == HEADWATERS_MUSIC {
                        let cached = |kind, id| {
                            let cmd = visible_audio_command(shell.runtime.audio(), kind, id)
                                .expect("declared title cue");
                            let pcm = shell
                                .audio_source_cache
                                .get(&BevyAudioCacheKey::from_command(&cmd))
                                .expect("title cue ready before the handoff");
                            assert_eq!(cmd.looped, pcm.loop_range.is_some());
                            pcm
                        };
                        let song = cached(AudioKind::Music, HEADWATERS_MUSIC);
                        let (start, end) = song.loop_range.expect("repeat after pickup");
                        assert!(start > 0 && start < end && end <= song.samples.len() / 2);
                        let handoff = 826_956;
                        assert_eq!(score.format, song.format);
                        assert_eq!(score.loop_range, Some((handoff + start, handoff + end)));
                        assert_eq!(&score.samples[2 * handoff..], song.samples.as_ref());
                        assert!(score.samples[823_264 * 2..handoff * 2].iter().any(|&s| s != 0));
                        assert_eq!(&score.samples[2 * handoff - 2..2 * handoff + 2], &[0; 4]);
                        let chime = cached(AudioKind::SoundEffect, TITLE_ENTRANCE_CHIME);
                        assert_eq!(chime.loop_range, None);
                        let mut mixed = chime.samples.to_vec();
                        keepsakes_score::mix_title_chime(&mut mixed);
                        assert!(song.samples.iter().zip(mixed).all(|(&note, bell)| {
                            (i32::from(note) + i32::from(bell)).abs() < 32_767
                        }));
                    } else {
                        assert_eq!(score.format.sample_rate_hz, 44_100);
                        assert_eq!(score.samples.len(), 1_653_911 * 2);
                        assert_eq!(score.loop_range, None);
                    }
                }
                assert!(
                    shell
                        .last_audio_events
                        .iter()
                        .all(|s| !s.contains("SFX_INTRO") && !s.contains("SUICUNE"))
                );
                let indexed = app.world().resource::<RenderedTilesetArt>();
                let lcd = indexed
                    .intro_presented_surface
                    .as_ref()
                    .expect("retained LCD during film");
                let images = app.world().resource::<Assets<Image>>();
                let visible = images
                    .get(&lcd.handle)
                    .and_then(|img| img.data.as_ref())
                    .expect("visible LCD");
                if tick.is_multiple_of(8) {
                    assert!(visible.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
                    assert!(
                        visible == movie.frame(tick).as_raw(),
                        "wrong frame at {tick}"
                    );
                }
                if tick.is_multiple_of(2) {
                    review_northstar_frame(images, lcd, &format!("movie-{tick:04}"));
                }
            } else if shell.splash_screen.is_none() {
                scenes.insert(intro.jumptable_index);
                if intro.scene_frame_counter >= 16 && captured.insert(intro.jumptable_index) {
                    review_northstar_presented_frame(
                        app,
                        &format!("source-scene-{:02}", intro.jumptable_index),
                    );
                }
            }
        } else {
            assert!(shell.splash_screen.is_none());
            break;
        }
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(
        shell.intro_screen.is_none(),
        "original source movie must finish"
    );
    if regional {
        assert_eq!(ticks.len() as u32, keepsakes_movie::FRAMES);
        assert!(ticks.contains(&0) && ticks.contains(&(keepsakes_movie::FRAMES - 1)));
    } else {
        assert!(scenes.len() >= 20, "run the complete source movie");
    }
    assert!(heard_opening, "the movie queues its opening score");
    let current = shell
        .shell
        .snapshot()
        .expect("presentation leaves gameplay alone");
    assert_eq!(current.overworld, before.overworld);
    assert_eq!(current.party, before.party);
    assert!(
        shell.intro_completion_clock.is_some(),
        "source cleanup records its own clock"
    );
    let mut art = RenderedTilesetArt::default();
    let source_title = crate::open_runtime_image(
        shell
            .asset_root
            .runtime_assets()
            .join("gfx/title/northstar.png"),
    )
    .expect("authored native title")
    .to_rgba8();
    let expected_prompt = northstar_title_region(source_title.as_raw(), (47, 133, 67, 7));
    let expected_lettering = northstar_title_region(source_title.as_raw(), (0, 0, 160, 44));
    let expected_head = northstar_title_region(source_title.as_raw(), (54, 44, 40, 34));
    let expected_chest = northstar_title_region(source_title.as_raw(), (60, 78, 48, 32));
    let mut first_hero: Option<Vec<u8>> = None;
    let mut settled_hero: Option<Vec<u8>> = None;
    let mut settled_head: Option<Vec<u8>> = None;
    let mut settled_chest: Option<Vec<u8>> = None;
    let mut planted_feet: Option<Vec<u8>> = None;
    let mut revealed = false;
    let mut ambient_wraps = 0;
    let mut previous_clock = 0;
    let mut maximum_hero_motion = 0;
    let mut maximum_head_outline_motion = 0;
    let mut maximum_chest_outline_motion = 0;
    let mut reveal_changes = 0;
    let mut completed_lettering_seen = false;
    // Observe the one-shot entrance and two complete ambient wraps through the
    // production clock. A periodic fade or a new movie must not restart it.
    let observation_frames =
        northstar_opening::REVEAL_FRAMES + 2 * northstar_opening::LOOP_FRAMES + 8;
    for index in 0..observation_frames / 4 {
        let shell = app.world().resource::<BevyRuntimeShell>();
        let title = shell.title_menu.as_ref().expect("regional title owner");
        assert!(!visible_title_main_menu_ready(title));
        let clock = title
            .northstar_opening
            .as_ref()
            .expect("Northstar presentation clock")
            .frame;
        if index == 0 {
            assert!(
                clock < northstar_opening::REVEAL_FRAMES,
                "original movie leads into the title reveal"
            );
        }
        if revealed {
            assert!(
                clock >= northstar_opening::REVEAL_FRAMES,
                "completed reveal never plays again"
            );
            ambient_wraps += usize::from(clock < previous_clock);
        }
        revealed |= clock >= northstar_opening::REVEAL_FRAMES;
        previous_clock = clock;
        assert!(shell.intro_screen.is_none() && shell.splash_screen.is_none());
        let frame = title_screen_frame_for_art(&mut art, &shell.asset_root, title, images)
            .unwrap_or_else(|| panic!("native title render: {:?}", art.title_screen_errors));
        let pixels = images
            .get(&frame.handle)
            .and_then(|image| image.data.as_ref())
            .expect("native pixels");
        assert_eq!(
            northstar_title_region(pixels, (47, 133, 67, 7)),
            expected_prompt,
            "Start prompt remains intact during the reveal and ambient motion"
        );
        let image_clock = clock / 4 * 4;
        if image_clock == northstar_opening::REVEAL_FRAMES {
            assert_eq!(
                northstar_title_region(pixels, (0, 0, 160, 44)),
                expected_lettering,
                "the reveal settles into the full authored title lettering"
            );
            completed_lettering_seen = true;
        }
        let hero = northstar_title_region(pixels, (24, 44, 112, 84));
        if let Some(first) = &first_hero {
            if settled_hero.is_none() {
                reveal_changes = reveal_changes.max(northstar_changed_pixels(&hero, first));
            }
        } else {
            first_hero = Some(hero.clone());
        }
        if revealed {
            let head = northstar_title_region(pixels, (54, 44, 40, 34));
            let chest = northstar_title_region(pixels, (60, 78, 48, 32));
            if image_clock == northstar_opening::REVEAL_FRAMES {
                assert_eq!(
                    northstar_changed_outline_pixels(&head, &expected_head),
                    0,
                    "the resting face retains its authored outline"
                );
                assert_eq!(
                    northstar_changed_outline_pixels(&chest, &expected_chest),
                    0,
                    "the resting chest retains its authored outline"
                );
            }
            if let Some(first) = &settled_head {
                maximum_head_outline_motion =
                    maximum_head_outline_motion.max(northstar_changed_outline_pixels(&head, first));
            } else {
                settled_head = Some(head);
            }
            if let Some(first) = &settled_chest {
                maximum_chest_outline_motion = maximum_chest_outline_motion
                    .max(northstar_changed_outline_pixels(&chest, first));
            } else {
                settled_chest = Some(chest);
            }
            let feet = northstar_title_region(pixels, (24, 128, 112, 4));
            if let Some(first) = &planted_feet {
                assert_eq!(&feet, first, "creature keeps its feet planted");
            } else {
                planted_feet = Some(feet);
            }
            if let Some(first) = &settled_hero {
                maximum_hero_motion =
                    maximum_hero_motion.max(northstar_changed_pixels(&hero, first));
            } else {
                settled_hero = Some(hero);
            }
        }
        let elapsed_frames = index * 4;
        let capture = if elapsed_frames <= northstar_opening::REVEAL_FRAMES {
            elapsed_frames % 12 == 0
        } else if elapsed_frames
            <= northstar_opening::REVEAL_FRAMES + northstar_opening::LOOP_FRAMES
        {
            (elapsed_frames - northstar_opening::REVEAL_FRAMES).is_multiple_of(24)
        } else {
            index % 30 == 0
        };
        let loop_seam = image_clock == northstar_opening::REVEAL_FRAMES
            || image_clock == northstar_opening::REVEAL_FRAMES + northstar_opening::LOOP_FRAMES - 4;
        if regional && index < 46 {
            for subframe in [0, 2] {
                let tick = keepsakes_movie::FRAMES + index * 4 + subframe;
                review_northstar_frame(images, &frame, &format!("movie-{tick:04}"));
            }
        }
        if capture || loop_seam {
            review_northstar_frame(images, &frame, &format!("animated-title-{index:03}"));
        }
        assert!(images.len() <= 2, "title retains bounded image allocations");
        // Check every audio tick, including the last one before the reveal.
        for tick in elapsed_frames..elapsed_frames + 4 {
            if regional {
                let shell = app.world().resource::<BevyRuntimeShell>();
                let ready = tick >= northstar_opening::REVEAL_FRAMES;
                let music = if ready {
                    shell.runtime.title_music_id().expect("title music")
                } else {
                    opening_music
                };
                assert_eq!(shell.active_music.as_deref(), Some(music), "tick {tick}");
                if ready && music == HEADWATERS_MUSIC {
                    assert!(
                        shell.last_audio_events.iter().all(|event| {
                            !event.starts_with("played Music MUSIC_MN_HEADWATERS ")
                        }),
                        "the handoff must not replay the title call"
                    );
                }
                let chimes = shell
                    .last_audio_events
                    .iter()
                    .filter(|e| e.starts_with("played SoundEffect SFX_TITLE_SCREEN_ENTRANCE "))
                    .count();
                assert_eq!(chimes, usize::from(ready), "title chime at tick {tick}");
            }
            app.update();
        }
    }
    assert!(
        reveal_changes > 100,
        "the native creature has a visible entrance"
    );
    assert!(
        maximum_hero_motion > 100,
        "the settled creature visibly moves"
    );
    assert!(
        maximum_head_outline_motion > 15,
        "the head changes position rather than only recoloring its water"
    );
    assert!(
        maximum_chest_outline_motion > 10,
        "the chest changes shape while the feet stay planted"
    );
    assert!(
        ambient_wraps >= 2,
        "observe two ambient cycles after the reveal"
    );
    assert!(
        completed_lettering_seen,
        "observe the completed title lettering"
    );
    println!(
        "TITLE MOTION: reveal {reveal_changes} pixels, ambient hero max {maximum_hero_motion} pixels, head outline {maximum_head_outline_motion} pixels, chest outline {maximum_chest_outline_motion} pixels, {ambient_wraps} completed ambient wraps"
    );
    let shell = app.world().resource::<BevyRuntimeShell>();
    let after = shell.shell.snapshot().expect("title leaves gameplay alone");
    assert_eq!(after.overworld, before.overworld);
    assert_eq!(after.party, before.party);
    assert_eq!(after.trainer, before.trainer);
    press_key_for_runtime_hotkey_app(app, KeyCode::Enter);
    northstar_wait(app, 64);
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .title_menu
            .as_ref()
            .is_some_and(visible_title_main_menu_ready)
    );
}

fn northstar_title_region(pixels: &[u8], bounds: (usize, usize, usize, usize)) -> Vec<u8> {
    assert_eq!(pixels.len(), 160 * 144 * 4, "native title dimensions");
    let (left, top, width, height) = bounds;
    (top..top + height)
        .flat_map(|y| {
            let start = (y * 160 + left) * 4;
            pixels[start..start + width * 4].iter().copied()
        })
        .collect()
}

fn northstar_changed_pixels(current: &[u8], previous: &[u8]) -> usize {
    assert_eq!(current.len(), previous.len());
    current
        .as_chunks::<4>()
        .0
        .iter()
        .zip(previous.as_chunks::<4>().0)
        .filter(|(current, previous)| current != previous)
        .count()
}

fn northstar_changed_outline_pixels(current: &[u8], previous: &[u8]) -> usize {
    assert_eq!(current.len(), previous.len());
    current
        .as_chunks::<4>()
        .0
        .iter()
        .zip(previous.as_chunks::<4>().0)
        .map(|(current, previous)| (current == &[0, 0, 0, 255]) != (previous == &[0, 0, 0, 255]))
        .filter(|changed| *changed)
        .count()
}

fn review_northstar_presented_frame(app: &App, name: &str) {
    let art = app.world().resource::<RenderedTilesetArt>();
    if let Some(frame) = &art.intro_presented_surface {
        review_northstar_frame(app.world().resource::<Assets<Image>>(), frame, name);
    }
}

fn northstar_lcd_pixels(app: &App) -> &[u8] {
    let art = app.world().resource::<RenderedTilesetArt>();
    let lcd = art.intro_presented_surface.as_ref().expect("presented LCD");
    app.world()
        .resource::<Assets<Image>>()
        .get(&lcd.handle)
        .and_then(|image| image.data.as_deref())
        .expect("LCD pixels")
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK"]
fn northstar_title_menu_with_save_keeps_the_hero_visible() -> Result<()> {
    let (root, runtime) = northstar_opening_test_runtime();
    let mut fixture =
        VisibleShellController::new_game(root.clone(), runtime.clone(), "REED", None)?;
    for (label, count) in [("continue", 3), ("mystery", 4)] {
        if count == 4 {
            fixture
                .shell
                .shell
                .use_mystery_gift(RuntimeMysteryGiftAction::Unlock)?;
        }
        let path = std::env::temp_dir().join(format!(
            "northstar-{label}-{}.crystalsave",
            uuid::Uuid::new_v4()
        ));
        fixture.save(&path)?;
        let mut shell = initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            BevyShellStart::Title {
                spawn_identifier: runtime.title_new_game_spawn_identifier()?,
                save_path: Some(path.clone()),
            },
            BevyShellConfig::default(),
        )?;
        shell.intro_screen = None;
        shell.intro_display_screen = None;
        shell.splash_screen = None;
        shell.title_menu.as_mut().expect("title").northstar_opening =
            Some(northstar_opening::Opening::new(true));
        let mut app = integrated_shell_test_app(shell);
        #[cfg(feature = "voxel-view")]
        app.insert_resource(crystal_voxel_view::VoxelViewSettings {
            enabled: true,
            ..Default::default()
        });
        app.update();
        let still = northstar_lcd_pixels(&app).to_vec();
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
        northstar_wait(&mut app, 64);
        let shell = app.world().resource::<BevyRuntimeShell>();
        let title = shell.title_menu.as_ref().expect("title");
        assert!(visible_title_main_menu_ready(title));
        assert_eq!(visible_title_menu_options(shell, title).len(), count);
        let menu = northstar_lcd_pixels(&app).to_vec();
        assert!(menu[..72 * 640] == still[..72 * 640]);
        review_northstar_presented_frame(&app, &format!("menu-{label}"));
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
        northstar_wait(&mut app, 32);
        let shell = app.world().resource::<BevyRuntimeShell>();
        let summary = shell
            .visible_continue_screen
            .as_ref()
            .expect("save summary");
        assert_eq!(summary.player_name, "REED");
        let pixels = northstar_lcd_pixels(&app);
        assert!(pixels[..72 * 640] == still[..72 * 640]);
        assert!(northstar_changed_pixels(&menu, pixels) > 500);
        review_northstar_presented_frame(&app, "menu-summary");
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
        northstar_wait(&mut app, 8);
        assert!(northstar_lcd_pixels(&app) == menu, "B restores the menu");
        let backup = crystal_core::save::save_backup_path(&path);
        std::fs::remove_file(path)?;
        if backup.exists() {
            std::fs::remove_file(backup)?;
        }
    }
    Ok(())
}

pub(super) fn northstar_opening_test_runtime() -> (AssetRoot, CrystalRuntime) {
    let path =
        PathBuf::from(std::env::var_os("CRYSTAL_NORTHSTAR_TITLE_PACK").expect("Northstar pack"));
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        crystal_assets::read_loaded_verified_compiled_game_pack(&path).expect("verified pack"),
    )
    .expect("runtime");
    assert!(northstar_opening::enabled(&runtime));
    (root, runtime)
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK with the original opening"]
fn northstar_original_movie_skip_preserves_title_and_menu() {
    let (root, runtime) = northstar_opening_test_runtime();
    assert!(startup_policy::plays_source_movie(&runtime, false));
    assert!(!startup_policy::plays_source_movie(&runtime, true));
    for (skip_key, confirm_key) in [
        (KeyCode::KeyX, KeyCode::Enter),
        (KeyCode::KeyZ, KeyCode::KeyZ),
        (KeyCode::Enter, KeyCode::Enter),
    ] {
        let shell = initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            BevyShellStart::Title {
                spawn_identifier: runtime.title_new_game_spawn_identifier().expect("spawn"),
                save_path: None,
            },
            BevyShellConfig::default(),
        )
        .expect("opening shell");
        let mut app = integrated_shell_test_app(shell);
        #[cfg(feature = "voxel-view")]
        if skip_key == KeyCode::KeyZ {
            app.insert_resource(crystal_voxel_view::VoxelViewSettings {
                enabled: true,
                ..Default::default()
            });
        }
        for _ in 0..2048 {
            app.update();
            if app
                .world()
                .resource::<BevyRuntimeShell>()
                .splash_screen
                .is_none()
            {
                break;
            }
        }
        assert!(
            app.world()
                .resource::<BevyRuntimeShell>()
                .splash_screen
                .is_none()
        );
        assert!(
            app.world()
                .resource::<BevyRuntimeShell>()
                .intro_screen
                .is_some()
        );
        northstar_wait(&mut app, 120);
        press_key_for_runtime_hotkey_app(&mut app, skip_key);
        northstar_wait(&mut app, 16);
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert!(shell.intro_screen.is_none(), "source skip cleanup finishes");
        if keepsakes_movie::enabled(&shell.runtime) {
            assert_eq!(
                shell.active_music.as_deref(),
                Some(shell.runtime.title_music_id().expect("title music")),
                "skipping the film also skips the remaining score"
            );
        }
        assert!(
            !shell
                .title_menu
                .as_ref()
                .is_some_and(visible_title_main_menu_ready),
            "skip must not also open the menu"
        );
        assert!(
            shell
                .title_menu
                .as_ref()
                .and_then(|title| title.northstar_opening.as_ref())
                .is_some_and(|opening| opening.frame < northstar_opening::REVEAL_FRAMES),
            "confirm while the reveal is still in progress"
        );
        press_key_for_runtime_hotkey_app(&mut app, confirm_key);
        northstar_wait(&mut app, 64);
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert!(
            shell
                .title_menu
                .as_ref()
                .is_some_and(visible_title_main_menu_ready)
        );
        assert_eq!(shell.last_error, None);
        assert!(
            shell
                .title_menu
                .as_ref()
                .and_then(|title| title.northstar_opening.as_ref())
                .is_some_and(|opening| opening.frame >= northstar_opening::REVEAL_FRAMES),
            "early confirm finishes the reveal before opening the menu"
        );
        let menu = northstar_lcd_pixels(&app).to_vec();
        review_northstar_presented_frame(&app, "skip-menu");
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::ArrowDown);
        let choices = (31, 95, 98, 30);
        assert_ne!(
            northstar_title_region(&menu, choices),
            northstar_title_region(northstar_lcd_pixels(&app), choices),
            "the retained menu must repaint the selection"
        );
        review_northstar_presented_frame(&app, "skip-menu-down");
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
        northstar_wait(&mut app, 32);
        let shell = app.world().resource::<BevyRuntimeShell>();
        let title = shell.title_menu.as_ref().expect("returned title");
        assert!(!visible_title_main_menu_ready(title));
        assert!(shell.intro_screen.is_none() && shell.splash_screen.is_none());
        assert!(
            title
                .northstar_opening
                .as_ref()
                .is_some_and(|opening| opening.frame >= northstar_opening::REVEAL_FRAMES),
            "B returns to the completed title without replaying its entrance"
        );
        assert_ne!(menu[129 * 640..], northstar_lcd_pixels(&app)[129 * 640..]);
        if confirm_key == KeyCode::KeyZ {
            // Reopen with A from the idle title. Keep the native frames around
            // the actual input and the menu interpreter's handoff for review.
            for tick in 0..180 {
                if tick == 60 {
                    press_key_for_runtime_hotkey_app(&mut app, confirm_key);
                } else {
                    app.update();
                }
                if tick % 3 == 0 {
                    review_northstar_presented_frame(&app, &format!("title-to-menu-{tick:03}"));
                }
            }
        } else {
            press_key_for_runtime_hotkey_app(&mut app, KeyCode::Enter);
            northstar_wait(&mut app, 64);
        }
        assert!(
            app.world()
                .resource::<BevyRuntimeShell>()
                .title_menu
                .as_ref()
                .is_some_and(visible_title_main_menu_ready)
        );
    }
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK and GEOTHITE_REDUCED_MOTION=1"]
fn northstar_reduced_motion_starts_at_still_title() {
    assert!(
        northstar_opening::prefers_reduced_motion(),
        "set GEOTHITE_REDUCED_MOTION=1"
    );
    let (root, runtime) = northstar_opening_test_runtime();
    let shell = initialize_bevy_runtime_shell(
        root,
        runtime.clone(),
        BevyShellStart::Title {
            spawn_identifier: runtime.title_new_game_spawn_identifier().expect("spawn"),
            save_path: None,
        },
        BevyShellConfig::default(),
    )
    .expect("reduced-motion opening shell");
    assert!(shell.splash_screen.is_none() && shell.intro_screen.is_none());
    assert!(
        shell
            .audio_source_cache
            .keys()
            .all(|key| key.audio_id != KEEPSAKES_OPENING_MUSIC),
        "a still title should not synthesize an unused score"
    );
    let mut app = integrated_shell_test_app(shell);
    app.update();
    let first = {
        let art = app.world().resource::<RenderedTilesetArt>();
        let frame = art
            .intro_presented_surface
            .as_ref()
            .expect("still title surface");
        app.world()
            .resource::<Assets<Image>>()
            .get(&frame.handle)
            .expect("native title")
            .data
            .clone()
    };
    {
        let shell = app.world().resource::<BevyRuntimeShell>();
        let mut art =
            northstar_opening_art::Art::load(&shell.asset_root, northstar_volume::View::Modeled)
                .expect("completed native title artwork");
        let mut images = Assets::<Image>::default();
        let completed = northstar_opening::Opening {
            frame: northstar_opening::REVEAL_FRAMES,
            reduced_motion: false,
        };
        let frame = art.render(&completed, &mut images);
        assert_eq!(
            images.get(&frame.handle).expect("completed title").data,
            first,
            "reduced motion starts with the completed composition"
        );
    }
    northstar_wait(&mut app, 128);
    let art = app.world().resource::<RenderedTilesetArt>();
    let frame = art
        .intro_presented_surface
        .as_ref()
        .expect("still title surface");
    assert_eq!(
        app.world()
            .resource::<Assets<Image>>()
            .get(&frame.handle)
            .expect("native title")
            .data,
        first
    );
    assert_eq!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .title_menu
            .as_ref()
            .expect("title")
            .northstar_opening
            .as_ref()
            .expect("title animation")
            .frame,
        0
    );
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::Enter);
    northstar_wait(&mut app, 64);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(
        shell
            .title_menu
            .as_ref()
            .is_some_and(visible_title_main_menu_ready)
    );
    assert_eq!(shell.last_error, None);
    let menu = northstar_lcd_pixels(&app).to_vec();
    let title = first.expect("original still title");
    assert_eq!(menu[..92 * 640], title[..92 * 640]);
    assert_ne!(menu[129 * 640..], title[129 * 640..]);
    northstar_wait(&mut app, 32);
    assert!(menu == northstar_lcd_pixels(&app));
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
    northstar_wait(&mut app, 32);
    assert!(
        title == northstar_lcd_pixels(&app),
        "B restores the full still title"
    );
}
