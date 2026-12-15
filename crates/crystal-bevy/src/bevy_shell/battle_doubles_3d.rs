// Preserve physical actor identities as the command cursor moves between allies.
// Only this boundary converts the HUD's row order into alternating render slots.
fn capture_double_battle(
    frame: &mut VisualBattleFrame,
    snapshot: &RuntimeShellSnapshot,
    battle: &crystal_runtime::RuntimeBattleSnapshot,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    use crystal_render_api::VisualDoubleBattle;
    use crystal_runtime::RuntimeDoublePicture;

    let clip = double_motion::active(shell);
    let mut doubles = VisualDoubleBattle {
        frame: clip.map_or(0, |clip| clip.frame),
        ..default()
    };
    let formation = battle.double_formation(&snapshot.party);
    let mut allies = [
        battle.active_player_party_index,
        battle.player_partner_index,
    ];
    if battle.choosing_partner {
        allies.swap(0, 1);
    }
    let members = [
        allies[0],
        battle.active_enemy_party_index,
        allies[1],
        battle.enemy_partner_index,
    ];
    for (slot, position) in [2, 0, 3, 1].into_iter().enumerate() {
        let Some(mon) = formation[position] else {
            continue;
        };
        let ally = position >= 2;
        let (side, facing) = if ally {
            (VisualBattleSide::Player, PokemonSpriteSide::Back)
        } else {
            (VisualBattleSide::Enemy, PokemonSpriteSide::Front)
        };
        let pose = &mut doubles.poses[slot];
        if let Some(clip) = clip {
            let motion = clip.pose(position);
            pose.offset = Vec2::from_array(motion.offset);
            pose.scale = motion.scale;
            pose.flash = motion.flash;
            pose.target = clip.targets[position];
            let kind = if clip.fainted[position] {
                Some(VisualBattleCueKind::Faint)
            } else if clip.recall[position] && (!clip.send_out[position] || clip.progress() < 0.5) {
                Some(VisualBattleCueKind::Withdraw)
            } else if clip.send_out[position] {
                Some(VisualBattleCueKind::SendOut)
            } else if clip.actor == Some(position) && clip.move_id.is_some() {
                Some(VisualBattleCueKind::Move)
            } else if pose.target && pose.flash > 0.0 {
                Some(VisualBattleCueKind::Impact)
            } else {
                None
            };
            pose.cue = kind.map(|kind| VisualBattleCue {
                kind,
                side,
                move_id: Arc::from(clip.move_id.as_deref().unwrap_or_default()),
                element: Arc::from(clip.move_type.as_deref().unwrap_or("NORMAL")),
                progress: clip.progress(),
                damaging: kind == VisualBattleCueKind::Impact
                    || clip.move_id.as_deref().is_some_and(|id| {
                        snapshot
                            .moves
                            .iter()
                            .any(|entry| entry.move_id == id && entry.power > 0)
                    }),
            });
        } else if shell.battle_messages.is_empty() {
            pose.target = battle.double_target_position() == Some(position);
            pose.highlighted = pose.target || battle.double_actor_position() == position;
        }
        // Keep the hidden model's camera envelope through Fly/Dig and recalls.
        let picture = battle.double_picture(position, mon);
        let (species, dvs) = match picture {
            RuntimeDoublePicture::Pokemon { species, dvs } => (species, dvs),
            _ => (mon.species.id.as_str(), mon.dvs),
        };
        let substitute = matches!(picture, RuntimeDoublePicture::Substitute);
        prepare_regional_species(&shell.asset_root, species);
        let shiny = visible_dvs_are_shiny(dvs);
        let asset_id = pokemon_asset_id_for_dvs(species, dvs);
        let source = if substitute {
            battle_substitute_frames(art, &shell.asset_root, images)?[usize::from(ally)].clone()
        } else {
            pokemon_frame_for_art(art, &shell.asset_root, &asset_id, facing, shiny, images)
                .with_context(|| format!("missing doubles model portrait {asset_id} {facing:?}"))?
        };
        let anchor = Vec2::new(if slot < 2 { 0. } else { 80. }, if ally { 48. } else { 0. });
        let source_rect = Rect::from_corners(anchor, anchor + source.size);
        let opaque = match art.battle_source_bounds_cache.entry(source.handle.id()) {
            std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let data = images
                    .get(&source.handle)
                    .and_then(|image| image.data.as_deref())
                    .context("missing doubles model portrait pixels")?;
                *entry.insert(immersive_source_opaque_bounds(data, source.size))
            }
        };
        let pokedex_size_m = snapshot
            .presentation
            .pokedex_entries
            .get(species)
            .filter(|entry| entry.species == species)
            .and_then(|entry| pokedex_dimension_meters(entry.height_digits));
        let entering = clip.is_some_and(|clip| clip.send_out[position]);
        let ready = if ally {
            shell.battle_entry_messages_remaining == 0 && !shell.battle_player_send_out_pending
        } else {
            shell.battle_entry_messages_remaining < 2 && !shell.battle_enemy_send_out_pending
        };
        let visible = shell.visible_battle_sliding_intro.is_none()
            && (ally || visible_trainer_result_frame(shell).is_none())
            && (entering || ready)
            && !matches!(picture, RuntimeDoublePicture::Hidden)
            && pose.scale > 0.;
        let battler = VisualBattleBattler {
            side,
            species_id: Arc::from(species),
            unown_form: species
                .eq_ignore_ascii_case("UNOWN")
                .then(|| dvs.unown_letter()),
            pokedex_size_m,
            party_index: members[slot],
            texture: source.handle,
            texture_size: source.size,
            source_rect,
            source_opaque_rect: Rect::from_corners(anchor + opaque.min, anchor + opaque.max),
            visible,
            allow_species_model: !substitute && pokedex_size_m.is_some(),
            shiny,
            model_palette: if shiny && !substitute {
                Some(crystal_render_api::VisualPokemonModelPalette {
                    normal: load_pokemon_palette(&shell.asset_root, &asset_id, facing, false)?,
                    appearance: load_pokemon_palette(&shell.asset_root, &asset_id, facing, true)?,
                })
            } else {
                None
            },
        };
        if slot < 2 {
            frame.battlers[slot] = Some(battler);
        } else {
            doubles.partners[slot - 2] = Some(battler);
        }
    }
    if let Some(animation) = clip.and_then(|clip| clip.program()) {
        // Both painters sample the same VM at the clip's retained tick.
        // Its two-side palette and scanline commands do not own other actors.
        doubles.objects = capture_immersive_source_frame_with_capture(
            snapshot,
            animation,
            &[None, None],
            art,
            &shell.asset_root,
            images,
            None,
            clip,
        )?
        .objects;
    }
    frame.doubles = Some(doubles);
    Ok(())
}

#[derive(Component)]
struct DoubleGauge(usize);
