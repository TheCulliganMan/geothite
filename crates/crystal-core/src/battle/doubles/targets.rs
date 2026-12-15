//! Move ranges and per-target execution. In Generation III Surf never hits the
//! user's ally. Earthquake, Magnitude and the sacrifice moves do, at full power.

use std::mem;

use serde::{Deserialize, Serialize};

use super::super::{BattleCombatState, BattleEvent, BattleSide, BattleTurnError};
use super::{active_index, pair_mut};
use crate::models::{Move, Pokemon, Stat};

/// A destination relative to the two positions currently facing the user.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoubleTarget {
    Opponent,
    OtherOpponent,
    Partner,
    #[default]
    Automatic,
}

/// Whether to offer a cursor, target both foes, hit all others, or resolve
/// automatically, including user, team, random and field effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveTargets {
    Selected,
    AllOpponents,
    Others,
    Automatic,
}

/// The Gen III targeting rule for a move in the pack. Curse depends on typing.
pub fn move_targets(data: &Move, user: &Pokemon) -> MoveTargets {
    match data.name.as_str() {
        "EARTHQUAKE" | "MAGNITUDE" | "SELFDESTRUCT" | "SELF_DESTRUCT" | "EXPLOSION" =>
            MoveTargets::Others,
        "ACID" | "BLIZZARD" | "BUBBLE" | "GROWL" | "ICY_WIND" | "LEER"
        | "POWDER_SNOW" | "RAZOR_LEAF" | "RAZOR_WIND" | "ROCK_SLIDE" | "STRING_SHOT"
        | "SURF" | "SWIFT" | "TAIL_WHIP" | "TWISTER" | "HEAT_WAVE" | "MUDDY_WATER"
        | "HYPER_VOICE" | "AIR_CUTTER" | "SWEET_SCENT"
        // The Minnesota pack adds two Fairy attacks and these regional area moves.
        | "DISARMING_VOICE" | "DAZZLING_GLEAM" | "WHITEOUT" | "HATCH_CLOUD"
        => MoveTargets::AllOpponents,
        "STRUGGLE" | "UPROAR" => MoveTargets::Automatic,
        _ => match data.effect.as_str() {
            "EARTHQUAKE" | "MAGNITUDE" | "SELFDESTRUCT" => MoveTargets::Others,
            "ATTACK_UP" | "ATTACK_UP_2" | "BATON_PASS" | "BELLY_DRUM" | "BIDE"
            | "CONVERSION" | "CONVERSION2" | "COUNTER" | "DEFENSE_CURL" | "DEFENSE_UP"
            | "DEFENSE_UP_2" | "DESTINY_BOND" | "ENDURE" | "EVASION_UP" | "FOCUS_ENERGY"
            | "HEAL" | "HEAL_BELL" | "LIGHT_SCREEN" | "METRONOME" | "MIRROR_COAT"
            | "MIRROR_MOVE" | "MIST" | "MOONLIGHT" | "MORNING_SUN" | "PERISH_SONG"
            | "PROTECT" | "RAIN_DANCE" | "RAMPAGE" | "REFLECT" | "RESET_STATS"
            | "SAFEGUARD" | "SANDSTORM" | "SLEEP_TALK" | "SPECIAL_ATTACK_UP"
            | "SPECIAL_DEFENSE_UP_2" | "SPEED_UP_2" | "SPIKES" | "SPLASH"
            | "SUBSTITUTE" | "SUNNY_DAY" | "SYNTHESIS" | "TELEPORT" => MoveTargets::Automatic,
            "CURSE" if user.species.type1 != "GHOST" && user.species.type2 != "GHOST" =>
                MoveTargets::Automatic,
            _ => MoveTargets::Selected,
        },
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct TargetContext {
    /// Physical slots for the acting mon, primary foe, second foe and ally.
    pub(super) slots: [usize; 4],
    pub(super) moves: Vec<super::scene::Invocation>,
    pub(super) target: DoubleTarget,
    pub(super) other_acted: bool,
    pub(super) ally_acted: bool,
    pub(super) ally_source: Option<BattleSide>,
    pub(super) spread: bool,
    pub(super) hit_primary: bool,
    pub(super) hit_secondary: bool,
}

pub(in crate::battle::turn) fn spread_penalty(
    state: &BattleCombatState,
    side: BattleSide,
    data: &Move,
) -> bool {
    state.doubles.as_ref().is_some_and(|pair| {
        move_targets(data, state.pokemon(side)) == MoveTargets::AllOpponents
            && (pair.context.spread
                || (state.pokemon(side.other()).hp > 0 && pair.slot(side.other()).pokemon.hp > 0))
    })
}

pub(in crate::battle::turn) fn for_targets(
    state: &mut BattleCombatState,
    side: BattleSide,
    data: &Move,
    prior: &[BattleSide],
    events: &mut Vec<BattleEvent>,
    mut apply: impl FnMut(
        &mut BattleCombatState,
        &[BattleSide],
        &mut Vec<BattleEvent>,
    ) -> Result<(), BattleTurnError>,
) -> Result<(), BattleTurnError> {
    let Some(pair) = state.doubles.as_deref() else {
        return apply(state, prior, events);
    };
    let selected = pair.context.target;
    let other_acted = pair.context.other_acted;
    let ally_acted = pair.context.ally_acted;
    let previous_spread = pair.context.spread;
    let range = move_targets(data, state.pokemon(side));
    let other = side.other();
    let ally = state.partner(side).is_some_and(|mon| mon.hp > 0);
    let both = state.partner(other).is_some_and(|mon| mon.hp > 0);
    let charging =
        data.effect == "RAZOR_WIND" && super::super::charging_move_state(state, side).is_none();
    let selected_ally = selected == DoubleTarget::Partner && range == MoveTargets::Selected;
    super::scene::begin_move(state, side, data, range, ally, both, events);
    let actor = state.pokemon(side).nickname.clone();
    pair_mut(state)
        .narration
        .push(format!("{actor} used {}!", data.name.replace('_', " ")));
    if selected_ally && !ally {
        pair_mut(state)
            .narration
            .push("But there was no target!".into());
        return Ok(());
    }

    let spread = matches!(range, MoveTargets::Others | MoveTargets::AllOpponents) && !charging;
    pair_mut(state).context.spread = spread && both;
    if !selected_ally {
        let start = events.len();
        apply(state, prior, events)?;
        describe_target(state, side, &events[start..]);
        pair_mut(state).context.hit_primary |= events[start..].iter().any(damaging);
        if data.effect == "MAGNITUDE" {
            pair_mut(state).magnitude = events[start..].iter().find_map(|event| match event {
                BattleEvent::MagnitudePower { power, .. } => Some(*power),
                _ => None,
            });
        }
    }
    if spread && both {
        state.swap_partner(other);
        let start = events.len();
        let opponent_prior = [other];
        apply(
            state,
            if other_acted { &opponent_prior } else { &[] },
            events,
        )?;
        describe_target(state, side, &events[start..]);
        pair_mut(state).context.hit_secondary |= events[start..].iter().any(damaging);
        state.swap_partner(other);
    }
    if selected_ally || (range == MoveTargets::Others && ally) {
        let start = events.len();
        let opponent_prior = [other];
        with_ally_target(state, side, |state| {
            apply(
                state,
                if ally_acted { &opponent_prior } else { &[] },
                events,
            )?;
            describe_target(state, side, &events[start..]);
            Ok(())
        })?;
        for event in &mut events[start..] {
            match event {
                BattleEvent::Fainted { side: fainted } if *fainted == other => *fainted = side,
                BattleEvent::Switched { side: switched, .. } if *switched == other => {
                    *switched = side
                }
                _ => {}
            }
        }
    }
    if matches!(
        data.effect.as_str(),
        "RESET_STATS" | "PERISH_SONG" | "HEAL_BELL"
    ) {
        state.swap_partner(side);
        if data.effect != "HEAL_BELL" {
            state.swap_partner(other);
        }
        apply(state, prior, events)?;
        if data.effect != "HEAL_BELL" {
            state.swap_partner(other);
        }
        state.swap_partner(side);
    }
    let pair = pair_mut(state);
    pair.context.spread = previous_spread;
    pair.magnitude = None;
    Ok(())
}

fn damaging(event: &BattleEvent) -> bool {
    matches!(event, BattleEvent::Damage { damage, .. } if *damage > 0)
}

// The interpreter uses two focused registers. Temporarily bind the target
// register to a teammate and the target's screen/party lookups to our team.
// The real opposing battler and its party remain untouched.
pub(super) fn with_ally_target(
    state: &mut BattleCombatState,
    side: BattleSide,
    apply: impl FnOnce(&mut BattleCombatState) -> Result<(), BattleTurnError>,
) -> Result<(), BattleTurnError> {
    let other = side.other();
    let mut pair = state
        .doubles
        .take()
        .expect("ally target in a double battle");
    pair.slot_mut(side).swap(state, other);
    pair.context.ally_source = Some(side);
    state.doubles = Some(pair);
    let team = match side {
        BattleSide::Player => state.player_party.clone(),
        BattleSide::Enemy => state.enemy_party.clone(),
    };
    let opponent_party = match other {
        BattleSide::Player => mem::replace(&mut state.player_party, team),
        BattleSide::Enemy => mem::replace(&mut state.enemy_party, team),
    };
    let (reflect, light, guard, mist, spikes) = match side {
        BattleSide::Player => (
            state.player_reflect_turns,
            state.player_light_screen_turns,
            state.player_safeguard_turns,
            state.player_mist_active,
            state.player_spikes,
        ),
        BattleSide::Enemy => (
            state.enemy_reflect_turns,
            state.enemy_light_screen_turns,
            state.enemy_safeguard_turns,
            state.enemy_mist_active,
            state.enemy_spikes,
        ),
    };
    let old = match other {
        BattleSide::Player => (
            mem::replace(&mut state.player_reflect_turns, reflect),
            mem::replace(&mut state.player_light_screen_turns, light),
            mem::replace(&mut state.player_safeguard_turns, guard),
            mem::replace(&mut state.player_mist_active, mist),
            mem::replace(&mut state.player_spikes, spikes),
        ),
        BattleSide::Enemy => (
            mem::replace(&mut state.enemy_reflect_turns, reflect),
            mem::replace(&mut state.enemy_light_screen_turns, light),
            mem::replace(&mut state.enemy_safeguard_turns, guard),
            mem::replace(&mut state.enemy_mist_active, mist),
            mem::replace(&mut state.enemy_spikes, spikes),
        ),
    };
    let before = active_index(state, other);
    let result = apply(state);
    match other {
        BattleSide::Player => {
            (
                state.player_reflect_turns,
                state.player_light_screen_turns,
                state.player_safeguard_turns,
                state.player_mist_active,
                state.player_spikes,
            ) = old;
            state.enemy_party[before] = state.player_party[before].clone();
            state.player_party = opponent_party;
        }
        BattleSide::Enemy => {
            (
                state.enemy_reflect_turns,
                state.enemy_light_screen_turns,
                state.enemy_safeguard_turns,
                state.enemy_mist_active,
                state.enemy_spikes,
            ) = old;
            state.player_party[before] = state.enemy_party[before].clone();
            state.enemy_party = opponent_party;
        }
    }
    let mut pair = state
        .doubles
        .take()
        .expect("restore opponent after ally move");
    pair.slot_mut(side).swap(state, other);
    pair.context.ally_source = None;
    state.doubles = Some(pair);
    result
}

fn describe_target(state: &mut BattleCombatState, side: BattleSide, events: &[BattleEvent]) {
    super::effects::remember(state, side, events);
    let target = state.pokemon(side.other()).nickname.clone();
    let actor = state.pokemon(side).nickname.clone();
    let lines = &mut pair_mut(state).narration;
    for event in events {
        match event {
            BattleEvent::Damage {
                critical,
                defender_hp_before,
                defender_hp_after,
                ..
            } => {
                let hp = defender_hp_before.saturating_sub(*defender_hp_after);
                let critical = if *critical { "Critical hit! " } else { "" };
                lines.push(format!("{critical}{target} lost {hp} HP!"));
            }
            BattleEvent::MoveProtected { .. } => lines.push(format!("{target} protected itself!")),
            BattleEvent::Missed { .. } | BattleEvent::AirborneAvoided { .. } => {
                lines.push(format!("{target} dodged!"))
            }
            BattleEvent::NoEffect { .. } | BattleEvent::StatusImmune { .. } => {
                lines.push(format!("No effect on {target}!"))
            }
            BattleEvent::StatusApplied {
                status,
                target: recipient,
                ..
            } => {
                let name = if *recipient == side { &actor } else { &target };
                let condition = match status.as_str() {
                    "SLEEP" => "fell asleep",
                    "PARALYSIS" => "is paralyzed",
                    "POISON" => "was poisoned",
                    "BAD_POISON" => "was badly poisoned",
                    "BURN" => "was burned",
                    "FREEZE" => "was frozen",
                    _ => "was afflicted",
                };
                lines.push(format!("{name} {condition}!"));
            }
            BattleEvent::ConfusionApplied { .. } => lines.push(format!("{target} is confused!")),
            BattleEvent::StatStageChanged {
                target: recipient,
                stat,
                amount,
                ..
            } => {
                let name = if *recipient == side { &actor } else { &target };
                let direction = if *amount > 0 { "rose" } else { "fell" };
                let stat = match stat {
                    Stat::Hp => "HP",
                    Stat::Attack => "Attack",
                    Stat::Defense => "Defense",
                    Stat::Speed => "Speed",
                    Stat::SpecialAttack => "Sp. Atk",
                    Stat::SpecialDefense => "Sp. Def",
                    Stat::Accuracy => "accuracy",
                    Stat::Evasion => "evasion",
                };
                lines.push(format!("{name}'s {stat} {direction}!"));
            }
            BattleEvent::ProtectFailed { .. }
            | BattleEvent::EndureFailed { .. }
            | BattleEvent::HealFailed { .. }
            | BattleEvent::StatusFailed { .. }
            | BattleEvent::BatonPassFailed { .. }
            | BattleEvent::ForceSwitchFailed { .. }
            | BattleEvent::StatStageFailed { .. } => lines.push("But it failed!".into()),
            BattleEvent::SubstituteDamaged { .. } => {
                lines.push(format!("{target}'s substitute took the hit!"))
            }
            _ => {}
        }
    }
}
