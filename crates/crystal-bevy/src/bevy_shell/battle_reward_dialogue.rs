//! Core awards the whole party at once. Only expose narration through the
//! current move offer, so the next input belongs to the announced learner.
use std::collections::VecDeque;
use std::sync::Arc;

use anyhow::Result;
use crystal_core::state::PendingMoveLearn;
use crystal_core::systems::evolution::EvolutionReport;

use super::{
    BevyRuntimeShell, VisibleEvolutionCancellation, advance_visible_battle_text_reveal,
    battle_message_page, mark_runtime_presentation_dirty, minnesota_map_active,
    queue_visible_shell_sound_effect, visible_battle_command_animation_active,
    visible_battle_message_is_complete, visible_pending_move_learn_intro_pages,
};

/// The next message can already be queued under the previous reward's panel.
pub(super) fn narration_covered(shell: &BevyRuntimeShell) -> bool {
    shell.move_learn_result.is_some()
        || shell.battle_exp_tween.as_ref().is_some_and(|t| t.started)
        || shell.battle_level_stats.front().is_some_and(|s| s.active)
}

/// Sample the page before advancing the graphical clocks. Finishing a line
/// or a timed pause on this tick must not consume the next acknowledgement.
pub(super) fn printing(shell: &BevyRuntimeShell) -> bool {
    if shell.move_learn_result.is_some() {
        return shell.visible_special_text_pause_frames.is_some();
    }
    !narration_covered(shell)
        && shell.battle_messages.front().is_some_and(|message| {
            !visible_battle_message_is_complete(shell, message)
        })
}

/// A choice or page turn runs after the printer tick. Start the newly exposed
/// page on this draw, without flashing the last learner's question underneath.
pub(super) fn begin_page(shell: &mut BevyRuntimeShell) {
    let Some(message) = shell.battle_messages.front() else {
        return;
    };
    let Some(scene) = &shell.battle_message_scene else {
        return;
    };
    if shell.battle_text_reveal.as_ref().is_some_and(|reveal| {
        reveal.text == *message && reveal.visible_chars > 0
    }) || shell.battle_entry_messages_remaining != 0
        || !shell.pending_battle_cries_after_messages.is_empty()
        || narration_covered(shell)
        || visible_battle_command_animation_active(shell)
        || !minnesota_map_active(scene)
    {
        return;
    }
    let scene = Arc::clone(scene);
    if !advance_visible_battle_text_reveal(shell, &scene, false) {
        return;
    }
    // Identify the learner immediately, then keep the configured print speed.
    if !shell.after_move.is_empty()
        && let Some(reveal) = &mut shell.battle_text_reveal
    {
        let first_word = battle_message_page(&reveal.text, reveal.page_index)
            .chars()
            .take_while(|ch| !ch.is_whitespace())
            .count();
        reveal.visible_chars = reveal.visible_chars.max(first_word);
    }
    mark_runtime_presentation_dirty(shell);
}

#[derive(Debug, Clone, Hash)]
pub(super) struct AfterMove {
    party_index: usize,
    species_id: String,
    move_id: String,
    messages: VecDeque<String>,
}

impl AfterMove {
    fn matches(&self, offer: &PendingMoveLearn) -> bool {
        self.party_index == offer.party_index
            && self.species_id == offer.species_id
            && self.move_id == offer.learned_move.name
    }
}

/// Further rewards and end-of-battle text follow the last queued choice.
pub(super) fn messages(shell: &mut BevyRuntimeShell) -> &mut VecDeque<String> {
    match shell.after_move.back_mut() {
        Some(later) => &mut later.messages,
        None => &mut shell.battle_messages,
    }
}

