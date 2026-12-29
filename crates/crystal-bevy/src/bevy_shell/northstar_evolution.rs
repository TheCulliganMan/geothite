use super::*;

mod audio;
mod stage;

pub(super) use stage::Stage;

// Crystal's EvolutionAnimation starts the music after the source cry.
// Each ReplaceFrontpic waits four VBlanks for the background map.
const MUSIC_LEAD: u16 = 80;
const SWAP: u16 = 4;
const FLASHES: u16 = 56 + 28 * 2 * SWAP;
const LIGHTS: u16 = 32 + 32;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Scene {
    frame: u16,
    in_battle: bool,
    source: String,
    nickname: String,
    target: String,
    shiny: bool,
    reduced_motion: bool,
    previous_music: Option<String>,
    pub(super) music: u16,
    pub(super) reveal: u16,
    pub(super) cry: u16,
    pub(super) success: u16,
    pub(super) end: u16,
    idle: Vec<u16>,
    main: Vec<u16>,
    statused: bool,
}

// Seven rounds. Wait on the original, then flash new/old one more time
// in each successive round. The final swap holds the new silhouette.
fn target_flash(mut elapsed: u16) -> bool {
    for count in 1..=7 {
        let wait = 16 - count * 2;
        if elapsed < wait {
            return false;
        }
        elapsed -= wait;
        let duration = count * 2 * SWAP;
        if elapsed < duration {
            return elapsed / SWAP % 2 == 0;
        }
        elapsed -= duration;
    }
    true
}

impl Scene {
    fn lead(&self) -> u16 {
        self.music + MUSIC_LEAD
    }

    pub(super) fn visual_phase(&self) -> u16 {
        if self.frame < self.lead() {
            0
        } else if self.frame < self.reveal {
            self.lead() + u16::from(self.picture().0 == self.target)
        } else if self.reduced_motion || self.frame >= self.success {
            self.frame.min(self.success).max(self.reveal)
        } else {
            self.frame
        }
    }

    pub(super) fn picture(&self) -> (&str, bool) {
        if self.frame >= self.reveal {
            return (&self.target, false);
        }
        if self.frame < self.lead() || self.reduced_motion {
            return (&self.source, false);
        }
        let target = target_flash(self.frame - self.lead());
        (if target { &self.target } else { &self.source }, true)
    }

    fn front_frame(&self) -> u16 {
        if self.reduced_motion || self.frame < self.reveal + LIGHTS {
            return 0;
        }
        let (frames, start) = if self.frame < self.cry {
            (&self.idle, self.reveal + LIGHTS)
        } else {
            (&self.main, self.cry)
        };
        frames
            .get(usize::from(self.frame - start))
            .copied()
            .unwrap_or(0)
    }
}

fn picture_frames(snapshot: &RuntimeShellSnapshot, id: &str) -> Vec<u16> {
    let Some(program) = snapshot.presentation.pokemon_frontpic_anim.get(id) else {
        return Vec::new();
    };
    let mut animation = VisibleFrontpicAnimation {
        species_id: id.to_owned(),
        speed: 0,
        pointer: 0,
        repeat: 0,
        wait: 0,
        frame: 0,
    };
    let mut frames = Vec::new();
    // A malformed optional picture must never strand a committed evolution.
    while frames.len() < 1024
        && matches!(
            step_visible_frontpic_animation(&mut animation, program),
            Ok(false)
        )
    {
        frames.push(animation.frame);
    }
    frames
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
    let statused = source.hp == 0 || matches!(source.status.as_deref(), Some("SLEEP" | "FREEZE"));
    let snapshot = shell.shell.presentation_snapshot()?;
    let catalog = shell.shell.runtime().audio();
    let music = if statused {
        0
    } else {
        snapshot
            .presentation
            .pokemon_cries
            .get(&source.species.id)
            .and_then(|cry| audio::duration(catalog, AudioKind::Cry, &cry.cry))
            .unwrap_or(50)
    };
    let reveal = music + MUSIC_LEAD + FLASHES + SWAP;
    let (idle, main) = if statused {
        (Vec::new(), Vec::new())
    } else {
        (
            picture_frames(&snapshot, &format!("{target}_IDLE")),
            picture_frames(&snapshot, target),
        )
    };
    // ANIM_MON_EVOLVE plays the idle program, waits 18 frames, then starts
    // the new cry without blocking the main picture program.
    let cry = reveal + LIGHTS + idle.len() as u16 + if statused { 0 } else { 18 };
    let success = cry + main.len() as u16;
    let end = success
        + audio::duration(catalog, AudioKind::SoundEffect, "SFX_CAUGHT_MON").unwrap_or(170)
        + 40;
    let scene = Scene {
        music,
        reveal,
        cry,
        success,
        end,
        idle,
        main,
        statused,
        frame: 0,
        in_battle,
        source: source.species.id.clone(),
        nickname: source.nickname.clone(),
        target: target.clone(),
        shiny: visible_pokemon_is_shiny(source),
        reduced_motion: northstar_opening::prefers_reduced_motion(),
        previous_music: shell.active_music.clone(),
    };
    audio::cue(shell, &scene, audio::Cue::Start);
    if music == 0 {
        audio::cue(shell, &scene, audio::Cue::Build);
    }
    shell.visible_evolution = Some(scene);
    mark_runtime_snapshot_dirty(shell);
    Ok(true)
}

