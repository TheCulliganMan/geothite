//! Isolated rules fixtures. No game, pack, save or map is required.

use std::collections::BTreeMap;

use crate::battle::turn::doubles::{self, DoubleAction, DoubleTarget, MoveTargets};
use crate::battle::turn::{
    self, BattleAction, BattleCombatState, BattleEvent, BattleSide, BattleTurnError,
    BattleTurnOutcome,
};
use crate::models::{Move, Pokemon};
use crate::random::Random;

use super::{
    move_data_with_effect, move_priorities, pokemon, stat_multipliers, type_categories,
    type_effectiveness_table, weather_modifiers,
};

fn moves() -> BTreeMap<String, Move> {
    [
        ("SURF", "WATER", 95, "NORMAL_HIT"),
        ("EARTHQUAKE", "GROUND", 100, "EARTHQUAKE"),
        ("PROTECT", "NORMAL", 0, "PROTECT"),
        ("TACKLE", "NORMAL", 35, "NORMAL_HIT"),
        ("SPLASH", "NORMAL", 0, "SPLASH"),
        ("BATON_PASS", "NORMAL", 0, "BATON_PASS"),
    ]
    .into_iter()
    .map(|(name, kind, power, effect)| {
        (
            name.into(),
            move_data_with_effect(name, kind.into(), power, 100, effect),
        )
    })
    .collect()
}

fn mon(name: &str, speed: u16, attack: &str) -> Pokemon {
    pokemon(name, speed, "NORMAL".into(), attack)
}

fn formation(first: &str, second: &str) -> BattleCombatState {
    let player = mon("BOREALYNX", 110, first);
    let partner = mon("VOYAGEAR", 85, second);
    let enemy = mon("YODELOON", 65, "SPLASH");
    let other = mon("SLUDGESKI", 45, "SPLASH");
    let mut state = BattleCombatState::new(player.clone(), enemy.clone())
        .with_parties(vec![player, partner], vec![enemy, other]);
    assert!(state.enable_doubles());
    state
}

fn use_move(target: DoubleTarget) -> DoubleAction {
    DoubleAction {
        action: BattleAction::Move { slot: 0 },
        target,
    }
}

fn resolve(
    state: BattleCombatState,
    first: DoubleAction,
    second: Option<DoubleAction>,
) -> Result<BattleTurnOutcome, BattleTurnError> {
    doubles::resolve_double_turn(
        state,
        first,
        second,
        &moves(),
        &BTreeMap::new(),
        &move_priorities(),
        &stat_multipliers(),
        &type_categories(),
        &type_effectiveness_table(),
        &weather_modifiers(),
        &mut Random::new(1),
    )
}

fn automatic(state: BattleCombatState) -> BattleTurnOutcome {
    let auto = use_move(DoubleTarget::Automatic);
    resolve(state, auto.clone(), Some(auto)).expect("two automatic commands")
}

#[test]
fn surf_spends_one_pp_and_keeps_the_ally_safe() {
    let state = formation("SURF", "SPLASH");
    let outcome = automatic(state);
    assert_eq!(
        outcome.order,
        [
            BattleSide::Player,
            BattleSide::Player,
            BattleSide::Enemy,
            BattleSide::Enemy
        ]
    );
    assert_eq!(outcome.state.turn, 1);
    assert_eq!(outcome.state.player_party[0].moves[0].current_pp, 4);
    assert_eq!(outcome.state.player_party[1].moves[0].current_pp, 4);
    for foe in &outcome.state.enemy_party {
        assert!(foe.hp < foe.max_hp);
        assert_eq!(foe.moves[0].current_pp, 4);
    }
    let ally = &outcome.state.player_party[1];
    assert_eq!(ally.hp, ally.max_hp);
    let pair = outcome.state.doubles.as_ref().expect("double scene");
    assert_eq!(pair.scenes.len(), 4);
    let surf = &pair.scenes[0];
    assert_eq!(surf.actor, Some(0));
    assert_eq!(surf.targets, [2, 3]);
    assert_eq!(surf.move_id.as_deref(), Some("SURF"));
    assert_eq!(surf.move_type.as_deref(), Some("WATER"));
    assert_eq!(surf.indices, [0, 1, 0, 1]);
    assert_eq!(surf.hp[2], outcome.state.enemy_party[0].hp);
    assert_eq!(surf.hp[3], outcome.state.enemy_party[1].hp);
    assert!(surf.before_hp[2] > surf.hp[2] && surf.before_hp[3] > surf.hp[3]);
    assert_eq!(surf.start, 0);
    assert_eq!(pair.scenes[3].end, pair.narration.len());
    for (slot, scene) in pair.scenes.iter().enumerate() {
        assert_eq!(scene.actor, Some(slot));
        assert!(scene.start < scene.end);
        if let Some(previous) = slot.checked_sub(1) {
            let prior = &pair.scenes[previous];
            assert_eq!(scene.start, prior.end);
            assert_eq!(scene.before_hp, prior.hp);
            assert_eq!(scene.before_indices, prior.indices);
        }
    }
}

