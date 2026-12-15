//! Read-only matchups for the highlighted reserve. Incoming multipliers are
//! for the opponent's visible types, never a prediction of its next move.
use crystal_assets::GameDataSet;
use crystal_core::battle::damage::{self, MoveCategory, TypeMultiplier};
use crystal_core::battle::turn::{self, BattleCombatState, BattleSide};
use crystal_runtime::{RuntimeCompetitiveBattleSnapshot, RuntimeShellSnapshot};

use super::super::{
    BevyRuntimeShell, battle_move_display_name, keepsakes_tactics, minnesota_map_active,
    source_type_display_name,
};

pub(in crate::bevy_shell) struct Preview {
    pub(in crate::bevy_shell) opponent: String,
    pub(in crate::bevy_shell) types: String,
    pub(in crate::bevy_shell) incoming: String,
    pub(in crate::bevy_shell) coverage: String,
    pub(super) fatal: bool,
}

fn multiplier(value: TypeMultiplier) -> String {
    RuntimeCompetitiveBattleSnapshot::effectiveness_text(value).to_ascii_uppercase()
}

fn incoming(hits: &[(&str, TypeMultiplier)]) -> String {
    let label = |limit| {
        let mut text = String::from("IN");
        for &(kind, rate) in hits {
            let name = source_type_display_name(kind).unwrap_or("???");
            text.push_str(&format!(
                " {} {}",
                &name[..name.len().min(limit)],
                multiplier(rate)
            ));
        }
        text
    };
    let text = label(8);
    if text.len() <= 25 { text } else { label(5) }
}

fn coverage(
    snapshot: &RuntimeShellSnapshot,
    data: &GameDataSet,
    entered: &BattleCombatState,
) -> String {
    // Show the highest type multiplier among ready, predictable attacks.
    // Compare damage only to break ties. This is not a best-move prediction.
    let mut best = None;
    for learned in &entered.player.moves {
        let Some(record) = data.moves.get(&learned.name) else {
            continue;
        };
        if learned.current_pp == 0 || keepsakes_tactics::fixed_damage(&record.effect) {
            continue;
        }
        let Ok(hit) = turn::preview_battle_move(
            entered,
            BattleSide::Player,
            record,
            &data.items,
            &data.move_priorities,
            &data.battle_stat_multipliers,
            &data.type_categories,
            &data.type_effectiveness,
            &data.weather_modifiers,
        ) else {
            continue;
        };
        if hit.category == MoveCategory::Status || hit.power.is_none() {
            continue;
        }
        let rate = hit.effectiveness;
        let score = (
            4 * u32::from(rate.numerator) / u32::from(rate.denominator),
            hit.damage_on_hit.map(|range| range[0]),
        );
        if best.as_ref().is_none_or(|(old, _, _)| score > *old) {
            best = Some((score, &learned.name, rate));
        }
    }
    let Some((_, name, rate)) = best else {
        return "OUT NO TYPE PREVIEW".into();
    };
    let name: String = battle_move_display_name(snapshot, name)
        .to_uppercase()
        .chars()
        .take(16)
        .collect();
    format!("OUT {name} {}", multiplier(rate))
}

/// Missing or stale battle data leaves the ordinary party picker usable.
pub(in crate::bevy_shell) fn preview(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    selected: usize,
) -> Option<Preview> {
    let slot = snapshot.party.slots.get(selected)?;
    if !minnesota_map_active(snapshot)
        || shell.battle_pack_target_mode.is_some()
        || shell.battle_party_action_cursor.is_some()
        || slot.pokemon.is_egg
        || slot.pokemon.hp == 0
        || slot.is_active_battle_pokemon
    {
        return None;
    }
    let battle = snapshot.battle.as_ref()?;
    // A single incoming matchup would omit the other foe's coverage.
    if battle.is_double {
        return None;
    }
    let combat = turn::active_battle_combat_state(shell.shell.session().state()).ok()?;
    let mut entered =
        turn::preview_battle_replacement(&combat, BattleSide::Player, slot.index).ok()?;
    // Shift mode announces the incoming partner before asking for a switch.
    if entered.enemy.hp == 0 {
        let next = battle.pending_trainer_replacement?;
        entered = turn::preview_battle_replacement(&entered, BattleSide::Enemy, next).ok()?;
    }
    let foe = &entered.enemy;
    let species = entered
        .enemy_transform
        .as_ref()
        .map_or(&foe.species, |form| &form.species);
    let (first, second) = entered
        .enemy_type_override
        .as_ref()
        .map_or((&species.type1, &species.type2), |types| {
            (&types.type1, &types.type2)
        });
    let partner = &entered.player.species;
    let mut defenders = vec![partner.type1.clone()];
    if partner.type2 != partner.type1 && !partner.type2.is_empty() {
        defenders.push(partner.type2.clone());
    }
    let data = shell.runtime.data();
    let mut hits = Vec::new();
    for kind in [first, second] {
        if kind.is_empty() || (!hits.is_empty() && first == second) {
            continue;
        }
        let rate = damage::calculate_type_effectiveness_multiplier(
            &data.type_effectiveness,
            kind,
            &defenders,
        )
        .ok()?;
        hits.push((kind.as_str(), rate));
    }
    let name: String = foe.nickname.to_uppercase().chars().take(10).collect();
    let fatal = entered.player.hp == 0;
    Some(Preview {
        opponent: format!("VS {name}"),
        types: defenders
            .iter()
            .map(|s| source_type_display_name(s).unwrap_or("???"))
            .collect::<Vec<_>>()
            .join("/"),
        incoming: incoming(&hits),
        coverage: if fatal {
            "SPIKES WILL KO ON ENTRY".into()
        } else {
            coverage(snapshot, data, &entered)
        },
        fatal,
    })
}
