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
    let lakelight = shell.runtime.data().moves.contains_key("HIVE_RIVET");
    assert_eq!(snapshot.moves.len(), if lakelight { 291 } else { 279 });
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
    let mut dedicated = 0;
    for id in data.minnesota_dex_members() {
        let mut normal = None;
        for attack in [9, 2] {
            let pokemon = data.create_pokemon(id, 50, Dv::from_non_hp(attack, 10, 10, 10))?;
            let key = pokemon_overworld_art::party_icon_id_if_present(&shell.asset_root, &pokemon)
                .unwrap_or_else(|| panic!("no icon for {id}"));
            assert_eq!(key.ends_with(":shiny"), attack == 2, "{id}");
            let frames = load_party_icon_frame(&shell.asset_root, &key, &mut images)?;
            let [idle, step] = frames.each_ref().map(|frame| {
                let image = images.get(&frame.handle).expect("party texture");
                assert_eq!((image.width(), image.height()), (16, 16));
                image.data.as_deref().expect("readable icon")
            });
            assert_ne!(idle, step, "static {id}");
            if let Some(original) = &normal {
                assert_ne!(original, idle, "shiny {id}");
            } else {
                dedicated += usize::from(key.starts_with("pokemon_party:"));
                normal = Some(idle.to_vec());
            }
        }
        count += 1;
    }
    assert_eq!((count, dedicated), (225, 43));
    Ok(())
}
