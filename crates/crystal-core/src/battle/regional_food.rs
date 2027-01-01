//! Minnesota held food shares the turn interpreter, including the focused
//! battler and target selected by the doubles adapter.
use std::collections::BTreeMap;

use crate::battle::damage::DamageResult;
use crate::battle::stats::BattleStatMultiplierTables;
use crate::models::{Move, Stat, max_move_pp};
use crate::northstar::berries::Berry;
use crate::northstar::pies::{Filling, Flavor, Pie};

use super::{BattleCombatState, BattleEvent, BattleSide, BattleTurnError};
use super::{
    apply_stat_stage_delta_to_target, attracted_by_state, battle_stat_boosts,
    battle_stat_boosts_mut, confusion_applied_since, is_fixed_damage_effect,
    recalculate_enemy_status_penalties, recalculate_loaded_stats, set_attracted_by_state,
    set_nightmare_source, set_toxic_turns, status_applied_since, substitute_hp,
    sync_consumed_move_pp_into_party, transform_state,
};

pub(super) fn slot(state: &BattleCombatState, side: BattleSide) -> usize {
    match side {
        BattleSide::Player => state.player_party_index,
        BattleSide::Enemy => state.enemy_party_index,
    }
}

fn serving(state: &BattleCombatState, side: BattleSide) -> Option<Pie> {
    let holder = state.pokemon(side);
    if holder.hp == 0 || state.pie_servings.contains(&(side, slot(state, side))) {
        return None;
    }
    Pie::from_item(holder.item.as_deref()?)
}

fn eat(state: &mut BattleCombatState, side: BattleSide, events: &mut Vec<BattleEvent>, start: usize) {
    if let Some(item_id) = state.pokemon_mut(side).item.take() {
        if Pie::from_item(&item_id).is_some() {
            let index = slot(state, side);
            state.pie_servings.push((side, index));
        }
        // A recovery message already names the item. Only announce it
        // separately for other effects such as resistance or a stat boost.
        if !events[start..].iter().any(|event| matches!(event,
            BattleEvent::HeldItemHpHealed { .. }
            | BattleEvent::HeldItemStatusHealed { .. }
            | BattleEvent::HeldItemPpRestored { .. }))
        {
            events.insert(start, BattleEvent::HeldItemActivated {
                side, item_id, held_effect: "HELD_BERRY".into(),
            });
        }
    }
}

fn heal(state: &mut BattleCombatState, side: BattleSide, id: &str, amount: u16, events: &mut Vec<BattleEvent>) {
    let holder = state.pokemon_mut(side);
    let hp_before = holder.hp;
    if hp_before == 0 || hp_before == holder.max_hp { return; }
    holder.hp = hp_before.saturating_add(amount.max(1)).min(holder.max_hp);
    events.push(BattleEvent::HeldItemHpHealed {
        side, item_id: id.into(), hp_before, hp_after: holder.hp, amount: holder.hp - hp_before,
    });
}

fn cure(
    state: &mut BattleCombatState, side: BattleSide, id: &str,
    tables: &BattleStatMultiplierTables, events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    let holder = state.pokemon_mut(side);
    let status_before = holder.status.take();
    let confusion_turns_before = std::mem::take(&mut holder.confusion_turns);
    if status_before.is_none() && confusion_turns_before == 0 { return Ok(()); }
    holder.sleep_turns = 0;
    if status_before.is_some() {
        set_toxic_turns(state, side, 0);
        set_nightmare_source(state, side, None);
        match side {
            BattleSide::Player => state.player_badge_before_status = true,
            BattleSide::Enemy => recalculate_enemy_status_penalties(state),
        }
        recalculate_loaded_stats(state, side, tables)?;
    }
    events.push(BattleEvent::HeldItemStatusHealed {
        side, item_id: id.into(), held_effect: "HELD_HEAL_STATUS".into(),
        status_before, confusion_turns_before,
    });
    Ok(())
}

