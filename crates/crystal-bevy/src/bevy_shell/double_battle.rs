//! Four-position battle commands on the shared visible controller.

use std::sync::Arc;

use anyhow::{Context, Result};
use crystal_assets::{DoubleBattleInput, DoubleBattleUpdate};
use crystal_core::battle::doubles::DoubleScene;
use crystal_core::battle::turn::BattleAction;
use crystal_runtime::RuntimeShellSnapshot;

use super::{
    BevyRuntimeShell, battle_level_up, double_motion, handle_visible_battle_item_refusal,
    mark_runtime_snapshot_dirty, push_visible_battle_reward_events, record_visible_runtime_action,
    reset_visible_battle_action_cursors, resolve_visible_battle_move,
    retain_visible_pre_reward_battle_scene, set_shell_action_status,
    settle_visible_battle_after_action,
};

pub(super) fn choose(shell: &mut BevyRuntimeShell, action: BattleAction) -> Result<()> {
    apply(shell, DoubleBattleInput::Choose(action))
}

pub(super) fn back(shell: &mut BevyRuntimeShell) -> Result<()> {
    apply(shell, DoubleBattleInput::Back)
}

pub(super) fn move_target(shell: &mut BevyRuntimeShell, delta: isize) -> Result<()> {
    let input = if delta < 0 {
        DoubleBattleInput::PreviousTarget
    } else {
        DoubleBattleInput::NextTarget
    };
    apply(shell, input)
}

pub(super) fn replace(shell: &mut BevyRuntimeShell, party_index: usize) -> Result<()> {
    apply(shell, DoubleBattleInput::Replace { party_index })
}

fn apply(shell: &mut BevyRuntimeShell, input: DoubleBattleInput) -> Result<()> {
    let before = matches!(
        input,
        DoubleBattleInput::Choose(_) | DoubleBattleInput::Replace { .. }
    )
    .then(|| shell.shell.presentation_snapshot())
    .transpose()?;
    let update = shell.shell.double_battle_input(input)?;
    mark_runtime_snapshot_dirty(shell);
    match update {
        DoubleBattleUpdate::ItemRefused { item_id, reason } => {
            return handle_visible_battle_item_refusal(shell, &item_id, anyhow::Error::msg(reason));
        }
        DoubleBattleUpdate::Target => {
            record_visible_runtime_action(shell, "battle:double:target")?;
            let prompt = shell
                .shell
                .session()
                .state()
                .script_runtime
                .active_battle_combat
                .as_ref()
                .and_then(|c| c.doubles.as_ref())
                .and_then(|d| d.target_cursor);
            set_shell_action_status(
                shell,
                if prompt.is_some() {
                    "CHOOSE TARGET"
                } else {
                    "CHOOSE MOVE"
                },
            );
        }
        DoubleBattleUpdate::Commands => {
            record_visible_runtime_action(shell, "battle:double:commands")?;
            reset_visible_battle_action_cursors(shell);
            let snapshot = shell.shell.presentation_snapshot()?;
            let battle = snapshot.battle.as_ref().context("missing double battle")?;
            if battle.commands.player_turn_automatic {
                return resolve_visible_battle_move(shell, 0);
            }
            set_shell_action_status(shell, "CHOOSE ACTION");
        }
        DoubleBattleUpdate::Resolved {
            narration,
            scenes,
            rewards,
        } => {
            record_visible_runtime_action(shell, "battle:double:resolve")?;
            reset_visible_battle_action_cursors(shell);
            let before = before.context("missing pre-turn double battle")?;
            let mut scene = shell.shell.snapshot()?;
            let battle = scene
                .battle
                .as_ref()
                .context("missing double battle after turn")?;
            let active = battle.active_player_party_index.context("missing player")?;
            // Keep level and evolution changes behind their reward messages.
            // The last action recorded HP before the EXP awards were applied.
            if !rewards.is_empty()
                && let Some(last) = scenes.last()
            {
                for slot in &mut scene.party.slots {
                    if let Some(i) = last.indices[..2].iter().position(|&idx| idx == slot.index)
                        && let Some(previous) =
                            before.party.slots.iter().find(|s| s.index == slot.index)
                    {
                        slot.pokemon.clone_from(&previous.pokemon);
                        slot.pokemon.hp = last.hp[i];
                    }
                }
            }
            let name = &scene
                .party
                .slots
                .iter()
                .find(|p| p.index == active)
                .context("missing active party member")?
                .pokemon
                .nickname;
            stage_scenes(shell, &before, &scene, narration, &scenes)?;
            for (index, reward) in rewards.iter().enumerate() {
                battle_level_up::stage_after(shell, &before, reward, &rewards[..index]);
                push_visible_battle_reward_events(shell, reward, active, name)?;
            }
            if !shell.battle_messages.is_empty() {
                retain_visible_pre_reward_battle_scene(shell, &scene);
            }
            set_shell_action_status(shell, "DOUBLE BATTLE");
            // Keep the last knockout visible until the normal final message
            // acknowledgement advances the defeated trainer's script.
            if shell.battle_messages.is_empty() {
                settle_visible_battle_after_action(shell)?;
            }
        }
    }
    Ok(())
}

