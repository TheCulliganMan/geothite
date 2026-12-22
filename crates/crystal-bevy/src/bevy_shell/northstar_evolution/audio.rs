//! The scene clock owns each cue. Decoding and playback use the pack's normal
//! music and transient channels, including each species' own cry mapping.
use anyhow::Result;

use super::{AudioProgramSource, Scene};
use crate::RuntimeAudioCatalog;
use crate::bevy_shell::{
    AudioKind, BevyRuntimeShell, clear_pending_music_commands, enqueue_bevy_audio_command,
    is_silent_music_id, queue_visible_pokemon_cry, queue_visible_shell_sound_effect,
    trim_event_log, visible_audio_command,
};

/// Use the same decoded sample count for PCM, compressed PCM and MIDI packs.
pub(super) fn duration(catalog: &RuntimeAudioCatalog, kind: AudioKind, id: &str) -> Option<u16> {
    let (len, format) = match &catalog.program(kind, id)?.source {
        AudioProgramSource::Pcm { bytes, format, .. } => (bytes.len(), format),
        AudioProgramSource::PcmGzip {
            byte_len, format, ..
        }
        | AudioProgramSource::Midi {
            byte_len, format, ..
        } => (*byte_len, format),
    };
    let rate = u64::from(format.sample_rate_hz)
        * u64::from(format.channels)
        * u64::from(format.bits_per_sample)
        / 8;
    (rate > 0).then(|| (len as u64 * 60).div_ceil(rate).min(3600) as u16)
}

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
            if scene.statused {
                Ok(())
            } else {
                queue_visible_pokemon_cry(shell, &scene.source, "evolution_before")
            }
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
            if scene.statused {
                Ok(())
            } else {
                queue_visible_pokemon_cry(shell, &scene.target, "evolution_after")
            }
        }
        Cue::Success => {
            stop_music(shell);
            queue_visible_shell_sound_effect(shell, "SFX_CAUGHT_MON")
        }
        Cue::Cancel => {
            // An early B can arrive while the first cry is still sounding.
            if !scene.statused && scene.frame >= scene.music {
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
    shell
        .last_audio_events
        .push(format!("evolution music {id}"));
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
        shell
            .last_audio_events
            .push(format!("evolution audio unavailable: {error:#}"));
    }
    trim_event_log(&mut shell.last_audio_events);
}