fn clear_drops(
    state: &mut BattleCombatState, side: BattleSide, id: &str,
    tables: &BattleStatMultiplierTables, events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    let mut changed = false;
    for (&stat, stage) in battle_stat_boosts_mut(state, side) {
        if *stage < 0 {
            events.push(BattleEvent::StatStageChanged {
                side, move_name: id.into(), target: side, stat,
                amount: -*stage, stage_before: *stage, stage_after: 0,
            });
            *stage = 0;
            changed = true;
        }
    }
    if changed { recalculate_loaded_stats(state, side, tables)?; }
    Ok(())
}

fn boost(
    state: &mut BattleCombatState, side: BattleSide, id: &str, stat: Stat,
    tables: &BattleStatMultiplierTables, events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    apply_stat_stage_delta_to_target(state, side, id, side, stat, 1, tables, events)
}

#[derive(Clone, Copy)]
enum Refill { Lowest, All, One(usize) }

fn refill(
    state: &mut BattleCombatState, side: BattleSide, id: &str, moves: &BTreeMap<String, Move>,
    target: Refill, amount: u8, events: &mut Vec<BattleEvent>,
) {
    if transform_state(state, side).is_some() { return; }
    let team = match side {
        BattleSide::Player => &state.player_party,
        BattleSide::Enemy => &state.enemy_party,
    };
    let Some(original) = team.get(slot(state, side)) else { return };
    let mut slots = state.pokemon(side).moves.iter().enumerate().filter_map(|(i, m)| {
        if original.moves.get(i)?.name != m.name { return None; }
        let cap = max_move_pp(moves.get(&m.name)?.pp, m.pp_ups);
        (m.current_pp < cap).then_some((m.current_pp, i, cap))
    }).collect::<Vec<_>>();
    if matches!(target, Refill::Lowest) {
        slots.sort_unstable();
        slots.truncate(1);
    }
    for (pp_before, index, cap) in slots {
        if matches!(target, Refill::One(wanted) if wanted != index) { continue; }
        let learned = &mut state.pokemon_mut(side).moves[index];
        learned.current_pp = pp_before.saturating_add(amount).min(cap);
        events.push(BattleEvent::HeldItemPpRestored {
            side, item_id: id.into(), move_name: learned.name.clone(), slot: index,
            pp_before, pp_after: learned.current_pp, amount: learned.current_pp - pp_before,
        });
        sync_consumed_move_pp_into_party(state, side, index);
    }
}

pub(super) fn resist(
    state: &mut BattleCombatState, side: BattleSide, attack: &Move, damage: u16,
    result: &DamageResult, events: &mut Vec<BattleEvent>,
) -> u16 {
    if damage < 2 || result.type_multiplier.numerator <= result.type_multiplier.denominator
        || substitute_hp(state, side) > 0 || is_fixed_damage_effect(attack)
    {
        return damage;
    }
    let fruit = state.pokemon(side).item.as_deref().and_then(Berry::from_item);
    let kind = match fruit {
        Some(Berry::Buffaloberry) => "ELECTRIC",
        Some(Berry::ArcticRaspberry) => "FIRE",
        Some(Berry::Hackberry) => "GROUND",
        Some(Berry::Bearberry) => "FIGHTING",
        Some(Berry::Bunchberry) => "ICE",
        _ => return damage,
    };
    if attack.move_type.as_str() != kind { return damage; }
    let start = events.len();
    eat(state, side, events, start);
    damage / 2
}

pub(super) fn cure_bonus(
    state: &mut BattleCombatState, side: BattleSide, id: &str, events: &mut Vec<BattleEvent>,
) {
    let Some(fruit) = Berry::from_item(id) else { return };
    if fruit == Berry::Wintergreen { set_attracted_by_state(state, side, None); }
    let foe_sleep = fruit == Berry::Gooseberry && !state.targeting_teammate()
        && matches!(events.last(), Some(BattleEvent::StatusApplied { side: source, target, status, .. })
            if *source == side.other() && *target == side && status == "SLEEP");
    if fruit.targeted_cure() || foe_sleep {
        let amount = state.pokemon(side).max_hp / 8;
        heal(state, side, id, amount, events);
    }
}