pub(super) fn advance(shell: &mut BevyRuntimeShell, ticks: u32, cancel: bool) -> Result<()> {
    let Some(mut scene) = shell.visible_evolution.take() else {
        return Ok(());
    };
    if cancel && scene.frame < scene.reveal {
        let restored = if scene.in_battle {
            cancel_visible_battle_evolution(shell)?
        } else {
            cancel_visible_field_evolution(shell)?
        };
        if restored {
            audio::cue(shell, &scene, audio::Cue::Cancel);
            mark_runtime_snapshot_dirty(shell);
            return Ok(());
        }
    }
    let previous = scene.frame;
    let previous_phase = scene.visual_phase();
    scene.frame = scene.frame.saturating_add(ticks.min(4) as u16);
    for (frame, cue) in [
        (scene.music, audio::Cue::Build),
        (scene.reveal, audio::Cue::Reveal),
        (scene.cry, audio::Cue::Cry),
        (scene.success, audio::Cue::Success),
    ] {
        if previous < frame && frame <= scene.frame {
            audio::cue(shell, &scene, cue);
        }
    }
    if previous < scene.reveal && scene.frame >= scene.reveal {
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
    if scene.frame >= scene.end {
        audio::cue(shell, &scene, audio::Cue::Return);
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

// A live trainer snapshot refreshed after a move decision can already contain
// the committed evolution. Project only that slot back to its post-level,
// pre-evolution Pokémon. Never overwrite the earlier HP or EXP scenes.
pub(super) fn retain_original_forms(shell: &mut BevyRuntimeShell) {
    for record in &shell.battle_evolution_cancellations {
        if record.accepted {
            continue;
        }
        let (Some(source), Some(target)) = (
            &record.report.cancel_snapshot,
            &record.report.target_species,
        ) else {
            continue;
        };
        for retained in shell
            .battle_message_scene
            .iter_mut()
            .chain(&mut shell.battle_message_scenes)
        {
            replace_form(retained, record.party_index, target, source);
        }
    }
}

fn replace_form(
    scene: &mut Arc<RuntimeShellSnapshot>,
    index: usize,
    expected: &str,
    pokemon: &crate::core::models::Pokemon,
) {
    if let Some(position) = scene
        .party
        .slots
        .iter()
        .position(|slot| slot.index == index && slot.pokemon.species.id == expected)
    {
        Arc::make_mut(scene).party.slots[position]
            .pokemon
            .clone_from(pokemon);
    }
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
        replace_form(retained, index, &scene.source, &pokemon);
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
        scene.front_frame(),
        images,
    )
    .with_context(|| format!("evolution front sprite {species}"))?;
    stage::draw(commands, scene, &mut art.evolution_stage, images);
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
        Transform::from_xyz(0.0, 96.0, 7.1),
        menu_pokemon::Portrait,
        FieldCommandMarker,
    ));
    spawn_scene_dialog_text_box(commands, art, &shell.asset_root, images, 7.2);
    let species = crystal_core::models::pokemon_species_display_name(&scene.target);
    let name = if scene.nickname.is_empty() {
        &scene.source
    } else {
        &scene.nickname
    };
    let first;
    let lines = if scene.frame < scene.lead() {
        first = format!("What? {name}");
        [first.as_str(), "is evolving!"]
    } else if scene.frame < scene.reveal {
        [name.as_str(), "Press B to stop"]
    } else if scene.frame < scene.success {
        ["", ""]
    } else {
        first = format!("{species}!");
        ["It's a", first.as_str()]
    };
    for (row, text) in lines.into_iter().enumerate() {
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

#[test]
fn crystal_evolution_flashes_then_holds_the_new_form() {
    assert!(!target_flash(13));
    assert!(target_flash(14));
    assert!(!target_flash(18));
    assert_eq!(
        (0..FLASHES).filter(|&tick| target_flash(tick)).count(),
        28 * 4
    );
    assert!(!target_flash(FLASHES - 1));
    assert!(target_flash(FLASHES));
}
