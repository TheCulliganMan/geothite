use super::*;

const LEAD: u16 = 32;
const REVEAL: u16 = 136;
const END: u16 = 176;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Scene {
    frame: u16,
    in_battle: bool,
    source: String,
    target: String,
    shiny: bool,
    reduced_motion: bool,
    previous_music: Option<String>,
}

impl Scene {
    pub(super) fn visual_phase(&self) -> u8 {
        match self.picture() {
            (species, false) if species == self.source => 0,
            (species, true) if species == self.source => 1,
            (_, true) => 2,
            (_, false) => 3,
        }
    }

    pub(super) fn picture(&self) -> (&str, bool) {
        if self.frame >= REVEAL {
            (&self.target, false)
        } else if self.frame < LEAD || self.reduced_motion {
            (&self.source, false)
        } else {
            // First deliberate, then closer together. Keep the background
            // stable (only the creature changes) and never strobe the screen.
            let target = matches!(self.frame, 49..=70 | 90..=106 | 121..=135);
            (if target { &self.target } else { &self.source }, true)
        }
    }
}

pub(super) fn blocks_save(shell: &BevyRuntimeShell) -> bool {
    startup_policy::is_minnesota(&shell.runtime)
        && (shell.visible_evolution.is_some()
            || !shell.battle_evolution_cancellations.is_empty()
            || shell.field_evolution_cancellation.is_some())
}

pub(super) fn begin(shell: &mut BevyRuntimeShell, in_battle: bool) -> Result<bool> {
    if !startup_policy::is_minnesota(&shell.runtime) || shell.visible_evolution.is_some() {
        return Ok(false);
    }
    let (record, line) = if in_battle {
        (
            shell.battle_evolution_cancellations.front(),
            shell.battle_messages.front(),
        )
    } else {
        (
            shell.field_evolution_cancellation.as_ref(),
            shell.field_notice.as_ref(),
        )
    };
    let Some(record) =
        record.filter(|record| !record.accepted && line == Some(&record.trigger_message))
    else {
        return Ok(false);
    };
    let (Some(source), Some(target)) = (
        &record.report.cancel_snapshot,
        &record.report.target_species,
    ) else {
        return Ok(false);
    };
    let scene = Scene {
        frame: 0,
        in_battle,
        source: source.species.id.clone(),
        target: target.clone(),
        shiny: visible_pokemon_is_shiny(source),
        reduced_motion: northstar_opening::prefers_reduced_motion(),
        previous_music: shell.active_music.clone(),
    };
    play_music(shell, northstar_evolution_cue::ID)?;
    let cry = queue_visible_pokemon_cry(shell, &scene.source, "evolution_before");
    record_cue_problem(shell, cry);
    shell.visible_evolution = Some(scene);
    mark_runtime_snapshot_dirty(shell);
    Ok(true)
}

fn play_music(shell: &mut BevyRuntimeShell, music: &str) -> Result<()> {
    let (mode, looped) = if music == northstar_evolution_cue::ID {
        (crate::assets::ModpackAudioPlaybackMode::RawPcm, false)
    } else {
        let playback = shell
            .shell
            .runtime()
            .audio()
            .require_playback_entry(AudioKind::Music, music)?;
        (
            playback.mode,
            matches!(
                playback.loop_policy,
                crate::assets::ModpackAudioLoopPolicy::Loop
            ),
        )
    };
    clear_pending_music_commands(&mut shell.pending_audio);
    enqueue_bevy_audio_command(
        &mut shell.pending_audio,
        BevyAudioCommand {
            battle_sound: None,
            cry_parameters: None,
            audio_id: music.to_owned(),
            kind: ModpackAudioKind::Music,
            mode,
            looped,
        },
    );
    shell.pending_music_stop = true;
    shell.active_music = Some(music.to_owned());
    shell.faded_music = None;
    shell
        .last_audio_events
        .push(format!("evolution music {music}"));
    Ok(())
}

fn stop_scene_music(shell: &mut BevyRuntimeShell) {
    shell
        .pending_audio
        .retain(|cmd| !matches!(cmd.kind, ModpackAudioKind::Music));
    shell.pending_music_stop = true;
    shell.active_music = None;
    shell.faded_music = None;
}

fn record_cue_problem(shell: &mut BevyRuntimeShell, cue: Result<()>) {
    if let Err(error) = cue {
        shell
            .last_audio_events
            .push(format!("evolution audio unavailable: {error:#}"));
        trim_event_log(&mut shell.last_audio_events);
    }
}