// The VM records the four occupied positions at each narration boundary.
// Reconstruct the visible HUD only. The session keeps the committed turn.
fn stage_scenes(
    shell: &mut BevyRuntimeShell,
    before: &RuntimeShellSnapshot,
    after: &RuntimeShellSnapshot,
    narration: Vec<String>,
    scenes: &[DoubleScene],
) -> Result<()> {
    let mut messages = narration.into_iter();
    let mut pending = [false; 4];
    let mut previous = None;
    for event in scenes {
        let initial = match previous.take() {
            Some(frame) => frame,
            None => project_frame(before, event.before_indices, event.before_hp, pending, None)?,
        };
        for slot in 0..4 {
            if event.before_hp[slot] > 0 && event.hp[slot] == 0 {
                pending[slot ^ 2] = true;
            }
            if event.fainted.contains(&slot) || event.send_out.contains(&slot) {
                pending[slot ^ 2] = false;
            }
        }
        let frame = project_frame(after, event.indices, event.hp, pending, Some(event))?;
        double_motion::queue(shell, event, initial, Arc::clone(&frame));
        for message in messages.by_ref().take(event.end - event.start) {
            shell.battle_messages.push_back(message);
            shell.battle_message_scenes.push_back(Arc::clone(&frame));
        }
        previous = Some(frame);
    }
    shell.battle_messages.extend(messages);
    shell.battle_message_scene = shell.battle_message_scenes.front().cloned();
    double_motion::start_page(shell);
    Ok(())
}

fn project_frame(
    snapshot: &RuntimeShellSnapshot,
    indices: [usize; 4],
    hp: [u16; 4],
    pending: [bool; 4],
    event: Option<&DoubleScene>,
) -> Result<Arc<RuntimeShellSnapshot>> {
    let mut frame = snapshot.clone();
    let battle = frame.battle.as_mut().context("missing doubles frame")?;
    if let Some(event) = event {
        battle
            .player_partner_appearance
            .clone_from(&event.appearance[1]);
        battle
            .enemy_partner_appearance
            .clone_from(&event.appearance[3]);
        let player = event.appearance[0].as_ref();
        let enemy = event.appearance[2].as_ref();
        (
            battle.player_transformed_species,
            battle.player_transformed_dvs,
        ) = player.and_then(|p| p.transform.clone()).unzip();
        (
            battle.enemy_transformed_species,
            battle.enemy_transformed_dvs,
        ) = enemy.and_then(|p| p.transform.clone()).unzip();
        battle.player_substitute_hp = player.map_or(0, |p| p.substitute_hp);
        battle.enemy_substitute_hp = enemy.map_or(0, |p| p.substitute_hp);
        battle.player_semi_invulnerable = player.is_some_and(|p| p.semi_invulnerable);
        battle.enemy_semi_invulnerable = enemy.is_some_and(|p| p.semi_invulnerable);
    } else if battle.active_player_party_index == Some(indices[1]) {
        // The last command or mandatory replacement may have focused
        // the right-hand ally. Restore both pictures in field order.
        let right = crystal_core::battle::doubles::PartnerAppearance {
            party_index: indices[1],
            transform: battle
                .player_transformed_species
                .take()
                .zip(battle.player_transformed_dvs.take()),
            substitute_hp: battle.player_substitute_hp,
            semi_invulnerable: battle.player_semi_invulnerable,
        };
        if let Some(left) = battle.player_partner_appearance.replace(right) {
            (
                battle.player_transformed_species,
                battle.player_transformed_dvs,
            ) = left.transform.unzip();
            battle.player_substitute_hp = left.substitute_hp;
            battle.player_semi_invulnerable = left.semi_invulnerable;
        }
    }
    battle.active_player_party_index = Some(indices[0]);
    battle.player_partner_index = Some(indices[1]);
    battle.active_enemy_party_index = Some(indices[2]);
    battle.enemy_partner_index = Some(indices[3]);
    battle.choosing_partner = false;
    battle.double_target = None;
    battle.double_move_slot = None;
    battle.double_faint_pending = pending;
    frame.party.active_battle_slot = Some(indices[0]);
    for slot in &mut frame.party.slots {
        slot.is_active_battle_pokemon = slot.index == indices[0];
        if let Some(i) = indices[..2].iter().position(|&idx| idx == slot.index) {
            slot.pokemon.hp = hp[i];
            if let Some(event) = event {
                slot.pokemon.status.clone_from(&event.status[i]);
            }
        }
    }
    for i in 2..4 {
        let foe = battle
            .enemy_party
            .get_mut(indices[i])
            .context("missing doubles opponent")?;
        foe.hp = hp[i];
        if let Some(event) = event {
            foe.status.clone_from(&event.status[i]);
        }
    }
    battle
        .enemy_pokemon
        .clone_from(&battle.enemy_party[indices[2]]);
    Ok(Arc::new(frame))
}
