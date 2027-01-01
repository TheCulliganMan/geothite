//! Generation III trainer doubles. One command per occupied position enters
//! a single initiative queue. The existing move interpreter receives the
//! acting battler and each target in turn, with one shared party per team.

#[path = "doubles/effects.rs"]
mod effects;
#[path = "doubles/order.rs"]
mod order;
#[path = "doubles/partner.rs"]
mod partner;
#[path = "doubles/round.rs"]
mod round;
#[path = "doubles/scene.rs"]
mod scene;
#[path = "doubles/targets.rs"]
mod targets;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::battle::damage::{TypeCategories, TypeEffectivenessTable, WeatherModifiers};
use crate::battle::stats::BattleStatMultiplierTables;
use crate::models::{Item, Move, Pokemon};
use crate::random::BattleRandomSource;
use crate::state::GameState;

use super::{
    BattleAction, BattleCombatState, BattleEvent, BattleSide, BattleTurnError, BattleTurnOutcome,
    MovePriorityTable,
};
pub(super) use effects::{change_occupant, lock_on_applies, seed_recipient, sight_queued};
use partner::Partner;
pub use partner::PartnerAppearance;
pub use scene::DoubleScene;
pub use targets::{DoubleTarget, MoveTargets, move_targets};
pub(super) use targets::{for_targets, spread_penalty};

/// A command and its destination, relative to the current user's side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoubleAction {
    pub action: BattleAction,
    pub target: DoubleTarget,
}

/// The move being aimed and the highlighted position. Both survive a save
/// made before confirming the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoubleTargetCursor {
    pub move_slot: usize,
    pub target: DoubleTarget,
}

/// State retained only while two positions on each team are in use. A fainted
/// position remains identifiable even when no reserve can fill it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoubleBattle {
    player: Partner,
    enemy: Partner,
    /// First command while the partner is choosing.
    pub queued: Option<DoubleAction>,
    /// Current destination in the target picker, if open.
    pub target_cursor: Option<DoubleTargetCursor>,
    /// Enemy party members defeated this round, in order, across replacements.
    pub defeated: Vec<usize>,
    /// Slot-specific text for this part of the round.
    pub narration: Vec<String>,
    /// Presentation only. Consumers take these cues before committing combat.
    #[serde(with = "scene::wire")]
    pub scenes: Vec<DoubleScene>,
    #[serde(skip)]
    replaced_player: Option<usize>,
    pending: Option<PendingTurn>,
    locked_targets: Vec<(BattleSide, usize, DoubleTarget)>,
    links: Vec<effects::Link>,
    delayed: Vec<effects::DelayedStrike>,
    mist_turns: [u8; 2],
    pub(super) spikes_layers: [u8; 2],
    #[serde(skip)]
    context: targets::TargetContext,
    #[serde(skip)]
    pub(super) magnitude: Option<u16>,
    #[serde(skip)]
    pub(super) last_action: bool,
}

impl DoubleBattle {
    /// The player must replace a fainted battler before initiative can continue.
    pub fn awaiting_replacement(&self) -> bool {
        self.pending.is_some()
    }

    fn slot(&self, side: BattleSide) -> &Partner {
        match side {
            BattleSide::Player => &self.player,
            BattleSide::Enemy => &self.enemy,
        }
    }

    fn slot_mut(&mut self, side: BattleSide) -> &mut Partner {
        match side {
            BattleSide::Player => &mut self.player,
            BattleSide::Enemy => &mut self.enemy,
        }
    }
}

impl BattleCombatState {
    pub(super) fn targeting_teammate(&self) -> bool {
        self.doubles.as_deref().is_some_and(|pair| pair.context.ally_source.is_some())
    }

    /// Open the partner positions with the first other conscious non-eggs.
    /// Returns false without changing combat if either team cannot send two.
    pub fn enable_doubles(&mut self) -> bool {
        if self.doubles.is_some() {
            return true;
        }
        if self.player.hp == 0 || self.enemy.hp == 0 || self.player.is_egg || self.enemy.is_egg {
            return false;
        }
        let (Some(player), Some(enemy)) = (
            self.living_reserve_indices(BattleSide::Player).next(),
            self.living_reserve_indices(BattleSide::Enemy).next(),
        ) else {
            return false;
        };
        self.doubles = Some(Box::new(DoubleBattle {
            player: Partner::new(self.player_party[player].clone(), player),
            enemy: Partner::new(self.enemy_party[enemy].clone(), enemy),
            queued: None,
            target_cursor: None,
            defeated: Vec::new(),
            narration: Vec::new(),
            scenes: Vec::new(),
            replaced_player: None,
            pending: None,
            locked_targets: Vec::new(),
            links: Vec::new(),
            delayed: Vec::new(),
            mist_turns: [0; 2],
            spikes_layers: [u8::from(self.player_spikes), u8::from(self.enemy_spikes)],
            context: targets::TargetContext::default(),
            magnitude: None,
            last_action: false,
        }));
        // The Crystal-only failure roll for certain enemy status moves does
        // not apply to either trainer's side in a Gen III double battle.
        self.enemy_effect_ai_random_fail = false;
        self.swap_partner(BattleSide::Player);
        self.reload_initial_player_loaded_stats();
        self.swap_partner(BattleSide::Player);
        true
    }

