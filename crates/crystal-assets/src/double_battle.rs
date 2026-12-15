//! Shared command and reward boundary for a trainer controlling two battlers.

use anyhow::{Context, Result, ensure};
use crystal_core::battle::doubles::{
    self, DoubleAction, DoubleScene, DoubleTarget, DoubleTargetCursor, MoveTargets,
};
use crystal_core::battle::start;
use crystal_core::battle::turn::{self, BattleAction, BattleCombatState, BattleSide};
use crystal_core::random::{DividerSource, ExactBattleRandom};
use crystal_core::state::{BattleMemory, GameState};
use crystal_core::systems::battle_rewards::BattleRewardOutcome;
use crystal_core::systems::item_use::ItemUseContext;
use serde::{Deserialize, Serialize};

use crate::GameDataSet;

/// One decision at the current command, target, or replacement prompt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DoubleBattleInput {
    Choose(BattleAction),
    NextTarget,
    PreviousTarget,
    Back,
    Replace { party_index: usize },
}

/// Only a committed turn or continuation can spend PP, consume items, or award EXP.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DoubleBattleUpdate {
    Target,
    Commands,
    ItemRefused {
        item_id: String,
        reason: String,
    },
    Resolved {
        narration: Vec<String>,
        /// Ordered action, send-out, residual and faint cues for this update only.
        scenes: Vec<DoubleScene>,
        rewards: Vec<BattleRewardOutcome>,
    },
}

fn targets(combat: &BattleCombatState) -> Vec<DoubleTarget> {
    let mut slots = Vec::with_capacity(3);
    if combat.enemy.hp > 0 {
        slots.push(DoubleTarget::Opponent);
    }
    if combat.partner(BattleSide::Enemy).is_some_and(|p| p.hp > 0) {
        slots.push(DoubleTarget::OtherOpponent);
    }
    if combat.partner(BattleSide::Player).is_some_and(|p| p.hp > 0) {
        slots.push(DoubleTarget::Partner);
    }
    slots
}

fn bag_item(action: &BattleAction) -> Option<&str> {
    match action {
        BattleAction::Item { item_id } | BattleAction::PartyItem { item_id, .. } => Some(item_id),
        _ => None,
    }
}

impl GameDataSet {
    /// Stages one doubles input without committing any partial inventory or combat changes.
    ///
    /// # Errors
    /// Returns an error for an illegal choice, malformed battle, or exhausted DIV trace.
    pub fn stage_double_battle_input<S: DividerSource + ?Sized>(
        &self,
        state: &GameState,
        input: DoubleBattleInput,
        divider: &mut S,
    ) -> Result<(GameState, DoubleBattleUpdate)>
    where
        S::Error: std::fmt::Display,
    {
        let mut staged = state.clone();
        let update = self.apply_double_battle_input(&mut staged, input, divider)?;
        Ok((staged, update))
    }

