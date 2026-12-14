#[test]
fn battle_sliding_intro_uses_asm_bg_and_oam_steps() {
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    assert_eq!(
        battle_sliding_intro_offsets(0),
        (142.0 * scale, -144.0 * scale)
    );
    assert_eq!(
        battle_sliding_intro_offsets(36),
        (70.0 * scale, -72.0 * scale)
    );
    assert_eq!(battle_sliding_intro_offsets(71), (0.0, -2.0 * scale));
    assert_eq!(battle_sliding_intro_offsets(72), (0.0, 0.0));
}

#[test]
fn battle_sliding_intro_owns_73_frames_without_dismissing_narration() {
    let mut shell = route36_battle_shell_for_render_regression();
    let transition = shell.visible_battle_transition.as_mut().unwrap();
    transition.frame = visible_battle_transition_total_frames(transition) - 1;
    advance_visible_battle_transition(&mut shell);
    let messages = shell.battle_messages.clone();
    for frame in 0..73 {
        assert_eq!(shell.visible_battle_sliding_intro, Some(frame));
        assert!(visible_noninteractive_battle_animation_owns_input(&shell));
        // The slide only changes LCD overrides, not the VBlank handler.
        assert!(!visible_special_vblank_handler_active(&shell));
        press_visible_a_button(&mut shell).expect("A during intro is ignored");
        assert_eq!(shell.battle_messages, messages);
        advance_visible_battle_sliding_intro(&mut shell);
    }
    assert_eq!(shell.visible_battle_sliding_intro, None);
    // A wild/static encounter keeps ownership for its frontpic animation;
    // the encounter text has not been dismissed or begun revealing.
    assert!(visible_noninteractive_battle_animation_owns_input(&shell));
    assert!(visible_wild_entrance_animation_active(&shell));
    assert_eq!(shell.battle_messages, messages);
    assert!(shell.battle_text_reveal.is_none());
}