    /// The party index in the other position, including an unfilled faint.
    pub fn partner_index(&self, side: BattleSide) -> Option<usize> {
        let pair = self.doubles.as_deref()?;
        if pair.context.ally_source == Some(side.other()) {
            return Some(active_index(self, side.other()));
        }
        Some(pair.slot(side).party_index)
    }

    /// The partner's battle copy, including temporary move and stat changes.
    pub fn partner(&self, side: BattleSide) -> Option<&Pokemon> {
        let pair = self.doubles.as_deref()?;
        if pair.context.ally_source == Some(side.other()) {
            return Some(self.pokemon(side.other()));
        }
        Some(&pair.slot(side).pokemon)
    }

    /// Access the partner's battle copy when synchronizing party changes.
    pub fn partner_mut(&mut self, side: BattleSide) -> Option<&mut Pokemon> {
        Some(&mut self.doubles.as_deref_mut()?.slot_mut(side).pokemon)
    }

    /// Exchange the focused and partner positions without a switch event.
    /// This moves all battler-local effects and leaves team effects in place.
    pub fn swap_partner(&mut self, side: BattleSide) {
        if let Some(mut pair) = self.doubles.take() {
            pair.slot_mut(side).swap(self, side);
            self.doubles = Some(pair);
        }
    }
}

fn active_index(state: &BattleCombatState, side: BattleSide) -> usize {
    match side {
        BattleSide::Player => state.player_party_index,
        BattleSide::Enemy => state.enemy_party_index,
    }
}

fn pair_mut(state: &mut BattleCombatState) -> &mut DoubleBattle {
    state
        .doubles
        .as_deref_mut()
        .expect("double turn owns two positions per team")
}

