//! Isolated lesson, trainer, animation and turn checks against the actual release.

use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_core::battle::damage::Weather;
use crystal_core::battle::start::{TrainerBattleRequest, TrainerBattleStartStatus};
use crystal_core::battle::turn::{
    BattleAction, BattleCombatState, BattleEvent, BattleSide, BattleTurnInput, BattleTurnOutcome,
};
use crystal_core::models::{Dv, LearnedMove, Move, Stat};
use crystal_core::random::Random;
use crystal_core::state::GameState;
use crystal_core::systems::move_reminder;

use super::{Lesson, RegionalRoster, catalog};
use crate::GameDataSet;

#[test]
fn regional_lessons_cover_the_active_families_and_all_types() -> Result<()> {
    let roster = RegionalRoster::current()?;
    let catalog = catalog()?;
    let mut slots = BTreeSet::new();
    let mut learners = BTreeSet::new();
    let mut types = BTreeSet::new();
    for row in &catalog.training {
        let learner = &row.learner;
        assert!(roster.allowed.contains(&learner.runtime_name));
        assert!(slots.insert((&learner.runtime_name, learner.level)));
        learners.insert(learner.runtime_name.as_str());
    }
    for entry in &catalog.moves {
        types.insert(&entry.battle.move_type);
        for learner in &entry.learners {
            assert!(roster.allowed.contains(&learner.runtime_name));
            assert!(slots.insert((&learner.runtime_name, learner.level)));
            learners.insert(learner.runtime_name.as_str());
        }
    }
    assert_eq!(types.len(), 18);
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../../planning/minnesota/pokemon/roster.json"
    ))?;
    for family in source["families"].as_array().context("families")? {
        let mut names = family["members"]
            .as_array()
            .context("members")?
            .iter()
            .filter_map(|member| member["name"].as_str())
            .map(str::to_ascii_uppercase);
        if names.clone().any(|name| roster.allowed.contains(&name)) {
            assert!(
                names.any(|name| learners.contains(name.as_str())),
                "{}",
                family["id"]
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET and CRYSTAL_LAKECOUNTRY_PACK"]
fn lakecountry_preserves_crystal_and_updates_every_regional_script() -> Result<()> {
    let parent = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_POLISH_TARGET")?)?;
    let pack = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKECOUNTRY_PACK")?)?;
    let old = parent.data();
    let data = pack.data();
    assert_eq!(data.moves.len(), 351);
    assert_eq!(data.audio, old.audio);
    assert_eq!(data.pokemon, old.pokemon);
    for species in old.pokemon.values().filter(|p| p.int_id <= 251) {
        assert_eq!(data.learnsets[&species.id], old.learnsets[&species.id]);
    }
    for (name, battle) in &old.moves {
        assert_eq!(data.moves[name], *battle);
        assert_eq!(
            data.type_categories.moves[name],
            old.type_categories.moves[name]
        );
        let slot = usize::from(battle.source_index);
        assert_eq!(data.move_names[slot - 1], old.move_names[slot - 1]);
        let previous = &old.battle_animation_table[slot];
        let current = &data.battle_animation_table[slot];
        let changed = old.battle_animations[previous] != data.battle_animations[current];
        assert_eq!(changed, slot > 251, "{name}");
    }
    let scripts: BTreeSet<_> = data.battle_animation_table[252..]
        .iter()
        .map(|label| &data.battle_animations[label])
        .collect();
    assert_eq!(scripts.len(), 100);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_LAKECOUNTRY_PACK"]
fn lakecountry_lessons_reminder_trainers_and_effects() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKECOUNTRY_PACK")?)?;
    let mut current = pack.data().clone();
    crate::lakecountry_lessons::apply(&mut current);
    let data = &current;
    for row in catalog()?.training {
        let name = &row.learner.runtime_name;
        let mon = data.create_pokemon(name, row.learner.level, Dv::default())?;
        assert_eq!(mon.moves.last().map(|m| &m.name), Some(&row.move_id));
        assert!(!data.learnsets[name].iter().any(|m| m.1 == "CURD_CRUNCH"));
    }
    check_legacy_curds(data)?;
    let state = GameState::reset_wram_for_new_game();
    assert_eq!(data.move_names[327], "Curd Squeak");
    assert_eq!(data.move_names[340], "Line Snare");
    for (species, lessons) in &data.learnsets {
        for row in lessons {
            assert!(crystal_core::models::move_data::allows_signature(species, &row.1));
        }
    }
    for lesson in catalog()?.moves {
        let id = &lesson.id;
        assert_eq!(data.moves[id], lesson.battle);
        assert_eq!(data.type_categories.moves[id], lesson.category);
        let index = usize::from(lesson.battle.source_index);
        assert_eq!(data.move_names[index - 1], lesson.display_name);
        for learner in &lesson.learners {
            let name = &learner.runtime_name;
            let level = learner.level;
            let before = data.create_pokemon(name, level - 1, Dv::default())?;
            assert!(!before.moves.iter().any(|slot| slot.name == *id));
            assert!(!move_reminder::relearnable_moves(&data.learnsets, &before)?.contains(id));
            let mut actor = data.create_pokemon(name, level, Dv::default())?;
            let learned = actor.moves.pop().context("level-up lesson")?;
            assert_eq!(learned.name, *id, "{name} at {level}");
            assert_eq!(learned.current_pp, lesson.battle.pp);
            assert!(move_reminder::relearnable_moves(&data.learnsets, &actor)?.contains(id));
        }
        let trainer = data
            .trainers
            .get(&lesson.trainer.id)
            .context("authored trainer")?;
        let request = TrainerBattleRequest::new(&trainer.trainer_class, &trainer.trainer_id, "");
        let TrainerBattleStartStatus::Started(start) =
            data.trainer_battle_start(&state, request)?
        else {
            anyhow::bail!("{} failed to start", lesson.trainer.id);
        };
        assert!(
            start.enemy_party.iter().any(|member| {
                member.species.id == lesson.trainer.runtime_name
                    && member
                        .moves
                        .iter()
                        .any(|slot| slot.name == *id && slot.current_pp == lesson.battle.pp)
            }),
            "{} lacks {id}",
            lesson.trainer.id
        );
        check_effect(data, &lesson).with_context(|| format!("checking {id}"))?;
    }
    Ok(())
}

fn check_legacy_curds(data: &GameDataSet) -> Result<()> {
    use crate::lakecountry_lessons::restore_owned_moves;
    use crystal_core::state::PendingMoveLearn;

    let mut state = GameState::reset_wram_for_new_game();
    let original = data.create_pokemon("CURDLET", 15, Dv::default())?;
    assert!(state.storage.party.add_pokemon(original.clone()));
    for row in catalog()?.training {
        let mut mon = data.create_pokemon(&row.learner.runtime_name, row.learner.level, Dv::default())?;
        let slot = mon.moves.last_mut().context("missing lesson")?;
        slot.name = "CURD_CRUNCH".into();
        slot.pp_ups = 1;
        slot.current_pp = 30;
        assert!(state.storage.party.add_pokemon(mon));
    }
    state.sync_party_from_storage();
    let mut duplicate = data.create_pokemon("PIPBOOM", 11, Dv::default())?;
    duplicate.moves[0].name = "CURD_CRUNCH".into();
    duplicate.moves[0].current_pp = 0;
    assert!(state.storage.pc_boxes[0].add_pokemon(duplicate));
    state.pending_move_learn = Some(PendingMoveLearn {
        party_index: 0,
        species_id: "CURDLET".into(),
        level: 15,
        learned_move: LearnedMove { name: "POUND".into(), current_pp: 1, pp_ups: 0 },
        defer_level_evolution: false,
    });
    let before = state.clone();
    assert!(!restore_owned_moves(data, &mut state));
    assert_eq!(state, before);
    state.pending_move_learn = None;
    assert!(restore_owned_moves(data, &mut state));
    assert_eq!(state.storage.party.pokemon[0].as_ref(), Some(&original));
    for (index, row) in catalog()?.training.iter().enumerate() {
        let partner = state.storage.party.pokemon[index + 1].as_ref().context("missing partner")?;
        let previous = before.storage.party.pokemon[index + 1].as_ref().context("old partner")?;
        let (last, rest) = partner.moves.split_last().context("lost moves")?;
        assert_eq!(rest, &previous.moves[..previous.moves.len() - 1]);
        assert_eq!(last.name, row.move_id);
        assert_eq!(last.pp_ups, 1);
        assert_eq!(last.current_pp, 30.min(crystal_core::models::max_move_pp(data.moves[&row.move_id].pp, 1)));
    }
    let boxed = state.storage.pc_boxes[0].pokemon[0].as_ref().context("lost boxed partner")?;
    assert_eq!(boxed.moves[0].current_pp, 0);
    assert_eq!(boxed.moves.iter().filter(|m| m.name == "FURY_ATTACK").count(), 1);
    assert!(!boxed.moves.iter().any(|m| m.name == "CURD_CRUNCH"));
    assert!(!restore_owned_moves(data, &mut state));
    Ok(())
}

fn check_effect(data: &GameDataSet, lesson: &Lesson) -> Result<()> {
    let learner = &lesson.learners[0];
    let mut player = data.create_pokemon(&learner.runtime_name, learner.level, Dv::default())?;
    let slot = player.moves.len() - 1;
    let battle = &lesson.battle;
    let effect = battle.effect.as_str();
    // The flinch move needs a slower foe. The priority moves need a faster one.
    let level = if effect == "FLINCH_HIT" { 42 } else { 100 };
    let mut foe = data.create_pokemon("RIMEGUARD", level, Dv::default())?;
    foe.moves = vec![LearnedMove {
        name: "SPLASH".into(),
        current_pp: data.moves["SPLASH"].pp,
        pp_ups: 0,
    }];
    match effect {
        "HEAL" | "LEECH_HIT" => player.hp = 1,
        "HEAL_BELL" => player.status = Some("POISON".into()),
        "THIEF" => foe.item = Some("TWISTEDSPOON".into()),
        "ALWAYS_HIT" => {
            player.stat_boosts.insert(Stat::Accuracy, -6);
            foe.stat_boosts.insert(Stat::Evasion, 6);
        }
        _ => {}
    }
    let mut initial = BattleCombatState::new(player, foe);
    if effect == "RAPID_SPIN" {
        initial.player_spikes = true;
        initial.player_leech_seed_source = Some(BattleSide::Enemy);
    }
    if effect == "HEAL_BELL" {
        let mut reserve = data.create_pokemon("POUCHID", 10, Dv::default())?;
        reserve.status = Some("BURN".into());
        initial.player_party.push(reserve);
    }
    if effect == "PRIORITY_HIT" {
        assert!(initial.enemy_loaded_stats.speed > initial.player_loaded_stats.speed);
    }
    let mut rolls = Random::new(93);
    for _ in 0..64 {
        let outcome = data.resolve_battle_turn_with_items(
            initial.clone(),
            BattleTurnInput {
                player: BattleAction::Move { slot },
                enemy: BattleAction::Move { slot: 0 },
            },
            &mut rolls,
        )?;
        assert_eq!(outcome.state.player.moves[slot].current_pp, battle.pp - 1);
        let damaged = outcome.state.enemy.hp < initial.enemy.hp;
        if damaged == (battle.power > 0) && effect_occurred(battle, &outcome) {
            return Ok(());
        }
    }
    anyhow::bail!("missing battle effect {effect}")
}

fn effect_occurred(battle: &Move, outcome: &BattleTurnOutcome) -> bool {
    let state = &outcome.state;
    let user = &state.player;
    let foe = &state.enemy;
    if let (Some(stat), Some(amount)) = (battle.stat, battle.amount) {
        let target = if amount < 0 { foe } else { user };
        return target.stat_boosts.get(&stat) == Some(&amount);
    }
    match battle.effect.as_str() {
        "RECOIL_HIT" => user.hp < user.max_hp,
        "REFLECT" => state.player_reflect_turns > 0,
        "SUNNY_DAY" => state.weather == Weather::Sun,
        "RAIN_DANCE" => state.weather == Weather::Rain,
        "SPIKES" => state.enemy_spikes,
        "SAFEGUARD" => state.player_safeguard_turns > 0,
        "SPECIAL_ATTACK_UP" => user.stat_boosts.get(&Stat::SpecialAttack) == Some(&1),
        "LEECH_HIT" | "HEAL" => user.hp > 1,
        "HEAL_BELL" => {
            user.status.is_none() && state.player_party.iter().all(|p| p.status.is_none())
        }
        "RAPID_SPIN" => !state.player_spikes && state.player_leech_seed_source.is_none(),
        "PRIORITY_HIT" => outcome.order.first() == Some(&BattleSide::Player),
        "FLINCH_HIT" => outcome
            .events
            .iter()
            .any(|event| matches!(event, BattleEvent::FlinchApplied { .. })),
        "BURN_HIT" => foe.status.as_deref() == Some("BURN"),
        "PARALYZE_HIT" => foe.status.as_deref() == Some("PARALYSIS"),
        "POISON_HIT" => foe.status.as_deref() == Some("POISON"),
        "CONFUSE_HIT" => foe.confusion_turns > 0,
        "TRAP_TARGET" => state.enemy_trap.is_some(),
        "THIEF" => foe.item.is_none() && user.item.as_deref() == Some("TWISTEDSPOON"),
        "DOUBLE_HIT" | "MULTI_HIT" => outcome.events.iter().any(|event| {
            matches!(event, BattleEvent::MultiHitCount { hits, .. } if
                (2..=5).contains(hits) && (battle.effect != "DOUBLE_HIT" || *hits == 2))
        }),
        "ALWAYS_HIT" => true,
        other => panic!("untested Lake Country effect {other}"),
    }
}
