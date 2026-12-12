//! Exercise the real lessons, reminder and battle engine with fresh regional opponents.

use std::env;

use anyhow::{Context, Result};
use crystal_core::battle::turn::{
    BattleAction, BattleCombatState, BattleSide, BattleTurnInput, BattleTurnOutcome,
};
use crystal_core::models::{Dv, LearnedMove, Stat};
use crystal_core::random::BattleRandomSource;
use crystal_core::systems::move_reminder;

use super::signatures;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{GameDataSet, ModpackAudioKind, minnesota_signature_animations};

#[test]
fn lessons_are_exclusive_to_active_species() -> Result<()> {
    let roster = RegionalRoster::current()?;
    for entry in signatures()? {
        let [learner] = entry.learners;
        assert!(roster.allowed.contains(&learner.runtime_name));
        assert!((30..=50).contains(&learner.level));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_LAKELIGHT_PACK and its CRYSTAL_LAKELIGHT_PARENT"]
fn lakelight_keeps_prior_audio_and_binds_real_lessons() -> Result<()> {
    let parent = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKELIGHT_PARENT")?)?;
    let pack = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKELIGHT_PACK")?)?;
    let data = pack.data();
    let previous = parent.data();
    assert_eq!(data.moves.len(), 291);
    assert_eq!(data.audio.len(), previous.audio.len() + 24);
    for asset in &previous.audio {
        assert!(data.audio.contains(asset), "changed {}", asset.id);
    }
    for (id, mov) in &previous.moves {
        assert_eq!(data.moves.get(id), Some(mov), "changed {id}");
    }
    for (id, species) in &previous.pokemon {
        if species.int_id <= 251 {
            assert_eq!(data.pokemon.get(id), Some(species));
            assert_eq!(data.learnsets.get(id), previous.learnsets.get(id));
        }
    }
    for signature in signatures()? {
        let id = &signature.id;
        let [learner] = signature.learners;
        let name = &learner.runtime_name;
        let level = learner.level;
        assert_eq!(data.moves[id], signature.battle);
        assert_eq!(data.type_categories.moves[id], signature.category);
        let index = usize::from(signature.battle.source_index);
        assert_eq!(data.move_names[index - 1], signature.display_name);
        let label = minnesota_signature_animations::animation_label(id);
        assert_eq!(data.battle_animation_table[index], label);
        let script = &data.battle_animations[&label];
        for suffix in ["CAST", "HIT"] {
            let cue = format!("SFX_MN_{id}_{suffix}");
            assert!(script.contains(&format!("anim_sound 0, 1, {cue}")));
            assert!(
                data.audio
                    .iter()
                    .any(|a| a.id == cue && a.kind == ModpackAudioKind::SoundEffect)
            );
        }
        let owners: Vec<_> = data
            .learnsets
            .iter()
            .filter(|(_, moves)| moves.iter().any(|m| m.1 == *id))
            .map(|(actor, _)| actor)
            .collect();
        assert_eq!(owners, [name]);
        let before = data.create_pokemon(name, level - 1, Dv::default())?;
        assert!(!before.moves.iter().any(|m| m.name == *id));
        assert!(!move_reminder::relearnable_moves(&data.learnsets, &before)?.contains(id));
        let mut actor = data.create_pokemon(name, level, Dv::default())?;
        let slot = actor
            .moves
            .iter()
            .position(|m| m.name == *id)
            .context("lesson missing at level")?;
        assert_eq!(actor.moves[slot].current_pp, signature.battle.pp);
        assert!(!move_reminder::relearnable_moves(&data.learnsets, &actor)?.contains(id));
        actor.moves.remove(slot);
        assert!(move_reminder::relearnable_moves(&data.learnsets, &actor)?.contains(id));
        check_turns(data, name, level, id)?;
    }
    Ok(())
}

struct Rolls(u32);

impl BattleRandomSource for Rolls {
    fn battle_random_byte(&mut self) -> u8 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 24) as u8
    }
}

fn check_turns(data: &GameDataSet, name: &str, level: u8, id: &str) -> Result<()> {
    let mut player = data.create_pokemon(name, level, Dv::default())?;
    let slot = player
        .moves
        .iter()
        .position(|m| m.name == id)
        .context("known move")?;
    let pp = player.moves[slot].current_pp;
    // Give the priority test a faster opponent, even with Greytag's high base Speed.
    let opponent = if id == "GREY_TAG" {
        "GREYTAG"
    } else {
        "RIMEGUARD"
    };
    let mut enemy = data.create_pokemon(opponent, 100, Dv::default())?;
    enemy.moves = vec![LearnedMove {
        name: "SPLASH".into(),
        current_pp: data.moves["SPLASH"].pp,
        pp_ups: 0,
    }];
    if id == "PAW_TRAIL" {
        player.stat_boosts.insert(Stat::Accuracy, -6);
        enemy.stat_boosts.insert(Stat::Evasion, 6);
    }
    let initial = BattleCombatState::new(player, enemy);
    if id == "GREY_TAG" {
        assert!(initial.player_loaded_stats.speed < initial.enemy_loaded_stats.speed);
    }
    let mut rolls = Rolls(712);
    let mut witnessed = false;
    for _ in 0..48 {
        let outcome = data.resolve_battle_turn_with_items(
            initial.clone(),
            BattleTurnInput {
                player: BattleAction::Move { slot },
                enemy: BattleAction::Move { slot: 0 },
            },
            &mut rolls,
        )?;
        assert_eq!(outcome.state.player.moves[slot].current_pp, pp - 1, "{id}");
        let damaged = outcome.state.enemy.hp < initial.enemy.hp;
        if id == "PAW_TRAIL" {
            assert!(damaged, "Paw Trail missed through evasion");
        }
        witnessed |= damaged && effect_occurred(id, &outcome);
    }
    assert!(
        witnessed,
        "{id} failed to deal damage with its advertised effect"
    );
    Ok(())
}

fn effect_occurred(id: &str, outcome: &BattleTurnOutcome) -> bool {
    let state = &outcome.state;
    let foe = &state.enemy;
    match id {
        "HIVE_RIVET" => state.player.stat_boosts[&Stat::Defense] == 1,
        "SAP_FLARE" => foe.status.as_deref() == Some("BURN"),
        "BANK_SHOT" => foe.stat_boosts[&Stat::Defense] == -1,
        "POLE_STAR" => foe.status.as_deref() == Some("PARALYSIS"),
        "LOON_ECHO" => foe.confusion_turns > 0,
        "GREY_TAG" => outcome.order.first() == Some(&BattleSide::Player),
        "HERD_ROLL" => state.player.hp < state.player.max_hp,
        "BOG_CHORD" => foe.stat_boosts[&Stat::SpecialAttack] == -1,
        "TILE_VEIL" => foe.stat_boosts[&Stat::Accuracy] == -1,
        "RUNE_STOMP" => foe.stat_boosts[&Stat::Speed] == -1,
        "PATINA_FANG" => foe.status.as_deref() == Some("POISON"),
        "PAW_TRAIL" => true,
        _ => panic!("missing effect check for {id}"),
    }
}
