//! The scene clock owns each cue. Decoding and playback use the pack's normal
//! music and transient channels, including each species' own cry mapping.
use anyhow::Result;

use super::Scene;
use crate::bevy_shell::{
    AudioKind, BevyRuntimeShell, clear_pending_music_commands, enqueue_bevy_audio_command,
    is_silent_music_id, queue_visible_pokemon_cry, queue_visible_shell_sound_effect,
    trim_event_log, visible_audio_command,
};

pub(super) enum Cue {
    Start,
    Build,
    Reveal,
    Cry,
    Success,
    Cancel,
    Return,
}

pub(super) fn cue(shell: &mut BevyRuntimeShell, scene: &Scene, cue: Cue) {
    let result = match cue {
        Cue::Start => {
            stop_music(shell);
            queue_visible_pokemon_cry(shell, &scene.source, "evolution_before")
        }
        Cue::Build => play_music(shell, "MUSIC_EVOLUTION"),
        Cue::Reveal => queue_visible_shell_sound_effect(shell, "SFX_EVOLVED"),
        Cue::Cry => {
            // A field-item notice may already own this same cry. It must not
            // repeat over the congratulations text when the scene exits.
            if !scene.in_battle
                && shell.pending_field_notice_cry.as_deref() == Some(scene.target.as_str())
            {
                shell.pending_field_notice_cry = None;
            }
            queue_visible_pokemon_cry(shell, &scene.target, "evolution_after")
        }
        Cue::Success => {
            stop_music(shell);
            queue_visible_shell_sound_effect(shell, "SFX_CAUGHT_MON")
        }
        Cue::Cancel => {
            // An early B can arrive while the first cry is still sounding.
            if scene.frame >= super::BUILD {
                let cry = queue_visible_pokemon_cry(shell, &scene.source, "evolution_cancel");
                report(shell, cry);
            }
            restore_music(shell, scene)
        }
        Cue::Return => restore_music(shell, scene),
    };
    report(shell, result);
}

fn stop_music(shell: &mut BevyRuntimeShell) {
    clear_pending_music_commands(&mut shell.pending_audio);
    shell.pending_music_stop = true;
    shell.active_music = None;
    shell.faded_music = None;
}

fn play_music(shell: &mut BevyRuntimeShell, id: &str) -> Result<()> {
    stop_music(shell);
    let command = visible_audio_command(shell.shell.runtime().audio(), AudioKind::Music, id)?;
    enqueue_bevy_audio_command(&mut shell.pending_audio, command);
    shell.active_music = Some(id.to_owned());
    shell.last_audio_events.push(format!("evolution music {id}"));
    Ok(())
}

fn restore_music(shell: &mut BevyRuntimeShell, scene: &Scene) -> Result<()> {
    match scene.previous_music.as_deref() {
        Some(id) if !is_silent_music_id(id) => play_music(shell, id),
        _ => {
            stop_music(shell);
            Ok(())
        }
    }
}

fn report(shell: &mut BevyRuntimeShell, result: Result<()>) {
    if let Err(error) = result {
        shell.last_audio_events.push(format!("evolution audio unavailable: {error:#}"));
    }
    trim_event_log(&mut shell.last_audio_events);
}
