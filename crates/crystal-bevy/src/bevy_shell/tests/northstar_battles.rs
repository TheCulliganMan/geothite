#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn regional_battle_portraits_keep_their_silhouettes_in_both_palettes() {
    use PokemonSpriteSide::{Back, Front};

    let (_, runtime) = winona::load();
    let root = runtime.materialize_runtime_files().expect("pack artwork");
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    assert!(
        runtime
            .data()
            .minnesota_dex_members()
            .any(|id| id == "DRIPTIP")
    );
    for id in runtime.data().minnesota_dex_members() {
        for (side, size) in [(Front, 56_usize), (Back, 48)] {
            let [normal, shiny] = [false, true].map(|shiny| {
                let frame = pokemon_frame_for_art(&mut art, &root, id, side, shiny, &mut images)
                    .unwrap_or_else(|| panic!("missing {id} {side:?}, shiny={shiny}"));
                assert_eq!(frame.size, Vec2::splat(size as f32));
                frame.handle
            });
            let pixels = |handle: &Handle<Image>| {
                images
                    .get(handle)
                    .expect("portrait")
                    .data
                    .as_deref()
                    .expect("RGBA")
            };
            let normal = pixels(&normal).as_chunks::<4>().0;
            let shiny = pixels(&shiny).as_chunks::<4>().0;
            assert!(
                normal.iter().zip(shiny).all(|(a, b)| a[3] == b[3]),
                "{id} {side:?}"
            );
            for right in [false, true] {
                let at =
                    |x: usize, y: usize| normal[y * size + if right { size - 1 - x } else { x }];
                let edge = (0..size)
                    .find(|&x| (0..size).any(|y| at(x, y)[3] != 0))
                    .expect("visible portrait");
                if side == Front {
                    assert!(edge > 0, "{id} touches the side of the front frame");
                    continue;
                }
                // A straight cut through the body can be outlined in black.
                // Check the shape as well as any exposed color at the margin.
                let mut previous = None;
                let mut straight = 0;
                let mut exposed = 0;
                for y in 0..size {
                    let contour = (0..3).find(|&x| at(x, y)[3] != 0);
                    straight = if contour.is_some() && contour == previous {
                        straight + 1
                    } else {
                        1
                    };
                    previous = contour;
                    assert!(straight < 8, "{id} flat back at y={y}, right={right}");
                    let [r, g, b, alpha] = at(edge, y);
                    if alpha == 0 || [r, g, b] == [0; 3] {
                        exposed = 0;
                    } else {
                        exposed += 1;
                        assert!(exposed < 5, "{id} back cut at y={y}, right={right}");
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with Daybreak portraits"]
fn winter_eyes_keep_contrast_in_the_battle_menu() -> anyhow::Result<()> {
    let (root, runtime) = winona::load();
    for (actor, target, map, level, x, y) in [
        ("DRIFTPEG", "PUCKLET", "MnR05C00R01", 21, 20, 44),
        ("PUCKLET", "DRIFTPEG", "MnR17C00R00", 38, 19, 40),
        ("RIMEGUARD", "FENCICLE", "MnR20Cave1F", 46, 13, 41),
        ("FENCICLE", "RIMEGUARD", "MnR20Cave1F", 48, 8, 42),
    ] {
        let mut controller = keepsakes_tactics::regional_matchup(
            &root,
            &runtime,
            (actor, 20),
            &["TACKLE"],
            (map, target, level, "TACKLE"),
        )?;
        controller.press(GameButton::B)?;
        let mut app = battle_render_regression_app(controller.shell);
        app.update();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
        let canvas = render_live_battle_canvas_for_test(world, target);
        let scale = canvas.width() / 160;
        let pixel = |x: u32| canvas.get_pixel((96 + x) * scale, y * scale).0;
        assert_eq!(pixel(x), [255; 4], "{target} missing eye white");
        assert_eq!(pixel(x + 1), [0, 0, 0, 255], "{target} missing outline");
        save_live_battle_canvas_for_test(world, &format!("{target}.png"));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn driptip_back_has_a_continuous_rock_outline_above_the_command_box() -> anyhow::Result<()> {
    let (root, runtime) = winona::load();
    let map = "MnR01C00R00";
    let foe = &runtime.data().wild_encounters[map]
        .grass
        .as_ref()
        .expect("Route 1 grass")
        .day[0];
    let mut controller = keepsakes_tactics::regional_matchup(
        &root,
        &runtime,
        ("DRIPTIP", 20),
        &["TACKLE"],
        (map, &foe.species, foe.level, "TACKLE"),
    )?;
    controller.press(GameButton::B)?;
    let mut app = battle_render_regression_app(controller.shell);
    app.update();
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
    let canvas = render_live_battle_canvas_for_test(world, "driptip");
    save_live_battle_canvas_for_test(world, "driptip.png");
    let scale = canvas.width() / 160;
    // The old crop ran straight through the highlight and shadow at x=17.
    // Follow the left edge to the tip of the shelf and back to the neck.
    for (y, left) in [(78, 17), (83, 16), (88, 18), (92, 21), (95, 18)] {
        let pixel = |x| canvas.get_pixel(x * scale, y * scale).0;
        assert_eq!(pixel(left), [0, 0, 0, 255], "missing outline at y={y}");
        assert_ne!(pixel(left - 1), pixel(left), "flat edge at y={y}");
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK"]
fn wild_battle_waits_for_ledge_landing_without_stalling() -> anyhow::Result<()> {
    let path = std::env::var("CRYSTAL_NORTHSTAR_TITLE_PACK")?;
    let mut shell = keepsakes_tactics::regional_fight(path.into())?.shell;
    prepare_visible_battle_entry(&mut shell)?;
    let to = shell.shell.session().snapshot().tile;
    let from = TilePosition::new(to.x, to.y - 2);
    shell.player_walk_from = Some(from);
    shell.player_walk_frame_ticks = 16;
    shell.player_walk_total_ticks = 16;
    shell.visible_ledge_jump = Some(VisibleLedgeJump { from, to, departure: Vec2::ZERO, frame: 0 });
    shell.pending_overworld_step_boundary = Some(PendingOverworldStepBoundary::WildBattle);
    let mut app = menu_render_test_app(shell);
    for _ in 0..32 {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        if shell.pending_overworld_step_boundary.is_none() {
            assert!(shell.visible_ledge_jump.is_none());
            assert_eq!(shell.player_walk_frame_ticks, 0);
            return Ok(());
        }
        assert_eq!(shell.visible_battle_transition.map(|t| t.frame), Some(0));
    }
    anyhow::bail!("wild encounter never released the ledge landing")
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK"]
fn northstar_transition_covers_both_fields_and_releases_the_slide() -> anyhow::Result<()> {
    use northstar_transition::Cel;

    let path = std::env::var("CRYSTAL_NORTHSTAR_TITLE_PACK")?;
    let mut shell = keepsakes_tactics::regional_fight(path.into())?.shell;
    prepare_visible_battle_entry(&mut shell)?;
    let checksum = shell.shell.snapshot()?.state_checksum;
    shell.pending_overworld_step_boundary = Some(PendingOverworldStepBoundary::WildBattle);
    let mut app = battle_render_regression_app(shell);
    app.add_systems(PostUpdate, northstar_transition::sync);
    #[cfg(feature = "voxel-view")]
    app.insert_resource(crystal_voxel_view::VoxelViewSettings {
        enabled: true,
        ..default()
    })
    .insert_resource(crystal_render_api::VisualWorldFrame {
        active: true,
        ..default()
    })
    .init_resource::<crystal_render_api::VisualWorldLighting>()
    .init_resource::<crystal_render_api::BattleFlashMode>()
    .init_resource::<crystal_render_api::VisualWorldEntryEffect>()
    .add_systems(
        Update,
        publish_visual_world_entry_effect.after(render_playfield),
    );
    let overlay = |world: &mut World| {
        world
            .query_filtered::<&Sprite, With<Cel>>()
            .single(world)
            .ok()
            .map(|sprite| sprite.image.clone())
    };
    app.update();
    assert!(overlay(app.world_mut()).is_none(), "finish the final walk");
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        shell.pending_overworld_step_boundary = None;
        shell
            .visible_battle_transition
            .as_mut()
            .expect("entry")
            .frame = 77;
        mark_runtime_snapshot_dirty(&mut shell);
    }
    app.update();
    let world = app.world_mut();
    let handle = overlay(world).expect("full-size Northstar overlay");
    let shell = world.resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None);
    #[cfg(feature = "fullscreen-scaling")]
    assert!(!fullscreen_battle_active(shell));
    #[cfg(feature = "voxel-view")]
    assert!(
        !world
            .resource::<crystal_render_api::VisualWorldEntryEffect>()
            .active
    );
    assert_eq!(
        world.query::<&BattleTransitionMarker>().iter(world).count(),
        0
    );
    let pixels = |world: &World| {
        world
            .resource::<Assets<Image>>()
            .get(&handle)
            .expect("same texture")
            .data
            .clone()
            .expect("overlay pixels")
    };
    let held = pixels(world);
    assert!(held.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255));
    #[cfg(feature = "voxel-view")]
    world.insert_resource(crystal_voxel_view::VoxelViewStatus {
        active: true,
        ..default()
    });
    app.update();
    assert_eq!(pixels(app.world()), held, "preparation hold");
    #[cfg(feature = "voxel-view")]
    assert!(
        app.world()
            .resource::<RenderedViewport>()
            .transition_modeled
    );
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        while shell.visible_battle_transition.is_some() {
            advance_visible_battle_transition(&mut shell);
        }
    }
    app.update();
    assert_eq!(overlay(app.world_mut()), Some(handle.clone()));
    assert!(
        pixels(app.world())
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255)
    );
    for _ in 0..20 {
        advance_visible_battle_sliding_intro(
            &mut app.world_mut().resource_mut::<BevyRuntimeShell>(),
        );
    }
    app.update();
    assert!(overlay(app.world_mut()).is_none());
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None);
    assert_eq!(shell.shell.snapshot()?.state_checksum, checksum);
    Ok(())
}

#[test]
#[ignore = "requires a Headwaters pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_transition_friend_and_league_native_cards() -> anyhow::Result<()> {
    use bevy::prelude::{Projection, Rect};
    use crystal_render_api::BattleFlashMode;
    use northstar_transition::Cel;

    let (root, runtime) = winona::load();
    let dir = std::env::var_os("NORTHSTAR_VS_FRAMES").map(std::path::PathBuf::from);
    if let Some(dir) = &dir {
        std::fs::create_dir_all(dir)?;
    }
    let ids = [
        "MN_JOSIE_FARM_KINDLIT",
        "MN_LEAGUE_1",
        "MN_LEAGUE_2",
        "MN_LEAGUE_3",
        "MN_HALDEN_FIRST",
    ];
    for (i, id) in ids.into_iter().enumerate() {
        let mut settled = None;
        for reduced in [false, true] {
            let mut c = if i == 0 {
                northstar_friend::farm_challenger()
            } else {
                league_return_trip::in_progress(&root, &runtime, i - 1, false)
            };
            c.shell.shell.session_mut().state_mut().options.text_speed = TextSpeed::Fast;
            c.press(GameButton::Up)?;
            let mut app = menu_render_test_app(c.shell);
            app.add_systems(PostUpdate, northstar_transition::sync);
            if reduced {
                app.insert_resource(BattleFlashMode::Reduced);
            }
            app.update();
            // MinimalPlugins leaves the projection square without a window.
            let world = app.world_mut();
            let mut cameras = world.query_filtered::<&mut Projection, With<MainCameraMarker>>();
            let mut projection = cameras.single_mut(world).expect("main camera");
            let Projection::Orthographic(camera) = &mut *projection else {
                panic!("expected a 2D camera");
            };
            camera.area =
                Rect::from_center_size(Vec2::ZERO, Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT));
            // Talk to the adjacent opponent and accept their actual invitation.
            // Stop confirming as soon as the trainer transition owns input.
            for tick in 0..1500 {
                if tick % 9 == 2 {
                    let shell = app.world().resource::<BevyRuntimeShell>();
                    let button = if shell
                        .yes_no_cursor
                        .as_ref()
                        .is_some_and(|cursor| cursor.option_index != 0)
                    {
                        KeyCode::ArrowUp
                    } else {
                        KeyCode::KeyZ
                    };
                    press_key_for_runtime_hotkey_app(&mut app, button);
                } else {
                    app.update();
                }
                let shell = app.world().resource::<BevyRuntimeShell>();
                assert_eq!(shell.last_error, None, "{id}");
                if shell.visible_battle_transition.is_some() {
                    break;
                }
            }
            let shell = app.world().resource::<BevyRuntimeShell>();
            let scene = shell
                .battle_message_scene
                .as_ref()
                .unwrap_or_else(|| panic!("did not reach {id}"));
            let battle = scene.battle.as_ref().expect("trainer invitation");
            assert!(
                matches!(&battle.kind, RuntimeBattleKind::Trainer { trainer_id, .. } if trainer_id == id)
            );
            let mut samples = Vec::new();
            let mut ticks = 0;
            while ticks < 112 {
                let world = app.world_mut();
                let shell = world.resource::<BevyRuntimeShell>();
                let Some(entry) = shell.visible_battle_transition else {
                    assert_eq!(shell.visible_battle_sliding_intro, Some(0));
                    assert!(
                        world
                            .query_filtered::<&Sprite, With<Cel>>()
                            .single(world)
                            .is_err()
                    );
                    break;
                };
                let sprite = world.query_filtered::<&Sprite, With<Cel>>().single(world)?;
                let image = world
                    .resource::<Assets<Image>>()
                    .get(&sprite.image)
                    .expect("native VS");
                assert_eq!((image.width(), image.height()), (160, 144));
                let pixels = image.data.as_deref().expect("CPU pixels");
                if reduced {
                    assert!(settled.as_deref() == Some(pixels), "moving still for {id}");
                }
                if [2, 10, 19, 26, 31, 40, 46].contains(&entry.frame) {
                    assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
                    if !reduced && entry.frame == 46 {
                        settled = Some(pixels.to_vec());
                    }
                    if let Some(dir) = &dir
                        && (!reduced || entry.frame == 2)
                    {
                        let suffix = if reduced {
                            "still".to_owned()
                        } else {
                            entry.frame.to_string()
                        };
                        image::save_buffer(
                            dir.join(format!("{id}-{suffix}.png")),
                            pixels,
                            image.width(),
                            image.height(),
                            image::ColorType::Rgba8,
                        )?;
                    }
                    samples.push(pixels.to_vec());
                }
                ticks += 1;
                app.update();
            }
            if !reduced {
                assert_eq!(samples.len(), 7);
                assert!(samples.windows(2).all(|pair| pair[0] != pair[1]), "{id}");
            }
            assert!(
                match (id, reduced) {
                    ("MN_JOSIE_FARM_KINDLIT", false) => 101..=107,
                    ("MN_JOSIE_FARM_KINDLIT", true) => 69..=71,
                    (_, false) => 68..=70,
                    (_, true) => 32..=34,
                }.contains(&ticks),
                "{id} {ticks}"
            );
        }
    }
    Ok(())
}

#[test]
fn northstar_vertical_waves_keep_detail_and_protect_the_opposite_picture() {
    for player_move in [false, true] {
        for rows in [1, 2] {
            let mut animation = battler_row_regression_synthetic(player_move, rows);
            animation.bg_events.extend([
                VisibleMoveBgEvent {
                    frame: 1,
                    effect_id: "BATTLE_BG_EFFECT_NORTHSTAR_CAST".into(),
                    duration: 18,
                    target: "BG_EFFECT_USER".into(),
                    param: 2,
                    incremented: false,
                },
                VisibleMoveBgEvent {
                    frame: 6,
                    effect_id: "BATTLE_BG_EFFECT_NIGHT_SHADE".into(),
                    duration: 0,
                    target: "BG_EFFECT_TARGET".into(),
                    param: 8,
                    incremented: false,
                },
            ]);
            for tick in 6..=22 {
                animation.frame = tick;
                let wave = visible_battle_line_offsets(Some(&animation)).expect("active wave");
                let (player, enemy) = visible_move_battler_row_extractions(Some(&animation));
                let caster = if player_move { player } else { enemy };
                let protected = visible_battler_line_offsets(Some(&wave), Some(0x90), caster)
                    .expect("caster palette");
                assert_eq!(protected.y, [0; 0x5f]);
                assert_eq!(protected.bgp, Some([0x90; 0x5f]));
                let target = if player_move {
                    assert!(wave.y[56..].iter().all(|&dy| dy == 0));
                    &wave.y[..56]
                } else {
                    assert!(wave.y[..48].iter().all(|&dy| dy == 0));
                    &wave.y[48..]
                };
                assert!(target.contains(&2) && target.contains(&-2));
                assert_eq!(target.first(), Some(&0));
                assert_eq!(target.last(), Some(&0));
                for triple in target.windows(3) {
                    // Never reverse or stretch one source row across three.
                    assert!(triple[0] < triple[2] + 2);
                    assert!(triple[0] <= triple[1] + 1);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PACK"]
fn northstar_confusion_keeps_the_casting_battler_intact() -> anyhow::Result<()> {
    let mut controller =
        keepsakes_tactics::regional_fight(std::env::var("CRYSTAL_BATTLES_PACK")?.into())?;
    controller.press(GameButton::B)?;
    let snapshot = controller.shell.shell.snapshot()?;
    let mut app = battle_render_regression_app(controller.shell);
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    for (id, player_move) in ["CONFUSION", "NIGHT_SHADE", "ICY_WIND"]
        .into_iter()
        .flat_map(|id| [(id, true), (id, false)])
    {
        let mut animation = battler_row_regression_animation(&snapshot, id, player_move);
        let start = animation
            .bg_events
            .iter()
            .find(|event| event.effect_id == "BATTLE_BG_EFFECT_NIGHT_SHADE")
            .expect("target wave")
            .frame;
        let size = if player_move { 48 } else { 56 };
        let mut rest = None;
        // Check the cast, all eight phases after recovery, then cleanup.
        for tick in [0, start + 3]
            .into_iter()
            .chain(start + 16..start + 24)
            .chain([animation.total_frames - 1])
        {
            animation.frame = tick;
            {
                let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
                shell.visible_move_animations = VecDeque::from([animation.clone()]);
                mark_runtime_presentation_dirty(&mut shell);
            }
            app.update();
            let world = app.world_mut();
            assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
            save_live_battle_canvas_for_test(world, &format!("{id}-{player_move}-{tick}.png"));
            let mut bodies =
                world.query_filtered::<(&Sprite, &Transform), With<BattleBattlerMarker>>();
            let mut sprites = world.query::<(&Sprite, &Transform)>();
            let origin = |sprite: &Sprite, pose: &Transform| {
                let size = sprite.custom_size.expect("battler size");
                pose.translation.truncate() + Vec2::new(-size.x, size.y) * 0.5
            };
            // A palette cycle can change the texture handle during Icy Wind.
            let (body, pose) = bodies
                .iter(world)
                .find(|(sprite, pose)| {
                    sprite
                        .custom_size
                        .is_some_and(|s| s.x == size as f32 * scale)
                        && (pose.translation.x < 0.0) == player_move
                })
                .expect("caster body");
            if tick == 0 {
                rest = Some(origin(body, pose));
                continue;
            }
            let (player, enemy) = visible_move_battler_offsets(Some(&animation));
            let expected = rest.expect("baseline picture")
                + if player_move { player } else { enemy }.truncate();
            let mut covered = vec![false; size];
            for (sprite, pose) in sprites.iter(world).filter(|(s, _)| s.image == body.image) {
                let source = sprite.rect.map_or(Vec2::ZERO, |rect| rect.min);
                let offset = Vec2::new(source.x, -source.y) * scale;
                assert_eq!(
                    origin(sprite, pose),
                    expected + offset,
                    "{id} player={player_move}, tick={tick}"
                );
                let top = source.y as usize;
                let rows = (sprite.custom_size.expect("caster strip size").y / scale) as usize;
                covered[top..top + rows].fill(true);
            }
            let clipped = ((expected.y - PLAYFIELD_TOP) / scale).max(0.0) as usize;
            assert!(
                covered[clipped..].iter().all(|&visible| visible),
                "{id} player={player_move}, tick={tick}"
            );
            #[cfg(feature = "voxel-view")]
            {
                let shell = world.resource::<BevyRuntimeShell>();
                let frame = extract_immersive_battle_fixture(shell, &snapshot, true);
                frame.validate().expect("valid immersive frame");
                assert!(
                    !frame
                        .cues
                        .iter()
                        .any(|cue| cue.kind == VisualBattleCueKind::SourcePicture)
                );
                let source = frame.source.expect("move rendering");
                assert!(
                    !source
                        .objects
                        .iter()
                        .any(|obj| obj.object_id.as_ref() == "SOURCE_BATTLER_ROWS")
                );
                assert_eq!(
                    source.line_y_offsets.is_some(),
                    tick != animation.total_frames - 1
                );
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PACK"]
fn northstar_battles_native_catalog_both_sides() -> anyhow::Result<()> {
    let shell =
        keepsakes_tactics::regional_fight(std::env::var("CRYSTAL_BATTLES_PACK")?.into())?.shell;
    let snapshot = shell.shell.snapshot()?;
    let bundle = serde_json::from_str(&snapshot.presentation.battle_anim_bundle)?;
    let mut labels = std::collections::BTreeSet::new();
    let installed = |id: &str| {
        shell
            .runtime
            .modpack()
            .id()
            .split('+')
            .any(|part| part == id)
    };
    let expected = if installed(crystal_assets::northstar_friend::LAKECOUNTRY) {
        351
    } else if installed(crystal_assets::northstar_friend::LAKECOUNTRY_V1) {
        321
    } else if shell.runtime.data().moves.contains_key("HIVE_RIVET") {
        291
    } else {
        279
    };
    assert_eq!(snapshot.moves.len(), expected);
    for entry in snapshot.moves.iter() {
        let id = &entry.move_id;
        for param in 0..=4 {
            let (label, duration, _, _, objects, effects) =
                visible_move_animation_definition(&snapshot, id, param)
                    .unwrap_or_else(|| panic!("{id} parameter {param} did not compile"));
            if param == 0 {
                assert!(labels.insert(label.clone()), "shared script for {id}");
            }
            let mut animation = battle_anim_regression_timeline(objects, 0);
            animation.animation_label = label;
            animation.move_id.clone_from(id);
            animation.total_frames = duration;
            animation.bg_events = effects;
            let mut original = animation.clone();
            original
                .bg_events
                .retain(|event| !event.effect_id.starts_with("BATTLE_BG_EFFECT_NORTHSTAR_"));
            let mut player_track = Vec::new();
            for side in [true, false] {
                animation.player_move = side;
                original.player_move = side;
                animation.frame = duration - 1;
                visible_battle_objects(&bundle, &animation)
                    .unwrap_or_else(|err| panic!("{id} parameter {param}, player={side}: {err}"));
                if (252..=279).contains(&entry.source_index) || param != 0 {
                    continue;
                }
                let mut moved = false;
                for frame in 0..duration {
                    animation.frame = frame;
                    original.frame = frame;
                    let (p, e) = visible_move_battler_offsets(Some(&animation));
                    let (p0, e0) = visible_move_battler_offsets(Some(&original));
                    let (player, enemy) = (p - p0, e - e0);
                    if side {
                        player_track.push((player, enemy));
                    } else {
                        let (user, target) = player_track[usize::from(frame)];
                        let forward_y = if crystal_assets::LAKELIGHT_MOVES.contains(&id.as_str()) {
                            -user.y.max(0.0)
                        } else {
                            user.y
                        };
                        assert_eq!(
                            (enemy, player),
                            (
                                Vec3::new(-user.x, forward_y, user.z),
                                Vec3::new(-target.x, target.y, target.z)
                            ),
                            "{id} does not mirror at frame {frame}"
                        );
                    }
                    moved |= player != Vec3::ZERO || enemy != Vec3::ZERO;
                    if frame == 0 || frame + 1 == duration {
                        assert_eq!(
                            (player, enemy),
                            (Vec3::ZERO, Vec3::ZERO),
                            "{id} frame {frame}"
                        );
                    }
                }
                assert!(moved, "missing gesture for {id}, player={side}");
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PACK"]
fn northstar_battles_party_icons_show_both_poses_and_palettes() -> anyhow::Result<()> {
    let shell =
        keepsakes_tactics::regional_fight(std::env::var("CRYSTAL_BATTLES_PACK")?.into())?.shell;
    let data = shell.runtime.data();
    let mut images = Assets::<Image>::default();
    let mut count = 0;
    for id in data.minnesota_dex_members() {
        let mut normal = None;
        for attack in [9, 2] {
            let pokemon = data.create_pokemon(id, 50, Dv::from_non_hp(attack, 10, 10, 10))?;
            let key = pokemon_overworld_art::party_icon_id_if_present(&shell.asset_root, &pokemon)
                .unwrap_or_else(|| panic!("no icon for {id}"));
            let variant = if attack == 2 { "shiny" } else { "normal" };
            assert_eq!(
                key,
                format!("pokemon_overworld:{}:{variant}", id.to_ascii_lowercase())
            );
            let sheet = pokemon_overworld_art::read_source(&shell.asset_root, &key)?
                .expect("regional walking sheet");
            assert_eq!(sheet.dimensions(), (16, 144), "{id}");
            for pose in sheet.as_raw().chunks_exact(16 * 16 * 4) {
                walking_ink_bounds(pose);
            }
            let frames = load_party_icon_frame(&shell.asset_root, &key, &mut images)?;
            let [idle, step] = frames.each_ref().map(|frame| {
                assert_eq!(frame.size, Vec2::splat(TILE_SIZE * 2.));
                let image = images.get(&frame.handle).expect("party texture");
                assert_eq!((image.width(), image.height()), (16, 16));
                image.data.as_deref().expect("readable icon")
            });
            assert_party_walker(&sheet, idle, step, false);
            if let Some(original) = &normal {
                assert_ne!(original, idle, "shiny {id}");
            } else {
                normal = Some(idle.to_vec());
            }
        }
        count += 1;
    }
    assert_eq!(count, 225);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PACK"]
fn northstar_party_steps_keep_rows_and_badges_registered() -> anyhow::Result<()> {
    let shell =
        keepsakes_tactics::regional_fight(std::env::var("CRYSTAL_BATTLES_PACK")?.into())?.shell;
    let snapshot = shell.shell.snapshot()?;
    assert!(minnesota_map_active(&snapshot));
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let mut app = App::new();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let mut commands = Commands::new(&mut queue, app.world());
    let mut keys = Vec::new();
    for row in 0..6 {
        let mut slot = snapshot.party.slots[0].clone();
        let item = if row == 1 { "FLOWER_MAIL" } else { "POTION" };
        slot.pokemon.is_egg = row == 4;
        slot.pokemon.item = (!slot.pokemon.is_egg).then(|| item.into());
        if row == 5 {
            slot.pokemon.hp = 0;
        }
        let key = party_icon_id(&snapshot, &slot.pokemon, &shell.asset_root)?;
        if slot.pokemon.is_egg {
            assert_eq!(key, snapshot.presentation.menu_icons["EGG"]);
        }
        keys.push(key);
        spawn_battle_party_icon(
            &mut commands,
            &snapshot,
            &slot,
            row + 1,
            0,
            true,
            row % 2 == 0,
            &mut art,
            &shell.asset_root,
            &mut images,
        )?;
    }
    queue.apply(app.world_mut());
    app.insert_resource(shell)
        .add_systems(Update, menu_pokemon::walk);
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    for tick in [0, 8, 16] {
        app.world_mut()
            .resource_mut::<BevyRuntimeShell>()
            .lcd_animation_frame = tick;
        app.update();
        let world = app.world_mut();
        let mut sprites = world.query::<(&Sprite, &Transform, Option<&menu_pokemon::Walker>)>();
        for (row, key) in keys.iter().enumerate() {
            let center = |x: f32, y: f32| {
                Vec2::new(
                    PLAYFIELD_LEFT + x * scale,
                    PLAYFIELD_TOP - (y + row as f32 * 16.) * scale,
                )
            };
            let (icon, _, walker) = sprites
                .iter(world)
                .find(|(_, t, _)| t.translation.truncate() == center(16., 28.))
                .expect("stationary party icon center");
            assert_eq!(walker.is_some(), row < 4);
            let moving = row < 4 && tick == 8 && !northstar_opening::prefers_reduced_motion();
            assert_eq!(
                icon.image,
                art.party_icon_cache[key][usize::from(moving)].handle
            );
            if row == 4 {
                continue;
            }
            let (badge, _, _) = sprites
                .iter(world)
                .find(|(_, t, _)| t.translation.truncate() == center(4., 32.))
                .expect("separate badge column");
            let overlay = if row == 1 { "mail" } else { "item" };
            assert_eq!(badge.image, art.party_icon_overlay_cache[overlay].handle);
        }
    }
    Ok(())
}