fn relief(state: &mut BattleCombatState, side: BattleSide, events: &mut Vec<BattleEvent>) {
    let holder = state.pokemon(side);
    if holder.hp == 0 { return; }
    let start = events.len();
    match holder.item.as_deref().and_then(Berry::from_item) {
        Some(Berry::Haskap) if holder.confusion_turns > 0 => {
            let confusion_turns_before = std::mem::take(&mut state.pokemon_mut(side).confusion_turns);
            events.push(BattleEvent::HeldItemStatusHealed {
                side, item_id: Berry::Haskap.item().into(), held_effect: "HELD_HEAL_CONFUSION".into(),
                status_before: None, confusion_turns_before,
            });
            heal(state, side, Berry::Haskap.item(), 20, events);
            eat(state, side, events, start);
        }
        Some(Berry::Wintergreen) if attracted_by_state(state, side).is_some() => {
            set_attracted_by_state(state, side, None);
            state.pokemon_mut(side).confusion_turns = 0;
            eat(state, side, events, start);
        }
        _ => {}
    }
}

pub(super) fn after_target(
    state: &mut BattleCombatState, user: BattleSide, start: usize,
    tables: &BattleStatMultiplierTables, events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    let side = user.other();
    relief(state, side, events);
    let holder = state.pokemon(side);
    if holder.hp == 0 || state.targeting_teammate() { return Ok(()); }
    let max = holder.max_hp;
    let dropped = events[start..].iter().any(|e| matches!(e,
        BattleEvent::StatStageChanged { target, stage_before, stage_after, .. }
        if *target == side && *stage_after < 0 && stage_after < stage_before));
    let before = events.len();
    if dropped && holder.item.as_deref() == Some(Berry::Chokeberry.item()) {
        clear_drops(state, side, Berry::Chokeberry.item(), tables, events)?;
        eat(state, side, events, before);
        return Ok(());
    }
    let Some(pie) = serving(state, side) else { return Ok(()) };
    match pie.filling {
        Filling::Driftless if events[start..].iter().any(|e| matches!(e,
            BattleEvent::Damage { side, result, damage, .. } if *side == user && *damage > 0
                && result.type_multiplier.numerator > result.type_multiplier.denominator)) => {
            heal(state, side, pie.id, max / 4, events);
            boost(state, side, pie.id, Stat::Speed, tables, events)?;
        }
        Filling::RedRiver if dropped => {
            clear_drops(state, side, pie.id, tables, events)?;
            heal(state, side, pie.id, max / 8, events);
            boost(state, side, pie.id, Stat::Attack, tables, events)?;
        }
        Filling::Itasca if status_applied_since(events, start, side)
            || confusion_applied_since(events, start, side) => {
            cure(state, side, pie.id, tables, events)?;
            heal(state, side, pie.id, max / 4, events);
        }
        _ => return Ok(()),
    }
    eat(state, side, events, before);
    Ok(())
}

pub(super) fn after_move(
    state: &mut BattleCombatState, side: BattleSide, moves: &BTreeMap<String, Move>,
    exhausted: Option<usize>, start: usize, tables: &BattleStatMultiplierTables,
    events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    relief(state, side, events);
    let mon = state.pokemon(side);
    let Some(id) = mon.item.clone() else { return Ok(()) };
    if mon.hp == 0 { return Ok(()); }
    let max = mon.max_hp;
    let pie = serving(state, side).map(|p| p.filling);
    let before = events.len();
    if pie == Some(Filling::MillCity)
        && events[start..].iter().any(|event| matches!(event,
            BattleEvent::Fainted { side: target } if *target == side.other()))
        && events[start..].iter().any(|event| matches!(event,
            BattleEvent::Damage { side: attacker, defender_hp_after: 0, damage, .. }
            if *attacker == side && *damage > 0))
    {
        heal(state, side, &id, max / 3, events);
        clear_drops(state, side, &id, tables, events)?;
    } else if let Some(index) = exhausted {
        let team = match side {
            BattleSide::Player => &state.player_party,
            BattleSide::Enemy => &state.enemy_party,
        };
        let source = team.get(slot(state, side)).and_then(|p| p.moves.get(index));
        if transform_state(state, side).is_some() || source != mon.moves.get(index) {
            return Ok(());
        }
        match Berry::from_item(&id) {
            Some(Berry::Dewberry) => refill(state, side, &id, moves, Refill::One(index), 5, events),
            Some(Berry::Partridgeberry) => refill(state, side, &id, moves, Refill::All, 2, events),
            _ if pie == Some(Filling::Gunflint) => {
                refill(state, side, &id, moves, Refill::All, 5, events);
                heal(state, side, &id, max / 4, events);
            }
            _ => {}
        }
    }
    if events.len() > before { eat(state, side, events, before); }
    Ok(())
}