fn restore_music(shell: &mut BevyRuntimeShell, scene: &Scene) {
    stop_scene_music(shell);
    if let Some(id) = scene
        .previous_music
        .as_deref()
        .filter(|id| !is_silent_music_id(id))
    {
        let restored = play_music(shell, id);
        record_cue_problem(shell, restored);
    }
}

pub(super) fn advance(shell: &mut BevyRuntimeShell, ticks: u32, cancel: bool) -> Result<()> {
    let Some(mut scene) = shell.visible_evolution.take() else {
        return Ok(());
    };
    if cancel && scene.frame < REVEAL {
        let restored = if scene.in_battle {
            cancel_visible_battle_evolution(shell)?
        } else {
            cancel_visible_field_evolution(shell)?
        };
        if restored {
            restore_music(shell, &scene);
            mark_runtime_snapshot_dirty(shell);
            return Ok(());
        }
    }
    let previous = scene.frame;
    let previous_phase = scene.visual_phase();
    scene.frame = scene.frame.saturating_add(ticks.min(4) as u16);
    if previous < REVEAL && scene.frame >= REVEAL {
        stop_scene_music(shell);
        let cry = queue_visible_pokemon_cry(shell, &scene.target, "evolution_after");
        record_cue_problem(shell, cry);
        // The existing settlement path owns subsequent text and move-learning.
        // Its generic cue is keyed by this same trigger, so discharge exactly
        // this pair here, not the next Pokémon's reward.
        if scene.in_battle {
            if let Some(front) = shell.battle_evolution_cancellations.front_mut() {
                if shell
                    .battle_evolution_cries
                    .front()
                    .is_some_and(|(_, line)| line == &front.trigger_message)
                {
                    shell.battle_evolution_cries.pop_front();
                }
                if shell
                    .battle_sounds_after_messages
                    .front()
                    .is_some_and(|(cue, line)| {
                        cue == "SFX_CAUGHT_MON" && line == &front.trigger_message
                    })
                {
                    shell.battle_sounds_after_messages.pop_front();
                }
                front.accepted = true;
            }
        } else if let Some(record) = shell.field_evolution_cancellation.as_mut() {
            record.accepted = true;
        }
    }
    if previous < REVEAL + 16 && scene.frame >= REVEAL + 16 {
        let fanfare = queue_visible_shell_sound_effect(shell, "SFX_CAUGHT_MON");
        record_cue_problem(shell, fanfare);
    }
    if scene.frame >= END {
        restore_music(shell, &scene);
        if scene.in_battle {
            refresh_reward_battler(shell, &scene);
        }
        // The trigger is still the fully revealed page we entered from.
        // Dismiss it once, after the evolved form has actually been visible.
        press_visible_a_button(shell)?;
    } else {
        let changed = scene.visual_phase() != previous_phase;
        shell.visible_evolution = Some(scene);
        if changed {
            mark_runtime_presentation_dirty(shell);
        }
    }
    Ok(())
}

// The battle backdrop, enemy, and reward text are intentionally retained
// after the last knockout. Carry the revealed ally forward into that backdrop
// rather than cutting back to its old rear sprite for the success message.
fn refresh_reward_battler(shell: &mut BevyRuntimeShell, scene: &Scene) {
    let Some(index) = shell
        .battle_evolution_cancellations
        .front()
        .filter(|record| record.accepted)
        .map(|record| record.party_index)
    else {
        return;
    };
    let Some(pokemon) = shell
        .shell
        .session()
        .state()
        .storage
        .party
        .pokemon
        .get(index)
        .and_then(Option::as_ref)
        .filter(|pokemon| pokemon.species.id == scene.target)
        .cloned()
    else {
        return;
    };

    for retained in shell
        .battle_message_scene
        .iter_mut()
        .chain(shell.battle_message_scenes.iter_mut())
    {
        if let Some(slot) = Arc::make_mut(retained)
            .party
            .slots
            .iter_mut()
            .find(|slot| slot.index == index && slot.pokemon.species.id == scene.source)
        {
            slot.pokemon.clone_from(&pokemon);
        }
    }
}

