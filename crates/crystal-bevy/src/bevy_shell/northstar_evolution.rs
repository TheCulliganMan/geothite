use super::*;

mod audio;
mod stage;

pub(super) use stage::Stage;

// GB frames. The old cry and the music lead-in have their own space before
// seven increasingly quick pairs. Keep the background steady throughout.
pub(super) const BUILD: u16 = 50;
pub(super) const LEAD: u16 = BUILD + 80;
const PAIRS: [u16; 7] = [30, 26, 22, 18, 14, 10, 8];
pub(super) const REVEAL: u16 = LEAD + 256;
pub(super) const CRY: u16 = REVEAL + 48;
pub(super) const SUCCESS: u16 = CRY + 52;
pub(super) const END: u16 = SUCCESS + 210;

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
}

impl Scene {
    // Retain the native scene between animation cels, including while
    // waiting for the final fanfare. Never round through a form change.
    pub(super) fn visual_phase(&self) -> u16 {
        let frame = self.frame;
        if self.reduced_motion {
            return [SUCCESS, REVEAL, LEAD, 0]
                .into_iter()
                .find(|&t| frame >= t)
                .unwrap_or(0);
        }
        match frame {
            0..BUILD => 0,
            BUILD..REVEAL => frame - (frame - BUILD) % 2,
            REVEAL..SUCCESS => frame - (frame - REVEAL) % 4,
            _ => SUCCESS,
        }
    }

    pub(super) fn picture(&self) -> (&str, bool) {
        if self.frame >= REVEAL {
            return (&self.target, false);
        }
        if self.frame < LEAD || self.reduced_motion {
            return (&self.source, false);
        }
        let mut elapsed = self.frame - LEAD;
        for hold in PAIRS {
            if elapsed < 2 * hold {
                return (
                    if elapsed < hold {
                        &self.source
                    } else {
                        &self.target
                    },
                    true,
                );
            }
            elapsed -= 2 * hold;
        }
        (&self.target, true)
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
        nickname: source.nickname.clone(),
        target: target.clone(),
        shiny: visible_pokemon_is_shiny(source),
        reduced_motion: northstar_opening::prefers_reduced_motion(),
        previous_music: shell.active_music.clone(),
    };
    audio::cue(shell, &scene, audio::Cue::Start);
    shell.visible_evolution = Some(scene);
    mark_runtime_snapshot_dirty(shell);
    Ok(true)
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
            audio::cue(shell, &scene, audio::Cue::Cancel);
            mark_runtime_snapshot_dirty(shell);
            return Ok(());
        }
    }
    let previous = scene.frame;
    let previous_phase = scene.visual_phase();
    scene.frame = scene.frame.saturating_add(ticks.min(4) as u16);
    for (frame, cue) in [
        (BUILD, audio::Cue::Build),
        (REVEAL, audio::Cue::Reveal),
        (CRY, audio::Cue::Cry),
        (SUCCESS, audio::Cue::Success),
    ] {
        if previous < frame && frame <= scene.frame {
            audio::cue(shell, &scene, cue);
        }
    }
    if previous < REVEAL && scene.frame >= REVEAL {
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
    if scene.frame >= END {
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
    stage::draw(commands, scene, &mut art.evolution_stage, images);
    // The frame is the pack's original square at 1:1 LCD pixels. A short
    // two-pixel rise accompanies the new cry without resampling the art.
    let lift = if scene.reduced_motion {
        0.0
    } else {
        match scene.frame.saturating_sub(CRY) {
            4..=7 | 20..=23 => 4.0,
            8..=19 => 8.0,
            _ => 0.0,
        }
    };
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
        Transform::from_xyz(0.0, 96.0 + lift, 7.1),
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
    let lines = if scene.frame < LEAD {
        first = format!("What? {name}");
        [first.as_str(), "is evolving!"]
    } else if scene.frame < REVEAL {
        [name.as_str(), "Press B to stop"]
    } else if scene.frame < SUCCESS {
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
fn silhouette_pairs_land_exactly_at_reveal() {
    assert_eq!(LEAD + 2 * PAIRS.iter().sum::<u16>(), REVEAL);
    assert!(PAIRS.windows(2).all(|pair| pair[0] > pair[1]));
}