#[test]
fn battle_sliding_intro_renders_trainer_and_wild_without_hud_or_cry() {
    for kind in ["wild", "static", "trainer", "tutorial"] {
        let mut shell = route36_battle_shell_for_render_regression();
        shell.visible_battle_transition = None;
        shell.visible_battle_sliding_intro = Some(36);
        shell.pending_audio.clear();
        if kind == "wild" {
            Arc::make_mut(shell.battle_message_scene.as_mut().unwrap()).battle
                .as_mut()
                .unwrap()
                .kind = RuntimeBattleKind::Wild {
                map_name: "Route36".into(),
                battle_music: String::new(),
            };
        } else if kind == "tutorial" {
            Arc::make_mut(shell.battle_message_scene.as_mut().unwrap()).battle
                .as_mut()
                .unwrap()
                .battle_type = "BATTLETYPE_TUTORIAL".into();
        } else if kind == "trainer" {
            let scene = Arc::make_mut(shell.battle_message_scene.as_mut().unwrap());
            scene.battle.as_mut().unwrap().kind = RuntimeBattleKind::Trainer {
                trainer_class: "BUG_CATCHER".into(),
                trainer_id: "WADE1".into(),
                trainer_name: "WADE".into(),
                event_flag: String::new(),
                seen_text: String::new(),
                win_text: String::new(),
                loss_text: String::new(),
                callback: String::new(),
                source_script: String::new(),
                reward: 0,
                encounter_music: String::new(),
                ai_move_flags: 0,
                ai_item_switch_flags: 0,
                ai_layers: vec![],
            };
            shell.battle_entry_messages_remaining = 3;
        }
        let mut app = battle_render_regression_app(shell);
        app.add_systems(Update, queue_battle_intro_cry);
        app.update();
        let world = app.world_mut();
        let shell = world.resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
        assert!(shell.pending_audio.is_empty());
        assert!(shell.last_battle_cry_key.is_none());
        let mut hud = world.query_filtered::<Entity, With<BattleHudMarker>>();
        assert_eq!(hud.iter(world).count(), 0);
        let mut battlers =
            world.query_filtered::<(&Transform, &Sprite), With<BattleBattlerMarker>>();
        let pics: Vec<_> = battlers.iter(world).collect();
        assert_eq!(pics.len(), 2);
        for (transform, sprite) in pics {
            let width = sprite.custom_size.unwrap().x;
            assert!(transform.translation.x - width * 0.5 >= PLAYFIELD_LEFT);
            assert!(transform.translation.x + width * 0.5 <= PLAYFIELD_LEFT + PLAYFIELD_WIDTH);
        }
        save_live_battle_canvas_for_test(world, &format!("intro-{kind}-36.png"));
        let image_count = world.resource::<Assets<Image>>().len();
        {
            let mut shell = world.resource_mut::<BevyRuntimeShell>();
            shell.visible_battle_sliding_intro = Some(72);
            mark_runtime_snapshot_dirty(&mut shell);
        }
        app.update();
        save_live_battle_canvas_for_test(app.world_mut(), &format!("intro-{kind}-72.png"));
        assert_eq!(
            app.world().resource::<Assets<Image>>().len(),
            image_count,
            "intro frames reuse their palette-converted textures"
        );
    }
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_battle_intro_waits_for_the_first_printed_glyph() -> anyhow::Result<()> {
    let path = std::env::var("CRYSTAL_KEEPSAKES_PACK")?;
    let mut shell = keepsakes_tactics::regional_fight(path.into())?.shell;
    prepare_visible_battle_entry(&mut shell)?;
    let transition = shell.visible_battle_transition.as_mut().expect("transition");
    transition.frame = visible_battle_transition_total_frames(transition) - 1;
    advance_visible_battle_transition(&mut shell);
    let messages = shell.battle_messages.clone();
    let mut app = battle_render_regression_app(shell);
    let clean_entrance = |app: &mut App, name: &str| {
        app.update();
        let world = app.world_mut();
        let shell = world.resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
        assert_eq!(shell.battle_messages, messages);
        let initial_flash = shell.visible_send_out_animation.as_ref().is_some_and(|effect| {
            effect.shiny && effect.frame == VisibleSendOutAnimation::NORMAL_FRAMES
        });
        // Sprite rows and HUD patches also use BattleCommandMarker. Compare
        // the actual composited window area against the untouched scenery.
        let lcd = render_live_battle_canvas_for_test(world, name);
        save_live_battle_canvas_for_test(world, name);
        let art = world.resource::<RenderedTilesetArt>();
        let scene = art.battle_panels.canvas.as_ref().expect("regional scenery");
        let image = world.resource::<Assets<Image>>().get(scene).expect("canvas");
        let pixels = image.data.as_deref().expect("CPU pixels");
        let lower = &pixels[160 * 96 * 4..];
        assert_eq!(lower.len(), 160 * 48 * 4);
        assert!(lower.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
        let scale = lcd.width() / 160;
        for (i, pixel) in lower.as_chunks::<4>().0.iter().enumerate() {
            let x = i as u32 % 160;
            let y = 96 + i as u32 / 160;
            let mut expected = image::Rgba(*pixel);
            if initial_flash {
                image::Pixel::blend(&mut expected, &image::Rgba([255, 255, 255, 96]));
            }
            assert_eq!(*lcd.get_pixel(scale * x, scale * y), expected, "{name} at {x},{y}");
        }
    };
    clean_entrance(&mut app, "northstar-intro-start.png");
    for frame in 1..=BATTLE_SLIDING_INTRO_FRAMES {
        advance_visible_battle_sliding_intro(&mut app.world_mut().resource_mut::<BevyRuntimeShell>());
        if frame == 36 {
            clean_entrance(&mut app, "northstar-intro-slide.png");
        }
    }
    assert!(visible_wild_entrance_animation_active(app.world().resource::<BevyRuntimeShell>()));
    // The regional fixture's opponent is shiny. Its opening flash is full
    // screen, then sparkles play before the normal front picture animates.
    clean_entrance(&mut app, "northstar-intro-flash.png");
    for frame in 1..=VisibleSendOutAnimation::SHINY_FRAMES {
        advance_visible_battle_animation_frame(&mut app.world_mut().resource_mut::<BevyRuntimeShell>())?;
        if frame == 16 {
            clean_entrance(&mut app, "northstar-intro-sparkles.png");
        }
    }
    assert!(app.world().resource::<BevyRuntimeShell>().visible_frontpic_animation.is_some());
    clean_entrance(&mut app, "northstar-intro-frontpic.png");
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        for _ in 0..512 {
            if shell.visible_frontpic_animation.is_none() {
                break;
            }
            advance_visible_frontpic_animation(&mut shell)?;
        }
        assert!(!visible_wild_entrance_animation_active(&shell));
    }
    clean_entrance(&mut app, "northstar-intro-arrived.png");
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        let snapshot = shell.shell.snapshot()?;
        assert!(advance_visible_battle_text_reveal(&mut shell, &snapshot, false));
        mark_runtime_presentation_dirty(&mut shell);
    }
    app.update();
    let world = app.world_mut();
    let art = world.resource::<RenderedTilesetArt>();
    let panel = art.battle_panels.command.clone().expect("Northstar narration");
    let mut commands = world.query_filtered::<&Sprite, With<BattleCommandMarker>>();
    assert!(commands.iter(world).any(|sprite| sprite.image == panel));
    save_live_battle_canvas_for_test(world, "northstar-intro-narration.png");
    Ok(())
}

