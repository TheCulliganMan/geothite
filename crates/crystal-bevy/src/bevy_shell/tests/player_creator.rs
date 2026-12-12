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
    app.update();
    app.update();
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
    let expected = prompt.designer.expect("Northstar design").appearance;
    assert_eq!(expected.skin, 4);
    assert_eq!(expected.hair_style, 3);
    assert_eq!(expected.headwear, 2);
    assert_eq!(shell.shell.session().state().player_appearance, None);
    assert!(format_gender_dialog(shell).contains("> HAIR  CROP"));
    save_live_menu_lcd_for_test(app.world_mut(), "player-editor.png");
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    for _ in 0..90 {
        if app
            .world()
            .resource::<BevyRuntimeShell>()
            .pending_gender_selection
            .is_none()
        {
            break;
        }
        app.update();
    }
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
        player_creator::card(&snapshot, design.appearance, true)?.len(),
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
