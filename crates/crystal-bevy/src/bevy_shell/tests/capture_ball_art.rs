#[test]
fn capture_ball_art_survives_shared_cache_and_split_shells() -> Result<()> {
    let mut shell = route36_battle_shell_for_render_regression();
    shell.visible_battle_transition = None;
    shell.visible_battle_sliding_intro = None;
    shell.battle_entry_messages_remaining = 0;
    shell.battle_player_send_out_pending = false;
    shell.battle_enemy_send_out_pending = false;
    shell.battle_messages.clear();
    shell.battle_message_scenes.clear();
    let snapshot = shell.shell.snapshot()?;
    let rules = &snapshot.battle_rules.capture_rules;
    let mut app = battle_render_regression_app(shell);
    let mut closed = std::collections::HashSet::new();
    let mut smoke = std::collections::HashSet::new();
    let balls = rules
        .ball_rules
        .keys()
        .map(String::as_str)
        .chain(
            crate::core::battle::capture::NORTHSTAR_BALLS
                .into_iter()
                .map(|(id, _)| id),
        )
        .chain(
            crate::core::battle::capture::SPECIALTY_BALLS
                .into_iter()
                .map(|ball| ball.id),
        );
    for ball in balls {
        let mut capture = capture_clock_fixture(ball, true, 4);
        for tick in [0, capture.opening_lid_frame(), capture.initial_poof_frame()] {
            capture.frame = tick;
            {
                let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
                shell.visible_capture_animation = Some(capture.clone());
                mark_runtime_presentation_dirty(&mut shell);
            }
            app.update();
            let world = app.world_mut();
            assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
            if matches!(ball, "STORM_BALL" | "MASTER_BALL") {
                save_live_battle_canvas_for_test(world, &format!("{ball}-{tick}.png"));
            }
            let mut objects =
                world.query_filtered::<(&Sprite, &Transform), With<BattleSourceObjectMarker>>();
            if tick != 0 {
                let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
                for (sprite, pose) in objects.iter(world) {
                    let center = (PLAYFIELD_TOP - pose.translation.y) / scale;
                    let size = sprite.custom_size.expect("capture bounds") / scale;
                    assert!(
                        center + size.y * 0.5 <= 56.0,
                        "{ball} at {tick} overlaps name, center {center}, size {size:?}"
                    );
                    if size.x > 16.0 {
                        assert_eq!(center, 32.0, "puff between the open halves");
                    }
                }
            }
            let images = world.resource::<Assets<Image>>();
            let textures = objects
                .iter(world)
                .map(|(sprite, _)| images.get(&sprite.image).expect("capture texture"))
                .collect::<Vec<_>>();
            if tick == 0 {
                let image = textures.first().expect("thrown ball");
                assert_eq!((image.width(), image.height()), (16, 16));
                assert!(closed.insert(image.data.clone()), "{ball} reused a shell");
            } else if tick == capture.opening_lid_frame() {
                assert_eq!(textures.len(), 2);
                for half in textures {
                    assert_eq!((half.width(), half.height()), (16, 8));
                    assert!(half.data.as_ref().expect("pixels").iter().any(|&v| v != 0));
                }
            } else {
                let poof = textures.iter().find(|img| img.width() > 16).expect("smoke");
                assert!(smoke.insert(poof.data.clone()), "{ball} reused a poof");
            }
        }
    }
    assert_eq!(closed.len(), 23);
    assert_eq!(smoke.len(), 23);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PACK"]
fn northstar_ball_art_follows_pack_selection_and_captured_partner() -> Result<()> {
    use crate::core::battle::turn::BattleSide;

    let mut c = keepsakes_tactics::regional_fight(std::env::var("CRYSTAL_BATTLES_PACK")?.into())?;
    let data = c.shell.runtime.data();
    let state = c.shell.shell.session_mut().state_mut();
    let ids = [
        "POKE_BALL",
        "GREAT_BALL",
        "FROST_BALL",
        "MARSH_BALL",
        "STORM_BALL",
    ];
    for id in ids {
        assert!(
            state
                .bag
                .add_item(&data.items[id], 12)
                .expect("fixture ball")
        );
    }
    let partner = state.storage.party.pokemon[0].as_mut().expect("partner");
    partner.capture_ball_id = Some("FROST_BALL".into());
    partner.item = Some("BERRY".into());
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.press(GameButton::B)?;
    let snapshot = c.shell.shell.snapshot()?;
    assert_eq!(
        capture_art::send_out_ball(&snapshot, BattleSide::Player),
        "FROST_BALL"
    );
    assert_eq!(
        capture_art::send_out_ball(&snapshot, BattleSide::Enemy),
        "POKE_BALL"
    );
    let items = ids.map(|id| (id.to_owned(), 12));
    let mut images = Assets::<Image>::default();
    let partner = &snapshot.party.slots[0].pokemon;
    let stats = visible_stats_screen_entries(&snapshot, &c.shell, partner, 1)?;
    assert!(stats.iter().any(|entry| entry == "CAUGHT IN FROST BALL"));
    let summary = load_source_stats_frame(&snapshot, &c.shell, partner, 1, &mut images)?;
    let pixels = images
        .get(&summary.handle)
        .expect("summary")
        .data
        .as_deref()
        .expect("summary RGBA");
    let pixel = (44 * 160 + 71) * 4;
    assert_eq!(
        &pixels[pixel..pixel + 4],
        &ball_art::shell_pixel("FROST_BALL", 8, 4)
    );
    let mut panels = std::collections::HashSet::new();
    for (i, ball) in ids.iter().enumerate() {
        let panel = minnesota_battle::pack::render(
            &snapshot,
            &c.shell,
            &FieldPackPocket::Balls,
            &items,
            i,
            0,
            minnesota_battle::pack::Mode::Battle(None),
        )?;
        let preview: Vec<_> = panel
            .pixels
            .as_chunks::<{ 160 * 4 }>()
            .0
            .iter()
            .skip(25)
            .take(23)
            .flat_map(|row| row[9 * 4..32 * 4].iter().copied())
            .collect();
        assert!(panels.insert(preview), "{ball} preview did not change");
        let classic = load_visible_field_pack_frame(
            &snapshot,
            &c.shell,
            &FieldPackPocket::Balls,
            &items,
            i,
            0,
            snapshot.item_description(ball).expect("item description"),
            &mut images,
        )?;
        if i == 4
            && let Some(dir) = std::env::var_os("POKEGEAR_PC_RENDER_DIR")
        {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir)?;
            let field = images
                .get(&classic.handle)
                .expect("Pack")
                .data
                .as_deref()
                .expect("RGBA");
            for (name, rgba) in [("field", field), ("battle", panel.pixels.as_slice())] {
                let view = image::RgbaImage::from_raw(160, 144, rgba.to_vec()).expect("Pack size");
                image::imageops::resize(&view, 640, 576, image::imageops::FilterType::Nearest)
                    .save(dir.join(format!("balls-{name}.png")))?;
            }
        }
    }
    // Reach USE through the actual Balls pocket, including the three new IDs.
    for button in [GameButton::Down, GameButton::A, GameButton::Right] {
        c.press(button)?;
    }
    let menu = c.shell.shell.snapshot()?;
    let ball_ids = carried_ball_item_ids(&menu);
    let index = ball_ids
        .iter()
        .position(|id| id == "STORM_BALL")
        .expect("Storm Ball");
    for _ in 0..index {
        c.press(GameButton::Down)?;
    }
    c.press(GameButton::A)?;
    assert!(c.shell.field_pack_action_cursor.is_some());
    c.press(GameButton::A)?;
    let captured = c
        .shell
        .visible_capture_animation
        .as_ref()
        .expect("capture action");
    assert_eq!(captured.ball_id, "STORM_BALL");
    assert_eq!(
        carried_item_quantity(&c.shell.shell.snapshot()?, "STORM_BALL"),
        Some(11)
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PACK"]
fn northstar_ball_art_uses_the_partner_ball_for_send_out() -> Result<()> {
    use crate::core::battle::turn::BattleSide;

    let mut c = keepsakes_tactics::regional_fight(std::env::var("CRYSTAL_BATTLES_PACK")?.into())?;
    let state = c.shell.shell.session_mut().state_mut();
    let partner = state.storage.party.pokemon[0].as_mut().expect("partner");
    partner.capture_ball_id = Some("FROST_BALL".into());
    partner.item = Some("BERRY".into());
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.press(GameButton::B)?;
    c.shell.visible_send_out_animation = Some(VisibleSendOutAnimation {
        side: BattleSide::Player,
        frame: 5,
        shiny: false,
    });
    let mut app = battle_render_regression_app(c.shell);
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
    save_live_battle_canvas_for_test(world, "frost-send-out.png");
    let frames = &world
        .resource::<RenderedTilesetArt>()
        .battle_send_out_poof_cache["FROST_BALL"];
    let image = world
        .resource::<Assets<Image>>()
        .get(&frames[1].handle)
        .expect("puff");
    let palette = ball_art::smoke_palette("FROST_BALL", [[255; 4]; 4]);
    let (pixels, _) = image.data.as_deref().expect("RGBA").as_chunks::<4>();
    assert!(pixels.iter().any(|p| p[3] != 0));
    assert!(pixels.iter().all(|p| p[3] == 0 || palette.contains(p)));
    Ok(())
}
