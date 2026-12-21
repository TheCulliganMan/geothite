//! Minnesota field feedback for actions that have no scripted sound of their own.

use std::time::Duration;

use anyhow::Result;
use bevy::platform::time::Instant;
use crystal_assets::{MapModule, ModpackAudioKind};
use crystal_core::state::BattleMemory;
use serde_json::Value;

use super::{AudioKind, BevyAudioCommand, BevyRuntimeShell, CachedPcmAudio};

#[derive(Debug, Clone, Copy)]
pub(super) enum JosieHeal {
    Requested,
    Queued,
    PlayingUntil(Instant),
}

impl JosieHeal {
    // Native and browser decoding can span updates. Start the clock at dispatch.
    pub(super) fn playing(audio: &CachedPcmAudio) -> Self {
        let frames = audio.samples.len() / usize::from(audio.format.channels);
        let seconds = frames as f64 / f64::from(audio.format.sample_rate_hz);
        Self::PlayingUntil(Instant::now() + Duration::from_secs_f64(seconds))
    }
}

// Take the music channel after the battle reload has drained its map music.
// The nurse resumes by script. Josie releases the channel at the end of the
// same jingle so normal dialogue or map music can resume without a text wait.
pub(super) fn play_josie_heal(shell: &mut BevyRuntimeShell) -> Result<bool> {
    match shell.josie_heal {
        Some(JosieHeal::Requested) => {
            super::clear_pending_music_commands(&mut shell.pending_audio);
            super::queue_visible_heal_music(shell, 0)?;
            shell.josie_heal = Some(JosieHeal::Queued);
            return Ok(true);
        }
        Some(JosieHeal::Queued)
            if super::pending_music_command_is(&shell.pending_audio, "MUSIC_HEAL") =>
        {
            return Ok(true);
        }
        Some(JosieHeal::PlayingUntil(end))
            if shell.active_music.as_deref() == Some("MUSIC_HEAL") && Instant::now() < end =>
        {
            return Ok(true);
        }
        _ => {}
    }
    shell.josie_heal = None;
    Ok(false)
}

pub(super) enum Action<'a> {
    HealParty,
    Item(&'a str),
    Pokemon,
    Egg,
}

fn regional_map(shell: &BevyRuntimeShell) -> Option<&MapModule> {
    let name = &shell.shell.session().overworld().map.name;
    if !name.starts_with("Mn") {
        return None;
    }
    shell.shell.runtime().data().maps.get(name)
}

pub(super) fn play(shell: &mut BevyRuntimeShell, id: &str) -> Result<()> {
    // Older packs can omit a cue. The successful action still stands.
    if regional_map(shell).is_some()
        && shell
            .shell
            .runtime()
            .audio()
            .playback_entry(AudioKind::SoundEffect, id)
            .is_some()
    {
        super::queue_visible_shell_sound_effect(shell, id)?;
    }
    Ok(())
}

// Max HP and PP can also increase from vitamins and PP Up. Preserve their
// original confirmation even when the item's numeric result looks like healing.
pub(super) fn play_item_recovery(
    shell: &mut BevyRuntimeShell,
    snapshot: &super::RuntimeShellSnapshot,
    item_id: &str,
) -> Result<()> {
    use crystal_core::systems::battle_items::{
        ITEM_EFFECT_BEHAVIOR_FULL_RESTORE, ITEM_EFFECT_BEHAVIOR_RESTORE_HP,
        ITEM_EFFECT_BEHAVIOR_RESTORE_HP_CONFUSE, ITEM_EFFECT_BEHAVIOR_RESTORE_PP,
    };

    let restores = snapshot.item_effect_plans.iter().any(|plan| {
        plan.item_id == item_id
            && matches!(
                plan.behavior_id.as_str(),
                ITEM_EFFECT_BEHAVIOR_FULL_RESTORE
                    | ITEM_EFFECT_BEHAVIOR_RESTORE_HP
                    | ITEM_EFFECT_BEHAVIOR_RESTORE_HP_CONFUSE
                    | ITEM_EFFECT_BEHAVIOR_RESTORE_PP
            )
    });
    play(shell, if restores { "SFX_FULL_HEAL" } else { "SFX_POTION" })
}

// Share the nurse's one-shot PCM, while the original effect retains the
// transient channel, battle operands and priority. Never restart map music.
pub(super) fn healing_source(
    shell: &BevyRuntimeShell,
    command: &BevyAudioCommand,
) -> Option<BevyAudioCommand> {
    if command.kind != ModpackAudioKind::SoundEffect
        || command.audio_id != "SFX_FULL_HEAL"
        || command.looped
    {
        return None;
    }
    regional_map(shell)?;
    let mut cue =
        super::visible_audio_command(shell.shell.runtime().audio(), AudioKind::Music, "MUSIC_HEAL")
            .ok()?;
    cue.looped = false;
    Some(cue)
}

