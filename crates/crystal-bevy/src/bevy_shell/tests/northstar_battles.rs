#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn prism_matchups_use_minnesota_plates_and_complete_back_views() -> anyhow::Result<()> {
    let (root, runtime) = winona::load();
    let featured = [
        ("POUCHID", "TESSLARV"),
        ("KINDLIT", "KEYPOUT"),
        ("BIRCHIT", "MAYQUIP"),
        ("SLIPPERINA", "MOTHOSAIC"),
        ("RIMEPELT", "LATCHUSK"),
        ("PORTABEAU", "HATCHRUSH"),
        ("BOREALYNX", "BANKMAW"),
        ("CYPRIELLE", "MUDNIP"),
        ("VOYAGEAR", "DRIPTIP"),
        ("TESSLARV", "MOTHOSAIC"),
        ("MOTHOSAIC", "TESSLARV"),
        ("MAYQUIP", "HATCHRUSH"),
        ("HATCHRUSH", "MAYQUIP"),
        ("MUDNIP", "BANKMAW"),
        ("BANKMAW", "MUDNIP"),
        ("KEYPOUT", "LATCHUSK"),
        ("LATCHUSK", "KEYPOUT"),
        ("DRIPTIP", "SINKNOOK"),
    ];
    // Keep the starter comparisons stable. For the rest of the roster,
    // rotate through other opponents with a real regional encounter slot.
    let numbers = runtime.data().minnesota_dex_numbers();
    let mut wild = std::collections::BTreeMap::new();
    for (map, entry) in &runtime.data().wild_encounters {
        if !map.starts_with("Mn") {
            continue;
        }
        for slot in entry
            .grass
            .iter()
            .chain(&entry.water)
            .flat_map(|table| table.day.iter().chain(&table.morning).chain(&table.night))
        {
            wild.entry(slot.species.as_str())
                .or_insert((map.as_str(), slot.level));
        }
    }
    let mut others = numbers
        .keys()
        .copied()
        .filter(|id| !featured.iter().any(|(player, _)| player == id))
        .collect::<Vec<_>>();
    let mut opponents = others
        .iter()
        .copied()
        .filter(|id| wild.contains_key(id))
        .collect::<Vec<_>>();
    opponents.sort_unstable();
    assert!(opponents.len() >= 2);
    others.sort_by_key(|id| std::cmp::Reverse(numbers[id]));
    let remaining = others.into_iter().enumerate().map(|(i, player)| {
        let foe = opponents[i % opponents.len()];
        let opponent = if player == "VERGLOOM" {
            "TESSLARV"
        } else if player == foe {
            opponents[(i + 1) % opponents.len()]
        } else {
            foe
        };
        (player, opponent)
    });
    let matchups = featured
        .into_iter()
        .chain(remaining)
        .map(|(player, opponent)| {
            let (map, level) = wild[opponent];
            (player, opponent, map, level)
        });
    check_prism_matchups(&root, &runtime, matchups)
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn prism_winter_fronts_survive_battle_compositing() -> anyhow::Result<()> {
    let (root, runtime) = winona::load();
    // Pucklet is in the Roadside Rink zone, outside Route 5's main grass table.
    let matchups = [
        ("DRIFTPEG", "PUCKLET", "MnR05C00R01", 21),
        ("PUCKLET", "DRIFTPEG", "MnR17C00R00", 38),
        ("RIMEGUARD", "FENCICLE", "MnR20Cave1F", 46),
        ("FENCICLE", "RIMEGUARD", "MnR20Cave1F", 48),
    ];
    check_prism_matchups(&root, &runtime, matchups)
}

