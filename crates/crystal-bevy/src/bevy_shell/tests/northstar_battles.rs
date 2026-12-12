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