#[test]
fn one_surf_can_finish_both_foes_before_the_second_partner_acts() {
    let mut state = formation("SURF", "TACKLE");
    state.enemy.hp = 1;
    state.partner_mut(BattleSide::Enemy).expect("partner").hp = 1;
    let result = resolve(
        state,
        use_move(DoubleTarget::Automatic),
        Some(use_move(DoubleTarget::Opponent)),
    )
    .expect("spread knockout");
    let doubles = result.state.doubles.as_ref().expect("doubles");
    assert_eq!(result.order, [BattleSide::Player]);
    assert_eq!(doubles.defeated, [0, 1]);
    assert_eq!(doubles.scenes.len(), 3);
    assert_eq!(doubles.scenes[0].before_hp[2..], [1, 1]);
    assert_eq!(doubles.scenes[0].hp[2..], [0, 0]);
    assert_eq!(doubles.scenes[1].fainted, [2]);
    assert_eq!(doubles.scenes[2].fainted, [3]);
    assert!(result.state.enemy_party.iter().all(|p| p.hp == 0));
    assert_eq!(result.state.player_party[0].moves[0].current_pp, 4);
    assert_eq!(result.state.player_party[1].moves[0].current_pp, 5);
}

#[test]
fn surf_penalty_only_applies_against_two_foes_and_never_to_earthquake() {
    let mut state = formation("SURF", "SPLASH");
    let moves = moves();
    let damage = |state: &BattleCombatState, name: &str| {
        turn::preview_battle_move(
            state,
            BattleSide::Player,
            &moves[name],
            &BTreeMap::new(),
            &move_priorities(),
            &stat_multipliers(),
            &type_categories(),
            &type_effectiveness_table(),
            &weather_modifiers(),
        )
        .expect("damage preview")
        .damage_on_hit
        .expect("damaging move")
    };
    let spread_surf = damage(&state, "SURF");
    let spread_quake = damage(&state, "EARTHQUAKE");
    state.partner_mut(BattleSide::Enemy).expect("other foe").hp = 0;
    assert!(damage(&state, "SURF")[0] > spread_surf[1]);
    assert_eq!(damage(&state, "EARTHQUAKE"), spread_quake);
}

#[test]
fn protect_covers_the_ally_through_a_full_power_earthquake() {
    let hit = automatic(formation("EARTHQUAKE", "SPLASH"));
    assert!(hit.state.player_party[1].hp < hit.state.player_party[1].max_hp);
    let guarded = automatic(formation("EARTHQUAKE", "PROTECT"));
    let scenes = &guarded.state.doubles.as_ref().expect("doubles").scenes;
    assert_eq!(scenes[0].actor, Some(1));
    assert_eq!(scenes[0].targets, [1]);
    assert_eq!(scenes[1].actor, Some(0));
    assert_eq!(scenes[1].targets, [2, 3, 1]);
    assert_eq!(scenes[1].before_hp[1], scenes[1].hp[1]);
    assert_eq!(
        guarded.state.player_party[1].hp,
        guarded.state.player_party[1].max_hp
    );
    assert!(
        guarded
            .events
            .iter()
            .any(|e| matches!(e, BattleEvent::MoveProtected { .. }))
    );
    assert!(
        guarded
            .state
            .enemy_party
            .iter()
            .all(|mon| mon.hp < mon.max_hp)
    );
}

#[test]
fn selected_partner_and_second_foe_take_independent_hits() {
    let state = formation("TACKLE", "TACKLE");
    let outcome = resolve(
        state,
        use_move(DoubleTarget::Partner),
        Some(use_move(DoubleTarget::OtherOpponent)),
    )
    .expect("resolve directed attacks");
    let scenes = &outcome.state.doubles.as_ref().expect("doubles").scenes;
    assert_eq!(scenes[0].targets, [1]);
    assert_eq!(scenes[1].targets, [3]);
    assert_eq!(outcome.state.enemy.hp, outcome.state.enemy.max_hp);
    for other in [
        &outcome.state.player_party[1],
        &outcome.state.enemy_party[1],
    ] {
        assert!(other.hp < other.max_hp);
    }
}

#[test]
fn a_reserve_inherits_incoming_targets_but_does_not_act_for_the_defeated_foe() {
    let mut state = formation("TACKLE", "TACKLE");
    state.enemy.hp = 1;
    state.enemy_party.push(mon("MAYQUIP", 55, "SPLASH"));
    let action = use_move(DoubleTarget::Opponent);
    let outcome = resolve(state, action.clone(), Some(action)).expect("replace between commands");
    let pair = outcome.state.doubles.as_ref().expect("doubles");
    assert_eq!(pair.defeated, [0]);
    assert_eq!(pair.scenes[1].fainted, [2]);
    assert_eq!(pair.scenes[2].send_out, [2]);
    assert_eq!(pair.scenes[2].before_indices, [0, 1, 0, 1]);
    assert_eq!(pair.scenes[2].indices, [0, 1, 2, 1]);
    assert_eq!(pair.scenes[3].targets, [2]);
    assert_eq!(pair.scenes[3].before_hp, pair.scenes[2].hp);
    assert_eq!(outcome.state.enemy_party_index, 2);
    assert!(outcome.state.enemy.hp < outcome.state.enemy.max_hp);
    assert_eq!(outcome.state.enemy.moves[0].current_pp, 5);
    assert_eq!(outcome.order.len(), 3);
}