fn check_prism_matchups<'a>(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    matchups: impl IntoIterator<Item = (&'a str, &'a str, &'a str, u8)>,
) -> anyhow::Result<()> {
    let artwork = runtime.materialize_runtime_files()?;
    let foreground = runtime
        .modpack()
        .id()
        .split('+')
        .any(|id| id == "northstar-prism-v3");
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let capture = std::env::var_os("POKEGEAR_PC_RENDER_DIR").map(PathBuf::from);
    if let Some(directory) = &capture {
        std::fs::create_dir_all(directory)?;
    }
    for (player, opponent, map, level) in matchups {
        let mut controller = keepsakes_tactics::regional_matchup_with_dvs(
            root,
            runtime,
            (player, 20),
            &["TACKLE"],
            (map, opponent, level, "TACKLE"),
            Dv::from_non_hp(9, 10, 10, 10),
        )?;
        controller.press(GameButton::B)?;
        let mut app = battle_render_regression_app(controller.shell);
        app.update();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
        let panels = &world.resource::<RenderedTilesetArt>().battle_panels;
        assert!(panels.canvas.is_some() && panels.sides.iter().all(Option::is_some));
        let canvas = render_live_battle_canvas_for_test(world, player);
        let scale = canvas.width() / 160;
        // Both portraits must survive compositing the arena, status plates and command window.
        for (species, side, size, left, top) in [
            (player, PokemonSpriteSide::Back, 48, 16, 48),
            (opponent, PokemonSpriteSide::Front, 56, 96, 0),
        ] {
            let frame =
                pokemon_frame_for_art(&mut art, &artwork, species, side, false, &mut images)
                    .expect("battle portrait");
            assert_eq!(frame.size, Vec2::splat(size as f32));
            let texture = images.get(&frame.handle).expect("portrait image");
            let rgba = texture.data.as_deref().expect("RGBA");
            let pixels = rgba.as_chunks::<4>().0;
            assert!(pixels.iter().any(|pixel| pixel[3] != 0), "blank {species}");
            let behind_menu = foreground && side == PokemonSpriteSide::Back;
            let top = if behind_menu { 56 } else { top };
            let mut touches_menu = false;
            let mut covered = false;
            for (i, pixel) in pixels.iter().enumerate() {
                if pixel[3] == 0 {
                    continue;
                }
                let (x, y) = (i as u32 % size, i as u32 / size);
                if side == PokemonSpriteSide::Back {
                    assert!(
                        (1..47).contains(&x) && (1..47).contains(&y),
                        "{species} edge at {x},{y}"
                    );
                }
                let shown = canvas.get_pixel((left + x) * scale, (top + y) * scale);
                if behind_menu && top + y >= 96 {
                    covered |= shown.0 != *pixel;
                } else {
                    touches_menu |= top + y == 95;
                    assert_eq!(shown.0, *pixel, "{species} {side:?} obscured at {x},{y}");
                }
            }
            if behind_menu {
                assert!(
                    touches_menu && covered,
                    "{species} must sit behind the menu"
                );
            }
        }
        if let Some(directory) = &capture {
            canvas.save(directory.join(format!("{player}-{opponent}.png")))?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn regional_battle_portraits_keep_their_silhouettes_in_both_palettes() {
    use PokemonSpriteSide::{Back, Front};

    let (_, runtime) = winona::load();
    let framed_backs = runtime.modpack().id().split('+').any(|id| {
        matches!(
            id,
            "northstar-prism-v1" | "northstar-prism-v2" | "northstar-prism-v3"
        )
    });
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
            if framed_backs && side == Back {
                for i in 0..size {
                    for edge in [i, size * size - 1 - i, size * i, (i + 1) * size - 1] {
                        assert_eq!(normal[edge][3], 0, "{id} clipped at {edge}");
                    }
                }
                assert!(normal.iter().any(|pixel| pixel[3] != 0));
                continue;
            }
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
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn driptip_back_has_a_continuous_rock_outline_above_the_command_box() -> anyhow::Result<()> {
    let (root, runtime) = winona::load();
    // The cropped portrait belongs to pre-Prism packs. The complete rock
    // is checked pixel by pixel in the Minnesota matchup fixture above.
    if runtime.modpack().id().split('+').any(|id| {
        matches!(
            id,
            "northstar-prism-v1" | "northstar-prism-v2" | "northstar-prism-v3"
        )
    }) {
        return Ok(());
    }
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