pub(super) fn record_seen(game: &mut GameState, state: &BattleCombatState, events: &[BattleEvent]) {
    if state.doubles.is_none() {
        return;
    }
    for event in events {
        if let BattleEvent::Switched {
            side: BattleSide::Enemy,
            party_index,
        } = event
            && let Some(mon) = state.enemy_party.get(*party_index)
        {
            game.pokedex.record_seen_pokemon(mon);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Position {
    side: BattleSide,
    partner: bool,
}

impl Position {
    fn slot(self) -> usize {
        match self.side {
            BattleSide::Player => usize::from(self.partner),
            BattleSide::Enemy => 2 + usize::from(self.partner),
        }
    }

    fn focus(self, state: &mut BattleCombatState) {
        if self.partner {
            state.swap_partner(self.side);
        }
    }

    fn index(self, state: &BattleCombatState) -> usize {
        if self.partner {
            state
                .partner_index(self.side)
                .expect("a double battle has a second position")
        } else {
            active_index(state, self.side)
        }
    }

    fn pokemon(self, state: &BattleCombatState) -> &Pokemon {
        if self.partner {
            state
                .partner(self.side)
                .expect("a double battle has a second position")
        } else {
            state.pokemon(self.side)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Command {
    position: Position,
    /// Actors are bound to their original occupant. Targets follow positions.
    actor: usize,
    command: DoubleAction,
    pursuit: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct PendingTurn {
    remaining: Vec<Command>,
    acted: Vec<Position>,
    paused_partner: bool,
    finished_effects: bool,
    fainted: Vec<(BattleSide, usize)>,
    damaged_by: Vec<(Position, Position)>,
}

struct Rules<'a> {
    moves: &'a BTreeMap<String, Move>,
    items: &'a BTreeMap<String, Item>,
    multipliers: &'a BattleStatMultiplierTables,
    categories: &'a TypeCategories,
    effectiveness: &'a TypeEffectivenessTable,
    weather: &'a WeatherModifiers,
}

/// Apply one proposed item to a disposable combat snapshot. This allows the
/// second command to see effects of the first before committing inventory.
///
/// # Errors
/// Returns a battle error for a non-item action, invalid item or illegal target.
pub fn preview_double_item(
    combat: &mut BattleCombatState,
    action: &BattleAction,
    moves: &BTreeMap<String, Move>,
    items: &BTreeMap<String, Item>,
    multipliers: &BattleStatMultiplierTables,
) -> Result<(), BattleTurnError> {
    let side = BattleSide::Player;
    match action {
        BattleAction::Item { item_id } => {
            super::execute_item(combat, side, item_id, items, multipliers, &mut Vec::new())
        }
        BattleAction::PartyItem {
            item_id,
            party_index,
            move_slot,
        } => super::execute_party_item(
            combat,
            side,
            item_id,
            *party_index,
            *move_slot,
            moves,
            items,
            multipliers,
            &mut Vec::new(),
        ),
        _ => Err(BattleTurnError::InvalidDoubleTurn),
    }
}

/// Resolve the selected commands alongside both trainers' opposing moves.
/// Returns at the end of a round or when a replacement choice is needed.
///
/// # Errors
/// Returns a battle error for incomplete commands, invalid data or an illegal action.
pub fn resolve_double_turn(
    mut state: BattleCombatState,
    player: DoubleAction,
    partner: Option<DoubleAction>,
    moves: &BTreeMap<String, Move>,
    items: &BTreeMap<String, Item>,
    priorities: &MovePriorityTable,
    stat_multipliers: &BattleStatMultiplierTables,
    type_categories: &TypeCategories,
    type_effectiveness: &TypeEffectivenessTable,
    weather_modifiers: &WeatherModifiers,
    rng: &mut dyn BattleRandomSource,
) -> Result<BattleTurnOutcome, BattleTurnError> {
    let rules = Rules {
        moves,
        items,
        multipliers: stat_multipliers,
        categories: type_categories,
        effectiveness: type_effectiveness,
        weather: weather_modifiers,
    };
    let Some(pair) = state.doubles.as_deref_mut() else {
        return Err(BattleTurnError::InvalidDoubleTurn);
    };
    if pair.pending.is_some() || (pair.player.pokemon.hp > 0) != partner.is_some() {
        return Err(BattleTurnError::InvalidDoubleTurn);
    }
    pair.queued = None;
    pair.target_cursor = None;
    pair.defeated.clear();
    pair.narration.clear();
    pair.scenes.clear();
    let mut events = Vec::new();
    let remaining = order::initiative(
        &mut state,
        player,
        partner,
        &rules,
        priorities,
        rng,
        &mut events,
    )?;
    let fainted = round::positions()
        .filter(|pos| pos.pokemon(&state).hp == 0)
        .map(|pos| (pos.side, pos.index(&state)))
        .collect();
    let pending = PendingTurn {
        remaining,
        fainted,
        ..PendingTurn::default()
    };
    round::resolve(state, pending, &rules, rng, events)
}

/// Continue a paused round after the mandatory player switch. The replacement
/// inherits incoming targets but cannot execute the fainted battler's command.
///
/// # Errors
/// Returns a battle error if the round wasn't paused or a remaining action fails.
pub fn resume_double_turn(
    mut state: BattleCombatState,
    moves: &BTreeMap<String, Move>,
    items: &BTreeMap<String, Item>,
    stat_multipliers: &BattleStatMultiplierTables,
    type_categories: &TypeCategories,
    type_effectiveness: &TypeEffectivenessTable,
    weather_modifiers: &WeatherModifiers,
    rng: &mut dyn BattleRandomSource,
) -> Result<BattleTurnOutcome, BattleTurnError> {
    let rules = Rules {
        moves,
        items,
        multipliers: stat_multipliers,
        categories: type_categories,
        effectiveness: type_effectiveness,
        weather: weather_modifiers,
    };
    let pending = state
        .doubles
        .as_deref_mut()
        .and_then(|pair| pair.pending.take())
        .ok_or(BattleTurnError::InvalidDoubleTurn)?;
    let pair = pair_mut(&mut state);
    pair.narration.clear();
    pair.scenes.clear();
    let previous = pair.replaced_player.take();
    if pending.paused_partner {
        state.swap_partner(BattleSide::Player);
    }
    let position = Position {
        side: BattleSide::Player,
        partner: pending.paused_partner,
    };
    let mut before = scene::Field::capture(&state);
    if let Some(index) = previous {
        before.indices[position.slot()] = index;
    }
    before.hp[position.slot()] = 0;
    scene::send_out(&mut state, position, before);
    round::resolve(state, pending, &rules, rng, Vec::new())
}