pub(super) fn render(
    commands: &mut Commands,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let scene = shell
        .visible_evolution
        .as_ref()
        .context("missing evolution scene")?;
    let (species, silhouette) = scene.picture();
    let picture = pokemon_animation_frame_for_art(
        art,
        &shell.asset_root,
        species,
        PokemonSpriteSide::Front,
        scene.shiny,
        0,
        images,
    )
    .with_context(|| format!("evolution front sprite {species}"))?;
    let picture = art.portraits.present(picture, images);

    // Northstar night palette, low lake horizon, and a single four-point star.
    // No full-screen flashes; space around the Pokémon preserves its outline.
    rectangle(
        commands,
        0.0,
        0.0,
        PLAYFIELD_WIDTH,
        PLAYFIELD_HEIGHT,
        [20, 33, 51],
        7.0,
    );
    rectangle(
        commands,
        0.0,
        -36.0,
        PLAYFIELD_WIDTH,
        72.0,
        [26, 57, 74],
        7.02,
    );
    rectangle(
        commands,
        0.0,
        -15.0,
        PLAYFIELD_WIDTH,
        3.0,
        [43, 83, 91],
        7.04,
    );
    for (x, y, length) in [
        (-171.0, 128.0, 4.0),
        (-112.0, 152.0, 8.0),
        (77.0, 166.0, 4.0),
        (144.0, 124.0, 16.0),
        (184.0, 155.0, 4.0),
    ] {
        rectangle(commands, x, y, length, 3.0, [183, 213, 191], 7.05);
        rectangle(commands, x, y, 3.0, length, [183, 213, 191], 7.05);
    }
    // A stationary, stepped aurora halo backs both silhouettes. It does not
    // switch on or off with them; the LCD never flashes.
    for row in -23_i16..=23 {
        let level = 1.0 - (f32::from(row) / 24.0).powi(2);
        let width = (level.sqrt() * 67.0).round() * 4.0;
        let inset = (level * 28.0) as u8;
        rectangle(
            commands,
            0.0,
            52.0 + f32::from(row) * 4.0,
            width,
            4.0,
            [46 + inset, 75 + inset, 80 + inset / 2],
            7.07,
        );
    }
    commands.spawn((
        Sprite {
            image: picture.handle,
            custom_size: Some(picture.size * 4.0),
            color: if silhouette {
                Color::BLACK
            } else {
                Color::WHITE
            },
            ..default()
        },
        Transform::from_xyz(0.0, 52.0, 7.1),
        FieldCommandMarker,
    ));
    spawn_scene_dialog_text_box(commands, art, &shell.asset_root, images, 7.2);
    for (row, text) in evolution_copy(scene.frame >= REVEAL)
        .into_iter()
        .enumerate()
    {
        if text.is_empty() {
            continue;
        }
        let (x, y) = battle_hud_tile_origin(
            FIELD_TEXT_BOX_TEXT_LEFT_TILE,
            FIELD_TEXT_BOX_TEXT_TOP_TILE + row as f32 * FIELD_TEXT_BOX_ROW_SPACING_TILES,
        );
        spawn_scene_dialog_bitmap_text(commands, art, &shell.asset_root, images, text, x, y, 7.4);
    }
    Ok(())
}

// An evolution scene never reads the retained battle/field dialogue queue.
// The second row remains dedicated to the cancel affordance until reveal.
fn evolution_copy(revealed: bool) -> [&'static str; 2] {
    if revealed {
        ["Complete!", ""]
    } else {
        ["Evolution", "Press B to stop"]
    }
}

fn rectangle(commands: &mut Commands, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], z: f32) {
    commands.spawn((
        Sprite::from_color(Color::srgb_u8(rgb[0], rgb[1], rgb[2]), Vec2::new(w, h)),
        Transform::from_xyz(x, y, z),
        FieldCommandMarker,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_copy_is_independent_and_fits_the_lcd() {
        assert_eq!(evolution_copy(false), ["Evolution", "Press B to stop"]);
        assert_eq!(evolution_copy(true), ["Complete!", ""]);
        let inner_cells = FIELD_TEXT_BOX_WIDTH_TILES as usize - 2;
        for line in evolution_copy(false)
            .into_iter()
            .chain(evolution_copy(true))
        {
            assert!(line.chars().count() <= inner_cells);
        }
    }

    #[test]
    fn phase_boundaries_show_original_both_silhouettes_and_reveal() {
        let mut scene = Scene {
            frame: 0,
            in_battle: true,
            source: "BIRCHIT".into(),
            target: "PORTABEAU".into(),
            shiny: false,
            reduced_motion: false,
            previous_music: None,
        };
        for (frame, expected) in [
            (0, 0),
            (31, 0),
            (32, 1),
            (49, 2),
            (71, 1),
            (90, 2),
            (107, 1),
            (121, 2),
            (135, 2),
            (136, 3),
            (175, 3),
        ] {
            scene.frame = frame;
            assert_eq!(scene.visual_phase(), expected, "frame {frame}");
        }
        scene.reduced_motion = true;
        for frame in 0..REVEAL {
            scene.frame = frame;
            assert_eq!(scene.picture(), ("BIRCHIT", false));
        }
        scene.frame = REVEAL;
        assert_eq!(scene.picture(), ("PORTABEAU", false));
    }
}