pub(super) fn offer(
    shell: &mut BevyRuntimeShell,
    party_index: usize,
    nickname: &str,
    move_id: &str,
    cancellation: Option<&mut VisibleEvolutionCancellation>,
) -> Result<()> {
    // Multiple awards can mention the same offer. An evolution can also
    // legitimately offer the same move again after the player declined it.
    let state = shell.shell.session().state();
    let Some(pending) = state
        .pending_move_learn
        .iter()
        .chain(&state.pending_move_learn_queue)
        .find(|p| p.party_index == party_index && p.learned_move.name == move_id)
    else {
        return Ok(());
    };
    if shell.after_move.iter().any(|step| step.matches(pending)) {
        return Ok(());
    }
    let species_id = pending.species_id.clone();
    let intro = visible_pending_move_learn_intro_pages(shell, nickname, move_id)?;
    if let Some(cancellation) = cancellation {
        cancellation
            .pending_move_messages
            .extend(intro.iter().cloned());
    }
    messages(shell).extend(intro);
    shell.after_move.push_back(AfterMove {
        party_index,
        species_id,
        move_id: move_id.to_owned(),
        messages: VecDeque::new(),
    });
    Ok(())
}

/// A resolved choice releases one group. Cancelling an evolution can remove
/// several offers at once, in which case its intro pages are removed together.
pub(super) fn resume(shell: &mut BevyRuntimeShell) {
    let current = shell.shell.session().state().pending_move_learn.as_ref();
    while let Some(mut next) = shell
        .after_move
        .pop_front_if(|step| current.is_none_or(|p| !step.matches(p)))
    {
        shell.battle_messages.append(&mut next.messages);
    }
    if let Some(scene) = &shell.battle_message_scene {
        shell
            .battle_message_scenes
            .resize(shell.battle_messages.len(), scene.clone());
    }
}

pub(super) fn evolution(
    shell: &mut BevyRuntimeShell,
    report: &EvolutionReport,
    party_index: usize,
    nickname: &str,
) -> Result<()> {
    let Some(target) = &report.target_species else {
        return Ok(());
    };
    let species = crystal_core::models::pokemon_species_display_name(target);
    let trigger = format!("What? {nickname} is evolving!");
    let evolved = format!("Congratulations! {nickname} evolved into {species}!");
    messages(shell).extend([trigger.clone(), evolved.clone()]);
    let mut cancellation = report
        .cancel_snapshot
        .as_ref()
        .map(|_| VisibleEvolutionCancellation {
            party_index,
            trigger_message: trigger.clone(),
            evolved_message: evolved,
            pending_move_messages: Vec::new(),
            report: report.clone(),
            accepted: false,
        });
    if !report.pending_move_learns.is_empty() {
        // The change of name is visible only after the evolution announcement.
        let evolved_name = super::visible_party_pokemon_name(shell, party_index)?;
        for learned in &report.pending_move_learns {
            offer(
                shell,
                party_index,
                &evolved_name,
                &learned.name,
                cancellation.as_mut(),
            )?;
        }
    }
    if let Some(cancellation) = cancellation {
        shell.battle_evolution_cancellations.push_back(cancellation);
    }
    shell
        .battle_evolution_cries
        .push_back((target.clone(), trigger.clone()));
    shell
        .battle_sounds_after_messages
        .push_back(("SFX_CAUGHT_MON".into(), trigger));
    Ok(())
}

pub(super) fn play_fanfare(shell: &mut BevyRuntimeShell) -> Result<()> {
    if shell
        .battle_fanfare_messages
        .front()
        .is_some_and(|fanfare| shell.battle_messages.front() == Some(fanfare))
    {
        if shell.battle_level_stats.front().is_some_and(|stats| {
            !stats.triggered && shell.battle_messages.front() == Some(&stats.trigger_message)
        }) {
            queue_visible_shell_sound_effect(shell, "SFX_HIT_END_OF_EXP_BAR")?;
        }
        shell.battle_fanfare_messages.pop_front();
        queue_visible_shell_sound_effect(shell, "SFX_DEX_FANFARE_50_79")?;
    }
    Ok(())
}