    fn apply_double_battle_input<S: DividerSource + ?Sized>(
        &self,
        state: &mut GameState,
        input: DoubleBattleInput,
        divider: &mut S,
    ) -> Result<DoubleBattleUpdate>
    where
        S::Error: std::fmt::Display,
    {
        ensure!(
            matches!(state.battle, BattleMemory::Trainer { .. }) && state.is_double_battle(),
            "double battle input outside a trainer double battle"
        );
        let combat = state
            .script_runtime
            .active_battle_combat
            .as_ref()
            .context("no combat")?;
        let field = combat.doubles.as_ref().context("no double battle")?;
        let mut rng = ExactBattleRandom::new(state.random_state, divider);
        let mut outcome = if field.awaiting_replacement() {
            let DoubleBattleInput::Replace { party_index } = input else {
                anyhow::bail!("choose a replacement before continuing the turn");
            };
            ensure!(
                state
                    .battle_switch_party_indices()
                    .any(|i| i == party_index),
                "replacement must be a healthy reserve"
            );
            start::switch_active_battle_party_index(state, party_index, &self.items)?;
            let mut combat = state
                .script_runtime
                .active_battle_combat
                .take()
                .context("no combat")?;
            combat.amulet_coin_active |= state.battle_amulet_coin_active;
            doubles::resume_double_turn(
                combat,
                &self.moves,
                &self.items,
                &self.battle_stat_multipliers,
                &self.type_categories,
                &self.type_effectiveness,
                &self.weather_modifiers,
                &mut rng,
            )
        } else {
            ensure!(
                combat.player.hp > 0 && combat.enemy.hp > 0,
                "turn already finished"
            );
            match input {
                DoubleBattleInput::NextTarget | DoubleBattleInput::PreviousTarget => {
                    let options = targets(combat);
                    let cursor = field.target_cursor.context("no target prompt")?;
                    let index = options
                        .iter()
                        .position(|&t| t == cursor.target)
                        .context("invalid target")?;
                    let next = if input == DoubleBattleInput::NextTarget {
                        (index + 1) % options.len()
                    } else {
                        (index + options.len() - 1) % options.len()
                    };
                    let combat = state
                        .script_runtime
                        .active_battle_combat
                        .as_mut()
                        .context("no combat")?;
                    combat
                        .doubles
                        .as_mut()
                        .context("no double battle")?
                        .target_cursor = Some(DoubleTargetCursor {
                        target: options[next],
                        ..cursor
                    });
                    return Ok(DoubleBattleUpdate::Target);
                }
                DoubleBattleInput::Back => {
                    let combat = state
                        .script_runtime
                        .active_battle_combat
                        .as_mut()
                        .context("no combat")?;
                    let field = combat.doubles.as_mut().context("no double battle")?;
                    if field.target_cursor.take().is_some() {
                        return Ok(DoubleBattleUpdate::Target);
                    }
                    ensure!(field.queued.take().is_some(), "no earlier command");
                    combat.swap_partner(BattleSide::Player);
                    state.battle_active_party_index = Some(combat.player_party_index);
                    return Ok(DoubleBattleUpdate::Commands);
                }
                DoubleBattleInput::Replace { .. } => anyhow::bail!("no replacement requested"),
                DoubleBattleInput::Choose(action) => {
                    if let Some(item_id) = bag_item(&action)
                        && let Err(error) = self.preview_double_items(state, combat, &action)
                    {
                        return Ok(DoubleBattleUpdate::ItemRefused {
                            item_id: item_id.to_owned(),
                            reason: error.to_string(),
                        });
                    }
                    let selected = self.double_move_needs_target(state, combat, &action)?;
                    let target = if selected {
                        let BattleAction::Move { slot } = &action else {
                            anyhow::bail!("only a directed move can open the target picker");
                        };
                        let options = targets(combat);
                        if options.len() > 1 && field.target_cursor.is_none() {
                            let combat = state
                                .script_runtime
                                .active_battle_combat
                                .as_mut()
                                .context("no combat")?;
                            combat
                                .doubles
                                .as_mut()
                                .context("no double battle")?
                                .target_cursor = Some(DoubleTargetCursor {
                                move_slot: *slot,
                                target: options[0],
                            });
                            return Ok(DoubleBattleUpdate::Target);
                        }
                        let target = if let Some(cursor) = field.target_cursor {
                            ensure!(
                                cursor.move_slot == *slot,
                                "cancel targeting before changing moves"
                            );
                            cursor.target
                        } else {
                            *options.first().context("no target")?
                        };
                        ensure!(options.contains(&target), "target is no longer active");
                        target
                    } else {
                        ensure!(
                            field.target_cursor.is_none(),
                            "finish the current target selection"
                        );
                        DoubleTarget::Automatic
                    };
                    let choice = DoubleAction { action, target };
                    let mut combat = state
                        .script_runtime
                        .active_battle_combat
                        .take()
                        .context("no combat")?;
                    let field = combat.doubles.as_mut().context("no double battle")?;
                    field.target_cursor = None;
                    let (first, second) = if let Some(first) = field.queued.take() {
                        combat.swap_partner(BattleSide::Player);
                        (first, Some(choice))
                    } else if combat.partner(BattleSide::Player).is_some_and(|p| p.hp > 0) {
                        combat.doubles.as_mut().context("no double battle")?.queued = Some(choice);
                        combat.swap_partner(BattleSide::Player);
                        state.battle_active_party_index = Some(combat.player_party_index);
                        state.script_runtime.active_battle_combat = Some(combat);
                        return Ok(DoubleBattleUpdate::Commands);
                    } else {
                        (choice, None)
                    };
                    // The first command is reversible until the other battler commits.
                    for (right, choice) in [Some(&first), second.as_ref()].into_iter().enumerate() {
                        if let Some(choice) = choice
                            && let Some(item) = bag_item(&choice.action)
                        {
                            self.use_bag_item(state, item, ItemUseContext::Battle)?;
                            if right == 1 {
                                combat.swap_partner(BattleSide::Player);
                            }
                            self.apply_player_item_happiness_before_battle_turn(
                                &mut combat,
                                &choice.action,
                            )?;
                            if right == 1 {
                                combat.swap_partner(BattleSide::Player);
                            }
                        }
                    }
                    doubles::resolve_double_turn(
                        combat,
                        first,
                        second,
                        &self.moves,
                        &self.items,
                        &self.move_priorities,
                        &self.battle_stat_multipliers,
                        &self.type_categories,
                        &self.type_effectiveness,
                        &self.weather_modifiers,
                        &mut rng,
                    )
                }
            }
        }
        .map_err(|error| anyhow::anyhow!("resolve double battle: {error:?}"))?;
        if let Some(error) = rng.divider_error() {
            anyhow::bail!("resolve double battle: {error}");
        }
        state.random_state = rng.state();
        let index = state
            .battle_active_party_index
            .context("no active player")?;
        // Presentation text and frames belong only to this update. They do
        // not become part of the next turn, saved combat, or its checksum.
        let field = outcome
            .state
            .doubles
            .as_mut()
            .context("lost double battle")?;
        let narration = std::mem::take(&mut field.narration);
        let scenes = std::mem::take(&mut field.scenes);
        turn::commit_battle_turn_outcome(state, index, &outcome)
            .map_err(|error| anyhow::anyhow!("commit double battle: {error:?}"))?;
        let field = outcome
            .state
            .doubles
            .as_ref()
            .context("lost double battle")?;
        let mut rewards = Vec::new();
        if !field.awaiting_replacement() && outcome.state.player.hp > 0 {
            let active = state
                .battle_active_enemy_party_index
                .context("no active enemy")?;
            for &index in &field.defeated {
                if !state.battle_rewarded_enemy_party_indices.contains(&index) {
                    focus_enemy(state, index)?;
                    rewards.push(self.claim_active_trainer_battle_rewards_now(state)?);
                }
            }
            focus_enemy(state, active)?;
        }
        Ok(DoubleBattleUpdate::Resolved {
            narration,
            scenes,
            rewards,
        })
    }

