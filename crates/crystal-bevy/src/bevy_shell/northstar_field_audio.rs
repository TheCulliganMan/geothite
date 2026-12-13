//! Minnesota field feedback for actions that have no scripted sound of their own.

use anyhow::Result;
use crystal_assets::{MapModule, ModpackAudioKind};
use crystal_core::state::BattleMemory;
use serde_json::Value;

use super::{AudioKind, BevyAudioCommand, BevyRuntimeShell};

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
