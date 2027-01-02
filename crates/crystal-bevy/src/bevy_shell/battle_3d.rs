// This module is included into the production shell. It extracts only the
// snapshot selected by render_playfield after retained-dialog scene selection.
// It never calls snapshot(), tick(), a command dispatcher, or turn resolution.
use crystal_render_api::{
    VisualBattleBattler, VisualBattleBattlerRows, VisualBattleCapture, VisualBattleCue,
    VisualBattleCueKind, VisualBattleEnvironment, VisualBattleFrame, VisualBattleSide,
    VisualBattleSourceFrame, VisualBattleSourceObject, VisualCapturePicture,
};

include!("battle_measurements.rs");
include!("battle_source_picture.rs");
include!("battle_trainers.rs");
include!("battle_doubles_3d.rs");

/// The installed pack owns both silhouettes and their shared normal palette.
/// Prepare one immutable skin per encountered regional species. A missing bank
/// leaves the original source picture available to the renderer.
fn prepare_regional_species(root: &AssetRoot, species: &str) -> bool {
    crystal_voxel_view::prepare_regional_species(species, |key| {
        crate::read_runtime_asset(root.runtime_assets().join(key)).ok()
    })
}

fn battle_model_palette(
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    species: &str,
    side: PokemonSpriteSide,
) -> Result<crystal_render_api::VisualPokemonModelPalette> {
    #[cfg(not(target_arch = "wasm32"))]
    let (normal, appearance) = {
        let sheet = art.battle_models.sheet(root, species, side)?;
        (sheet.normal, sheet.shiny_palette(root)?)
    };
    #[cfg(target_arch = "wasm32")]
    let (normal, appearance) = {
        let _ = art;
        (load_pokemon_palette(root, species, side, false)?, load_pokemon_palette(root, species, side, true)?)
    };
    Ok(crystal_render_api::VisualPokemonModelPalette { normal, appearance })
}

#[derive(Component, Clone, Copy)]
struct ImmersiveBattleReplaced;
#[derive(Component)]
struct ImmersiveBattleSourceObject(usize);

/// Called at the same presentation boundary as battle_canvas_active. Source
/// images remain an explicit honest fallback for species without exact meshes.
fn capture_presented_battle(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    canvas_active: bool,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    #[cfg(feature = "operation-trace")]
    let _span = bevy::log::info_span!("crystal_battle_extract").entered();
    // Clear first so an art error restores the complete classic renderer.
    commands.insert_resource(VisualBattleFrame::default());
    let preparing = !canvas_active && shell.visible_battle_transition.is_some()
        && !matches!(shell.pending_overworld_step_boundary, Some(PendingOverworldStepBoundary::WildBattle));
    let _preparation_trace = shell.visible_battle_transition.and_then(|transition|
        crystal_voxel_view::loading_trace::span("battle.prepare_extract", || serde_json::json!({
            "frame": transition.frame, "preparing": preparing,
            "battle": snapshot.battle.is_some(), "canvas": canvas_active,
        })));
    let Some(battle) = snapshot.battle.as_ref().filter(|_| canvas_active || preparing) else {
        return Ok(());
    };
    let _extract = crystal_voxel_view::loading_trace::span("battle.extract", || serde_json::json!({}));
    // Trainer portraits remain controller-timed overlays over the retained
    // encounter, including result narration. Ending the Pokémon's turn does
    // not authorize a switch of the entire scene to the classic LCD.
    let map = snapshot.maps.iter().find(|map| map.map_name == snapshot.overworld.map_name);
    let environment = map.and_then(|map| {
            map.attributes.environment.as_deref().or_else(|| {
                map.metadata
                    .as_ref()
                    .map(|metadata| metadata.environment.as_str())
            })
        })
        .unwrap_or("");
    let soudan = northstar_frontier::mine_scene(shell, snapshot);
    let frontier = northstar_frontier::exhibition_venue(shell, snapshot);
    let origin = shell.battle_origin.published()
        .filter(|origin| origin.source.map_name == snapshot.overworld.map_name);
    let tile = origin.map_or(snapshot.overworld.tile, |origin| origin.source.tile);
    let field = (soudan.is_none() && frontier.is_none()).then_some(
        crystal_render_api::VisualBattleFieldOrigin {
            generation: origin.map_or(shell.battle_origin.generation, |origin| origin.generation),
            core_tile: IVec2::new(i32::from(tile.x), i32::from(tile.y)),
        },
    );
    let mut frame = VisualBattleFrame {
        active: true,
        selecting_command: canvas_active
            && (shell.battle_action_cursor.is_some() || shell.battle_move_cursor.is_some())
            && shell.battle_messages.is_empty()
            && shell.battle_faint_prompt_cursor.is_none()
            && shell.battle_shift_prompt_cursor.is_none()
            && !visible_battle_command_animation_active(shell),
        preparing,
        use_source_scene: immersive_battle_requires_source_scene(shell),
        map_id: Arc::from(snapshot.overworld.map_name.as_str()),
        soudan,
        frontier,
        field,
        environment: if soudan.is_some() {
            VisualBattleEnvironment::Cave
        } else if frontier == Some(crystal_render_api::VisualFrontierVenue::Lighthouse) {
            VisualBattleEnvironment::Water
        } else if frontier.is_some() {
            VisualBattleEnvironment::Interior
        } else {
            immersive_battle_environment_at(
                &snapshot.overworld.map_name, environment, snapshot.seasonal_water,
                &snapshot.progression.time,
                matches!(snapshot.overworld.mode, MovementMode::Surf | MovementMode::SurfPika),
                battle.battle_type == "BATTLETYPE_FISH",
                map.map(|m| ((m.attributes.width * 2, m.attributes.height * 2),
                    snapshot.overworld.tile, snapshot.overworld.facing)),
            )
        },
        ..Default::default()
    };
    if frame.fieldhouse().is_some() {
        frame.environment = VisualBattleEnvironment::Interior;
        frame.field = None;
    }
    frame.trainers = immersive_battle_trainers(snapshot, battle, shell);
    #[cfg(not(target_arch = "wasm32"))]
    if preparing && !frame.use_source_scene && art.battle_models.pictures_pending(shell) {
        // Terrain and trainers can start immediately. Never publish incomplete
        // battlers or invoke a synchronous PNG decode while their job runs.
        frame.models_pending = true;
        frame.doubles = battle.is_double.then(Default::default);
        commands.insert_resource(frame);
        return Ok(());
    }
    if battle.is_double {
        capture_double_battle(&mut frame, snapshot, battle, shell, art, images)?;
        #[cfg(not(target_arch = "wasm32"))]
        art.battle_models.prepare(shell, &mut frame);
        commands.insert_resource(frame);
        return Ok(());
    }
    // The opponent's classic exit precedes a dialogue pause. Throw only
    // when the actual send-out starts, so the ball never hangs over a text
    // box. Keep the normal 36-tick deadline and the separate shiny clock.
    let mut presentation = shell.visible_send_out_animation.clone();
    let mut winding_up = false;
    if frame.map_id.starts_with("Mn")
        && let Some(send) = presentation.as_mut()
        && send.side == crate::core::battle::turn::BattleSide::Enemy
        && send.frame < VisibleSendOutAnimation::NORMAL_FRAMES
        && let Some(trainer) = frame.trainers[1].as_mut()
    {
        const ARRIVAL: u8 = 18;
        winding_up = send.frame < ARRIVAL;
        if send.frame <= ARRIVAL {
            trainer.release_progress = Some(f32::from(send.frame) / f32::from(ARRIVAL));
        }
        send.frame = send.frame.saturating_sub(ARRIVAL);
    }
    let animation = shell.visible_move_animations.front();
    let mut source_pictures: [Option<SpriteFrame>; 2] = [None, None];
    let (player_visible, enemy_visible) = visible_move_battler_visibility(animation);
    let (player_art, enemy_art) = visible_move_battler_art_overrides(animation);
    let (player_species, enemy_species) = visible_move_battler_species_overrides(animation);
    let (player_shiny, enemy_shiny) = visible_move_battler_shiny_overrides(animation);
    let pending_faints = visible_pending_faint_sides(shell);
    let player = battle.active_player_party_index.and_then(|index| {
        snapshot
            .party
            .slots
            .iter()
            .find(|slot| slot.index == index)
            .map(|slot| &slot.pokemon)
    });
    for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
        let is_player = side == VisualBattleSide::Player;
        let Some(pokemon) = (if is_player {
            player
        } else {
            Some(&battle.enemy_pokemon)
        }) else {
            continue;
        };
        let art_override = if is_player { player_art } else { enemy_art };
        let species_override = if is_player {
            player_species
        } else {
            enemy_species
        };
        let transformed = if is_player {
            battle.player_transformed_species.as_deref()
        } else {
            battle.enemy_transformed_species.as_deref()
        };
        let transform_pending = animation.is_some_and(|animation| {
            animation.started
                && animation.animation_label == "BattleAnim_Transform"
                && animation.player_move == is_player
                && art_override != VisibleBattlerArtOverride::Transform
        });
        let opposite_species = if is_player {
            Some(
                battle
                    .enemy_transformed_species
                    .as_deref()
                    .unwrap_or(&battle.enemy_pokemon.species.id),
            )
        } else {
            battle
                .player_transformed_species
                .as_deref()
                .or_else(|| player.map(|p| p.species.id.as_str()))
        };
        let species = species_override
            .or_else(|| {
                (art_override == VisibleBattlerArtOverride::Transform)
                    .then_some(opposite_species)
                    .flatten()
            })
            .or_else(|| if transform_pending { None } else { transformed })
            .unwrap_or(&pokemon.species.id);
        #[cfg(target_arch = "wasm32")]
        prepare_regional_species(&shell.asset_root, species);
        let substitute = match art_override {
            VisibleBattlerArtOverride::Substitute => true,
            VisibleBattlerArtOverride::Pokemon => false,
            _ => {
                if is_player {
                    battle.player_substitute_hp > 0
                } else {
                    battle.enemy_substitute_hp > 0
                }
            }
        };
        let minimize = art_override == VisibleBattlerArtOverride::Minimize;
        let dvs = if transform_pending {
            pokemon.dvs
        } else if is_player {
            battle.player_transformed_dvs.unwrap_or(pokemon.dvs)
        } else {
            battle.enemy_transformed_dvs.unwrap_or(pokemon.dvs)
        };
        let shiny = (if is_player { player_shiny } else { enemy_shiny })
            .unwrap_or_else(|| visible_dvs_are_shiny(dvs));
        let frontpic_frame = if is_player {
            0
        } else {
            shell
                .visible_frontpic_animation
                .as_ref()
                .filter(|animation| animation.species_id == battle.enemy_pokemon.species.id)
                .map(|animation| animation.frame)
                .unwrap_or(0)
        };
        let source_frame = if minimize {
            battle_minimize_frame(art, &shell.asset_root, images)?.clone()
        } else if substitute {
            battle_substitute_frames(art, &shell.asset_root, images)?[usize::from(is_player)]
                .clone()
        } else {
            pokemon_animation_frame_for_art(
                art,
                &shell.asset_root,
                &pokemon_asset_id_for_dvs(species, dvs),
                if is_player {
                    PokemonSpriteSide::Back
                } else {
                    PokemonSpriteSide::Front
                },
                shiny,
                frontpic_frame,
                images,
            )
            .context("immersive battle fallback source art unavailable")?
        };
        let source_frame = if !is_player && !minimize && !substitute {
            battle_padded_frontpic(art, images, &source_frame)?
        } else {
            source_frame
        };
        let send_out = presentation.as_ref().filter(|animation| {
            (animation.side == crate::core::battle::turn::BattleSide::Player) == is_player
        });
        let reveal_tiles = send_out.and_then(VisibleSendOutAnimation::battler_clip_tiles);
        let source_frame = if let Some(tiles) = reveal_tiles {
            battle_pic_resize_frame(art, images, &source_frame,
                if is_player { PokemonSpriteSide::Back } else { PokemonSpriteSide::Front }, tiles)?
        } else {
            source_frame
        };
        let neutral_picture = source_frame.clone();
        source_pictures[side.index()] = Some(neutral_picture.clone());
        let started = animation.filter(|a| a.started);
        let clips = visible_move_battler_clip_tiles(started);
        let remove = visible_remove_mon_clips(started);
        let extraction = immersive_picture_extractions(started, art)[side.index()];
        let clip = if is_player { clips.0 } else { clips.1 };
        let remove = if is_player { remove.0 } else { remove.1 };
        let source_picture = clip.is_some() || remove.is_some() || extraction.is_some();
        let source_frame = if source_picture {
            let frame = if !minimize && !substitute && let Some(tiles) = clip {
                battle_pic_resize_frame(art, images, &source_frame,
                    if is_player { PokemonSpriteSide::Back } else { PokemonSpriteSide::Front }, tiles)?
            } else { source_frame };
            let mask = immersive_picture_mask(frame.size,
                if minimize || substitute { clip } else { None }, remove, extraction, false);
            immersive_masked_picture(art, images, &frame, mask)?
        } else { source_frame };
        if source_picture {
            if let Some(pixels) = images.get(&neutral_picture.handle).and_then(|image| image.data.as_ref()) {
                art.battle_source_palette_cache.entry(source_frame.handle.id())
                    .or_insert_with(|| immersive_source_palette(pixels));
            }
            frame.cues.push(VisualBattleCue {
                kind: VisualBattleCueKind::SourcePicture, side,
                move_id: Arc::from("SOURCE_PICTURE"), element: Arc::from("NORMAL"),
                progress: 0., damaging: false,
            });
        }
        let size = if minimize || substitute {
            Vec2::splat(16.0)
        } else {
            source_frame.size
        };
        let anchor = if is_player {
            Vec2::new(16.0, 48.0)
        } else {
            Vec2::new(96.0, 0.0)
        };
        let source_rect = Rect::from_corners(anchor, anchor + size);
        let opaque = match art
            .battle_source_bounds_cache
            .entry(neutral_picture.handle.id())
        {
            std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let image = images
                    .get(&neutral_picture.handle)
                    .context("source battler bounds image")?;
                *entry.insert(immersive_source_opaque_bounds(
                    &image.data.as_ref().expect("CPU image pixels"),
                    source_frame.size,
                ))
            }
        };
        let texture_scale = size / source_frame.size;
        let source_opaque_rect = Rect::from_corners(
            anchor + opaque.min * texture_scale,
            anchor + opaque.max * texture_scale,
        );
        let unchecked = if is_player {
            battle.player_spikes_zero_hp_unchecked
        } else {
            battle.enemy_spikes_zero_hp_unchecked
        };
        let semi_invulnerable = if is_player {
            battle.player_semi_invulnerable
        } else {
            battle.enemy_semi_invulnerable
        };
        let send_out_pending = if is_player {
            shell.battle_player_send_out_pending
                || (shell.battle_entry_messages_remaining == 0
                    && shell
                        .battle_messages
                        .front()
                        .is_some_and(|message| visible_message_is_player_send_out(message)))
        } else {
            shell.battle_enemy_send_out_pending
        };
        let exiting = shell
            .visible_trainer_exit_animation
            .as_ref()
            .is_some_and(|exit| {
                (exit.side == crate::core::battle::turn::BattleSide::Player) == is_player
            });
        let entry_visible = shell.visible_battle_sliding_intro.is_none()
            && if is_player {
                shell.battle_entry_messages_remaining == 0
                    && battle.battle_type != "BATTLETYPE_TUTORIAL"
            } else {
                visible_trainer_result_frame(shell).is_none()
                    && (!matches!(battle.kind, RuntimeBattleKind::Trainer { .. })
                        || shell.battle_entry_messages_remaining < 2)
            };
        let visible = entry_visible
            && (pokemon.hp > 0 || unchecked || pending_faints[side.index()])
            && (if is_player {
                player_visible
            } else {
                enemy_visible
            })
            && (!semi_invulnerable
                || visible_move_reveals_hidden_user(animation, is_player))
            && !send_out_pending
            && !exiting
            && send_out.is_none_or(|animation| animation.battler_scale() > 0.0)
            && (is_player
                || !shell
                    .visible_capture_animation
                    .as_ref()
                    .is_some_and(VisibleCaptureAnimation::enemy_hidden));
        let pokedex_size_m = snapshot
            .presentation
            .pokedex_entries
            .get(species)
            .filter(|entry| entry.species == species)
            .and_then(|entry| pokedex_dimension_meters(entry.height_digits));
        frame.battlers[side.index()] = Some(VisualBattleBattler {
            side,
            species_id: Arc::from(species),
            unown_form: species.eq_ignore_ascii_case("UNOWN").then(|| dvs.unown_letter()),
            pokedex_size_m,
            party_index: if is_player {
                battle.active_player_party_index
            } else {
                battle.active_enemy_party_index
            },
            texture: source_frame.handle,
            texture_size: source_frame.size,
            source_rect,
            source_opaque_rect,
            visible,
            allow_species_model: !substitute && !minimize && pokedex_size_m.is_some(),
            shiny,
            model_palette: if shiny && !substitute && !minimize {
                let asset_id = pokemon_asset_id_for_dvs(species, dvs);
                let side = if is_player { PokemonSpriteSide::Back } else { PokemonSpriteSide::Front };
                Some(battle_model_palette(art, &shell.asset_root, &asset_id, side)?)
            } else { None },
        });
    }
    if let Some(capture) = shell.visible_capture_animation.as_ref() {
        frame.capture = Some(visible_capture_present_state(capture));
        if immersive_capture_prototype_enabled()
            && immersive_capture_source_supported(shell, snapshot, &frame.battlers)
        {
            frame.use_source_scene =
                immersive_battle_requires_source_scene_supported(shell, false, true);
        }
    }
    if let Some(animation) = animation.filter(|animation| animation.started) {
        frame.source = if shell.visible_move_audio_wait.is_none() {
            Some(capture_immersive_source_frame(
                snapshot,
                animation,
                &frame.battlers,
                art,
                &shell.asset_root,
                images,
            )?)
        } else {
            None
        };
        if immersive_modeled_rows_enabled(animation, immersive_row_prototype_enabled())
            && immersive_row_prototype_supported(animation, &frame.battlers)
            && art.battle_object_runtime.as_ref().is_some_and(|playback| {
                immersive_row_prototype_oam_supported(&playback.battler_rows)
            })
            && let Some(source) = &mut frame.source
        {
            if animation.move_id == "TACKLE" {
                // Tackle is a source LCD band scroll. Moving the whole actor
                // as well would apply the same displacement twice.
                source.battler_offsets = [Vec2::ZERO; 2];
                source.line_x_offsets = immersive_row_prototype_tackle_scx(animation);
            }
            if let Some(source) = &frame.source {
                frame.cues.retain(|cue| cue.kind != VisualBattleCueKind::SourcePicture
                    || source.battler_rows[cue.side.index()].is_none());
            }
            frame.use_source_scene = immersive_battle_requires_source_scene_inner(shell, true);
        }
        if let Some(source) = &mut frame.source {
            immersive_source_picture_rows(source, animation, &source_pictures, art, images)?;
            retain_complete_immersive_source_placement(&mut source.objects);
        }
        let side = if animation.player_move {
            VisualBattleSide::Player
        } else {
            VisualBattleSide::Enemy
        };
        let move_data = snapshot
            .moves
            .iter()
            .find(|entry| entry.move_id == animation.move_id);
        if let Some(kind) = immersive_program_cue(
            &frame.map_id,
            &animation.move_id,
            &animation.animation_label,
            move_data.is_some(),
        ) {
            frame.cues.push(VisualBattleCue {
                kind,
                side,
                move_id: Arc::from(animation.move_id.as_str()),
                element: Arc::from(move_data.map_or("NORMAL", |entry| entry.move_type.as_str())),
                progress: immersive_battle_progress(
                    u32::from(animation.frame),
                    u32::from(animation.total_frames),
                ),
                damaging: move_data.is_some_and(|entry| entry.power > 0),
            });
        }
    }
    // Failure EnterMon and retained success outlive the old capture cue. OAM
    // publication follows its real lifetime and shares classic's exact clock.
    if !animation.is_some_and(|animation| animation.started)
        && shell.visible_send_out_animation.is_none()
        && shell.visible_move_audio_wait.is_none()
        && let Some(capture) = shell
            .visible_capture_animation
            .as_ref()
            .filter(|capture| capture.retained_objects_visible())
    {
        let source_animation = visible_capture_source_animation(capture);
        frame.source = Some(capture_immersive_source_frame_with_capture(
            snapshot,
            &source_animation,
            &frame.battlers,
            art,
            &shell.asset_root,
            images,
            Some(capture),
            None,
        )?);
    }
    if let Some(send_out) = presentation.as_ref().filter(|_| !winding_up) {
        if !send_out.shiny || send_out.frame < VisibleSendOutAnimation::NORMAL_FRAMES {
            frame.source = Some(capture_immersive_send_out_frame(
                snapshot, send_out, &frame.battlers, art, &shell.asset_root, images,
            )?);
        } else {
            frame.source = Some(capture_immersive_source_frame(
                snapshot, &visible_send_out_shiny_source_animation(send_out),
                &frame.battlers, art, &shell.asset_root, images,
            )?);
        }
        frame.cues.push(VisualBattleCue {
            kind: VisualBattleCueKind::SendOut,
            side: if send_out.side == crate::core::battle::turn::BattleSide::Player {
                VisualBattleSide::Player
            } else {
                VisualBattleSide::Enemy
            },
            move_id: Arc::from("SEND_OUT"),
            element: Arc::from("NORMAL"),
            progress: immersive_battle_progress(
                u32::from(send_out.frame),
                u32::from(send_out.total_frames()),
            ),
            damaging: false,
        });
    }
    if let Some(capture) = shell.visible_capture_animation.as_ref().filter(|capture| {
        capture.retained_objects_visible()
            && (capture.blocked
                || capture.frame < capture.enemy_hidden_frame()
                || capture.enemy_hidden())
    }) {
        frame.cues.push(VisualBattleCue {
            kind: if capture.blocked {
                VisualBattleCueKind::CaptureDeflect
            } else {
                VisualBattleCueKind::Capture
            },
            side: VisualBattleSide::Enemy,
            move_id: Arc::from(capture.ball_id.as_str()),
            element: Arc::from("NORMAL"),
            progress: immersive_battle_progress(
                u32::from(capture.frame),
                u32::from(if capture.blocked {
                    capture.total_frames()
                } else {
                    capture.opening_lid_frame()
                }),
            ),
            damaging: false,
        });
    }
    // Impact only follows the visible HP tween. A move animation does not
    // imply a hit: misses/protect/status actions must not manufacture damage.
    if let Some(tween) = shell
        .battle_hp_tween
        .as_ref()
        .filter(|_| !visible_battle_animation_owns_frame(shell))
    {
        for (side, current, target) in [
            (
                VisualBattleSide::Player,
                tween.player_pixels,
                tween.player_target_pixels,
            ),
            (
                VisualBattleSide::Enemy,
                tween.enemy_pixels,
                tween.enemy_target_pixels,
            ),
        ] {
            if current > target {
                frame.cues.push(VisualBattleCue {
                    kind: VisualBattleCueKind::Impact,
                    side,
                    move_id: Arc::from("VISIBLE_HP_LOSS"),
                    element: Arc::from("NORMAL"),
                    progress: 1.0 - f32::from(current.saturating_sub(target)) / 48.0,
                    damaging: true,
                });
            }
        }
    }
    debug_assert!(frame.validate().is_ok());
    if preparing {
        // Exercise the actual actor/material pipelines in the hidden image.
        // Source timing still controls the first presented battle frame.
        for battler in frame.battlers.iter_mut().flatten() { battler.visible = true; }
        frame.cues.clear();
        frame.source = None;
    }
    #[cfg(not(target_arch = "wasm32"))]
    art.battle_models.prepare(shell, &mut frame);
    commands.insert_resource(frame);
    Ok(())
}

