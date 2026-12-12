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