    // Preview both requests in command order, including their combined Bag
    // cost. Nothing reaches the real party or inventory until both commit.
    fn preview_double_items(
        &self,
        state: &GameState,
        combat: &BattleCombatState,
        action: &BattleAction,
    ) -> Result<()> {
        let mut party = combat.clone();
        let mut inventory = state.clone();
        let mut apply = |party: &mut BattleCombatState, command: &BattleAction| -> Result<()> {
            let item = bag_item(command).context("missing item")?;
            self.use_bag_item(&mut inventory, item, ItemUseContext::Battle)?;
            doubles::preview_double_item(
                party,
                command,
                &self.moves,
                &self.items,
                &self.battle_stat_multipliers,
            )
            .map_err(|e| anyhow::anyhow!("battle item refused: {e:?}"))
        };
        if let Some(queued) = combat.doubles.as_ref().and_then(|d| d.queued.as_ref())
            && bag_item(&queued.action).is_some()
        {
            party.swap_partner(BattleSide::Player);
            apply(&mut party, &queued.action)?;
            party.swap_partner(BattleSide::Player);
        }
        apply(&mut party, action)
    }

    fn double_move_needs_target(
        &self,
        state: &GameState,
        combat: &BattleCombatState,
        action: &BattleAction,
    ) -> Result<bool> {
        if let BattleAction::Switch { party_index } | BattleAction::MoveSwitch { party_index, .. } =
            action
        {
            ensure!(
                state
                    .battle_switch_party_indices()
                    .any(|i| i == *party_index),
                "choose a free reserve"
            );
        }
        if turn::battle_action_locked_before_menu(combat, BattleSide::Player) {
            ensure!(
                matches!(action, BattleAction::Move { .. }),
                "a move is already in progress"
            );
            return Ok(false);
        }
        match action {
            BattleAction::Move { slot } | BattleAction::MoveSwitch { slot, .. } => {
                let moves = turn::battle_moves(combat, BattleSide::Player);
                let disabled = combat
                    .player_disable
                    .as_ref()
                    .filter(|d| d.turns_remaining > 0)
                    .map(|d| d.move_name.as_str());
                if combat.player_bide_turns > 0
                    || !moves
                        .iter()
                        .any(|m| m.current_pp > 0 && disabled != Some(m.name.as_str()))
                {
                    return Ok(false);
                }
                let learned = moves.get(*slot).context("no move in selected slot")?;
                ensure!(
                    learned.current_pp > 0 && disabled != Some(learned.name.as_str()),
                    "move unavailable"
                );
                let data = self.moves.get(&learned.name).context("unknown move")?;
                ensure!(
                    matches!(action, BattleAction::MoveSwitch { .. })
                        == (data.effect == "BATON_PASS"),
                    "Baton Pass needs a reserve"
                );
                Ok(doubles::move_targets(data, &combat.player) == MoveTargets::Selected)
            }
            BattleAction::Switch { .. } => {
                ensure!(
                    combat.player_trap.is_none() && combat.player_escape_trap.is_none(),
                    "cannot recall a trapped partner"
                );
                Ok(false)
            }
            BattleAction::Item { .. } | BattleAction::PartyItem { .. } => Ok(false),
            _ => anyhow::bail!("invalid player command for a trainer double battle"),
        }
    }
}

// The reward routine addresses the defeated party member. The live combat
// slots stay in place, including any replacements already sent out mid-turn.
fn focus_enemy(state: &mut GameState, index: usize) -> Result<()> {
    let BattleMemory::Trainer {
        enemy_pokemon,
        enemy_party,
        ..
    } = &mut state.battle
    else {
        anyhow::bail!("lost trainer party during double battle");
    };
    enemy_pokemon.clone_from(enemy_party.get(index).context("missing opponent")?);
    state.battle_active_enemy_party_index = Some(index);
    Ok(())
}