#[test]
fn battle_sliding_intro_art_uses_source_blackout_palette() {
    let shell = route36_battle_shell_for_render_regression();
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let palette = load_named_predef_palette(&shell.asset_root, "PREDEFPAL_BLACKOUT").unwrap();
    for asset in [
        "battle-player:chris_back",
        "battle-player:kris_back",
        "battle-player:dude",
        "battle-trainer:bug_catcher",
        "pokemon:sudowoodo",
    ] {
        let frame =
            battle_sliding_intro_art(&mut art, &shell.asset_root, &mut images, asset).unwrap();
        let image = images.get(&frame.handle).unwrap();
        assert!(image.data.as_ref().expect("CPU image pixels").chunks_exact(4).any(|p| p[3] != 0));
        assert!(
            image
                .data.as_ref().expect("CPU image pixels")
                .chunks_exact(4)
                .filter(|p| p[3] != 0)
                .all(|p| palette.iter().any(|colour| p[..3] == colour[..]))
        );
    }
}

#[test]
fn battle_sliding_intro_clips_first_frame_at_lcd_edges() {
    let mut app = App::new();
    app.add_systems(Update, |mut commands: Commands| {
        let enemy = SpriteFrame {
            handle: Handle::default(),
            size: Vec2::splat(56.0),
        };
        let player = SpriteFrame {
            handle: Handle::default(),
            size: Vec2::splat(48.0),
        };
        spawn_battle_portrait(&mut commands, &enemy, Vec2::new(-48.0, 0.0), 3.0, None);
        spawn_battle_portrait(&mut commands, &player, Vec2::new(158.0, 48.0), 3.0, None);
    });
    app.update();
    let world = app.world_mut();
    let mut pics = world.query_filtered::<(&Sprite, &Transform), With<BattleBattlerMarker>>();
    let mut rects = pics
        .iter(world)
        .map(|(sprite, transform)| {
            let width = sprite.custom_size.unwrap().x;
            assert!(transform.translation.x - width * 0.5 >= PLAYFIELD_LEFT);
            assert!(transform.translation.x + width * 0.5 <= PLAYFIELD_LEFT + PLAYFIELD_WIDTH);
            sprite.rect.unwrap()
        })
        .collect::<Vec<_>>();
    rects.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
    assert_eq!(
        rects,
        vec![
            Rect::new(0.0, 0.0, 2.0, 48.0),
            Rect::new(48.0, 0.0, 56.0, 56.0)
        ]
    );
}