/// The same four smoke frames and two picture-bank reveals as the classic
/// renderer, projected over the retained arena. No second animation clock.
fn capture_immersive_send_out_frame(
    snapshot: &RuntimeShellSnapshot,
    animation: &VisibleSendOutAnimation,
    battlers: &[Option<VisualBattleBattler>; 2],
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<VisualBattleSourceFrame> {
    let mut source = VisualBattleSourceFrame {
        frame: u16::from(animation.frame),
        bgp: 0xe4,
        battler_bgps: [0xe4; 2],
        battler_palettes: [[[1.0; 4]; 4]; 2],
        battler_textures: std::array::from_fn(|index| battlers[index].as_ref()
            .map_or_else(Handle::default, |battler| battler.texture.clone())),
        battler_offsets: [Vec2::ZERO; 2],
        screen_offset: Vec2::ZERO,
        line_x_offsets: None,
        line_y_offsets: None,
        objects: Vec::new(),
        battler_rows: [None; 2],
    };
    let index = usize::from(animation.frame / 3);
    if index < 4 {
        let ball = capture_art::send_out_ball(snapshot, animation.side);
        let smoke = battle_send_out_poof_frames(art, root, images, ball)?[index].clone();
        let player = animation.side == crate::core::battle::turn::BattleSide::Player;
        let side = if player { VisualBattleSide::Player } else { VisualBattleSide::Enemy };
        source.objects.push(VisualBattleSourceObject {
            slot: 0,
            object_id: Arc::from("SEND_OUT_POOF"),
            texture: smoke.handle.clone(),
            neutral_texture: smoke.handle,
            center: send_out_poof_center(animation.side),
            size: smoke.size,
            uv_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            placement: Some(crystal_render_api::VisualBattleSourcePlacement::BattlerLocal { side }),
        });
    }
    Ok(source)
}

/// Adapt only the interpreter's current presented frame. The source object
/// runtime is shared with the classic draw: advancing twice to the same tick
/// is a no-op, so F3 neither restarts nor doubles the source program.
fn capture_immersive_source_frame(
    snapshot: &RuntimeShellSnapshot,
    animation: &VisibleMoveAnimation,
    battlers: &[Option<VisualBattleBattler>; 2],
    art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<VisualBattleSourceFrame> {
    capture_immersive_source_frame_with_capture(
        snapshot, animation, battlers, art, asset_root, images, None, None,
    )
}

fn capture_immersive_source_frame_with_capture(
    snapshot: &RuntimeShellSnapshot,
    animation: &VisibleMoveAnimation,
    battlers: &[Option<VisualBattleBattler>; 2],
    art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    images: &mut Assets<Image>,
    capture: Option<&VisibleCaptureAnimation>,
    clip: Option<&double_motion::DoubleClip>,
) -> Result<VisualBattleSourceFrame> {
    #[cfg(feature = "operation-trace")]
    let _span = bevy::log::info_span!("crystal_battle_source_extract").entered();
    let bundle = battle_anim_render_bundle(art, snapshot)?;
    let mut playback = match art.battle_object_runtime.take() {
        Some(playback)
            if playback.source == animation.object_events
                && playback.bg_source == animation.bg_events
                && playback.move_id == animation.move_id
                && playback.player == animation.player_move
                && playback.label == animation.animation_label
                && u32::from(animation.frame) + 1 >= playback.next_tick =>
        {
            playback
        }
        _ => new_visible_battle_objects(&bundle, animation)?,
    };
    advance_visible_battle_objects(&mut playback, &bundle, animation)?;
    let oam_layer = visible_battle_oam_layer(&playback);
    let live_slots = visible_capture_oam_slots(&playback, capture);
    let battler_palettes =
        visible_battle_object_battler_palettes(snapshot, asset_root, animation, &live_slots, clip)?;
    let live_battler_rows = playback.battler_rows.clone();
    let object_obp0_write = playback.obp0_write;
    art.battle_object_runtime = Some(playback);
    let mut registers = visible_battle_dmg_palette_registers(Some(animation));
    if let Some((tick, value)) = object_obp0_write {
        if registers
            .obp0_write_frame
            .is_none_or(|frame| tick >= u32::from(frame))
        {
            registers.obp0 = value;
        }
    }
    let (player_bgp, enemy_bgp) = visible_move_battler_bgps(Some(animation));
    let (player_offset, enemy_offset) = visible_move_battler_offsets(Some(animation));
    let source_scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let mut source = VisualBattleSourceFrame {
        frame: animation.frame,
        bgp: registers.bgp,
        battler_bgps: [
            player_bgp.unwrap_or(registers.bgp),
            enemy_bgp.unwrap_or(registers.bgp),
        ],
        battler_palettes: [[[1.0; 4]; 4]; 2],
        battler_textures: [Handle::default(), Handle::default()],
        battler_offsets: [
            player_offset.truncate() / source_scale,
            enemy_offset.truncate() / source_scale,
        ],
        screen_offset: visible_move_screen_offset(Some(animation)).truncate() / source_scale,
        line_x_offsets: visible_battle_line_x_offsets(Some(animation)),
        line_y_offsets: visible_battle_line_y_offsets(Some(animation)),
        objects: Vec::with_capacity(10),
        battler_rows: if immersive_modeled_rows_enabled(animation, immersive_row_prototype_enabled())
            && immersive_row_prototype_supported(animation, battlers)
        {
            immersive_row_prototype_rows(animation, &live_battler_rows, oam_layer)
        } else {
            [None; 2]
        },
    };
    for (index, battler) in battlers.iter().enumerate() {
        let Some(battler) = battler else {
            continue;
        };
        // Source sprite images are immutable cached frames. Palette flashes
        // create separate images, so reading the neutral palette once per
        // source texture preserves all register changes without sorting an
        // entire scaled battler image on each source animation sample.
        let palette = match art.battle_source_palette_cache.entry(battler.texture.id()) {
            std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let image = images
                    .get(&battler.texture)
                    .context("source battler palette image")?;
                *entry.insert(immersive_source_palette(&image.data.as_ref().expect("CPU image pixels")))
            }
        };
        source.battler_palettes[index] = palette;
        source.battler_textures[index] = if source.battler_bgps[index] == 0xe4 {
            battler.texture.clone()
        } else {
            battle_battler_bgp_frame(
                art,
                images,
                &SpriteFrame {
                    handle: battler.texture.clone(),
                    size: battler.texture_size,
                },
                source.battler_bgps[index],
            )?
            .handle
        };
    }
    for (slot, live) in live_slots.iter().enumerate() {
        let Some(live) = live.as_ref().filter(|live| !live.oam.entries.is_empty()) else {
            continue;
        };
        let VisibleMoveObjectCommand::Spawn { object_id, .. } =
            &animation.object_events[live.event_index].command
        else {
            continue;
        };
        let object = &bundle["objects"][object_id];
        let frame = &bundle["framesets"][live.frameset][live.frame];
        let palette = battle_object_palette_name(live.bytes[5] & 7)?;
        let mut render = |obp0, obp1| {
            battle_anim_rendered_frame_with_battler_palettes(
                art,
                &bundle,
                asset_root,
                object_id,
                object,
                live.frameset,
                live.frame,
                frame,
                !animation.player_move,
                false,
                false,
                Some(palette),
                obp0,
                obp1,
                Some(&live.oam),
                &battler_palettes,
                capture.map(|capture| capture.ball_id.as_str()),
                images,
            )
        };
        let rendered = render(registers.obp0, registers.obp1)?;
        let neutral = if registers.obp0 == 0xe4 && registers.obp1 == 0xe4 {
            rendered.clone()
        } else {
            render(0xe4, 0xe4)?
        };
        let size = rendered.sprite.size / source_scale;
        let top_left = Vec2::new(
            (live.oam.origin.0 - 8 + i32::from(rendered.offset_x)) as f32,
            (live.oam.origin.1 - 16
                + i32::from(rendered.offset_y)
                + visible_rollout_object_y_offset(animation, slot)) as f32,
        );
        let Some(clip) = visible_battle_object_clip(top_left, size) else {
            continue;
        };
        source.objects.push(VisualBattleSourceObject {
            slot,
            object_id: Arc::from(object_id.as_str()),
            texture: rendered.sprite.handle,
            neutral_texture: neutral.sprite.handle,
            center: clip.screen.center(),
            size: clip.screen.size(),
            uv_rect: Rect::from_corners(clip.texture.min / size, clip.texture.max / size),
            placement: immersive_battle_source_placement(animation, &bundle, live),
        });
    }
    retain_complete_immersive_source_placement(&mut source.objects);
    Ok(source)
}

fn immersive_source_palette(pixels: &[u8]) -> [[f32; 4]; 4] {
    let mut colors: Vec<_> = pixels
        .chunks_exact(4)
        .filter(|pixel| pixel[3] != 0)
        .map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect();
    colors.sort_unstable();
    colors.dedup();
    colors.sort_by_key(|c| {
        std::cmp::Reverse(u32::from(c[0]) * 299 + u32::from(c[1]) * 587 + u32::from(c[2]) * 114)
    });
    if colors.len() < 4 {
        colors.insert(0, [255; 3]);
    }
    std::array::from_fn(|shade| {
        let color = colors.get(shade).unwrap_or_else(|| colors.last().unwrap());
        [
            f32::from(color[0]) / 255.0,
            f32::from(color[1]) / 255.0,
            f32::from(color[2]) / 255.0,
            1.0,
        ]
    })
}

// Residual status and item effects share the move queue. Keep their source
// objects and timing without making a Minnesota patient launch an attack.
fn immersive_program_cue(
    map: &str,
    id: &str,
    label: &str,
    catalog_move: bool,
) -> Option<VisualBattleCueKind> {
    match id {
        "FAINT_MON" => Some(VisualBattleCueKind::Faint),
        "RETURN_MON" => Some(VisualBattleCueKind::Withdraw),
        _ if label == "BattleAnim_ReturnMon" => Some(VisualBattleCueKind::Withdraw),
        _ if !catalog_move && map.starts_with("Mn") => None,
        _ => Some(VisualBattleCueKind::Move),
    }
}

#[cfg(test)]
#[test]
fn regional_status_and_item_effects_keep_the_actor_at_rest() {
    use VisualBattleCueKind::{Faint, Move, Withdraw};
    let classify = |id, label, known| immersive_program_cue("MnDevilsKettle", id, label, known);
    assert_eq!(classify("ITEM_RECOVERY", "BattleAnim_Recover", false), None);
    assert_eq!(classify("BattleAnim_Psn", "BattleAnim_Psn", false), None);
    assert_eq!(classify("RECOVER", "BattleAnim_Recover", true), Some(Move));
    assert_eq!(classify("FAINT_MON", "", false), Some(Faint));
    assert_eq!(classify("RETURN_MON", "", false), Some(Withdraw));
    assert_eq!(classify("", "BattleAnim_ReturnMon", false), Some(Withdraw));
    assert_eq!(
        immersive_program_cue("Route29", "ITEM_RECOVERY", "", false),
        Some(Move)
    );
}

fn immersive_battle_progress(frame: u32, total: u32) -> f32 {
    (frame as f32 / total.max(1) as f32).clamp(0.0, 1.0)
}

/// Read the authoritative published water phase, not Icefields in a name.
/// The runtime can defer thaw/freezing until a player reaches land; a
/// fresh calendar sample must not contradict that live traversal decision.
fn immersive_battle_environment_at(
    map: &str, environment: &str,
    phase: crystal_core::northstar::winter_water::Phase,
    time: &crystal_core::systems::time::TimeState,
    surfing: bool, fishing: bool,
    cast_site: Option<((u16, u16), crystal_core::world::map::TilePosition, crystal_core::world::map::Direction)>,
) -> VisualBattleEnvironment {
    use crystal_core::northstar::winter_water::Phase;
    if map.starts_with("Mn") && surfing {
        return VisualBattleEnvironment::Water;
    }
    // The classic scene already distinguishes an authenticated fishing hole
    // from a flowing channel on the same mixed watershed. Consume exactly
    // that predicate at this presentation boundary, using the actual legal
    // fishing battle, local tile, facing, original map bounds and retained
    // water phase. A snowy map alone does not authorize an ice arena.
    if fishing && cast_site.is_some_and(|(bounds, tile, facing)| {
        minnesota_battle_backdrop::outdoor_water_scene(
            map, phase, outdoor_weather_policy::snow_cover(time),
            environment.eq_ignore_ascii_case("WATER"), true, Some(bounds), tile, facing,
        ).1
    }) {
        return VisualBattleEnvironment::Ice;
    }
    if map == "MnRainyRiverIcefields" {
        let frozen = match phase {
            Phase::Native => outdoor_weather_policy::snow_cover(time),
            phase => phase.frozen(),
        };
        return if frozen && !fishing {
            VisualBattleEnvironment::Ice
        } else if fishing || environment.eq_ignore_ascii_case("WATER") {
            VisualBattleEnvironment::Water
        } else {
            VisualBattleEnvironment::Meadow
        };
    }
    immersive_battle_environment(map, environment)
}

fn immersive_battle_environment(map: &str, environment: &str) -> VisualBattleEnvironment {
    if let Some(region) = map.strip_prefix("Mn") {
        return if crystal_voxel_view::minnesota_ice_cave(map) || region == "StillrootGrove"
            || (region.contains("Icefields") && region != "RainyRiverIcefields") {
            VisualBattleEnvironment::Ice
        } else if environment.eq_ignore_ascii_case("CAVE") || region.contains("Tunnel") {
            VisualBattleEnvironment::Cave
        } else if ["INDOOR", "GATE", "DUNGEON"].iter().any(|s| environment.eq_ignore_ascii_case(s))
            || region.ends_with("Gym")
        {
            VisualBattleEnvironment::Interior
        } else if environment.eq_ignore_ascii_case("FOREST")
            || region.ends_with("Northwoods")
            || region.contains("Woods")
            || region.contains("Forest")
            || region.starts_with("PreservePine")
        {
            VisualBattleEnvironment::Forest
        } else if environment.eq_ignore_ascii_case("WATER")
            || matches!(region, "BoundaryWaters" | "ElyShorePass" | "DevilsKettle")
            || region.starts_with("MississippiConfluence")
        {
            VisualBattleEnvironment::Water
        } else {
            VisualBattleEnvironment::Meadow
        };
    }
    let map = map.to_ascii_lowercase();
    let environment = environment.to_ascii_lowercase();
    if map.contains("icepath") {
        VisualBattleEnvironment::Ice
    } else if environment.contains("cave") || map.contains("cave") || map.contains("tunnel") {
        VisualBattleEnvironment::Cave
    } else if environment.contains("water") || map.contains("whirl") {
        VisualBattleEnvironment::Water
    } else if map.contains("forest") {
        VisualBattleEnvironment::Forest
    } else if environment.contains("indoor")
        || environment.contains("gate")
        || environment.contains("dungeon")
    {
        VisualBattleEnvironment::Interior
    } else {
        VisualBattleEnvironment::Meadow
    }
}

/// Park only replaced visual layers. Controls, text, HP, PP, choices and their
/// input ownership remain exclusively in the production classic shell.
fn sync_immersive_battle_layers(
    mut commands: Commands,
    status: Res<crystal_voxel_view::BattleViewStatus>,
    frame: Res<VisualBattleFrame>,
    world_status: Res<crystal_voxel_view::VoxelViewStatus>,
    mut cameras: Query<&mut Camera, With<MainCameraMarker>>,
    settings: Res<crystal_voxel_view::VoxelViewSettings>,
    rendered: Res<RenderedViewport>,
    shell: Res<BevyRuntimeShell>,
    hud: Query<
        (
            Entity,
            &Transform,
            Option<&ImmersiveBattleUiSource>,
            Option<&bevy::camera::visibility::RenderLayers>,
        ),
        With<BattleHudMarker>,
    >,
    replaced: Query<
        (
            Entity,
            Option<&bevy::camera::visibility::RenderLayers>,
            Option<&ImmersiveBattleSourceObject>,
            Option<&BattlePortraitMarker>,
            Has<northstar_cast::Opponent>,
            Option<&BattleTransitionMarker>,
        ),
        Or<(
            With<FixedBattleCanvasMarker>,
            With<BattleBattlerMarker>,
            With<BattlePortraitMarker>,
            With<ImmersiveBattleReplaced>,
            With<BattleTransitionMarker>,
        )>,
    >,
    overlay_enabled: Option<ResMut<ImmersiveBattleSourceOverlayEnabled>>,
) {
    // Only the modeled world renders directly to the window. Battle is an
    // offscreen LCD quad, so clear its uncovered margins on every frame.
    // Clear the underlying 3D pass while the player still sees the classic
    // field. The world camera must keep drawing to specialize its pipelines.
    let world_visible = world_status.active && !rendered.classic_field_visible;
    let clear = immersive_composite_clear_color(world_visible, status.active);
    for mut camera in &mut cameras {
        use bevy::camera::ClearColorConfig::{Default, None};
        if !matches!(
            (clear, camera.clear_color),
            (Default, Default) | (None, None)
        ) {
            camera.clear_color = clear;
        }
    }
    let active = settings.enabled
        && status.active
        && !rendered.title_active
        && shell.visible_battle_transition.is_none()
        && !(shell.pokedex_menu_open
            && shell.pokedex_scripted_entry
            && shell.pending_standard_capture.is_some());
    // LCD scroll owns the BG plane, never source OAM. Keep every source object
    // in the native HUD pass throughout the move, including zero-scroll frames,
    // so global-only shake cannot shift it or switch its renderer mid-sequence.
    let retain_source_objects = active && frame.source.is_some();
    let world_entry = settings.enabled && world_visible && shell.visible_battle_transition.is_some();
    // Keep the entry wipe clear. During the 3D shot, a color portrait
    // supplies the Minnesota opponent when no matching rig is present.
    let hide_portraits = settings.enabled && !rendered.title_active
        && (status.active || world_visible);
    let show_cast = active && northstar_cast::show_portrait(&frame, &status);
    for (entity, layers, source_object, portrait, cast_opponent, transition) in &replaced {
        let replaced = (hide_portraits && portrait.is_some())
            || (world_entry && transition.is_some())
            || (active && !(retain_source_objects && source_object.is_some()));
        set_immersive_hidden_layer(
            &mut commands,
            entity,
            layers,
            replaced && !(show_cast && cast_opponent),
        );
    }
    if let Some(mut enabled) = overlay_enabled {
        enabled.enabled = retain_source_objects;
        enabled.park_classic = active && !retain_source_objects;
    }
    // The classic clear sprites are opaque erasers. Hiding only the white
    // eraser would resurrect the erased HUD. Apply the same source-space
    // mask to the underlying HUD entities before parking the eraser itself.
    let mut cleared = shell.battle_fainted_hud;
    if shell.visible_move_animations.front().is_some_and(|animation| {
        animation.started
            && shell.visible_move_audio_wait.is_none()
            && shell.runtime.data().moves.contains_key(&animation.move_id)
    }) {
        // Let the complete presented move breathe. The classic animation
        // clears HUD glyphs transiently; retaining a backing creates blank
        // cards over the scene. Values and source transforms remain owned
        // by the controller and return with the normal post-move redraw.
        cleared = [true; 2];
    }
    for (entity, transform, source, layers) in &hud {
        let source_transform = source.map_or(*transform, |source| source.0);
        if active
            && immersive_battle_hud_is_erased(source_transform.translation.truncate(), cleared)
        {
            set_immersive_hidden_layer(&mut commands, entity, layers, true);
        } else if replaced.get(entity).is_err() {
            set_immersive_hidden_layer(&mut commands, entity, layers, false);
        }
    }
}

fn set_immersive_hidden_layer(
    commands: &mut Commands,
    entity: Entity,
    current: Option<&bevy::camera::visibility::RenderLayers>,
    hidden: bool,
) {
    let hidden_layer = bevy::camera::visibility::RenderLayers::layer(
        crystal_voxel_view::HIDDEN_CLASSIC_WORLD_RENDER_LAYER,
    );
    if hidden && current != Some(&hidden_layer) {
        commands.entity(entity).insert(hidden_layer);
    } else if !hidden && current.is_some() {
        commands
            .entity(entity)
            .remove::<bevy::camera::visibility::RenderLayers>();
    }
}

fn immersive_composite_clear_color(
    world_active: bool,
    _battle_active: bool,
) -> bevy::camera::ClearColorConfig {
    // Battles now composite an offscreen image inside the original LCD. Clear
    // its uncovered window margins; only the window-rendered world is loaded.
    if world_active {
        bevy::camera::ClearColorConfig::None
    } else {
        bevy::camera::ClearColorConfig::Default
    }
}

fn immersive_battle_hud_is_erased(point: Vec2, cleared: [bool; 2]) -> bool {
    [
        (cleared[0], 9.0, 7.0, 11.0, 5.0),
        (cleared[1], 1.0, 0.0, 10.0, 4.0),
    ]
    .into_iter()
    .any(|(cleared, left, top, width, height)| {
        let (x, y) = field_window_center(left, top, width, height);
        let extent = Vec2::new(width, height) * TILE_SIZE * 0.5;
        cleared && (point - Vec2::new(x, y)).abs().cmple(extent).all()
    })
}

/// Early title and post-capture Dex branches can return before extraction.
/// A transition may retain an explicitly hidden preparation packet.
fn clear_inactive_visual_battle(
    mut frame: ResMut<VisualBattleFrame>,
    rendered: Res<RenderedViewport>,
    shell: Res<BevyRuntimeShell>,
) {
    if rendered.title_active
        || (shell.visible_battle_transition.is_some() && !frame.preparing)
        || (shell.pokedex_menu_open
            && shell.pokedex_scripted_entry
            && shell.pending_standard_capture.is_some())
    {
        if frame.active {
            *frame = VisualBattleFrame::default();
        }
    }
}

#[cfg(test)]
mod immersive_battle_bridge_tests {
    use super::*;
    #[test]
    fn source_opaque_bounds_preserve_transparent_padding() {
        let mut pixels = vec![0; 8 * 8 * 4];
        for y in 2..7 {
            for x in 1..5 {
                pixels[(y * 8 + x) * 4 + 3] = 255;
            }
        }
        assert_eq!(
            immersive_source_opaque_bounds(&pixels, Vec2::splat(8.0)),
            Rect::new(1.0, 2.0, 5.0, 7.0)
        );
        assert_eq!(
            immersive_source_opaque_bounds(&[0; 8 * 8 * 4], Vec2::splat(8.0)),
            Rect::new(0.0, 0.0, 8.0, 8.0)
        );
    }
    #[test]
    fn source_palette_cache_keeps_luminance_order_and_transparency() {
        let pixels = [
            0, 0, 0, 255, 180, 160, 140, 255, 80, 70, 60, 255, 200, 200, 200, 0, 0, 0, 0, 255,
        ];
        let colors = immersive_source_palette(&pixels);
        assert_eq!(colors[0], [1.0; 4]);
        assert_eq!(
            colors[1],
            [180.0 / 255.0, 160.0 / 255.0, 140.0 / 255.0, 1.0]
        );
        assert_eq!(colors[2], [80.0 / 255.0, 70.0 / 255.0, 60.0 / 255.0, 1.0]);
        assert_eq!(colors[3], [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(immersive_source_palette(&[]), [[1.0; 4]; 4]);
    }
    #[test]
    fn immersive_battle_compositor_preserves_active_modeled_overworld() {
        assert!(matches!(
            immersive_composite_clear_color(true, false),
            bevy::camera::ClearColorConfig::None
        ));
    }
    #[test]
    fn immersive_battle_compositor_clears_margins_around_offscreen_battle() {
        assert!(matches!(
            immersive_composite_clear_color(false, true),
            bevy::camera::ClearColorConfig::Default
        ));
    }
    #[test]
    fn immersive_battle_compositor_clears_stale_pixels_when_both_underlays_stop() {
        for (world, battle) in [
            (true, false),
            (false, true),
            (false, false),
            (false, true),
            (false, false),
        ] {
            let mut camera = Camera::default();
            camera.clear_color = immersive_composite_clear_color(world, battle);
            assert_eq!(
                matches!(
                    camera.clear_color,
                    bevy::camera::ClearColorConfig::Default
                ),
                !world
            );
        }
    }
    #[test]
    fn arena_selection_is_presentation_only() {
        for (map, environment, expected) in [
            ("MnVoyageursIceB1F", "CAVE", VisualBattleEnvironment::Ice),
            ("MnSuperiorIceCave1F", "CAVE", VisualBattleEnvironment::Ice),
            ("MnR17CaveB2F", "CAVE", VisualBattleEnvironment::Ice),
            ("MnBemidjiNorthwoods", "ROUTE", VisualBattleEnvironment::Forest),
            ("MnMaraisCedarApproach", "FOREST", VisualBattleEnvironment::Forest),
            ("MnMississippiLowerWoods", "ROUTE", VisualBattleEnvironment::Forest),
            ("MnBoundaryWaters", "ROUTE", VisualBattleEnvironment::Water),
            ("MnWinonaHome2F", "INDOOR", VisualBattleEnvironment::Interior),
            ("MnWinona", "TOWN", VisualBattleEnvironment::Meadow),
        ] {
            assert_eq!(immersive_battle_environment(map, environment), expected, "{map}");
        }
        assert_eq!(
            immersive_battle_environment("IcePathB1F", "CAVE"),
            VisualBattleEnvironment::Ice
        );
        assert_eq!(
            immersive_battle_environment("IlexForest", "ROUTE"),
            VisualBattleEnvironment::Forest
        );
        assert_eq!(
            immersive_battle_environment("Route29", "ROUTE"),
            VisualBattleEnvironment::Meadow
        );
        assert_eq!(
            immersive_battle_environment("WhirlIslandB2F", "CAVE"),
            VisualBattleEnvironment::Cave
        );
    }
    #[test]
    fn rainy_river_3d_battle_uses_actual_live_water_phase_and_permanent_ice_exceptions() {
        use crystal_core::northstar::winter_water::{self,Phase};
        use crystal_core::systems::time::{GameDate,TimeState};
        use crystal_core::world::collision::PlayerTraversalState;
        use VisualBattleEnvironment::{Ice,Meadow,Water};
        let mut time=TimeState::default();
        let warm=GameDate::new(2026,7,1);
        let cold=(1..=28).find_map(|day| {
            let date=GameDate::new(2026,1,day);
            time.update_server_datetime(date,12,0,0);
            winter_water::snow_cover(&time).then_some(date)
        }).expect("real snowy day");
        let map="MnRainyRiverIcefields";
        for hour in [12,22] {
            for (date,snow) in [(warm,false),(cold,true)] {
                time.update_server_datetime(date,hour,0,0);
                assert_eq!(winter_water::snow_cover(&time),snow);
                // Use the phase actually computed by runtime for the native
                // map and badge/traversal rules, rather than fabricated ice.
                for badge in [false,true] {
                    let phase=winter_water::phase_for(map,snow,badge,false,PlayerTraversalState::Walk,Phase::Native);
                    for phase in [phase,Phase::Native] {
                        assert_eq!(immersive_battle_environment_at(map,"ROUTE",phase,&time,false,false,None),if snow {Ice}else{Meadow});
                        assert_eq!(immersive_battle_environment_at(map,"ROUTE",phase,&time,false,true,Some(((64,48),crystal_core::world::map::TilePosition::new(13,8),crystal_core::world::map::Direction::Right))),if snow {Ice}else{Water});
                        assert_eq!(immersive_battle_environment_at(map,"ROUTE",phase,&time,true,false,None),Water);
                    }
                }
                // The two authoritative exceptions retain their own frost.
                for (map,env) in [("MnStillrootGrove","FOREST"),("MnVoyageursIceB1F","CAVE")] {
                    assert_eq!(immersive_battle_environment_at(map,env,Phase::Native,&time,false,false,None),Ice);
                }
                // A deferred live phase beats a conflicting clock sample.
                let deferred=if snow {Phase::Open}else{Phase::Frozen};
                assert_eq!(immersive_battle_environment_at(map,"ROUTE",deferred,&time,false,false,None),if snow {Meadow}else{Ice});
            }
        }
    }

    #[test]
    fn exact_fishing_holes_choose_ice_without_freezing_dry_or_superior_battles() {
        use crystal_core::northstar::winter_water::{self, Phase};
        use crystal_core::systems::time::{GameDate, TimeState};
        use crystal_core::world::map::{Direction, TilePosition};
        use VisualBattleEnvironment::{Ice, Water};
        let mut time = TimeState::default();
        // Authenticated installed pack bank/tile receipt: Leech (31,22 FLOOR)->(32,22 WATER);
        // the Grand Rapids mill (19,35 FLOOR)->(19,36 WATER). Both targets
        // are authentic hole masks, not a name- or weather-based guess.
        time.update_server_datetime(GameDate::new(2026,7,1),12,0,0);
        assert!(!winter_water::snow_cover(&time));
        for (map, bounds, bank, hole, facing, wrong) in [
            ("MnLeechLake", (64,48), (31,22), (32,22), Direction::Right, Direction::Left),
            ("MnGrandRapids", (48,48), (19,35), (19,36), Direction::Down, Direction::Up),
        ] {
            let (w,h)=bounds;
            let bank=TilePosition::new(bank.0,bank.1);
            let hole=TilePosition::new(hole.0,hole.1);
            assert!(winter_water::ice_hole(map,hole,w,h));
            assert!(winter_water::standing_basin(map,hole));
            let site=Some((bounds,bank,facing));
            let wrong_site=Some((bounds,bank,wrong));
            let ordinary=immersive_battle_environment(map,"TOWN");
            assert_ne!(ordinary,Ice);
            for phase in [Phase::Frozen,Phase::FrozenLocked] {
                assert_eq!(immersive_battle_environment_at(map,"TOWN",phase,&time,false,true,site),Ice,
                    "retained frozen phase overrides a newer thawing clock");
                assert_eq!(immersive_battle_environment_at(map,"TOWN",phase,&time,false,false,site),ordinary);
                assert_eq!(immersive_battle_environment_at(map,"TOWN",phase,&time,false,true,wrong_site),ordinary);
                assert_eq!(immersive_battle_environment_at(map,"TOWN",phase,&time,false,true,None),ordinary);
                assert_eq!(immersive_battle_environment_at(map,"TOWN",phase,&time,true,true,site),Water);
            }
            assert_eq!(immersive_battle_environment_at(map,"TOWN",Phase::Open,&time,false,true,site),ordinary);
            assert_eq!(immersive_battle_environment_at(map,"TOWN",Phase::Native,&time,false,true,site),ordinary);
        }
        let cold=(1..=28).find_map(|d| {
            let date=GameDate::new(2026,1,d);
            time.update_server_datetime(date,12,0,0);
            winter_water::snow_cover(&time).then_some(date)
        }).expect("actual winter day");
        time.update_server_datetime(cold,12,0,0);
        // Source-proved Superior south shore: (43,32 FLOOR)->(44,32 WATER).
        // A snowy clock, actual fishing direction, and even an erroneous
        // frozen phase cannot create an inland ice hole on Superior.
        let coast="MnR10C00R00";
        assert!(winter_water::superior_descent(coast));
        assert!(!winter_water::ice_hole(coast,TilePosition::new(44,32),64,40));
        let site=Some(((64,40),TilePosition::new(43,32),Direction::Right));
        for phase in [Phase::Native,Phase::Frozen,Phase::Open] {
            assert_eq!(immersive_battle_environment_at(coast,"ROUTE",phase,&time,false,true,site),
                immersive_battle_environment(coast,"ROUTE"));
        }
        // Same map as seasonally frozen inland kettle ponds, but this
        // native shore (51,4 FLOOR)->(52,4 WATER) is outside those ponds.
        // A successful coastal cast still selects the ordinary scene.
        let mixed="MnR11C00R01";
        let open_water=TilePosition::new(52,4);
        assert!(winter_water::seasonal_water_map(mixed));
        assert!(!winter_water::seasonal_basin(mixed,open_water));
        assert!(!winter_water::ice_hole(mixed,open_water,64,48));
        let open_site=Some(((64,48),TilePosition::new(51,4),Direction::Right));
        assert_eq!(immersive_battle_environment_at(mixed,"ROUTE",Phase::Frozen,&time,false,true,open_site),
            immersive_battle_environment(mixed,"ROUTE"));
        let lake="MnLeechLake";
        let site=Some(((64,48),TilePosition::new(31,22),Direction::Right));
        assert_eq!(immersive_battle_environment_at(lake,"TOWN",Phase::Native,&time,false,true,site),Ice);
        assert_ne!(immersive_battle_environment_at(lake,"TOWN",Phase::Open,&time,false,true,site),Ice);
        // Rainy's old frozen-by-map fishing branch must no longer produce
        // ice without an exact native cast; retain ordinary open water.
        assert_eq!(immersive_battle_environment_at("MnRainyRiverIcefields","ROUTE",Phase::Frozen,&time,false,true,None),Water);
    }

    #[test]
    fn cue_progress_is_bounded_even_for_empty_or_finished_animation() {
        assert_eq!(immersive_battle_progress(30, 60), 0.5);
        assert_eq!(immersive_battle_progress(0, 0), 0.0);
        assert_eq!(immersive_battle_progress(90, 60), 1.0);
    }
}

/// Opt-in fresh-session native preview fixture. It seeds only this disposable
/// location-test session, then reaches battle commands through the production
/// controller. Normal play, loaded saves and the battle renderer never call it.
#[cfg(feature = "location-tester")]
fn prepare_immersive_battle_preview(
    mut shell: BevyRuntimeShell,
    shadow_ball: bool,
    psychic: bool,
    hyper_beam: bool,
    surf: bool,
    size_comparison: bool,
    pidgeotto: bool,
    enemy_gust: bool,
    poke_ball_failure: bool,
    starter: Option<&str>,
    regional_trainer: Option<&str>,
    regional_opponent: Option<&str>,
    regional_lead_level: Option<u8>,
    shiny: bool,
    unown_form: Option<u8>,
) -> Result<BevyRuntimeShell> {
    anyhow::ensure!(regional_lead_level.is_none_or(|level| (1..=60).contains(&level)
        && regional_opponent.is_some() && regional_trainer.is_none() && shell.quick_save_path.is_none()),
        "regional lead level requires a fresh disposable explicit regional wild fixture");
    let model_dvs = model_preview::dvs(starter.unwrap_or(""), shiny, unown_form)?;
    let regional = starter.is_some_and(|name| prepare_regional_species(&shell.asset_root, name));
    if let Some(opponent) = regional_opponent {
        anyhow::ensure!(regional && regional_trainer.is_none()
            && shell.quick_save_path.is_none()
            && shell.shell.runtime().data().pokemon.contains_key(opponent)
            && prepare_regional_species(&shell.asset_root, opponent),
            "explicit opponent requires an active, modeled species in a disposable regional wild preview");
    }
    anyhow::ensure!(
        !regional || (shell.quick_save_path.is_none() && !enemy_gust),
        "regional battle preview requires a disposable native fixture"
    );

    anyhow::ensure!(
        starter.is_none()
            || (starter.is_some_and(crystal_voxel_view::has_authored_battle_species)
                && (enemy_gust || ![shadow_ball, psychic, hyper_beam, surf,
                    size_comparison, pidgeotto, poke_ball_failure].into_iter().any(|active| active))),
        "species model preview requires an authored body and the Gust or default wild fixture"
    );
    anyhow::ensure!(
        [
            shadow_ball,
            psychic,
            hyper_beam,
            surf,
            size_comparison,
            pidgeotto,
            enemy_gust,
            poke_ball_failure
        ]
        .into_iter()
        .filter(|active| *active)
        .count()
            <= 1,
        "battle preview move fixtures are mutually exclusive"
    );
    anyhow::ensure!(
        !(enemy_gust || poke_ball_failure) || shell.quick_save_path.is_none(),
        "deterministic battle preview must not have a save destination"
    );
    complete_visible_smoke_player_name_if_needed(&mut shell, Some("CHRIS"))?;
    let initial = shell.shell.snapshot()?;
    let expected_map = if regional && (regional_trainer.is_some()
        || regional_opponent.is_some_and(|name| name != "KETTLURK")) {
        initial.overworld.map_name.as_str()
    } else if regional {
        "MnDevilsKettle"
    } else if size_comparison {
        "UnionCave1F"
    } else if enemy_gust {
        "Route44"
    } else {
        "Route36"
    };
    anyhow::ensure!(
        initial.overworld.map_name == expected_map && initial.party.slots.is_empty(),
        "immersive battle preview requires a fresh empty-party {expected_map} session"
    );
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("CRYSTAL_RENDER_TEST_NATIVE_TRAINER_ENTRY").as_deref() == Ok("1") {
        let script = regional_trainer.context("native entry proof requires a regional trainer script")?;
        anyhow::ensure!(regional && shell.quick_save_path.is_none(), "native entry proof requires a disposable regional preview");
        let id = shell.shell.runtime().data().maps[expected_map].objects.iter()
            .find(|o| o.script == script && o.object_type == "OBJECTTYPE_TRAINER")
            .and_then(|o| o.object_identifier.clone()).context("native original trainer identifier")?;
        return prepare_map_trainer_encounter_preview_for_object(shell, expected_map, Some(&id));
    }
    let trainer = initial.trainer;
    let move_fixture = if shadow_ball {
        // A legal level-25 actor keeps the level-20 Sudowoodo alive on this
        // first turn, including a critical hit, so the rig can settle back
        // to idle instead of the preview immediately entering classic faint.
        Some(("GENGAR", 25, "TM_SHADOW_BALL", "SHADOW_BALL"))
    } else if psychic {
        Some(("KADABRA", 20, "TM_PSYCHIC_M", "PSYCHIC_M"))
    } else if hyper_beam {
        // Sudowoodo resists this level-20 Normal actor's Hyper Beam, keeping
        // the opponent alive so the next real turn can exercise recharge.
        Some(("RATICATE", 20, "TM_HYPER_BEAM", "HYPER_BEAM"))
    } else if surf {
        Some(("TOTODILE", 20, "HM_SURF", "SURF"))
    } else {
        None
    };
    if regional {
        shell.shell.add_party_pokemon(
            starter.context("regional preview lead")?,
            regional_lead_level.unwrap_or(60),
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            model_dvs,
        )?;
    } else if enemy_gust || starter.is_some() {
        // A requested body can also be reviewed in the existing scripted wild
        // encounter. This does not substitute for or change Vance's fixture.
        // The original grass showcases let Vance's unchanged AI prefer Gust. The
        // ordinary level-25 leads are slower than his Pidgeotto. Meganium
        // uses its minimum natural evolution level, 32, and acts first.
        let evolved_grass = starter == Some("MEGANIUM");
        shell.shell.add_party_pokemon(
            if evolved_grass { "BAYLEEF" } else { starter.unwrap_or("CHIKORITA") },
            25,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            model_dvs,
        )?;
        if evolved_grass {
            // A legal retained learnset represents declining Body Slam at 31
            // before evolving at 32. Copy the source-created moves and their
            // PP, just as the older Cyndaquil showcase retains earlier moves.
            // This seeds only the disposable fixture, never a gameplay rule.
            let retained_moves = {
                let state = shell.shell.session_mut().state_mut();
                let moves = state.storage.party.pokemon[0]
                    .take().context("preview Bayleef")?.moves;
                state.sync_party_from_storage();
                moves
            };
            shell.shell.add_party_pokemon(
                "MEGANIUM", 32, None, None, &trainer.player_name,
                trainer.player_id, model_dvs,
            )?;
            let state = shell.shell.session_mut().state_mut();
            state.storage.party.pokemon[0].as_mut()
                .context("preview evolved Meganium")?.moves = retained_moves;
            state.sync_party_from_storage();
        }
    } else if pidgeotto {
        shell.shell.add_party_pokemon(
            "PIDGEOTTO",
            25,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
    } else if size_comparison {
        shell.shell.add_party_pokemon(
            "DIGLETT",
            40,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
    } else if let Some((species, level, tm, move_name)) = move_fixture {
        shell.shell.add_party_pokemon(
            species,
            level,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
        // Let the real item mutation validate compatibility and set the move's
        // legal PP. Never inject a fabricated move or mutate a user save.
        shell.shell.add_bag_item(tm, 1)?;
        shell.shell.use_bag_tmhm_on_party_pokemon(tm, 0, Some(0))?;
        let snapshot = shell.shell.snapshot()?;
        anyhow::ensure!(
            snapshot.party.slots[0].pokemon.moves[0].name == move_name,
            "pack did not teach {move_name} in the preview's first move slot"
        );
    } else {
        shell.shell.add_party_pokemon(
            "CYNDAQUIL",
            10,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
        // Keep the legal level-10 move list (Tackle first) while giving this
        // disposable QA actor enough health to exercise menus and several turns.
        let low_level_moves = {
            let state = shell.shell.session_mut().state_mut();
            let moves = state.storage.party.pokemon[0]
                .take()
                .context("preview lead")?
                .moves;
            state.sync_party_from_storage();
            moves
        };
        shell.shell.add_party_pokemon(
            "CYNDAQUIL",
            40,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
        {
            let state = shell.shell.session_mut().state_mut();
            state.storage.party.pokemon[0]
                .as_mut()
                .context("preview replacement lead")?
                .moves = low_level_moves;
            state.sync_party_from_storage();
        }
    }
    if !regional {
        shell.shell.add_party_pokemon(
            "TOTODILE",
            35,
            None,
            None,
            &trainer.player_name,
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
    }
    for (item, quantity) in [("POKE_BALL", 5), ("POTION", 5), ("MASTER_BALL", 1)] {
        shell.shell.add_bag_item(item, quantity)?;
    }
    // This disposable developer fixture also exercises the real new-entry Dex
    // transition after capture. It never loads or changes a user save.
    shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)?;
    mark_runtime_snapshot_dirty(&mut shell);
    settle_visible_shell_smoke_until_idle(&mut shell)?;
    if let Some(script) = regional_trainer {
        anyhow::ensure!(regional && expected_map.starts_with("Mn"),
            "regional trainer preview requires a named native source map");
        let data = shell.shell.runtime().data();
        let object = data.maps[expected_map].objects.iter().find(|o| o.script == script
            && o.object_type == "OBJECTTYPE_TRAINER").context("ordinary native trainer source")?;
        let request = data.scripted_trainer_battle_request(expected_map, &object.script, 0)?;
        let actual_id = request.trainer_id.clone();
        shell.shell.start_scripted_trainer_battle(expected_map, script, 0)?;
        let snapshot = shell.shell.snapshot()?;
        anyhow::ensure!(snapshot.battle.as_ref().is_some_and(|b| matches!(&b.kind,
            RuntimeBattleKind::Trainer { trainer_id, .. } if trainer_id == &actual_id)),
            "preview must use the actual original trainer");
    } else if let Some(opponent) = regional_opponent.filter(|name| *name != "KETTLURK") {
        // Select a real encounter from the chosen native grass tile, not a
        // synthetic species/level pair. Only the disposable fixture's bounded
        // divider is replayed; the actual roll, scaling, species creation and
        // battle activation remain on their production paths.
        use crate::core::random::{CrystalRandom, ReplayDivider};
        use crate::core::world::encounters::EncounterSurface;
        let runtime = shell.shell.runtime().clone();
        let session = shell.shell.session().overworld().clone();
        anyhow::ensure!(expected_map.starts_with("Mn")
            && session.current_encounter_surface_checked()? == Some(EncounterSurface::Grass),
            "paired opponent needs the selected native grass source");
        let data = runtime.data();
        let state = shell.shell.session_mut().state_mut();
        let mut divider_state = 0xc5afu16;
        let samples = (0..1_000_000).map(|_| {
            let feedback = divider_state & 1;
            divider_state >>= 1;
            if feedback != 0 { divider_state ^= 0xb400; }
            divider_state as u8
        });
        let mut divider = ReplayDivider::new(samples);
        let mut rng = CrystalRandom::new(state.random_state, &mut divider);
        let mut found = false;
        for _ in 0..8_192 {
            let roll = data.check_wild_encounter_after_step(state, &session, &mut rng)?;
            if !roll.as_ref().and_then(|roll| roll.resolved.as_ref())
                .is_some_and(|slot| slot.encounter.species == opponent) {
                continue;
            }
            let battle = data.start_resolved_wild_encounter_after_step(state, &session, &roll, &mut rng)?
                .context("native selected opponent battle")?;
            anyhow::ensure!(battle.enemy_pokemon.species.id == opponent,
                "native encounter selected the wrong opponent");
            found = true;
            break;
        }
        anyhow::ensure!(found, "no native {opponent} encounter in 8192 bounded fixture rolls");
        state.random_state = rng.state();
        mark_runtime_snapshot_dirty(&mut shell);
    } else if regional {
        // Use this pack's compiled command index. The isolated render has no
        // progression inputs, quest flags, controller walk or save destination.
        let script = "MN_DEVILS_KETTLURK";
        let index = shell.shell.runtime().data().maps.get(expected_map)
            .and_then(|map| map.scripted_wild_battles.iter().find(|battle| {
                battle.source_script == script && battle.request.species == "KETTLURK"
            }))
            .context("regional scripted wild battle")?
            .startbattle_command_index;
        shell.shell.start_scripted_wild_battle(expected_map, script, index)?;
    } else if size_comparison {
        // Use Daniel's actual level-11 Onix and original trainer script. The
        // normal save-reference validator remains authoritative for the fixture.
        shell
            .shell
            .start_scripted_trainer_battle("UnionCave1F", "TrainerHikerDaniel", 0)?;
    } else if enemy_gust {
        // Use Vance's original trainer-table entry, original party, and AI.
        // His first level-25 Pidgeotto naturally retains Gust in slot one.
        shell
            .shell
            .start_scripted_trainer_battle("Route44", "TrainerBirdKeeperVance1", 0)?;
        let snapshot = shell.shell.snapshot()?;
        let battle = snapshot
            .battle
            .as_ref()
            .context("enemy Gust preview battle")?;
        anyhow::ensure!(
            battle.enemy_pokemon.species.id == "PIDGEOTTO"
                && battle.enemy_pokemon.level == 25
                && battle
                    .enemy_moves
                    .get(1)
                    .is_some_and(|learned| { learned.name == "GUST" && learned.current_pp == 35 }),
            "Vance's compiled lead must naturally know Gust with its legal PP"
        );
    } else {
        shell
            .shell
            .start_scripted_wild_battle("Route36", "WateredWeirdTreeScript", 12)?;
    }
    if let Some(opponent) = regional_opponent {
        let paired = shell.shell.snapshot()?;
        let lead = &paired.party.slots[0].pokemon.species.id;
        let battle = paired.battle.as_ref().context("paired preview battle")?;
        anyhow::ensure!(Some(lead.as_str()) == starter
            && battle.enemy_pokemon.species.id == opponent,
            "paired preview native identities differ");
        println!("native paired fixture: player={lead}, opponent={opponent}, map={expected_map}, enemy_level={}",
            battle.enemy_pokemon.level);
    }
    prepare_visible_battle_entry(&mut shell)?;
    let mut controller = VisibleShellController { shell };
    for _ in 0..64 {
        controller.wait_frames(1)?;
        let ready = controller.shell.battle_messages.is_empty()
            && controller.shell.visible_battle_transition.is_none()
            && controller.shell.visible_battle_sliding_intro.is_none()
            && controller.shell.visible_send_out_animation.is_none()
            && controller.shell.battle_action_cursor.is_some();
        if ready {
            if enemy_gust {
                // Bounded first-turn QA stimulus through the exact Random
                // implementation, never a forced enemy action. With add=0,
                // sub=253 and zero DIV samples, BattleRandom returns 253:
                // slot 1 for the ordinary AI, a hit for 100%-accuracy Gust,
                // no critical hit, and an accepted source damage roll.
                // Normal VBlank Random(false) preserves this stimulus too.
                // Keep the original zero input repeated for a bounded 180s
                // arming + 300s recording at 60 VBlanks/s (two samples per
                // normal VBlank), with 7,936 samples left for the real turn.
                // Restart this disposable preview before another attempt.
                const DIV_SAMPLE_BUDGET: usize = 65_536;
                // Razor Leaf has 95% accuracy, so the former 253 stimulus
                // correctly misses. 233 still selects AI slot 1, stays above
                // both critical thresholds, passes Razor Leaf's real accuracy
                // check, and rotates to 244 for accepted damage variation.
                // Only the explicit Razor Leaf rig showcases use this input.
                let sub = if matches!(starter, Some("CHIKORITA" | "BAYLEEF" | "MEGANIUM")) { 233 } else { 253 };
                let session = controller.shell.shell.session_mut();
                session.state_mut().random_state =
                    crystal_core::random::CrystalRandomState { add: 0, sub };
                *session.divider_mut_for_tests() =
                    crystal_core::random::RuntimeDividerSource::replay([0; DIV_SAMPLE_BUDGET]);
            } else if hyper_beam {
                // Reproducible developer DIV stimuli, using the same LFSR as
                // controller regressions. This is not captured cartridge
                // timing: normal play retains its live divider and the core
                // still performs its real accuracy, damage and recharge logic.
                let mut divider_state = 0xc5afu16;
                let samples = (0..16_384).map(|_| {
                    let feedback = divider_state & 1;
                    divider_state >>= 1;
                    if feedback != 0 {
                        divider_state ^= 0xb400;
                    }
                    divider_state as u8
                });
                let session = controller.shell.shell.session_mut();
                session.state_mut().random_state = Default::default();
                *session.divider_mut_for_tests() =
                    crystal_core::random::RuntimeDividerSource::replay(samples);
            }
            if poke_ball_failure {
                // A bounded hardware-stimulus replay for one ordinary throw.
                // Starting from zero, DIV [0, 3] produces hRandomSub=253;
                // zero DIV pairs retain 253 through normal VBlanks and capture.
                // It selects legal enemy slot 1, exceeds the catch/wobble
                // thresholds, and rotate_right(1)=254 passes DamageVariation's
                // >=217 rejection gate. The former byte 248 rotated to 124
                // and could never leave that gate. No core RNG, catch
                // rule, action, or presentation outcome is changed. 65,536
                // samples cover 180s arming + 300s recording at 60 VBlanks/s
                // (two samples per normal VBlank), with 7,936 for the turn.
                // Restart this disposable preview before another attempt.
                const DIV_SAMPLE_BUDGET: usize = 65_536;
                let samples = [0, 3]
                    .into_iter()
                    .chain(std::iter::repeat_n(0, DIV_SAMPLE_BUDGET - 2));
                let session = controller.shell.shell.session_mut();
                session.state_mut().random_state = Default::default();
                *session.divider_mut_for_tests() =
                    crystal_core::random::RuntimeDividerSource::replay(samples);
            }
            mark_runtime_snapshot_dirty(&mut controller.shell);
            return Ok(controller.shell);
        }
        controller.press(GameButton::A)?;
    }
    anyhow::bail!("production battle introduction did not reach a command menu in preview fixture")
}

/// Start a single visual program after the renderer has warmed. The normal
/// animation system presents every cue. No menu input, damage or turn is issued.
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
fn move_study_start_ready(active_frames: u32, modeled_requested: bool, ready_readback: bool) -> bool {
    active_frames >= 66 && (!modeled_requested || ready_readback)
}

#[cfg(all(test, feature = "location-tester", not(target_arch = "wasm32")))]
#[test]
fn native_move_study_waits_for_complete_gpu_arena_before_first_cue() {
    assert!(!move_study_start_ready(65, true, true));
    assert!(!move_study_start_ready(66, true, false));
    assert!(!move_study_start_ready(500, true, false));
    assert!(move_study_start_ready(66, true, true));
    assert!(move_study_start_ready(66, false, false));
}

/// Native location-tester only. Observe the real command owner; inject only
/// logical joypad edges into the same accepted key snapshot as native review
/// walks. Never write menu cursors, battle state, a move program or rewards.
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
fn install_controller_move_proof(app: &mut App, move_id: String) -> Result<()> {
    use crystal_render_api::{VisualBattleCueKind, VisualBattleFrame, VisualBattleSide};
    let shell = app.world().resource::<BevyRuntimeShell>();
    let snapshot = shell.shell.snapshot()?;
    let lead = snapshot.party.slots.first().context("preview lead")?;
    let battle = snapshot.battle.as_ref().context("preview battle")?;
    anyhow::ensure!(shell.quick_save_path.is_none() && move_id == "BUBBLEBEAM"
        && lead.pokemon.species.id == "KETTLURK" && lead.pokemon.level == 40
        && battle.enemy_pokemon.species.id == "MOTHOSAIC" && !battle.is_double,
        "controller proof requires the exact native disposable pair");
    let slot = battle.player_moves.iter().position(|m| m.name == move_id)
        .context("controller proof move must actually be learned")?;
    let pp = battle.player_moves[slot].current_pp;
    anyhow::ensure!(pp > 0, "learned move must have usable PP");
    let enemy_hp = battle.enemy_pokemon.hp;
    let mut warm = 0_u32;
    let mut phase = 0_u8;
    let mut last_input = 0_u32;
    let mut expected_cursor: Option<usize> = None;
    let mut saw_cue = false;
    let mut settled = 0_u32;
    eprintln!("controller-proof prepared KETTLURK Lv40 vs MOTHOSAIC Lv{}; {} slot {} PP {} enemy HP {}",
        battle.enemy_pokemon.level, move_id, slot, pp, enemy_hp);
    app.add_systems(Update,
        (move |status: Res<crystal_voxel_view::BattleViewStatus>,
               frame: Res<VisualBattleFrame>,
               capture: Option<Res<render_capture::Capture>>,
               runtime: Res<BevyRuntimeShell>,
               mut input: ResMut<handheld_input::HandheldInput>| {
            if phase == 5 { return; }
            assert!(runtime.quick_save_path.is_none(), "controller proof cannot attach a save");
            if status.last_error.is_some() { panic!("controller proof renderer error: {:?}",status.last_error); }
            let ready = status.active && status.prepared && !status.preparation_pending
                && status.active_frames >= 66
                && status.source_art_species.is_empty()
                && status.modeled_species.iter().any(|s| s == "KETTLURK")
                && status.modeled_species.iter().any(|s| s == "MOTHOSAIC")
                && render_capture::recording_battle_warmup_enabled(capture.as_deref())
                && render_capture::recording_battle_readback_ready(capture.as_deref());
            if !ready { assert!(phase == 0, "controller proof lost native renderer after input"); return; }
            let current = runtime.shell.snapshot().expect("native controller snapshot");
            let battle = current.battle.as_ref().expect("native pair must remain in battle");
            assert_eq!(battle.enemy_pokemon.species.id, "MOTHOSAIC");
            assert!(battle.enemy_pokemon.hp > 0, "native pair must remain alive");
            let lead = &current.party.slots[0].pokemon;
            assert_eq!(lead.species.id, "KETTLURK");
            assert!(lead.hp > 0, "native lead must remain alive");
            let actual = &battle.player_moves[slot];
            assert_eq!(actual.name, move_id);
            assert!((pp-1..=pp).contains(&actual.current_pp), "exactly one move may consume PP");
            saw_cue |= frame.cues.iter().any(|cue| cue.side == VisualBattleSide::Player
                && cue.kind == VisualBattleCueKind::Move && cue.move_id.as_ref() == move_id.as_str());
            let now = status.active_frames;
            let clear = !visible_battle_command_animation_active(&runtime)
                && runtime.pending_ui_button_presses.is_empty();
            // Modelled readback is ready before counting a further idle second;
            // ordinary recording includes this natural command scene.
            if phase == 0 {
                if !clear || !frame.cues.is_empty() || !runtime.battle_messages.is_empty() || runtime.battle_action_cursor.is_none() {
                    warm = 0; return;
                }
                warm += 1;
                if warm < 60 { return; }
                let cursor = runtime.battle_action_cursor.as_ref().unwrap();
                assert_eq!(cursor.option_index, 0, "FIGHT must be selected");
                assert_eq!(actual.current_pp, pp);
                eprintln!("controller-proof idle verified at active frame {now}; press normal A/FIGHT");
                input.keys.press(KeyCode::KeyZ); // logical GameButton::A
                last_input = now; phase = 1;
                return;
            }
            if now.saturating_sub(last_input) < 3 || !clear { return; }
            match phase {
                1 => {
                    if let Some(cursor) = runtime.battle_move_cursor.as_ref() {
                        assert!(runtime.battle_messages.is_empty(), "FIGHT menu has unexpected narration");
                        expected_cursor = Some(cursor.option_index);
                        phase = 2;
                        eprintln!("controller-proof real move menu visible; selected slot {}", cursor.option_index);
                    } else {
                        assert!(now.saturating_sub(last_input)<180, "FIGHT did not open via normal input");
                    }
                }
                2 => {
                    let cursor = runtime.battle_move_cursor.as_ref().expect("move menu still owns input");
                    let expected = expected_cursor.unwrap();
                    if cursor.option_index != expected {
                        assert!(now.saturating_sub(last_input)<180, "move selection did not advance exactly");
                        return;
                    }
                    assert_eq!(actual.current_pp, pp);
                    if expected == slot {
                        eprintln!("controller-proof selecting actual menu slot {slot} {} PP {pp}",move_id);
                        input.keys.press(KeyCode::KeyZ);
                        phase = 3;
                    } else if expected < slot {
                        input.keys.press(KeyCode::ArrowDown);
                        expected_cursor = Some(expected+1);
                    } else {
                        input.keys.press(KeyCode::ArrowUp);
                        expected_cursor = Some(expected-1);
                    }
                    last_input = now;
                }
                3 | 4 => {
                    if phase == 3 {
                        if actual.current_pp == pp {
                            assert!(now.saturating_sub(last_input)<180, "normal move command did not consume PP");
                            return;
                        }
                        eprintln!("controller-proof actual turn PP {} -> {}; enemy HP {} -> {}",
                            pp,actual.current_pp,enemy_hp,battle.enemy_pokemon.hp);
                        phase = 4;
                    }
                    assert_eq!(actual.current_pp, pp-1);
                    if runtime.battle_messages.is_empty() && runtime.battle_action_cursor.is_some()
                        && runtime.battle_move_cursor.is_none() && frame.cues.is_empty() {
                        assert!(saw_cue, "command returned without native Bubblebeam cue");
                        settled += 1;
                        if settled >= 30 {
                            eprintln!("controller-proof PASS genuine Bubblebeam; 30 stable return frames; PP {}; enemy HP {}",actual.current_pp,battle.enemy_pokemon.hp);
                            phase = 5;
                        }
                    } else {
                        settled = 0;
                        // Acknowledge actual narration only after its animation
                        // owner releases input; never enter another FIGHT.
                        if !runtime.battle_messages.is_empty() && now.saturating_sub(last_input)>=18 {
                            input.keys.press(KeyCode::KeyZ);
                            last_input=now;
                        }
                    }
                }
                _ => unreachable!(),
            }
        }).after(handheld_input::gather_input).before(apply_keyboard_input)
    );
    Ok(())
}

#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
fn install_move_study(app: &mut App, move_id: String) -> Result<()> {
    let shell = app.world().resource::<BevyRuntimeShell>();
    let snapshot = shell.shell.snapshot()?;
    anyhow::ensure!(
        snapshot.overworld.map_name == "MnDevilsKettle" && snapshot.battle.is_some(),
        "move study requires the isolated Minnesota fixture"
    );
    let (animation_label, total_frames, sound_events, cry_events, object_events, bg_events) =
        visible_move_animation_definition(&snapshot, &move_id, 0)
            .with_context(|| format!("missing move program for {move_id}"))?;
    let lead = snapshot.party.slots.first().context("move study lead")?;
    let caption = vec![
        format!("{} used", lead.pokemon.species.id),
        format!("{}!", move_learning_label(&snapshot, &move_id)),
    ];
    let mut program = Some(VisibleMoveAnimation {
        trigger_message: String::new(),
        move_id,
        animation_label,
        player_move: true,
        started: true,
        waiting_for_hp: false,
        frame: 0,
        total_frames,
        sound_events,
        next_sound_event: 0,
        cry_events,
        next_cry_event: 0,
        object_events,
        bg_events,
        actor_species_override: None,
        actor_shiny_override: None,
    });
    app.add_systems(
        bevy::prelude::PreUpdate,
        move |status: Res<crystal_voxel_view::BattleViewStatus>,
              capture: Option<Res<render_capture::Capture>>,
              settings: Res<crystal_voxel_view::VoxelViewSettings>,
              mut runtime: ResMut<BevyRuntimeShell>| {
            // Recording warms for 30 frames. Leave another 36 frames for
            // a short establishing shot before the first move cue.
            if move_study_start_ready(status.active_frames, settings.enabled,
                render_capture::recording_battle_readback_ready(capture.as_deref()))
                && let Some(animation) = program.take()
            {
                // No turn ran to replace the opening send-out caption.
                runtime.battle_retained_text.clone_from(&caption);
                runtime.visible_move_animations.push_back(animation);
                mark_runtime_presentation_dirty(&mut runtime);
            }
        },
    );
    Ok(())
}

#[cfg(feature = "location-tester")]
fn field_model_review_party(shell: &BevyRuntimeShell) -> Result<(String, Dv)> {
    // Model review may choose the disposable party lead while the actual
    // checked bottle use, authored script and encounter remain unchanged.
    let species = std::env::var("CRYSTAL_RENDER_TEST_PARTY_SPECIES")
        .unwrap_or_else(|_| "CYNDAQUIL".into()).to_ascii_uppercase();
    anyhow::ensure!(crystal_voxel_view::has_authored_battle_species(&species)
        && shell.shell.runtime().data().pokemon.contains_key(&species),
        "CRYSTAL_RENDER_TEST_PARTY_SPECIES requires a packed, authored species");
    let shiny = match std::env::var("CRYSTAL_RENDER_TEST_PARTY_SHINY").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("0") => false,
        Ok("1") => true,
        _ => anyhow::bail!("CRYSTAL_RENDER_TEST_PARTY_SHINY must be 0 or 1"),
    };
    let form = match std::env::var("CRYSTAL_RENDER_TEST_PARTY_UNOWN_FORM") {
        Ok(letter) => Some(model_preview::unown_form(&letter)?),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => return Err(error).context("read preview Unown form"),
    };
    let dvs = model_preview::dvs(&species, shiny, form)?;
    Ok((species, dvs))
}

/// Disposable source-location setup. All watering, narration and battle entry
/// remain ordinary controller actions; this helper never starts a battle.
#[cfg(feature = "location-tester")]
fn prepare_route36_encounter_preview(mut shell: BevyRuntimeShell) -> Result<BevyRuntimeShell> {
    anyhow::ensure!(
        shell.quick_save_path.is_none(),
        "encounter preview cannot write a user save"
    );
    complete_visible_smoke_player_name_if_needed(&mut shell, Some("CHRIS"))?;
    let initial = shell.shell.snapshot()?;
    anyhow::ensure!(
        initial.overworld.map_name == "Route36"
            && initial.overworld.tile == TilePosition::new(35, 10)
            && initial.party.slots.is_empty()
            && initial.battle.is_none(),
        "encounter preview requires a fresh empty-party Route36 path session"
    );
    let (species, dvs) = field_model_review_party(&shell)?;
    shell.shell.add_party_pokemon(
        &species,
        20,
        None,
        None,
        &initial.trainer.player_name,
        initial.trainer.player_id,
        dvs,
    )?;
    shell.shell.add_bag_item("SQUIRTBOTTLE", 1)?;
    shell.shell.register_key_item("SQUIRTBOTTLE")?;
    settle_visible_shell_smoke_until_idle(&mut shell)?;
    {
        let (state, overworld) = shell.shell.session_mut().state_and_overworld_mut();
        overworld.set_player_facing(Direction::Up);
        state.overworld = crate::core::state::OverworldMemory::from_snapshot(&overworld.snapshot());
    }
    anyhow::ensure!(
        shell
            .shell
            .current_overworld_interaction_checked()?
            .is_some_and(|interaction| interaction.script == "SudowoodoScript"),
        "encounter preview must face the actual checked Weird Tree"
    );
    anyhow::ensure!(
        shell.shell.snapshot()?.battle.is_none(),
        "field fixture must remain outside battle"
    );
    mark_runtime_snapshot_dirty(&mut shell);
    Ok(shell)
}

// Diagnostic fixture only: never broaden ordinary gameplay fishing rules.
#[cfg(feature = "location-tester")]
fn native_regional_fishing_preview_target(
    map: &str,
    phase: crystal_core::northstar::winter_water::Phase,
    bounds: (u16, u16),
    water: TilePosition,
    original_water: bool,
) -> bool {
    use crystal_core::northstar::winter_water::{self, Phase};
    winter_water::seasonal_water_map(map)
        && (phase == Phase::Open
            || (phase.frozen() && original_water
                && winter_water::seasonal_basin(map, water)
                && winter_water::ice_hole(map, water, bounds.0, bounds.1)))
}

#[cfg(all(test, feature = "location-tester"))]
#[test]
fn native_regional_fishing_preview_accepts_only_actual_frozen_holes() {
    use crystal_core::northstar::winter_water::Phase;
    let lake = "MnLeechLake";
    let bounds = (64, 48);
    let hole = TilePosition::new(32, 22);
    let ordinary = TilePosition::new(35, 24);
    for phase in [Phase::Frozen, Phase::FrozenLocked] {
        assert!(native_regional_fishing_preview_target(lake, phase, bounds, hole, true));
        assert!(!native_regional_fishing_preview_target(lake, phase, bounds, ordinary, true));
        assert!(!native_regional_fishing_preview_target(lake, phase, bounds, hole, false));
        assert!(!native_regional_fishing_preview_target(lake, phase, (33, 24), hole, true));
        assert!(native_regional_fishing_preview_target("MnGrandRapids", phase,
            (48, 48), TilePosition::new(19,36), true));
        assert!(!native_regional_fishing_preview_target("MnR11C00R01", phase,
            (64, 48), TilePosition::new(52,4), true));
        assert!(!native_regional_fishing_preview_target("MnR10C00R00", phase,
            (64, 40), TilePosition::new(44,32), true));
    }
    assert!(native_regional_fishing_preview_target(lake, Phase::Open, bounds, hole, true));
    assert!(native_regional_fishing_preview_target(lake, Phase::Open, bounds, ordinary, true));
    assert!(!native_regional_fishing_preview_target(lake, Phase::Native, bounds, hole, true));
}

/// Disposable shoreline setup using the compiled map's actual collision. The
/// player casts with ordinary inputs; bite, species and combat remain untouched.
#[cfg(feature = "location-tester")]
fn prepare_fishing_encounter_preview(mut shell: BevyRuntimeShell) -> Result<BevyRuntimeShell> {
    use crate::core::world::collision::{Terrain, describe_collision, sample_raw_collision};
    anyhow::ensure!(shell.quick_save_path.is_none(), "fishing preview cannot write a user save");
    complete_visible_smoke_player_name_if_needed(&mut shell, Some("CHRIS"))?;
    let initial = shell.shell.snapshot()?;
    anyhow::ensure!(
        initial.party.slots.is_empty() && initial.battle.is_none(),
        "fishing preview requires a fresh empty-party field session"
    );
    let runtime = shell.shell.runtime().clone();
    let data = runtime.data();
    // Review the actual shoreline of a chosen city without replacing its art
    // or forcing an encounter. The ordinary fixture still defaults to Route32.
    let review_map = std::env::var("CRYSTAL_RENDER_TEST_FISHING_MAP").ok();
    let regional = initial.overworld.map_name.starts_with("Mn");
    let map_name = if regional { initial.overworld.map_name.as_str() } else { review_map.as_deref().unwrap_or("Route32") };
    use crystal_core::northstar::winter_water::{self,Phase};
    if regional {
        anyhow::ensure!(review_map.as_deref().is_none_or(|m| m == map_name)
            && winter_water::seasonal_water_map(map_name)
            && (initial.seasonal_water == Phase::Open || initial.seasonal_water.frozen()),
            "native regional fishing requires a selected seasonal lake phase and fixed clock");
        anyhow::ensure!(data.map_fishing_group(map_name)?.is_some(),"native lake has no authored rod encounter group");
    }
    let map = data.overworld_map(map_name).context("compiled fishing map")?;
    let tileset = data.tileset_collision(data.map_tileset_name(map_name)?)
        .context("compiled shoreline collision")?;
    let (width, height) = map.tile_bounds();
    let effective_permission = |tile:TilePosition| sample_raw_collision(&map,&tileset,tile).map(|sample| {
        if regional {winter_water::effective_permission(map_name,initial.seasonal_water,tile,width,height,sample.permission)}
        else {sample.permission}
    });
    let mut shoreline = None;
    // Regional diagnostics authenticate the requested source bank, rather
    // than silently relocating to the first (possibly offshore) dry tile.
    // Older Johto review fixtures keep their preexisting search behavior.
    let candidates = if regional {
        vec![initial.overworld.tile]
    } else {
        (0..height).flat_map(|y| (0..width).map(move |x| TilePosition::new(x as i16,y as i16))).collect()
    };
    'tiles: for shore in candidates {
            if effective_permission(shore) != Some(crate::core::world::collision::permissions::FLOOR)
                || data.maps[map_name].objects.iter().any(|object| object_tile_position_checked(object)==Some(shore))
                || (regional && (data.maps[map_name].events.warps.iter().any(|w| (w.x as i16,w.y as i16)==(shore.x,shore.y))
                    || data.maps[map_name].events.coord_events.iter().any(|e| (e.x as i16,e.y as i16)==(shore.x,shore.y))
                    || data.maps[map_name].events.bg_events.iter().any(|e| (e.x as i16,e.y as i16)==(shore.x,shore.y)))) {
                continue;
            }
            for facing in [Direction::Right, Direction::Down, Direction::Left, Direction::Up] {
                let Some(water) = crate::core::world::movement::checked_move_by_stride(
                    shore, facing, crate::core::world::movement::StepOptions::default().stride_tiles,
                ) else { continue; };
                if effective_permission(water).is_some_and(|permission| describe_collision(permission).terrain == Terrain::Water) {
                    if regional {
                        let original_water = sample_raw_collision(&map, &tileset, water)
                            .is_some_and(|sample| describe_collision(sample.permission).terrain == Terrain::Water);
                        if !native_regional_fishing_preview_target(map_name, initial.seasonal_water,
                            (width, height), water, original_water) {
                            continue;
                        }
                        // A frozen diagnostic must use the exact clear authored
                        // hole target, not another water edge or an occupied event.
                        if initial.seasonal_water.frozen() {
                            let target = (water.x, water.y);
                            let module = &data.maps[map_name];
                            if module.objects.iter().any(|o| object_tile_position_checked(o) == Some(water))
                                || module.events.warps.iter().any(|w| (w.x as i16,w.y as i16) == target)
                                || module.events.coord_events.iter().any(|e| (e.x as i16,e.y as i16) == target)
                                || module.events.bg_events.iter().any(|e| (e.x as i16,e.y as i16) == target) {
                                continue;
                            }
                        }
                    }
                    shoreline = Some((shore, facing, water));
                    break 'tiles;
                }
            }
    }
    let (shore, facing, water) = shoreline.with_context(|| format!("{map_name} has no unoccupied native land/water edge at the requested diagnostic location"))?;
    shell.shell.add_party_pokemon(
        if regional {"KINDLIT"} else {"CYNDAQUIL"}, 20, None, None, &initial.trainer.player_name,
        initial.trainer.player_id, Dv::from_non_hp(9, 9, 9, 9),
    )?;
    {
        let (state, overworld) = shell.shell.session_mut().state_and_overworld_mut();
        data.transition_overworld_session(
            state, overworld, map_name, shore,
            crate::core::systems::map_context::SpawnMemoryUpdate::Preserve,
            &runtime.music_ids(),
        )?;
        overworld.set_player_facing(facing);
        state.overworld = crate::core::state::OverworldMemory::from_snapshot(&overworld.snapshot());
    }
    reset_visible_navigation_state(&mut shell);
    mark_runtime_snapshot_dirty(&mut shell);
    settle_visible_shell_smoke_until_idle(&mut shell)?;
    shell.shell.add_bag_item("GOOD_ROD", 1)?;
    shell.shell.register_key_item("GOOD_ROD")?;
    let ready=shell.shell.snapshot()?;
    anyhow::ensure!(ready.battle.is_none() && ready.overworld.map_name == map_name
        && ready.overworld.tile == shore && ready.overworld.facing == facing,
        "fishing fixture must await actual input at the native shore");
    if regional {
        // Check the actual runtime fishing command's own target resolver,
        // not merely the map's raw terrain. The controller will cast there.
        let session = shell.shell.session();
        anyhow::ensure!(ready.seasonal_water == initial.seasonal_water,
            "native regional diagnostic water phase changed before actual rod input");
        anyhow::ensure!(data.checked_fishing_water_target(session.state(), session.overworld())? == water,
            "native regional shoreline does not match the actual fishing command target");
        println!("native regional rod contact: {map_name} ({},{}) facing {facing:?} -> ({},{})",shore.x,shore.y,water.x,water.y);
        println!("native regional rod phase: {:?}; frozen-hole={}", ready.seasonal_water,
            ready.seasonal_water.frozen());
    }
    mark_runtime_snapshot_dirty(&mut shell);
    Ok(shell)
}

#[cfg(feature = "location-tester")]
#[derive(Clone, Copy)]
enum WalkingEncounterPreviewMap {
    Route29Grass,
    UnionCaveFloor,
    IcePathFloor,
}

/// Fresh, disposable source-map setup. The preview never starts a battle: an
/// ordinary movement input must pass the real step and encounter rules.
#[cfg(feature = "location-tester")]
fn prepare_walking_encounter_preview(
    shell: BevyRuntimeShell,
    preview: WalkingEncounterPreviewMap,
) -> Result<BevyRuntimeShell> {
    let review_map = if matches!(preview, WalkingEncounterPreviewMap::Route29Grass) {
        std::env::var("CRYSTAL_RENDER_TEST_WALKING_MAP").ok()
    } else { None };
    prepare_walking_encounter_preview_at_map(shell, preview, review_map.as_deref())
}

#[cfg(feature = "location-tester")]
fn prepare_walking_encounter_preview_at_map(
    mut shell: BevyRuntimeShell,
    preview: WalkingEncounterPreviewMap,
    review_map: Option<&str>,
) -> Result<BevyRuntimeShell> {
    use crate::core::world::collision::{is_grass_encounter_permission, sample_collision};
    anyhow::ensure!(
        shell.quick_save_path.is_none(),
        "walking preview cannot write a user save"
    );
    complete_visible_smoke_player_name_if_needed(&mut shell, Some("CHRIS"))?;
    let initial = shell.shell.snapshot()?;
    anyhow::ensure!(
        initial.party.slots.is_empty() && initial.battle.is_none(),
        "walking preview requires a fresh empty-party field session"
    );
    let runtime = shell.shell.runtime().clone();
    let data = runtime.data();
    let map_name = match preview {
        WalkingEncounterPreviewMap::Route29Grass => review_map.unwrap_or("Route29"),
        WalkingEncounterPreviewMap::UnionCaveFloor => "UnionCave1F",
        WalkingEncounterPreviewMap::IcePathFloor => "IcePath1F",
    };
    let approach = if matches!(preview, WalkingEncounterPreviewMap::UnionCaveFloor) {
        match std::env::var("CRYSTAL_RENDER_TEST_CAVE_APPROACH").as_deref() {
            Err(std::env::VarError::NotPresent) | Ok("right") => Direction::Right,
            Ok("left") => Direction::Left,
            _ => anyhow::bail!("CRYSTAL_RENDER_TEST_CAVE_APPROACH must be left or right"),
        }
    } else { Direction::Right };
    let map = data
        .overworld_map(map_name)
        .context("compiled walking encounter map")?;
    // Use the production metadata rule for land encounters. Forest maps such
    // as Ilex use ordinary floor with CAVE metadata, rather than grass tiles.
    // This selects only the disposable starting step; gameplay rolls the battle.
    let encounter_environment = &data.runtime_map_metadata_for_name(map_name)?.environment;
    let floor_encounters = encounter_environment.eq_ignore_ascii_case("cave")
        || encounter_environment.eq_ignore_ascii_case("dungeon");
    let tileset = data.tileset_collision(data.map_tileset_name(map_name)?)?;
    let (width, height) = map
        .checked_tile_bounds()
        .context("checked walking map bounds")?;
    let occupied: std::collections::HashSet<_> = data.maps[map_name]
        .objects
        .iter()
        .filter_map(object_tile_position_checked)
        .collect();
    let plain = |tile: TilePosition| {
        !occupied.contains(&tile)
            && sample_collision(&map, &tileset, tile)
                .is_some_and(|sample| walking_plain_support(sample.permission))
    };
    let from = if matches!(preview, WalkingEncounterPreviewMap::IcePathFloor) {
        // This is original ordinary lower floor beside real ICE. Do not turn
        // sliding ice or the gaps between shelves into presentation support.
        anyhow::ensure!(data.map_tileset_name(map_name)? == "ice_path"
            && (width, height) == (40, 36),
            "Ice Path preview requires its compiled tileset and source extent");
        let module = &data.maps[map_name];
        anyhow::ensure!(module.events.coord_events.is_empty()
            && !module.objects.iter().any(|object| object.object_type == "OBJECTTYPE_TRAINER")
            && !module.events.warps.iter().any(|warp| warp_tile_position_checked(warp)
                .is_some_and(|tile| (6..=13).contains(&tile.x) && (16..=17).contains(&tile.y))),
            "Ice Path preview floor must stay outside trainer, coordinate-event and warp triggers");
        let layout = crate::read_runtime_asset(&shell.asset_root.runtime_assets()
            .join("data/tilesets/ice_path_metatiles.bin"))
            .context("read compiled Ice Path drawing for preview support")?;
        const FLOOR_DRAWING: [u8; METATILE_TILE_COUNT] = [
            0x9a,0x19,0x9a,0x9a, 0x19,0x9a,0x19,0x19,
            0x9a,0x19,0x19,0x19, 0xaa,0x19,0x19,0x9a,
        ];
        anyhow::ensure!(layout.get(0x02 * METATILE_TILE_COUNT..0x03 * METATILE_TILE_COUNT)
            == Some(&FLOOR_DRAWING[..]),
            "Ice Path preview lower-floor drawing differs from its checked source");
        for y in 16..=17 {
            for x in 6..=13 {
                let tile = TilePosition::new(x, y);
                anyhow::ensure!(plain(tile) && sample_collision(&map, &tileset, tile)
                    .is_some_and(|sample| sample.permission == crate::core::world::collision::permissions::FLOOR
                        && sample.metatile_id == 0x02),
                    "Ice Path preview requires its unoccupied two-row floor band at ({x},{y})");
            }
        }
        for y in 16..=17 {
            let ice = sample_collision(&map, &tileset, TilePosition::new(14, y))
                .context("Ice Path preview neighboring source ice")?;
            anyhow::ensure!(ice.metatile_id == 0x1f
                && ice.permission == crate::core::world::collision::permissions::ICE
                && !walking_plain_support(ice.permission),
                "Ice Path preview must retain neighboring unsupported sliding ice");
        }
        // Verify the actual ice drawing next to the corridor without imposing
        // a uniform-ground mask on the mixed source floor art.
        for (offset, tile) in [(0,0xc6),(1,0xc7),(4,0xd6),(5,0xd7),
            (8,0xc6),(9,0xc7),(12,0xd6),(13,0xd7)] {
            anyhow::ensure!(layout.get(0x1f * METATILE_TILE_COUNT + offset) == Some(&tile),
                "Ice Path preview neighboring ice drawing changed");
        }
        TilePosition::new(8, 16)
    } else if matches!(preview, WalkingEncounterPreviewMap::UnionCaveFloor) {
        // Collision alone also admits Union Cave's isolated pale plateau:
        // block $09 is FLOOR, while the lower half of its $0d edge is WALL.
        // Use this bounded source-drawn floor strip for the disposable preview;
        // ordinary play and the later complete-body terrain check are unchanged.
        anyhow::ensure!(
            data.map_tileset_name(map_name)? == "cave",
            "Union Cave preview requires the checked cave tileset"
        );
        let layout = crate::read_runtime_asset(
            &shell
                .asset_root
                .runtime_assets()
                .join("data/tilesets/cave_metatiles.bin"),
        )
        .context("read compiled cave drawing for preview support")?;
        anyhow::ensure!(
            layout.get(0x02 * METATILE_TILE_COUNT..0x03 * METATILE_TILE_COUNT)
                == Some(&[0x01; METATILE_TILE_COUNT][..]),
            "Union Cave preview floor drawing differs from its checked source"
        );
        // This connected two-row band supports the ordinary (8,26)<->(9,26)
        // steps and both deterministic facing corridors (6,26) and (11,26).
        // Check actual collision and drawing identity, including body margins.
        for y in 26..=27 {
            for x in 5..=12 {
                let tile = TilePosition::new(x, y);
                anyhow::ensure!(
                    plain(tile)
                        && sample_collision(&map, &tileset, tile).is_some_and(|sample| {
                            sample.permission == crate::core::world::collision::permissions::FLOOR
                                && sample.metatile_id == 0x02
                        }),
                    "Union Cave preview requires its original unoccupied floor band at ({x},{y})"
                );
            }
        }
        let (from, to) = if approach == Direction::Left {
            (TilePosition::new(11, 26), TilePosition::new(10, 26))
        } else {
            (TilePosition::new(8, 26), TilePosition::new(9, 26))
        };
        anyhow::ensure!(
            !data.maps[map_name].objects.iter().any(|object| {
                object.object_type == "OBJECTTYPE_TRAINER"
                    && object_tile_position_checked(object).is_some_and(|tile| {
                        [from, to].into_iter().any(|player| {
                            let dx = (i32::from(player.x) - i32::from(tile.x)).abs();
                            let dy = (i32::from(player.y) - i32::from(tile.y)).abs();
                            (dx == 0 || dy == 0) && dx + dy <= i32::from(object.radius)
                        })
                    })
            }),
            "Union Cave preview step is covered by trainer sight"
        );
        from
    } else {
        let mut selected: Option<(usize, TilePosition)> = None;
        for y in 0..height {
            for x in 0..width {
                let from = TilePosition::new(x as i16, y as i16);
                let Some(to) =
                    crate::core::world::movement::checked_move_by_stride(from, Direction::Right, 1)
                else {
                    continue;
                };
                // The initial observation must already classify as a land
                // encounter surface, before the real step rolls an encounter.
                if !plain(from)
                    || !plain(to)
                    || (!floor_encounters
                        && !sample_collision(&map, &tileset, from)
                            .is_some_and(|sample| is_grass_encounter_permission(sample.permission)))
                    || !sample_collision(&map, &tileset, to)
                        .is_some_and(|sample| is_grass_encounter_permission(sample.permission)
                            || (floor_encounters
                                && sample.permission == crate::core::world::collision::permissions::FLOOR))
                {
                    continue;
                }
                // Keep the disposable starting step outside nearby trainers' sight
                // in either facing, without changing their ordinary runtime state.
                if data.maps[map_name].objects.iter().any(|object| {
                    object.object_type == "OBJECTTYPE_TRAINER"
                        && object_tile_position_checked(object).is_some_and(|tile| {
                            [from, to].into_iter().any(|player| {
                                let dx = (i32::from(player.x) - i32::from(tile.x)).abs();
                                let dy = (i32::from(player.y) - i32::from(tile.y)).abs();
                                (dx == 0 || dy == 0) && dx + dy <= i32::from(object.radius)
                            })
                        })
                }) {
                    continue;
                }
                let core = IVec2::new(i32::from(to.x), i32::from(to.y));
                let mut walkable = Vec::new();
                for dy in -3..=3 {
                    for dx in -3..=3 {
                        let p = core + IVec2::new(dx, dy);
                        if p.x < 0 || p.y < 0 || p.x >= i32::from(width) || p.y >= i32::from(height)
                        {
                            continue;
                        }
                        if plain(TilePosition::new(p.x as i16, p.y as i16)) {
                            walkable.push(p);
                        }
                    }
                }
                if walking_presentation_tile(core, IVec2::X, &walkable).is_none() {
                    continue;
                }
                // Prefer an open representative neighborhood; ties remain row-major.
                // This selects only the preview's starting point, not an encounter.
                if selected.is_none_or(|(score, _)| walkable.len() > score) {
                    selected = Some((walkable.len(), from));
                }
            }
        }
        selected
            .with_context(|| {
                format!("{map_name} has no checked encounter step with an open corridor")
            })?
            .1
    };
    let (species, dvs) = field_model_review_party(&shell)?;
    shell.shell.add_party_pokemon(
        &species,
        20,
        None,
        None,
        &initial.trainer.player_name,
        initial.trainer.player_id,
        dvs,
    )?;
    {
        let (state, overworld) = shell.shell.session_mut().state_and_overworld_mut();
        data.transition_overworld_session(
            state,
            overworld,
            map_name,
            from,
            crate::core::systems::map_context::SpawnMemoryUpdate::Preserve,
            &runtime.music_ids(),
        )?;
        overworld.set_player_facing(approach);
        state.overworld = crate::core::state::OverworldMemory::from_snapshot(&overworld.snapshot());
    }
    reset_visible_navigation_state(&mut shell);
    mark_runtime_snapshot_dirty(&mut shell);
    settle_visible_shell_smoke_until_idle(&mut shell)?;
    let ready = shell.shell.snapshot()?;
    anyhow::ensure!(
        ready.battle.is_none()
            && ready.overworld.map_name == map_name
            && ready.overworld.tile == from
            && ready.overworld.facing == approach
            && ready.overworld.mode == MovementMode::Normal,
        "walking fixture must await an ordinary step at its checked source tile"
    );
    anyhow::ensure!(
        shell.shell.current_encounter_surface_checked()?
            == Some(crate::core::world::encounters::EncounterSurface::Grass),
        "walking fixture requires verified source land-encounter classification"
    );
    mark_runtime_snapshot_dirty(&mut shell);
    Ok(shell)
}

/// Publish the full immersive viewport in the native HUD pass.
/// Source attack coordinates are mapped into this presentation canvas.
fn publish_immersive_battle_canvas(
    mut canvas: ResMut<crystal_render_api::VisualBattleCanvas>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    if physical.min_element() <= 0.0 {
        canvas.physical_size = UVec2::ZERO;
        return;
    }
    #[cfg(feature = "fullscreen-scaling")]
    let (size, _) = fullscreen_view(window, physical);
    #[cfg(not(feature = "fullscreen-scaling"))]
    let size = physical / (physical / Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)).min_element();
    canvas.set_if_neq(crystal_render_api::VisualBattleCanvas {
        size,
        physical_size: physical.as_uvec2(),
    });
}

/// The legacy per-line send-out palette still requires the source canvas.
/// Captures, faints, withdrawals and row extraction retain the 3D environment.
fn immersive_battle_requires_source_scene(shell: &BevyRuntimeShell) -> bool {
    immersive_battle_requires_source_scene_inner(shell, false)
}

fn immersive_battle_requires_source_scene_inner(
    shell: &BevyRuntimeShell,
    allow_rows: bool,
) -> bool {
    immersive_battle_requires_source_scene_supported(shell, allow_rows, false)
}

fn immersive_battle_requires_source_scene_supported(
    shell: &BevyRuntimeShell,
    allow_rows: bool,
    allow_capture: bool,
) -> bool {
    // A queued faint or withdrawal still waits behind the real HP/text clock.
    // Its future clipping cannot replace the currently presented scene.
    let animation = shell
        .visible_move_animations
        .front()
        .filter(|animation| animation.started);
    // Capture uses the current sculpture and source ball OAM on every platform.
    // The optional isolated-image experiment no longer owns scene admission.
    let _ = (allow_rows, allow_capture);
    visible_beta_send_out_mon1_line_bgps(animation).is_some()
}

fn visible_capture_present_state(capture: &VisibleCaptureAnimation) -> VisualBattleCapture {
    VisualBattleCapture {
        frame: capture.frame,
        ball_id: Arc::from(capture.ball_id.as_str()),
        presented: capture.started || capture.complete,
        enemy_picture: if capture.enemy_hidden() {
            VisualCapturePicture::Hidden
        } else if let Some(tiles) = capture.enemy_clip_tiles() {
            VisualCapturePicture::Tiles(tiles)
        } else {
            VisualCapturePicture::Full
        },
    }
}

fn immersive_capture_prototype_enabled() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("CRYSTAL_BATTLE_CAPTURE_PROTOTYPE").as_deref() == Ok("1")
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

fn immersive_capture_source_supported(
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    battlers: &[Option<VisualBattleBattler>; 2],
) -> bool {
    // First-command native pilot only. The retained snapshot does not yet
    // expose persistent Minimize; do not infer a normal image after enemy turns.
    snapshot.battle.as_ref().is_some_and(|battle| {
        battle.enemy_turns_taken == 0
            && battle.enemy_transformed_species.is_none()
            && battle.enemy_substitute_hp == 0
            && !battle.enemy_semi_invulnerable
            && battle.battle_type != "BATTLETYPE_TUTORIAL"
    })
        // Ball resolution queues the future enemy response before the throw.
        // Only the started front animation owns move presentation, matching
        // capture source publication and the authoritative animation dispatcher.
        && !shell.visible_move_animations.front().is_some_and(|animation| animation.started)
        && shell.visible_move_audio_wait.is_none()
        && shell.visible_send_out_animation.is_none()
        && battlers[1].as_ref().is_some_and(|enemy| {
            enemy.allow_species_model && (!enemy.shiny || enemy.model_palette.is_some())
                && enemy.texture_size == Vec2::splat(56.0)
                && enemy.source_rect == Rect::new(96.0, 0.0, 152.0, 56.0)
        })
}

include!("battle_row_prototype.rs");

fn immersive_source_opaque_bounds(pixels: &[u8], size: Vec2) -> Rect {
    let width = size.x as usize;
    let mut min = size;
    let mut max = Vec2::ZERO;
    for (index, _) in pixels
        .chunks_exact(4)
        .enumerate()
        .filter(|(_, pixel)| pixel[3] != 0)
    {
        let point = Vec2::new((index % width) as f32, (index / width) as f32);
        min = min.min(point);
        max = max.max(point + Vec2::ONE);
    }
    if max.cmple(min).any() {
        Rect::from_corners(Vec2::ZERO, size)
    } else {
        Rect::from_corners(min, max)
    }
}

#[derive(Component, Clone, Copy)]
struct ImmersiveBattleUiSource(Transform);
#[derive(Component)]
struct ImmersiveBattleHudBacking {
    side: usize,
    border: bool,
}

const BATTLE_HUD_INSET: f32 = 32.0;
const BATTLE_HUD_BORDER: f32 = 14.0;
const BATTLE_UI_GAP: f32 = 8.0;

fn battle_command_inset(pixels_per_unit: f32, display_dpi: f32) -> f32 {
    // Cap the two margins at 24 display pixels when the classic LCD is
    // enlarged to fill a desktop window.
    (24.0 * display_dpi / pixels_per_unit - BATTLE_UI_GAP).clamp(0.0, 24.0)
}

// Prefer whole physical pixels, but keep at least one display pixel per
// source pixel at fractional desktop zoom. Half steps in display space
// keep a nearly double-size font from dropping all the way to eight pixels.
fn battle_glyph_scale(source_pixels: f32, pixels_per_unit: f32, display_dpi: f32) -> f32 {
    let half_steps = (2.0 * source_pixels / display_dpi).floor().max(2.0);
    let snapped = source_pixels.floor().max(half_steps * 0.5 * display_dpi);
    snapped.min(source_pixels) / (4.0 * pixels_per_unit)
}

/// Four actual gauge rectangles and the untouched command board. On wide
/// screens the two allies occupy the unused space left and right of the
/// menu, instead of taking a whole additional horizontal band from battle.
#[derive(Clone, Copy)]
struct DoubleHudGeometry {
    flank: bool,
    gauge_size: Vec2,
    gap: f32,
    top_y: f32,
    ally_y: f32,
    ally_x: f32,
    top_safe: f32,
    bottom_safe: f32,
}
fn double_hud_geometry(
    view: Vec2, pixel: f32, command_width: f32, command_height: f32, inset: f32,
) -> DoubleHudGeometry {
    let size=Vec2::new(78.,22.)*pixel;
    let gap=pixel*2.;
    // Preserve the original font size and actual menu width. A flank may
    // never overlap the controller's message or commands at small sizes.
    let flank=command_width + 2.*size.x + 4.*gap <= view.x
        && command_height >= size.y + gap;
    let top_y=view.y*0.5-gap-size.y*0.5;
    let ally_y=if flank{
        -view.y*0.5+inset+size.y*0.5+gap
    }else{
        -view.y*0.5+inset+command_height+gap+size.y*0.5
    };
    let ally_x=if flank{ command_width*0.5+gap+size.x*0.5 }else{(size.x+gap)*0.5};
    let bottom_safe=if flank {
        1.-(inset+command_height+gap)/view.y
    }else{
        1.-(inset+command_height+size.y+2.*gap)/view.y
    };
    DoubleHudGeometry{
        flank,gauge_size:size,gap,top_y,ally_y,ally_x,
        top_safe:(size.y+2.*gap)/view.y,bottom_safe,
    }
}

#[cfg(test)]
#[test]
fn native_double_hud_flanks_preserve_full_font_and_expand_actual_visible_stage(){
    let wide=double_hud_geometry(Vec2::new(1024.,576.),3.,480.,144.,16.);
    assert!(wide.flank);
    assert_eq!(wide.gauge_size,Vec2::new(234.,66.));
    assert!(wide.ally_x-wide.gauge_size.x*0.5>=240.+wide.gap);
    assert!(wide.ally_x+wide.gauge_size.x*0.5<512.);
    assert!(wide.bottom_safe-wide.top_safe>0.56);
    let narrow=double_hud_geometry(Vec2::new(540.,570.),2.,320.,96.,12.);
    assert!(!narrow.flank);
    assert_eq!(narrow.gauge_size,Vec2::new(156.,44.));
    assert!(narrow.ally_y-narrow.gauge_size.y*0.5>=-285.+12.+96.);
    let same_font_wide=double_hud_geometry(Vec2::new(900.,570.),2.,320.,96.,12.);
    assert!(same_font_wide.flank && narrow.bottom_safe<same_font_wide.bottom_safe);
}

// Size source glyphs in display pixels. A fixed world-unit cap becomes an
// eight-pixel font when the native LCD camera uses less than one pixel/unit.
fn immersive_battle_source_ui_scale(
    view_width: f32,
    pixels_per_unit: f32,
    display_dpi: f32,
    display_height: f32,
) -> f32 {
    // The two name/HP panels occupy up to 96 and 80 source pixels. Their
    // backings extend beyond the measured glyphs even on a narrow phone.
    let gutters = 2.0 * (BATTLE_HUD_INSET + BATTLE_HUD_BORDER) + BATTLE_UI_GAP;
    let fit = (view_width - gutters).max(1.0) * pixels_per_unit / (96.0 + 80.0);
    let limit = (display_height / 180.0).clamp(1.0, 3.0) * display_dpi;
    battle_glyph_scale(fit.min(limit), pixels_per_unit, display_dpi)
}

fn minnesota_battle_ui_scale(physical: Vec2, pixels_per_unit: f32, dpi: f32) -> f32 {
    // Both rims are inside the textures. Reserving the legacy external borders
    // would unnecessarily drop the 390px portrait layout from 2x to 1.5x.
    let margin = (2.0 * BATTLE_HUD_INSET + BATTLE_UI_GAP) * pixels_per_unit;
    let fit = (physical.x - margin).max(1.) / minnesota_battle::COMBINED_WIDTH;
    let limit = (physical.y / 180.).clamp(dpi, 3. * dpi);
    battle_glyph_scale(fit.min(limit), pixels_per_unit, dpi)
}

#[cfg(test)]
#[test]
fn minnesota_battle_plates_fit_portrait_at_double_resolution() {
    for dpi in [1., 1.25, 1.5, 2., 3.] {
        let physical = Vec2::new(390., 570.) * dpi;
        let zoom = 0.5 * dpi;
        let scale = minnesota_battle_ui_scale(physical, zoom, dpi);
        let source_pixel = scale * zoom * TILE_SIZE / SOURCE_TILE_SIZE as f32;
        assert!(source_pixel >= 2. * dpi);
        let width = minnesota_battle::COMBINED_WIDTH * source_pixel;
        assert!(width + (2. * BATTLE_HUD_INSET + BATTLE_UI_GAP) * zoom <= physical.x);
    }
}

fn immersive_battle_board_scale(physical: Vec2, pixels_per_unit: f32, display_dpi: f32) -> f32 {
    // The single move list can use more width than the paired HP cards.
    // Reserve its bottom margin before choosing the largest readable scale.
    let inset = battle_command_inset(pixels_per_unit, display_dpi);
    let margin = (inset + BATTLE_UI_GAP) * pixels_per_unit;
    let rows = COMPETITIVE_MOVE_BOARD_HEIGHT_TILES * SOURCE_TILE_SIZE as f32;
    let limit = ((physical.y * 0.35 - margin) / rows).clamp(display_dpi, 2.0 * display_dpi);
    let fit = (physical.x - margin).max(1.0) / 160.0;
    battle_glyph_scale(fit.min(limit), pixels_per_unit, display_dpi)
}

#[cfg(test)]
#[test]
fn native_battle_hud_glyphs_remain_readable_without_overlapping_panels() {
    for (width, height, minimum) in [
        (256.0, 200.0, 8.0),
        (320.0, 294.0, 10.0),
        (390.0, 570.0, 12.0),
        (540.0, 320.0, 12.0),
        (640.0, 360.0, 16.0),
        (640.0, 480.0, 16.0),
        (640.0, 576.0, 16.0),
        (1280.0, 800.0, 16.0),
    ] {
        for dpi in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            let physical = Vec2::new(width, height) * dpi;
            #[cfg(feature = "fullscreen-scaling")]
            let pixels_per_unit = fullscreen_pixels_per_world_unit(physical, dpi) * dpi;
            #[cfg(not(feature = "fullscreen-scaling"))]
            let pixels_per_unit = (physical / Vec2::new(640.0, 576.0)).min_element();
            let scale = immersive_battle_source_ui_scale(
                physical.x / pixels_per_unit,
                pixels_per_unit,
                dpi,
                height,
            );
            let glyph_css = TILE_SIZE * scale * pixels_per_unit / dpi;
            assert!(
                (minimum - 0.01..=24.01).contains(&glyph_css),
                "{width}x{height} at {dpi}x: glyph width {glyph_css} CSS pixels"
            );
            let edges = 2.0 * (BATTLE_HUD_INSET + BATTLE_HUD_BORDER);
            let combined = (704.0 * scale + edges + BATTLE_UI_GAP) * pixels_per_unit;
            assert!(
                combined <= physical.x + 0.01,
                "HUD backings overlap at {width}x{height}/{dpi}x"
            );
        }
    }
}

#[cfg(test)]
#[test]
fn native_competitive_board_retains_readable_text_inside_its_reserved_strip() {
    for (width, height) in [
        (256.0, 200.0),
        (320.0, 294.0),
        (390.0, 570.0),
        (540.0, 320.0),
        (640.0, 360.0),
        (640.0, 480.0),
        (640.0, 576.0),
        (1280.0, 800.0),
    ] {
        for dpi in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            let physical = Vec2::new(width, height) * dpi;
            #[cfg(feature = "fullscreen-scaling")]
            let pixels_per_unit = fullscreen_pixels_per_world_unit(physical, dpi) * dpi;
            #[cfg(not(feature = "fullscreen-scaling"))]
            let pixels_per_unit = (physical / Vec2::new(640.0, 576.0)).min_element();
            let hud = immersive_battle_source_ui_scale(
                physical.x / pixels_per_unit,
                pixels_per_unit,
                dpi,
                height,
            );
            let board = immersive_battle_board_scale(physical, pixels_per_unit, dpi);
            let glyph_css = TILE_SIZE * board * pixels_per_unit / dpi;
            let minimum = if height >= 560.0 { 16.0 } else { 8.0 };
            assert!(
                (minimum - 0.01..=16.01).contains(&glyph_css),
                "move labels at {width}x{height}/{dpi}x are {glyph_css} CSS pixels"
            );
            assert!(20.0 * glyph_css <= width, "move board cropped at {width}");
            let (_, source_center) =
                battle_window_center(0., 7., 20., COMPETITIVE_MOVE_BOARD_HEIGHT_TILES);
            let source_half = COMPETITIVE_MOVE_BOARD_HEIGHT_TILES * TILE_SIZE * 0.5;
            let view_height = physical.y / pixels_per_unit;
            let inset = battle_command_inset(pixels_per_unit, dpi);
            let command_center = -view_height * 0.5 + inset + 96. * board;
            let bottom =
                (command_center + (source_center - source_half + 192.) * board + view_height * 0.5)
                    * pixels_per_unit;
            let top =
                (command_center + (source_center + source_half + 192.) * board + view_height * 0.5)
                    * pixels_per_unit;
            assert!(
                (bottom - inset * pixels_per_unit).abs() < 0.01,
                "the full board keeps the bottom gutter when the font changes"
            );
            let command_height = (COMPETITIVE_MOVE_BOARD_HEIGHT_TILES * TILE_SIZE * board)
                .max(BATTLE_TEXT_BOX_HEIGHT_TILES * TILE_SIZE * hud);
            let reserved = (inset + command_height + BATTLE_UI_GAP) * pixels_per_unit;
            let native = (inset + BATTLE_UI_GAP) * pixels_per_unit + 88.0 * dpi;
            assert!(
                reserved <= (physical.y * 0.35).max(native) + 0.01,
                "the board must leave room for the checked 3D camera at {width}x{height}"
            );
            assert!(top + 7.99 * pixels_per_unit <= reserved);
            if width == 1280. && height == 800. {
                assert!(
                    reserved <= physical.y * 0.25 + 0.01,
                    "the dense board must stay below the established complete-battler strip"
                );
            }
        }
    }
}

#[derive(Component)]
struct ImmersiveBattlePortraitSource(Transform);

/// Match source portraits to the selected camera's player/enemy screen order.
/// The controller still owns their clipping, slide offsets and lifetime.
fn sync_immersive_battle_portrait_layout(
    mut commands: Commands,
    status: Res<crystal_voxel_view::BattleViewStatus>,
    mut portraits: Query<(Entity, &mut Transform, Option<&ImmersiveBattlePortraitSource>), With<BattlePortraitMarker>>,
) {
    for (entity, mut transform, source) in &mut portraits {
        let base = source.map_or(*transform, |source| source.0);
        if status.active {
            if source.is_none() {
                commands.entity(entity).insert(ImmersiveBattlePortraitSource(base));
            }
            *transform = base;
            if status.player_on_right {
                transform.translation.x = -base.translation.x;
                transform.scale.x = -base.scale.x;
            }
        } else if source.is_some() {
            *transform = base;
            commands.entity(entity).remove::<ImmersiveBattlePortraitSource>();
        }
    }
}

/// Re-layout the exact production sprites, never their values or input state.
/// Run after fullscreen parenting so compact battle panels do not inherit the
/// fullscreen LCD zoom. Stored source transforms also make F3 reversible.
fn sync_immersive_battle_ui_layout(
    mut commands: Commands,
    status: Res<crystal_voxel_view::BattleViewStatus>,
    mut ui_bounds: ResMut<crystal_voxel_view::BattleUiBounds>,
    shell: Res<BevyRuntimeShell>,
    frame: Option<Res<VisualBattleFrame>>,
    art: Option<Res<RenderedTilesetArt>>,
    mut gauges: Query<
        (&DoubleGauge, &mut Sprite, &mut Transform, &mut Visibility),
        (With<DoubleGauge>, Without<ImmersiveBattleHudBacking>),
    >,
    mut previous_doubles: Local<bool>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut ui: Query<
        (
            Entity,
            &mut Sprite,
            &mut Transform,
            Option<&ImmersiveBattleUiSource>,
            Option<&BattleHudMarker>,
            Has<minnesota_battle::Plate>,
            Option<&minnesota_battle::wide::Adaptive>,
        ),
        (
            Or<(
                With<BattleCommandMarker>,
                With<BattleHudMarker>,
                With<BattleWindowFrameMarker>,
            )>,
            Without<FixedBattleCanvasMarker>,
            Without<BattleBattlerMarker>,
            Without<ImmersiveBattleReplaced>,
            Without<ImmersiveBattleHudBacking>,
            Without<DoubleGauge>,
        ),
    >,
    mut panels: Query<
        (
            &ImmersiveBattleHudBacking,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        ),
        With<ImmersiveBattleHudBacking>,
    >,
    mut initialized: Local<bool>,
) {
    if !*initialized {
        for slot in 0..4 {
            commands.spawn((Sprite::default(), Visibility::Hidden, DoubleGauge(slot)));
        }
        for side in 0..2 {
            for border in [true, false] {
                commands.spawn((
                    (Sprite {
                            color: if border {
                                Color::srgb(0.11, 0.17, 0.18)
                            } else {
                                Color::srgb(0.93, 0.94, 0.83)
                            },
                            ..default()
                        },
Visibility::Hidden,),
                    ImmersiveBattleHudBacking { side, border },
                ));
            }
        }
        *initialized = true;
    }
    let full_modal = shell.battle_switch_cursor.is_some()
        || battle_move_learning::active(&shell)
        || shell.battle_party_summary_open
        || shell.battle_pack_target_mode.is_some()
        || shell.bag_cursor.is_some()
        || shell.ball_cursor.is_some()
        || shell.key_item_cursor.is_some()
        || shell.tmhm_cursor.is_some()
        || shell
            .battle_level_stats
            .front()
            .is_some_and(|stats| stats.active);
    let active = status.active && !full_modal;
    let doubles = frame.as_deref().is_some_and(|frame| frame.doubles.is_some());
    if *previous_doubles != doubles {
        // A second HUD strip must not constrain a later singles encounter.
        *ui_bounds = default();
        *previous_doubles = doubles;
    }
    let double_frame = frame.as_deref().filter(|_| active && doubles);
    let board = art.as_deref().and_then(|art| art.battle_panels.doubles.as_ref());
    if double_frame.is_none() || board.is_none() {
        for (_, _, _, mut visibility) in &mut gauges {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    if !active {
        for (entity, mut sprite, mut transform, source, _, _, responsive) in &mut ui {
            if let Some(source) = source {
                if let Some(layout) = responsive {
                    layout.apply(&mut sprite, false);
                }
                *transform = source.0;
                commands
                    .entity(entity)
                    .remove::<ImmersiveBattleUiSource>()
                    .remove::<bevy::camera::visibility::RenderLayers>();
            }
        }
        for (_, _, _, mut visibility) in &mut panels {
            *visibility = Visibility::Hidden;
        }
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    if physical.min_element() <= 0.0 {
        return;
    }
    #[cfg(feature = "fullscreen-scaling")]
    let (view, pixels_per_unit) = fullscreen_view(window, physical);
    #[cfg(not(feature = "fullscreen-scaling"))]
    let (view, pixels_per_unit) = {
        let pixels_per_unit = (physical / Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)).min_element();
        (physical / pixels_per_unit, pixels_per_unit)
    };
    // Leave the battle itself room between the native panels. Filling the
    // entire width with enlarged source glyphs squeezed small Pokémon into
    // a narrow strip, especially on the 4:3 native viewport.
    // The web canvas can retain a 1x Winit scale override while its backing
    // store is Retina-sized. Use the real CSS ratio for this font cap; the
    // compositor's world-unit projection still uses its own window scale.
    #[cfg(target_arch = "wasm32")]
    let display_dpi = web_sys::window().map(|browser| browser.device_pixel_ratio() as f32)
        .filter(|dpi| dpi.is_finite() && *dpi > 0.0).unwrap_or(window.scale_factor());
    #[cfg(not(target_arch = "wasm32"))]
    let display_dpi = window.scale_factor();
    let display_height = physical.y / display_dpi;
    let command_inset = battle_command_inset(pixels_per_unit, display_dpi);
    let board_scale = immersive_battle_board_scale(physical, pixels_per_unit, display_dpi);
    let regional = double_frame.is_some()
        || ui.iter().any(|(_, _, _, _, _, plate, layout)| plate || layout.is_some());
    let scale = if regional {
        minnesota_battle_ui_scale(physical, pixels_per_unit, display_dpi)
    } else {
        immersive_battle_source_ui_scale(view.x, pixels_per_unit, display_dpi, display_height)
    };
    if regional {
        // Keep glyphs the same physical size as the compact HUD. Only add the
        // portraits and extra data when the entire pair fits at that scale.
        let required = minnesota_battle::wide::PAIR_WIDTH * scale * TILE_SIZE / SOURCE_TILE_SIZE as f32
            + 2. * BATTLE_HUD_INSET + BATTLE_UI_GAP;
        let moves = minnesota_battle::wide::MOVES_WIDTH as f32 * board_scale * TILE_SIZE / SOURCE_TILE_SIZE as f32
            + 2. * BATTLE_UI_GAP;
        for (_, mut sprite, _, _, _, _, layout) in &mut ui {
            if let Some(layout) = layout {
                let width = if layout.is_move_board() { moves } else { required };
                layout.apply(&mut sprite, width <= view.x);
            }
        }
    }
    let expanded_board = shell.battle_move_cursor.is_some()
        && ui.iter().any(|(_, sprite, _, _, _, _, layout)| {
            layout.is_some_and(|layout| layout.is_move_board()) || sprite.custom_size
                == Some(Vec2::new(
                    20.0 * TILE_SIZE,
                    COMPETITIVE_MOVE_BOARD_HEIGHT_TILES * TILE_SIZE,
                ))
        });
    let competitive = expanded_board
        || shell
            .cached_snapshot
            .as_ref()
            .is_some_and(|(_, snapshot)| snapshot.competitive_battle.is_some());
    let command_scale = if expanded_board { board_scale } else { scale };
    let text_height = BATTLE_TEXT_BOX_HEIGHT_TILES * TILE_SIZE * scale;
    let command_height = if competitive {
        text_height.max(COMPETITIVE_MOVE_BOARD_HEIGHT_TILES * TILE_SIZE * board_scale)
    } else {
        text_height
    };
    if let (Some(frame), Some(texture)) = (double_frame, board) {
        let pixel = (scale * TILE_SIZE / SOURCE_TILE_SIZE as f32)
            .min((view.x - BATTLE_UI_GAP) / 160.)
            .min(view.y / 196.);
        let command_pixels=if expanded_board {
            (minnesota_battle::wide::MOVES_WIDTH as f32).max(160.)
        }else{160.};
        let command_width=command_pixels*command_scale*TILE_SIZE/SOURCE_TILE_SIZE as f32;
        let geo=double_hud_geometry(view,pixel,command_width,command_height,command_inset);
        if geo.flank {
            ui_bounds.reserve_modeled_panels(physical, geo.top_safe, geo.bottom_safe);
        }else{
            ui_bounds.reserve(physical,geo.top_safe,geo.bottom_safe);
        }
        let size=geo.gauge_size;
        for (gauge, mut sprite, mut transform, mut visibility) in &mut gauges {
            let slot = gauge.0;
            let ally = slot % 2 == 0;
            let position = [2, 0, 3, 1][slot];
            let show = frame.actor(slot).is_some()
                && shell.visible_battle_sliding_intro.is_none()
                && shell.visible_battle_transition.is_none()
                && shell.visible_trainer_exit_animation.is_none()
                && visible_trainer_result_frame(&shell).is_none()
                && if ally {
                    shell.battle_entry_messages_remaining == 0 && !shell.battle_player_send_out_pending
                } else {
                    shell.battle_entry_messages_remaining < 2 && !shell.battle_enemy_send_out_pending
                };
            visibility.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
            if !show {
                continue;
            }
            let (x, y) = minnesota_battle::double_board::gauge_origin(position);
            let origin = Vec2::new(x as f32, y as f32);
            sprite.image = texture.clone();
            sprite.rect = Some(Rect::from_corners(origin, origin + Vec2::new(78., 22.)));
            sprite.custom_size = Some(size);
            let lane = if ally {geo.ally_x}else{(size.x+geo.gap)*0.5};
            let x=lane*if slot<2{-1.}else{1.};
            transform.translation=Vec3::new(x,if ally{geo.ally_y}else{geo.top_y},3.25);
        }
    }
    let mut bounds = [None::<Rect>; 2];
    let mut backed = [false; 2];
    for (_, sprite, transform, source, hud, plate, _) in &ui {
        if hud.is_none() {
            continue;
        }
        let base = source.map_or(*transform, |source| source.0);
        let side = usize::from(base.translation.y > PLAYFIELD_TOP - TILE_SIZE * 4.5);
        backed[side] |= plate;
        let center = base.translation.truncate();
        let half =
            sprite.custom_size.unwrap_or(Vec2::splat(TILE_SIZE)) * base.scale.truncate() * 0.5;
        let rect = Rect::from_corners(center - half, center + half);
        bounds[side] = Some(bounds[side].map_or(rect, |previous| {
            Rect::from_corners(previous.min.min(rect.min), previous.max.max(rect.max))
        }));
    }
    // Reserve the measured HUD backing plus a small visible gap. Keep the
    // full command/narration window's height, so input and cosmetic erasure
    // cannot reframe the battle halfway through a turn.
    if (double_frame.is_none() || board.is_none()) && let Some(height) = bounds
        .iter()
        .flatten()
        .map(|rect| rect.height())
        .reduce(f32::max)
    {
        // Minnesota's rim is painted inside each plate. Only the source HUD
        // has an additional backing sprite extending below the measured art.
        let self_contained = regional && backed.iter().all(|&plate| plate);
        let border = if self_contained { 0. } else { BATTLE_HUD_BORDER };
        let top = (BATTLE_HUD_INSET + height * scale + border + BATTLE_UI_GAP)
            * pixels_per_unit
            / physical.y;
        let bottom =
            1.0 - (command_inset + command_height + BATTLE_UI_GAP) * pixels_per_unit / physical.y;
        if self_contained {
            ui_bounds.reserve_modeled_panels(physical, top, bottom);
        } else {
            ui_bounds.reserve(physical, top, bottom);
        }
    }
    let panel_center = |side: usize, rect: Rect| {
        // Keep each production HP/name panel above its own Pokémon when the
        // map's clear establishing view is on the opposite camera side.
        let side = side ^ usize::from(status.player_on_right);
        let size = rect.size() * scale;
        Vec2::new(
            if side == 0 {
                -view.x * 0.5 + BATTLE_HUD_INSET + size.x * 0.5
            } else {
                view.x * 0.5 - BATTLE_HUD_INSET - size.x * 0.5
            },
            view.y * 0.5 - BATTLE_HUD_INSET - size.y * 0.5,
        )
    };
    let main_menu = shell.battle_action_cursor.is_some()
        && shell.battle_move_cursor.is_none()
        && shell.battle_messages.is_empty()
        && !visible_battle_command_animation_active(&shell)
        && shell.battle_faint_prompt_cursor.is_none()
        && shell.battle_shift_prompt_cursor.is_none()
        && ui.iter().any(|(_, sprite, transform, source, hud, _, _)| {
            let base = source.map_or(*transform, |source| source.0);
            hud.is_none()
                && sprite.custom_size == Some(Vec2::new(384.0, 192.0))
                && (base.translation.x - 128.0).abs() < 0.01
        });
    let command_anchor = if main_menu {
        Vec2::new(128.0, -192.0)
    } else {
        Vec2::new(0.0, -192.0)
    };
    let command_center = Vec2::new(0.0, -view.y * 0.5 + command_inset + 96.0 * command_scale);
    for (entity, sprite, mut transform, source, hud, _, _) in &mut ui {
        let base = source.map_or(*transform, |source| source.0);
        if source.is_none() {
            commands
                .entity(entity)
                .insert(ImmersiveBattleUiSource(base));
        }
        commands.entity(entity).remove::<ChildOf>();
        *transform = base;
        if hud.is_some() {
            let side = usize::from(base.translation.y > PLAYFIELD_TOP - TILE_SIZE * 4.5);
            if let Some(rect) = bounds[side] {
                let point = panel_center(side, rect)
                    + (base.translation.truncate() - rect.center()) * scale;
                transform.translation.x = point.x;
                transform.translation.y = point.y;
                transform.scale = base.scale * Vec3::new(scale, scale, 1.0);
            }
        } else {
            // The current actor is already named in its HUD. The cartridge's
            // seven-column duplicate prompt splits long names mid-word; omit
            // that redundant panel while retaining every actual menu choice.
            let omit = main_menu
                && (base.translation.x < -64.0
                    || sprite.custom_size.is_some_and(|size| size.x > 384.1));
            if omit {
                commands
                    .entity(entity)
                    .insert(bevy::camera::visibility::RenderLayers::layer(
                        crystal_voxel_view::HIDDEN_CLASSIC_WORLD_RENDER_LAYER,
                    ));
            } else {
                commands
                    .entity(entity)
                    .remove::<bevy::camera::visibility::RenderLayers>();
            }
            let point = command_center + (base.translation.truncate() - command_anchor) * command_scale;
            transform.translation.x = point.x;
            transform.translation.y = point.y;
            transform.scale = base.scale * Vec3::new(command_scale, command_scale, 1.0);
        }
    }
    let mut cleared = shell.battle_fainted_hud;
    if shell.visible_move_animations.front().is_some_and(|animation| {
        animation.started
            && shell.visible_move_audio_wait.is_none()
            && shell.runtime.data().moves.contains_key(&animation.move_id)
    }) {
        // Let the complete presented move breathe. The classic animation
        // clears HUD glyphs transiently; retaining a backing creates blank
        // cards over the scene. Values and source transforms remain owned
        // by the controller and return with the normal post-move redraw.
        cleared = [true; 2];
    }
    for (panel, mut sprite, mut transform, mut visibility) in &mut panels {
        let Some(rect) = bounds[panel.side] else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = if backed[panel.side] || cleared[panel.side] {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        let center = panel_center(panel.side, rect);
        transform.translation =
            Vec3::new(center.x, center.y, if panel.border { 3.20 } else { 3.21 });
        let padding = if panel.border {
            2.0 * BATTLE_HUD_BORDER
        } else {
            20.0
        };
        sprite.custom_size = Some(rect.size() * scale + Vec2::splat(padding));
    }
}

use projected_source_oam::{
    ImmersiveBattleSourceObjectLayout, ImmersiveBattleSourceOverlayEnabled,
    sync_immersive_battle_source_object_layout,
};