#[test]
fn a_fainted_partner_pauses_the_round_and_the_replacement_does_not_inherit_its_command() {
    let mut state = formation("TACKLE", "SPLASH");
    state.partner_mut(BattleSide::Player).expect("ally").hp = 1;
    state.player_party.push(mon("CYPRIELLE", 55, "TACKLE"));
    let result = resolve(
        state,
        use_move(DoubleTarget::Partner),
        Some(use_move(DoubleTarget::Automatic)),
    )
    .expect("party choice");
    let mut state = result.state;
    assert_eq!(state.turn, 0);
    assert_eq!(state.player_party_index, 1);
    assert!(
        state
            .doubles
            .as_ref()
            .expect("doubles")
            .awaiting_replacement()
    );
    turn::switch_battle_combat_pokemon_normally(&mut state, BattleSide::Player, 2)
        .expect("select reserve");
    let result = doubles::resume_double_turn(
        state,
        &moves(),
        &BTreeMap::new(),
        &stat_multipliers(),
        &type_categories(),
        &type_effectiveness_table(),
        &weather_modifiers(),
        &mut Random::new(13),
    )
    .expect("complete the same round");
    assert_eq!(result.state.turn, 1);
    assert_eq!(result.state.player_party_index, 0);
    assert_eq!(result.state.partner_index(BattleSide::Player), Some(2));
    let scenes = &result.state.doubles.as_ref().expect("doubles").scenes;
    assert_eq!(scenes[0].send_out, [1]);
    assert_eq!(scenes[0].before_indices, [0, 1, 0, 1]);
    assert_eq!(scenes[0].before_hp[1], 0);
    assert_eq!(scenes[0].indices, [0, 2, 0, 1]);
    assert_eq!(scenes[1].before_indices, scenes[0].indices);
    assert_eq!(result.state.player_party[2].moves[0].current_pp, 5);
    assert_eq!(result.order, [BattleSide::Enemy, BattleSide::Enemy]);
}

#[test]
fn baton_pass_keeps_the_old_actor_until_the_send_out_message() {
    let mut state = formation("BATON_PASS", "SPLASH");
    state.player_party.push(mon("CYPRIELLE", 55, "SPLASH"));
    let outcome = resolve(
        state,
        DoubleAction {
            action: BattleAction::MoveSwitch {
                slot: 0,
                party_index: 2,
            },
            target: DoubleTarget::Automatic,
        },
        Some(use_move(DoubleTarget::Automatic)),
    )
    .expect("pass and switch");
    let scenes = &outcome.state.doubles.as_ref().expect("doubles").scenes;
    assert_eq!(scenes[0].move_id.as_deref(), Some("BATON_PASS"));
    assert_eq!(scenes[0].actor, Some(0));
    assert_eq!(scenes[0].indices, [0, 1, 0, 1]);
    assert_eq!(scenes[1].send_out, [0]);
    assert_eq!(scenes[1].before_indices, scenes[0].indices);
    assert_eq!(scenes[1].indices, [2, 1, 0, 1]);
    assert_eq!(scenes[1].start, scenes[0].end);
}

#[test]
fn switches_cannot_duplicate_an_occupied_or_reserved_position() {
    let mut state = formation("SPLASH", "SPLASH");
    state.player_party.push(mon("CYPRIELLE", 55, "SPLASH"));
    let switch = |party_index| DoubleAction {
        action: BattleAction::Switch { party_index },
        target: DoubleTarget::Automatic,
    };
    assert!(matches!(
        resolve(state.clone(), switch(1), Some(switch(2))),
        Err(BattleTurnError::SwitchTargetAlreadyActive { party_index: 1, .. })
    ));
    assert!(matches!(
        resolve(state, switch(2), Some(switch(2))),
        Err(BattleTurnError::SwitchTargetAlreadyActive { party_index: 2, .. })
    ));
}

#[test]
fn later_generation_range_changes_do_not_change_generation_three_commands() {
    let user = mon("BOREALYNX", 50, "SPLASH");
    for name in ["COTTON_SPORE", "POISON_GAS"] {
        let data = move_data_with_effect(name, "NORMAL".into(), 0, 100, "SPEED_DOWN");
        assert_eq!(doubles::move_targets(&data, &user), MoveTargets::Selected);
    }
}