#[test]
fn trainer_exits_crop_both_portraits_until_the_last_column_leaves_the_lcd() {
    use crate::core::battle::turn::BattleSide;
    use bevy::ecs::world::CommandQueue;

    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let root = AssetRoot::new(".");
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    for (side, id, width, x, y) in [
        (BattleSide::Player, "player", 48.0, 16.0, 48.0),
        (BattleSide::Enemy, "opponent", 56.0, 96.0, 0.0),
    ] {
        art.intro_cache.insert(
            IntroArtKey {
                asset_id: id.into(),
            },
            SpriteFrame {
                handle: Handle::default(),
                size: Vec2::splat(width),
            },
        );
        let mut exit = VisibleTrainerExitAnimation {
            side,
            frame: 0,
            send_out_after: false,
        };
        for frame in 0..exit.total_frames() {
            exit.frame = frame;
            let mut world = World::new();
            let mut queue = CommandQueue::default();
            let left = PLAYFIELD_LEFT + x * scale + exit.x_offset();
            let top = PLAYFIELD_TOP - y * scale;
            spawn_battle_trainer_marker(
                &mut Commands::new(&mut queue, &world),
                &mut art,
                &root,
                &mut images,
                id,
                Vec3::new(left, top, 3.0),
            )
            .expect("cached trainer portrait");
            queue.apply(&mut world);

            let mut portraits =
                world.query_filtered::<(&Sprite, &Transform), With<BattlePortraitMarker>>();
            if frame >= 21 {
                assert_eq!(portraits.iter(&world).count(), 0, "{side:?} frame {frame}");
                continue;
            }
            let (sprite, transform) = portraits.single(&world).expect("partially visible trainer");
            let visible = width.min(f32::from(7 - frame / 3) * 8.0);
            let start = if side == BattleSide::Player {
                width - visible
            } else {
                0.0
            };
            assert_eq!(
                sprite.rect,
                Some(Rect::new(start, 0.0, start + visible, width))
            );
            let size = Vec2::new(visible, width) * scale;
            assert_eq!(sprite.custom_size, Some(size));
            assert_eq!(
                transform.translation.x,
                left.max(PLAYFIELD_LEFT) + size.x * 0.5
            );
            assert_eq!(transform.translation.y, top - size.y * 0.5);
        }
    }
}

#[test]
#[cfg(feature = "fullscreen-scaling")]
fn fullscreen_battle_clips_the_final_pass_and_restores_the_window() {
    use bevy::camera::{CameraOutputMode, ClearColorConfig};

    let mut app = App::new();
    app.add_systems(PostUpdate, sync_fullscreen_scaling);
    let window = app
        .world_mut()
        .spawn((Window::default(), bevy::window::PrimaryWindow))
        .id();
    let camera = app.world_mut().spawn((Camera2d, MainCameraMarker)).id();
    let camera_state = |app: &App| {
        let camera = app.world().get::<Camera>(camera).expect("main camera");
        camera
            .viewport
            .as_ref()
            .map(|v| (v.physical_position, v.physical_size))
    };
    app.update();
    assert_eq!(camera_state(&app).is_some(), DESKTOP_LCD);
    let canvas = app.world_mut().spawn(FixedBattleCanvasMarker).id();
    for (width, height, origin, size) in [
        (1920, 1080, (400, 36), (1120, 1008)),
        (321, 569, (0, 140), (320, 288)),
        (640, 576, (0, 0), (640, 576)),
    ] {
        app.world_mut()
            .get_mut::<Window>(window)
            .expect("window")
            .resolution = WindowResolution::new(width, height).with_scale_factor_override(1.0);
        app.update();
        assert_eq!(
            camera_state(&app),
            Some((UVec2::from(origin), UVec2::from(size)))
        );
        assert!(matches!(
            app.world().get::<Camera>(camera).expect("main camera").output_mode,
            CameraOutputMode::Write { clear_color: ClearColorConfig::Custom(color), .. }
                if color == Color::BLACK
        ));
    }
    #[cfg(feature = "voxel-view")]
    {
        use crystal_voxel_view::BattleViewStatus;
        app.init_resource::<BattleViewStatus>();
        app.world_mut().resource_mut::<BattleViewStatus>().active = true;
        app.update();
        assert_eq!(
            camera_state(&app),
            None,
            "modeled battle HUD spans the window"
        );
        app.world_mut().resource_mut::<BattleViewStatus>().active = false;
        app.update();
        assert!(camera_state(&app).is_some());
    }
    app.world_mut().despawn(canvas);
    app.update();
    if DESKTOP_LCD {
        assert_eq!(camera_state(&app), Some((UVec2::ZERO, UVec2::new(640, 576))));
        return;
    }
    assert_eq!(camera_state(&app), None);
    assert!(matches!(
        app.world()
            .get::<Camera>(camera)
            .expect("main camera")
            .output_mode,
        CameraOutputMode::Write {
            clear_color: ClearColorConfig::Default,
            ..
        }
    ));
}

