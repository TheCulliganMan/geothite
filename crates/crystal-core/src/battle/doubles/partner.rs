//! Per-position volatile registers. Team screens, hazards, weather, party
//! storage and turn counters remain on the shared combat record.

use std::mem;

use serde::{Deserialize, Serialize};

use super::super::{
    BattleCombatState, BattleDisableState, BattleEncoreState, BattleEscapeTrapState,
    BattleFutureSightState, BattleLastDamageState, BattleLoadedStats, BattleSide,
    BattleTransformState, BattleTrapState, BattleTypeOverride,
};
use crate::models::{Dv, Pokemon};

/// Visible effects of the second position, separate from the saved party record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerAppearance {
    /// Used to associate a retained portrait with its original party member.
    pub party_index: usize,
    /// Copied species and palette while Transform is in effect.
    pub transform: Option<(String, Dv)>,
    /// The substitute stands in for the battler while this is positive.
    pub substitute_hp: u16,
    /// The battler is absent during the first turn of Fly or Dig.
    pub semi_invulnerable: bool,
}

impl BattleCombatState {
    /// Returns the other battler's temporary appearance, or `None` in singles.
    pub fn partner_appearance(&self, side: BattleSide) -> Option<PartnerAppearance> {
        let partner = self.doubles.as_ref()?.slot(side);
        Some(PartnerAppearance {
            party_index: partner.party_index,
            transform: partner
                .transform
                .as_ref()
                .map(|t| (t.species.id.clone(), t.dvs)),
            substitute_hp: partner.substitute_hp,
            semi_invulnerable: partner.airborne_move.is_some(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Partner {
    pub(super) pokemon: Pokemon,
    loaded_stats: BattleLoadedStats,
    pub(super) party_index: usize,
    minimized: bool,
    leech_seed_source: Option<BattleSide>,
    curse_source: Option<BattleSide>,
    spikes_zero_hp_unchecked: bool,
    nightmare_source: Option<BattleSide>,
    toxic_turns: u8,
    trap: Option<BattleTrapState>,
    escape_trap: Option<BattleEscapeTrapState>,
    lock_on_target: bool,
    x_accuracy: bool,
    attracted_by: Option<BattleSide>,
    recharge_move: Option<String>,
    airborne_move: Option<String>,
    charging_move: Option<String>,
    last_move: Option<String>,
    last_counter_move: Option<String>,
    used_moves: Vec<String>,
    turns_taken: u8,
    burn_attack_penalty_active: bool,
    paralysis_speed_penalty_active: bool,
    badge_before_status: bool,
    destiny_bond_active: bool,
    encore: Option<BattleEncoreState>,
    disable: Option<BattleDisableState>,
    protect_active: bool,
    endure_active: bool,
    substitute_hp: u16,
    protect_counter: u8,
    identified: bool,
    last_damage: Option<BattleLastDamageState>,
    fury_cutter_chain: u8,
    rollout_chain: u8,
    rollout_turns: u8,
    defense_curled: bool,
    rage_active: bool,
    rage_counter: u8,
    bide_turns: u8,
    bide_damage: u16,
    future_sight: Option<BattleFutureSightState>,
    transform: Option<BattleTransformState>,
    type_override: Option<BattleTypeOverride>,
}

impl Partner {
    pub(super) fn new(mut pokemon: Pokemon, party_index: usize) -> Self {
        pokemon.turns_in_battle = pokemon.turns_in_battle.max(1);
        let mut loaded_stats = BattleLoadedStats::from_raw(&pokemon);
        loaded_stats.apply_status(&pokemon);
        let burn_attack_penalty_active = pokemon.status.as_deref() == Some("BURN");
        let paralysis_speed_penalty_active = pokemon.status.as_deref() == Some("PARALYSIS");
        Self {
            pokemon,
            loaded_stats,
            party_index,
            minimized: false,
            leech_seed_source: None,
            curse_source: None,
            spikes_zero_hp_unchecked: false,
            nightmare_source: None,
            toxic_turns: 0,
            trap: None,
            escape_trap: None,
            lock_on_target: false,
            x_accuracy: false,
            attracted_by: None,
            recharge_move: None,
            airborne_move: None,
            charging_move: None,
            last_move: None,
            last_counter_move: None,
            used_moves: Vec::new(),
            turns_taken: 0,
            burn_attack_penalty_active,
            paralysis_speed_penalty_active,
            badge_before_status: false,
            destiny_bond_active: false,
            encore: None,
            disable: None,
            protect_active: false,
            endure_active: false,
            substitute_hp: 0,
            protect_counter: 0,
            identified: false,
            last_damage: None,
            fury_cutter_chain: 0,
            rollout_chain: 0,
            rollout_turns: 0,
            defense_curled: false,
            rage_active: false,
            rage_counter: 0,
            bide_turns: 0,
            bide_damage: 0,
            future_sight: None,
            transform: None,
            type_override: None,
        }
    }

    /// Only the two focused positions are visible to single-target effects.
    /// Moving all their registers together also preserves transformations,
    /// PP, move locks and the individual Protect streaks.
    pub(super) fn swap(&mut self, combat: &mut BattleCombatState, side: BattleSide) {
        match side {
            BattleSide::Player => {
                mem::swap(&mut self.pokemon, &mut combat.player);
                mem::swap(&mut self.loaded_stats, &mut combat.player_loaded_stats);
                mem::swap(&mut self.party_index, &mut combat.player_party_index);
                mem::swap(&mut self.minimized, &mut combat.player_minimized);
                mem::swap(
                    &mut self.leech_seed_source,
                    &mut combat.player_leech_seed_source,
                );
                mem::swap(&mut self.curse_source, &mut combat.player_curse_source);
                mem::swap(
                    &mut self.spikes_zero_hp_unchecked,
                    &mut combat.player_spikes_zero_hp_unchecked,
                );
                mem::swap(
                    &mut self.nightmare_source,
                    &mut combat.player_nightmare_source,
                );
                mem::swap(&mut self.toxic_turns, &mut combat.player_toxic_turns);
                mem::swap(&mut self.trap, &mut combat.player_trap);
                mem::swap(&mut self.escape_trap, &mut combat.player_escape_trap);
                mem::swap(&mut self.lock_on_target, &mut combat.player_lock_on_target);
                mem::swap(&mut self.x_accuracy, &mut combat.player_x_accuracy);
                mem::swap(&mut self.attracted_by, &mut combat.player_attracted_by);
                mem::swap(&mut self.recharge_move, &mut combat.player_recharge_move);
                mem::swap(&mut self.airborne_move, &mut combat.player_airborne_move);
                mem::swap(&mut self.charging_move, &mut combat.player_charging_move);
                mem::swap(&mut self.last_move, &mut combat.player_last_move);
                mem::swap(
                    &mut self.last_counter_move,
                    &mut combat.player_last_counter_move,
                );
                mem::swap(&mut self.used_moves, &mut combat.player_used_moves);
                mem::swap(&mut self.turns_taken, &mut combat.player_turns_taken);
                mem::swap(
                    &mut self.badge_before_status,
                    &mut combat.player_badge_before_status,
                );
                mem::swap(
                    &mut self.destiny_bond_active,
                    &mut combat.player_destiny_bond_active,
                );
                mem::swap(&mut self.encore, &mut combat.player_encore);
                mem::swap(&mut self.disable, &mut combat.player_disable);
                mem::swap(&mut self.protect_active, &mut combat.player_protect_active);
                mem::swap(&mut self.endure_active, &mut combat.player_endure_active);
                mem::swap(&mut self.substitute_hp, &mut combat.player_substitute_hp);
                mem::swap(
                    &mut self.protect_counter,
                    &mut combat.player_protect_counter,
                );
                mem::swap(&mut self.identified, &mut combat.player_identified);
                mem::swap(&mut self.last_damage, &mut combat.player_last_damage);
                mem::swap(
                    &mut self.fury_cutter_chain,
                    &mut combat.player_fury_cutter_chain,
                );
                mem::swap(&mut self.rollout_chain, &mut combat.player_rollout_chain);
                mem::swap(&mut self.rollout_turns, &mut combat.player_rollout_turns);
                mem::swap(&mut self.defense_curled, &mut combat.player_defense_curled);
                mem::swap(&mut self.rage_active, &mut combat.player_rage_active);
                mem::swap(&mut self.rage_counter, &mut combat.player_rage_counter);
                mem::swap(&mut self.bide_turns, &mut combat.player_bide_turns);
                mem::swap(&mut self.bide_damage, &mut combat.player_bide_damage);
                mem::swap(&mut self.future_sight, &mut combat.player_future_sight);
                mem::swap(&mut self.transform, &mut combat.player_transform);
                mem::swap(&mut self.type_override, &mut combat.player_type_override);
            }
            BattleSide::Enemy => {
                mem::swap(&mut self.pokemon, &mut combat.enemy);
                mem::swap(&mut self.loaded_stats, &mut combat.enemy_loaded_stats);
                mem::swap(&mut self.party_index, &mut combat.enemy_party_index);
                mem::swap(&mut self.minimized, &mut combat.enemy_minimized);
                mem::swap(
                    &mut self.leech_seed_source,
                    &mut combat.enemy_leech_seed_source,
                );
                mem::swap(&mut self.curse_source, &mut combat.enemy_curse_source);
                mem::swap(
                    &mut self.spikes_zero_hp_unchecked,
                    &mut combat.enemy_spikes_zero_hp_unchecked,
                );
                mem::swap(
                    &mut self.nightmare_source,
                    &mut combat.enemy_nightmare_source,
                );
                mem::swap(&mut self.toxic_turns, &mut combat.enemy_toxic_turns);
                mem::swap(&mut self.trap, &mut combat.enemy_trap);
                mem::swap(&mut self.escape_trap, &mut combat.enemy_escape_trap);
                mem::swap(&mut self.lock_on_target, &mut combat.enemy_lock_on_target);
                mem::swap(&mut self.x_accuracy, &mut combat.enemy_x_accuracy);
                mem::swap(&mut self.attracted_by, &mut combat.enemy_attracted_by);
                mem::swap(&mut self.recharge_move, &mut combat.enemy_recharge_move);
                mem::swap(&mut self.airborne_move, &mut combat.enemy_airborne_move);
                mem::swap(&mut self.charging_move, &mut combat.enemy_charging_move);
                mem::swap(&mut self.last_move, &mut combat.enemy_last_move);
                mem::swap(
                    &mut self.last_counter_move,
                    &mut combat.enemy_last_counter_move,
                );
                mem::swap(&mut self.turns_taken, &mut combat.enemy_turns_taken);
                mem::swap(
                    &mut self.burn_attack_penalty_active,
                    &mut combat.enemy_burn_attack_penalty_active,
                );
                mem::swap(
                    &mut self.paralysis_speed_penalty_active,
                    &mut combat.enemy_paralysis_speed_penalty_active,
                );
                mem::swap(
                    &mut self.destiny_bond_active,
                    &mut combat.enemy_destiny_bond_active,
                );
                mem::swap(&mut self.encore, &mut combat.enemy_encore);
                mem::swap(&mut self.disable, &mut combat.enemy_disable);
                mem::swap(&mut self.protect_active, &mut combat.enemy_protect_active);
                mem::swap(&mut self.endure_active, &mut combat.enemy_endure_active);
                mem::swap(&mut self.substitute_hp, &mut combat.enemy_substitute_hp);
                mem::swap(&mut self.protect_counter, &mut combat.enemy_protect_counter);
                mem::swap(&mut self.identified, &mut combat.enemy_identified);
                mem::swap(&mut self.last_damage, &mut combat.enemy_last_damage);
                mem::swap(
                    &mut self.fury_cutter_chain,
                    &mut combat.enemy_fury_cutter_chain,
                );
                mem::swap(&mut self.rollout_chain, &mut combat.enemy_rollout_chain);
                mem::swap(&mut self.rollout_turns, &mut combat.enemy_rollout_turns);
                mem::swap(&mut self.defense_curled, &mut combat.enemy_defense_curled);
                mem::swap(&mut self.rage_active, &mut combat.enemy_rage_active);
                mem::swap(&mut self.rage_counter, &mut combat.enemy_rage_counter);
                mem::swap(&mut self.bide_turns, &mut combat.enemy_bide_turns);
                mem::swap(&mut self.bide_damage, &mut combat.enemy_bide_damage);
                mem::swap(&mut self.future_sight, &mut combat.enemy_future_sight);
                mem::swap(&mut self.transform, &mut combat.enemy_transform);
                mem::swap(&mut self.type_override, &mut combat.enemy_type_override);
            }
        }
    }
}