pub(super) fn end_turn(
    state: &mut BattleCombatState, side: BattleSide, moves: &BTreeMap<String, Move>,
    tables: &BattleStatMultiplierTables, events: &mut Vec<BattleEvent>,
) -> Result<(), BattleTurnError> {
    relief(state, side, events);
    let mon = state.pokemon(side);
    let Some(id) = mon.item.as_deref() else { return Ok(()) };
    if mon.hp == 0 || !id.starts_with("MN_") { return Ok(()); }
    let max = mon.max_hp;
    let hp = u32::from(mon.hp);
    let early = hp * 3 < u32::from(max) * 2;
    let low = hp * 2 < u32::from(max);
    let critical = hp * 4 <= u32::from(max);
    let before = events.len();
    if let Some(berry) = Berry::from_item(id) {
        let threshold = match berry {
            Berry::WildStrawberry => early,
            Berry::Thimbleberry => critical,
            _ => low,
        };
        if let Some(amount) = berry.healing(max) {
            if threshold {
                heal(state, side, berry.item(), amount, events);
                eat(state, side, events, before);
            }
        } else if critical && matches!(berry, Berry::BlackRaspberry | Berry::BlackCurrant
            | Berry::RedCurrant | Berry::Blackberry | Berry::Nannyberry)
            && let Some(stat) = berry.flavor().stat()
            && battle_stat_boosts(state, side).get(&stat).is_some_and(|v| *v < 6)
        {
            boost(state, side, berry.item(), stat, tables, events)?;
            if matches!(events.last(), Some(BattleEvent::StatStageChanged { .. })) {
                eat(state, side, events, before);
            }
        }
        return Ok(());
    }
    let Some(pie) = serving(state, side) else { return Ok(()) };
    let id = pie.id;
    match pie.filling {
        Filling::Pair(a, b) if (a == b && early) || low => {
            heal(state, side, id, pie.recovery(max), events);
            if pie.has(Flavor::Fresh) { cure(state, side, id, tables, events)?; }
            if pie.has(Flavor::Rich) { refill(state, side, id, moves, Refill::Lowest, 5, events); }
            for flavor in [Some(a), (a != b).then_some(b)].into_iter().flatten() {
                if let Some(stat) = flavor.stat() {
                    boost(state, side, id, stat, tables, events)?;
                }
            }
        }
        Filling::SplitRock if critical => {
            heal(state, side, id, max / 2, events);
            clear_drops(state, side, id, tables, events)?;
        }
        Filling::NorthernLights if critical => {
            heal(state, side, id, max / 8, events);
            for stat in [Stat::Attack, Stat::SpecialAttack, Stat::Speed] {
                boost(state, side, id, stat, tables, events)?;
            }
        }
        Filling::TwinPorts if low => {
            if let Some(ally) = state.partner_mut(side).filter(|p| p.hp > 0) {
                ally.hp = ally.hp.saturating_add((ally.max_hp / 4).max(1)).min(ally.max_hp);
                heal(state, side, id, max / 4, events);
            } else {
                heal(state, side, id, (u32::from(max) * 3 / 8) as u16, events);
            }
        }
        _ => return Ok(()),
    }
    eat(state, side, events, before);
    Ok(())
}
