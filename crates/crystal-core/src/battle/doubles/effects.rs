//! Effects whose source or destination may be in either opposing position.
//! Party identities survive swapping focus for commands and replacements.

use std::mem;

use serde::{Deserialize, Serialize};

use crate::battle::turn::{
    self, BattleCombatState, BattleEvent, BattleFutureSightState, BattleSide, BattleTurnError,
};
use crate::models::Pokemon;
use crate::random::BattleRandomSource;

use super::round::positions;
use super::targets::with_ally_target;
use super::{Position, Rules, active_index, pair_mut};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Occupant(BattleSide, usize);

impl Occupant {
    fn position(self, state: &BattleCombatState) -> Option<Position> {
        positions().find(|pos| pos.side == self.0 && pos.index(state) == self.1)
    }

    fn standing(self, state: &BattleCombatState) -> bool {
        self.position(state)
            .is_some_and(|pos| pos.pokemon(state).hp != 0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Kind {
    Seed,
    Trap,
    EscapeTrap,
    Attraction,
    LockOn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Link {
    source: Occupant,
    target: Occupant,
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct DelayedStrike {
    source: Occupant,
    target: Occupant,
    strike: BattleFutureSightState,
}

fn occupant(state: &BattleCombatState, register: BattleSide) -> Occupant {
    let side = state
        .doubles
        .as_ref()
        .and_then(|pair| pair.context.ally_source)
        .unwrap_or(register);
    Occupant(side, active_index(state, register))
}

pub(super) fn remember(state: &mut BattleCombatState, side: BattleSide, events: &[BattleEvent]) {
    let source = occupant(state, side);
    let target = occupant(state, side.other());
    for event in events {
        let kind = match event {
            BattleEvent::LeechSeedApplied { .. } => Kind::Seed,
            BattleEvent::TrapApplied { .. } => Kind::Trap,
            BattleEvent::EscapeTrapApplied { .. } => Kind::EscapeTrap,
            BattleEvent::AttractApplied { .. } => Kind::Attraction,
            BattleEvent::LockOnApplied { .. } => Kind::LockOn,
            BattleEvent::FutureSightQueued { .. } => {
                if let Some(strike) = turn::future_sight_state(state, side).cloned() {
                    turn::set_future_sight_state(state, side, None);
                    pair_mut(state).delayed.push(DelayedStrike {
                        source,
                        target,
                        strike,
                    });
                }
                continue;
            }
            BattleEvent::MistApplied { .. } => {
                pair_mut(state).mist_turns[side as usize] = 5;
                continue;
            }
            _ => continue,
        };
        let links = &mut pair_mut(state).links;
        links.retain(|link| {
            link.kind != kind
                || if kind == Kind::LockOn {
                    link.source != source
                } else {
                    link.target != target
                }
        });
        links.push(Link {
            source,
            target,
            kind,
        });
    }
}

pub(in crate::battle::turn) fn seed_recipient(
    state: &mut BattleCombatState,
    victim: BattleSide,
    fallback: BattleSide,
) -> &mut Pokemon {
    let pos = state.doubles.as_ref().and_then(|pair| {
        let target = occupant(state, victim);
        pair.links
            .iter()
            .find(|link| link.kind == Kind::Seed && link.target == target)
            .and_then(|link| link.source.position(state))
    });
    match pos {
        Some(Position {
            side,
            partner: true,
        }) => state
            .partner_mut(side)
            .expect("linked seed recipient is a partner"),
        Some(Position {
            side,
            partner: false,
        }) => state.pokemon_mut(side),
        None => state.pokemon_mut(fallback),
    }
}

pub(in crate::battle::turn) fn lock_on_applies(
    state: &BattleCombatState,
    side: BattleSide,
) -> bool {
    state.doubles.as_ref().is_none_or(|pair| {
        let user = occupant(state, side);
        pair.links
            .iter()
            .filter(|link| link.kind == Kind::LockOn && link.source == user)
            .all(|link| link.target == occupant(state, side.other()))
    })
}

pub(in crate::battle::turn) fn sight_queued(state: &BattleCombatState, side: BattleSide) -> bool {
    state.doubles.as_ref().is_some_and(|pair| {
        let target = occupant(state, side.other());
        pair.delayed.iter().any(|strike| strike.target == target)
    })
}

// Future Sight follows a position. Leech Seed heals whoever replaced the
// sower, but leaves the field when its victim switches normally.
pub(in crate::battle::turn) fn change_occupant(
    state: &mut BattleCombatState,
    register: BattleSide,
    old: usize,
    new: usize,
) {
    let Some(pair) = state.doubles.as_deref_mut() else {
        return;
    };
    let side = pair.context.ally_source.unwrap_or(register);
    if side == BattleSide::Player && pair.awaiting_replacement() {
        pair.replaced_player = Some(old);
    }
    let before = Occupant(side, old);
    let after = Occupant(side, new);
    for strike in &mut pair.delayed {
        if strike.source == before {
            strike.source = after;
        }
        if strike.target == before {
            strike.target = after;
        }
    }
    for link in &mut pair.links {
        if link.kind == Kind::Seed && link.source == before {
            link.source = after;
        }
    }
    pair.locked_targets
        .retain(|&(team, who, _)| (team, who) != (side, old));
    match register {
        BattleSide::Player => state.player_last_damage = None,
        BattleSide::Enemy => state.enemy_last_damage = None,
    }
}

pub(super) fn release_inactive(state: &mut BattleCombatState) {
    let links = mem::take(&mut pair_mut(state).links);
    for link in links {
        let (owner, other) = if link.kind == Kind::LockOn {
            (link.source, link.target)
        } else {
            (link.target, link.source)
        };
        let Some(position) = owner.position(state) else {
            continue;
        };
        if other.standing(state) || link.kind == Kind::Seed {
            pair_mut(state).links.push(link);
            continue;
        }
        position.focus(state);
        match link.kind {
            Kind::Trap => turn::clear_trap_state(state, owner.0),
            Kind::EscapeTrap => turn::clear_escape_trap_state(state, owner.0),
            Kind::Attraction => turn::set_attracted_by_state(state, owner.0, None),
            Kind::LockOn => turn::set_lock_on_target_state(state, owner.0, false),
            Kind::Seed => {}
        }
        position.focus(state);
    }
}

pub(super) fn tick_mist(state: &mut BattleCombatState) {
    for side in [BattleSide::Player, BattleSide::Enemy] {
        let turns = &mut pair_mut(state).mist_turns[side as usize];
        if *turns > 0 {
            *turns -= 1;
            if *turns == 0 {
                turn::set_mist_active(state, side, false);
            }
        }
    }
}

pub(super) fn tick_delayed(
    state: &mut BattleCombatState,
    rules: &Rules<'_>,
    rng: &mut dyn BattleRandomSource,
    events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    for mut queued in mem::take(&mut pair_mut(state).delayed) {
        let Some(source) = queued.source.position(state) else {
            continue;
        };
        let Some(target) = queued.target.position(state) else {
            continue;
        };
        let before = super::scene::Field::capture(state);
        let start = events.len();
        source.focus(state);
        turn::set_future_sight_state(state, source.side, Some(queued.strike));
        let mut tick = |state: &mut BattleCombatState| {
            turn::apply_end_turn_future_sight(
                state,
                rules.moves,
                rules.items,
                rules.multipliers,
                rng,
                events,
            )
        };
        if target.side == source.side {
            with_ally_target(state, source.side, tick)?;
        } else {
            target.focus(state);
            tick(state)?;
            target.focus(state);
        }
        if let Some(strike) = turn::future_sight_state(state, source.side).cloned() {
            queued.strike = strike;
            pair_mut(state).delayed.push(queued);
            turn::set_future_sight_state(state, source.side, None);
        }
        source.focus(state);
        if let Some(data) = events[start..].iter().find_map(|event| match event {
            BattleEvent::FutureSightLanded { move_name, .. } => rules.moves.get(move_name),
            _ => None,
        }) {
            super::scene::delayed(state, before, source, target, data);
        }
    }
    Ok(())
}