#[test]
fn wild_shiny_entrance_sparkles_before_frontpic_and_releases_input() {
    for scene in [BattleScene::On, BattleScene::Off] {
        let mut shell = wild_shiny_entrance_shell_for_test(scene);
        let messages = shell.battle_messages.clone();
        begin_visible_wild_entrance_animation(&mut shell).unwrap();
        assert!(shell.visible_frontpic_animation.is_none());
        assert_eq!(shell.visible_send_out_animation.as_ref().unwrap().frame, VisibleSendOutAnimation::NORMAL_FRAMES);
        for _ in 0..VisibleSendOutAnimation::SHINY_FRAMES {
            assert!(visible_wild_entrance_animation_active(&shell));
            assert!(visible_noninteractive_battle_animation_owns_input(&shell));
            assert_eq!(shell.visible_send_out_animation.as_ref().unwrap().battler_scale(), 1.0);
            press_visible_a_button(&mut shell).unwrap();
            assert_eq!(shell.battle_messages, messages);
            advance_visible_battle_animation_frame(&mut shell).unwrap();
        }
        assert!(shell.visible_send_out_animation.is_none());
        assert_eq!(shell.pending_audio.iter().filter(|audio| audio.audio_id == "SFX_SHINE").count(), 8);
        assert!(!shell.pending_audio.iter().any(|audio| audio.audio_id == "SFX_BALL_POOF"));
        assert_eq!(shell.visible_frontpic_animation.is_some(), scene == BattleScene::On);
        for _ in 0..1000 {
            if shell.visible_frontpic_animation.is_none() { break; }
            advance_visible_battle_animation_frame(&mut shell).unwrap();
        }
        assert!(shell.visible_frontpic_animation.is_none());
        assert!(!visible_wild_entrance_animation_active(&shell));
        assert!(!visible_noninteractive_battle_animation_owns_input(&shell));
        assert_eq!(shell.battle_messages, messages);
    }
}

fn wild_shiny_entrance_shell_for_test(scene: BattleScene) -> BevyRuntimeShell {
    let mut shell = route36_battle_shell_for_render_regression();
    shell.visible_battle_transition = None;
    shell.visible_battle_sliding_intro = None;
    {
        let state = shell.shell.session_mut().state_mut();
        state.options.battle_scene = scene;
        let crate::core::state::BattleMemory::StaticWild { enemy_pokemon, enemy_party, .. } = &mut state.battle
            else { panic!("static wild fixture"); };
        enemy_pokemon.dvs = Dv::from_non_hp(14, 10, 10, 10);
        enemy_pokemon.max_hp = enemy_pokemon.calculate_stat(crate::core::models::Stat::Hp).unwrap();
        enemy_pokemon.attack = enemy_pokemon.calculate_stat(crate::core::models::Stat::Attack).unwrap();
        enemy_pokemon.defense = enemy_pokemon.calculate_stat(crate::core::models::Stat::Defense).unwrap();
        enemy_pokemon.speed = enemy_pokemon.calculate_stat(crate::core::models::Stat::Speed).unwrap();
        enemy_pokemon.special_attack = enemy_pokemon.calculate_stat(crate::core::models::Stat::SpecialAttack).unwrap();
        enemy_pokemon.special_defense = enemy_pokemon.calculate_stat(crate::core::models::Stat::SpecialDefense).unwrap();
        enemy_pokemon.hp = enemy_pokemon.max_hp;
        enemy_party[0] = enemy_pokemon.clone();
    }
    mark_runtime_snapshot_dirty(&mut shell);
    shell.battle_message_scene = Some(Arc::new(shell.shell.snapshot().unwrap()));
    shell.pending_audio.clear();
    shell
}

#[test]
fn wild_shiny_entrance_renders_sparkles_without_encounter_text() {
    let mut shell = wild_shiny_entrance_shell_for_test(BattleScene::On);
    begin_visible_wild_entrance_animation(&mut shell).unwrap();
    shell.visible_send_out_animation.as_mut().unwrap().frame += 16;
    let mut app = battle_render_regression_app(shell);
    app.update();
    assert!(app.world().resource::<BevyRuntimeShell>().last_error.is_none());
    assert!(app.world().resource::<BevyRuntimeShell>().battle_text_reveal.is_none());
    save_live_battle_canvas_for_test(app.world_mut(), "wild-shiny-sparkles.png");
}