pub(super) fn scripted(
    shell: &mut BevyRuntimeShell,
    script: &str,
    index: usize,
    action: Action<'_>,
) -> Result<()> {
    let Some(map) = regional_map(shell) else {
        return Ok(());
    };
    // Only add cues to local map scripts. The shared nurse script heals
    // before starting its machine, so the animation isn't active yet.
    let Some(rows) = map.scripts.get(script).and_then(Value::as_array) else {
        return Ok(());
    };
    if let Some(receipt) = rows.get(index + 1..)
        && has_receipt_sound(receipt, Some(map))
    {
        return Ok(());
    }
    let id = match action {
        Action::HealParty
            if script.ends_with("Victory")
                && super::josie_dialogue(map, script)
                && shell
                    .shell
                    .runtime()
                    .audio()
                    .playback_entry(AudioKind::Music, "MUSIC_HEAL")
                    .is_some() =>
        {
            shell.josie_heal = Some(JosieHeal::Requested);
            return Ok(());
        }
        Action::HealParty => "SFX_FULL_HEAL",
        Action::Item(item) => {
            let item = shell.shell.runtime().data().item(item)?;
            super::special_item_sound_for_pocket(&item.pocket)?
        }
        Action::Pokemon => "SFX_CAUGHT_MON",
        Action::Egg => "SFX_GET_EGG",
    };
    play(shell, id)
}

fn has_receipt_sound(rows: &[Value], map: Option<&MapModule>) -> bool {
    // A receipt may follow the first writetext or live in a shared success
    // label (fossil exchanges). Never count a later, separate interaction.
    for row in rows {
        match row["command"].as_str() {
            Some("playsound" | "specialsound") => return true,
            Some("special") if row["args"][0] == "HealMachineAnim" => return true,
            Some(
                "waitbutton" | "promptbutton" | "yesorno" | "giveitem" | "verbosegiveitem"
                | "givepoke" | "giveegg",
            ) => return false,
            Some("sjump") => {
                return map
                    .and_then(|map| map.scripts.get(row["args"][0].as_str()?))
                    .and_then(Value::as_array)
                    .is_some_and(|target| has_receipt_sound(target, None));
            }
            _ => {}
        }
    }
    false
}

const FIELD_CUES: &[&str] = &[
    "SFX_ITEM",
    "SFX_GET_TM",
    "SFX_GET_EGG",
    "SFX_CAUGHT_MON",
    "SFX_FULL_HEAL",
    "SFX_POTION",
    "SFX_SWITCH_POCKETS",
];

fn field_cue(command: &BevyAudioCommand) -> bool {
    command.battle_sound.is_none() && FIELD_CUES.contains(&command.audio_id.as_str())
}

// Both backends have one transient channel. Preserve normal SFX priority
// (an item wins over a click), but keep a cue that would be lost (a TM
// loses to a click) or interrupt another field cue. Never wait in the script.
pub(super) fn defer_busy_cues(
    shell: &BevyRuntimeShell,
    queued: &mut Vec<BevyAudioCommand>,
) -> Vec<BevyAudioCommand> {
    if !queued.iter().any(field_cue)
        || !matches!(shell.shell.session().state().battle, BattleMemory::Inactive)
        || shell.battle_message_scene.is_some()
        || regional_map(shell).is_none()
    {
        return Vec::new();
    }
    let priorities = shell.shell.runtime().audio().sound_effect_priorities();
    let active = shell
        .active_transient_kind
        .map(|_| shell.current_sfx_priority);
    let mut busy = shell.active_transient_kind == Some(ModpackAudioKind::SoundEffect)
        && FIELD_CUES
            .iter()
            .any(|id| priorities.get(*id).copied() == active);
    let competing_priority = queued
        .iter()
        .filter(|command| !field_cue(command))
        .filter_map(|command| priorities.get(&command.audio_id).copied())
        .chain(active)
        .min();
    queued
        .extract_if(.., |command| {
            if !field_cue(command) {
                return false;
            }
            let blocked = competing_priority.is_some_and(|other| {
                priorities
                    .get(&command.audio_id)
                    .is_some_and(|priority| other < *priority)
            });
            let defer = busy || blocked;
            busy = true;
            defer
        })
        .collect()
}
