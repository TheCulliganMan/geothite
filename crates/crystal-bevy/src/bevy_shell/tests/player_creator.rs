#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Minnesota stock lead sheets"]
fn legacy_leads_use_their_field_design_on_the_card_and_in_battle() -> Result<()> {
    use crystal_core::player_appearance::PlayerAppearance;

    let (_, runtime) = winona::load();
    let root = runtime.materialize_runtime_files()?;
    let spawn = runtime.title_new_game_spawn_identifier()?;
    let shell = RuntimeGameShell::new_game_at_runtime_tile(
        root.clone(),
        runtime,
        spawn,
        "MnWinonaFieldStation",
        4,
        2,
    )?;
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let info = VisibleTrainerCardPage::Info;
    for (gender, classic) in [
        (PLAYER_GENDER_MALE, "battle-player:chris_back"),
        (PLAYER_GENDER_FEMALE, "battle-player:kris_back"),
    ] {
        let female = gender == PLAYER_GENDER_FEMALE;
        let lead = PlayerAppearance::field_lead(female);
        let mut snapshot = shell.snapshot()?;
        snapshot.trainer.player_gender = gender;
        snapshot.trainer.player_appearance = None;
        let id = player_creator::battle_id(&mut art, &root, &mut images, &snapshot);
        assert_eq!(id, player_creator::BACK);
        let frame = northstar_cast::battle_frame(&mut art, &root, id, &mut images)?;
        assert_eq!(
            images
                .get(&frame.handle)
                .context("lead back")?
                .data
                .as_deref(),
            Some(lead.back_portrait().as_slice()),
        );
        let slide = battle_sliding_intro_art(&mut art, &root, &mut images, id)?;
        let silhouette = images
            .get(&slide.handle)
            .context("lead silhouette")?
            .data
            .as_deref()
            .context("silhouette pixels")?;
        assert!(
            silhouette
                .iter()
                .skip(3)
                .step_by(4)
                .eq(lead.back_portrait().iter().skip(3).step_by(4))
        );
        let front = art.northstar_field.snapshot_portrait(
            &root,
            &snapshot,
            northstar_field::Portrait::Front,
        );
        assert_eq!(front, Some(lead));
        let id = player_creator::portrait_id(&mut art, &mut images, front, female, false);
        let frame = &art.intro_cache[&IntroArtKey {
            asset_id: id.into(),
        }];
        assert_eq!(
            images
                .get(&frame.handle)
                .context("lead front")?
                .data
                .as_deref(),
            Some(lead.portrait().as_slice()),
        );
        let card = load_trainer_card_frame(&root, &snapshot, info, 0, true, &mut images)?;
        let expected = player_creator::card(&root, &snapshot, lead, true)?;
        assert_eq!(
            images.get(&card.handle).context("lead card")?.data.as_ref(),
            Some(&expected),
        );
        assert_eq!(snapshot.trainer.player_appearance, None);
        let key = trainer_card_art_key(&snapshot, info, true, 0);
        snapshot.overworld.map_name = "NewBarkTown".into();
        assert_ne!(key, trainer_card_art_key(&snapshot, info, true, 0));
        assert_eq!(
            player_creator::battle_id(&mut art, &root, &mut images, &snapshot),
            classic,
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK pointing to a local Northstar pack"]
fn northstar_player_creator_preview_commit_cancel_and_restore() -> Result<()> {
    let (root, runtime) = northstar_opening_test_runtime();
    // Isolate the native new-game prompt without starting or playing the campaign.
    let mut shell = initialize_bevy_runtime_shell(
        root.clone(),
        runtime.clone(),
        BevyShellStart::Title {
            spawn_identifier: runtime.title_new_game_spawn_identifier()?,
            save_path: None,
        },
        BevyShellConfig::default(),
    )?;
    shell.title_menu = None;
    shell.intro_screen = None;
    shell.intro_display_screen = None;
    shell.splash_screen = None;
    shell.new_game_pre_overworld = true;
    open_visible_gender_selection(&mut shell)?;
    let mut app = menu_render_test_app(shell);
    for _ in 0..=VISIBLE_GENDER_FADE_IN_FRAMES {
        app.update();
    }
    save_live_menu_lcd_for_test(app.world_mut(), "player-base.png");
    for key in [
        KeyCode::ArrowRight,
        KeyCode::ArrowDown,
        KeyCode::ArrowRight,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
    ] {
        press_key_for_runtime_hotkey_app(&mut app, key);
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    let prompt = shell
        .pending_gender_selection
        .as_ref()
        .expect("design open");
    let body = prompt.designer.expect("Northstar design").appearance;
    assert_eq!(body.skin, 4);
    assert_eq!(body.hair_style, 3);
    assert_eq!(body.headwear, 2);
    assert_eq!(shell.shell.session().state().player_appearance, None);
    assert!(format_gender_dialog(shell).contains("> HAIR  CROP"));
    let trainer_id = shell.shell.session().state().player_id;
    let surface = retained_fullscreen_surface(app.world_mut());
    save_live_menu_lcd_for_test(app.world_mut(), "player-editor.png");
    // Exercise all four pages through the actual controls, including the
    // magnified face, back portrait, outfit preview and code entry.
    for row in 3..=18 {
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::ArrowDown);
        press_key_for_runtime_hotkey_app(&mut app, KeyCode::ArrowRight);
        save_live_menu_lcd_for_test(app.world_mut(), &format!("player-row-{row:02}.png"));
    }
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::Enter);
    save_live_menu_lcd_for_test(app.world_mut(), "player-tools.png");
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    save_live_menu_lcd_for_test(app.world_mut(), "player-code.png");
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::Enter);
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
    let draft = app
        .world()
        .resource::<BevyRuntimeShell>()
        .pending_gender_selection
        .as_ref()
        .and_then(|p| p.designer)
        .expect("edited design");
    let expected = draft.appearance;
    assert_eq!(expected.glasses, 1);
    assert_eq!(expected.jacket, 4);
    assert_eq!(expected.emblem, 1);
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(shell.pending_name_input.is_some(), "{:?}", shell.last_error);
    assert!(shell.pending_oak_intro.is_none() && shell.pending_name_choice.is_none());
    assert_eq!(retained_fullscreen_surface(app.world_mut()), surface);
    let pixels = app
        .world()
        .resource::<Assets<Image>>()
        .get(&surface.texture)
        .expect("name page")
        .data
        .as_deref()
        .expect("LCD pixels");
    for (i, pixel) in expected.portrait().as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            let offset = ((19 + i / 48) * 160 + 8 + i % 48) * 4;
            assert_eq!(
                &pixels[offset..offset + 4],
                pixel,
                "created portrait pixel {i}"
            );
        }
    }
    // Empty END must not silently choose a stock trainer. Back restores the
    // exact row and edits, including the base, without committing a draft.
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::Enter);
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    save_live_menu_lcd_for_test(app.world_mut(), "player-name-required.png");
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        shell
            .pending_gender_selection
            .as_ref()
            .and_then(|p| p.designer),
        Some(draft)
    );
    assert!(shell.shell.session().state().player_name.is_empty());
    assert_eq!(shell.shell.session().state().player_appearance, None);
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    type_northstar_trainer_name(&mut app);
    save_live_menu_lcd_for_test(app.world_mut(), "player-name.png");
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(shell.pending_oak_intro.is_some(), "{:?}", shell.last_error);
    assert_eq!(
        shell.shell.session().state().player_appearance,
        Some(expected)
    );
    assert_eq!(
        shell.shell.session().state().player_gender,
        PLAYER_GENDER_FEMALE
    );
    assert_eq!(shell.shell.session().state().player_id, trainer_id);
    assert_eq!(shell.shell.session().state().player_name, "Ari");
    let mut images = Assets::<Image>::default();
    let mut art = RenderedTilesetArt::default();
    let mut greeting = false;
    let mut showcase = false;
    let mut send_off = false;
    for _ in 0..1200 {
        // No audio device is installed in this isolated renderer.
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        if shell
            .pending_oak_intro
            .as_ref()
            .is_some_and(|intro| intro.wooper_cry_queued)
        {
            shell
                .pending_audio
                .retain(|command| matches!(command.kind, ModpackAudioKind::Music));
            shell.active_transient_kind = None;
            shell.transient_audio_playing = false;
        }
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        assert!(shell.pending_name_input.is_none() && shell.pending_name_choice.is_none());
        let Some(intro) = &shell.pending_oak_intro else {
            break;
        };
        assert!(
            !intro
                .current_text
                .to_ascii_lowercase()
                .contains("your name")
        );
        if intro.waiting_for_input {
            let page = intro.current_text.as_str();
            assert!(
                page.lines().count() <= 2 && page.lines().all(|line| line.chars().count() <= 18)
            );
            let scene = match intro.current_sprite.as_deref() {
                Some("battle-trainer:mn_prof_tamarack") if page.contains("Ari") => {
                    greeting = true;
                    Some("greeting")
                }
                Some("JIGLET") if !showcase => {
                    showcase = true;
                    Some("showcase")
                }
                Some("PLAYER") if page.contains("Ari") => {
                    send_off = true;
                    let art = app.world().resource::<RenderedTilesetArt>();
                    assert_eq!(art.player_portrait_design, Some(expected));
                    Some("departure")
                }
                _ => None,
            };
            if let Some(scene) = scene {
                let trainer = shell.shell.snapshot()?.trainer;
                for (modeled, view) in [(false, "classic"), (true, "modeled")] {
                    art.portraits.enabled = modeled;
                    let frame = load_oak_intro_screen_frame(
                        &shell.asset_root,
                        intro,
                        &trainer,
                        &mut art,
                        &mut images,
                    )?;
                    review_northstar_frame(&images, &frame, &format!("{scene}-{view}"));
                }
            }
            press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
        } else {
            app.update();
        }
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(greeting && showcase && send_off);
    assert!(!shell.new_game_pre_overworld && shell.pending_oak_intro.is_none());
    let arrived = shell.shell.snapshot()?;
    assert_eq!(arrived.overworld.map_name, "MnWinonaHome2F");
    assert_eq!(arrived.trainer.player_name, "Ari");
    assert_eq!(arrived.trainer.player_id, trainer_id);
    assert_eq!(arrived.trainer.player_appearance, Some(expected));
    let card = load_trainer_card_frame(
        &shell.asset_root,
        &arrived,
        VisibleTrainerCardPage::Info,
        0,
        true,
        &mut images,
    )?;
    review_northstar_frame(&images, &card, "player-card");
    if let Some(directory) = std::env::var_os("CRYSTAL_NORTHSTAR_REVIEW_DIR") {
        let path = PathBuf::from(directory).join("creator-arrival.crystalsave");
        app.world_mut()
            .resource_mut::<BevyRuntimeShell>()
            .shell
            .save(path)?;
    }
    drop(app);

    // An existing uncustomized trainer can edit through the actual card controls.
    let mut c = VisibleShellController::new_game(root.clone(), runtime.clone(), "FINN", None)?;
    c.shell.shell.set_player_appearance(None)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    let before = c.snapshot()?.trainer;
    c.press(GameButton::Start)?;
    let snapshot = c.snapshot()?;
    let options = visible_start_menu_options(&c.shell, &snapshot);
    let index = options
        .iter()
        .position(|o| *o == StartMenuOption::TrainerCard)
        .expect("card");
    for _ in 0..index {
        c.press(GameButton::Down)?;
    }
    c.press(GameButton::A)?;
    assert!(player_creator::can_open(&c.shell));
    for key in [GameButton::Select, GameButton::Right, GameButton::B] {
        c.press(key)?;
    }
    assert_eq!(c.snapshot()?.trainer.player_appearance, None);
    assert!(player_creator::can_open(&c.shell));
    for key in [GameButton::Select, GameButton::Select, GameButton::Right] {
        c.press(key)?;
    }
    // Enter a known cross-platform code using the same controls as a player.
    c.press(GameButton::Start)?;
    c.press(GameButton::A)?;
    let mut cursor = 0;
    for symbol in b"92N4S2V4YKWS" {
        let target = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ"
            .iter()
            .position(|c| c == symbol)
            .expect("valid code symbol");
        for _ in 0..(target / 8 + 4 - cursor / 8) % 4 {
            c.press(GameButton::Down)?;
        }
        for _ in 0..(target % 8 + 8 - cursor % 8) % 8 {
            c.press(GameButton::Right)?;
        }
        c.press(GameButton::A)?;
        cursor = target;
    }
    let VisibleTrainerCardPage::Designer(design) = c.shell.trainer_card_page else {
        panic!("editor must own input");
    };
    for i in 0..18 {
        assert_eq!(design.appearance.value(i), 1);
    }
    assert_eq!(c.snapshot()?.trainer.player_appearance, None);
    c.press(GameButton::A)?;
    let snapshot = c.snapshot()?;
    assert_eq!(snapshot.trainer.player_name, before.player_name);
    assert_eq!(snapshot.trainer.player_id, before.player_id);
    assert_eq!(snapshot.trainer.player_gender, before.player_gender);
    assert_eq!(snapshot.trainer.player_appearance, Some(design.appearance));
    assert_eq!(
        player_creator::card(&c.shell.asset_root, &snapshot, design.appearance, true)?.len(),
        160 * 144 * 4
    );
    c.press(GameButton::B)?;
    c.press(GameButton::B)?;
    let path = std::env::temp_dir().join(format!("player-{}.crystalsave", uuid::Uuid::new_v4()));
    c.save(&path)?;
    let restored = VisibleShellController::load_save(root, runtime, path.clone(), None);
    std::fs::remove_file(&path)?;
    let backup = path.with_extension("crystalsave.bak");
    if backup.exists() {
        std::fs::remove_file(backup)?;
    }
    assert_eq!(
        restored?.snapshot()?.trainer.player_appearance,
        Some(design.appearance)
    );
    Ok(())
}

// Type a mixed-case name using the live keyboard, including one correction.
// Leave the cursor on END so callers can inspect the last editable frame.
fn type_northstar_trainer_name(app: &mut App) {
    for key in [
        KeyCode::KeyZ,
        KeyCode::KeyZ,
        KeyCode::KeyX,
        KeyCode::ShiftRight,
        KeyCode::ArrowLeft,
        KeyCode::ArrowDown,
        KeyCode::KeyZ,
        KeyCode::ArrowUp,
        KeyCode::KeyZ,
        KeyCode::Enter,
    ] {
        press_key_for_runtime_hotkey_app(app, key);
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    let input = shell.pending_name_input.as_ref().expect("name page");
    assert_eq!(input.value, "Ari");
    assert_eq!(input.cursor_row, visible_name_input_bottom_row_index());
    assert_eq!(visible_name_input_bottom_group(input.cursor_column), 3);
}
