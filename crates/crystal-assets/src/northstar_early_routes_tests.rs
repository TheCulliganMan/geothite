//! Compiled sight, victory and solo reward fixtures for the first four routes.

use anyhow::{Context, Result, bail};
use crystal_core::battle::start::{self, TrainerBattleStartStatus};
use crystal_core::models::{Dv, Pokemon};
use crystal_core::random::ReplayDivider;
use crystal_core::state::{BattleMemory, GameState};
use crystal_core::systems::battle_rewards::{self, BattleLevelUpHappinessContext};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::session::object_tile_position_checked;

use crate::{GameDataSet, MapModule, RuntimeMapTrainerInteractionOutcome};

#[test]
#[ignore = "requires an external campaign pack in MN_EARLY_ROUTES_PACK"]
fn early_route_trainers_trigger_once_and_prepare_each_starter_for_four_gyms() -> Result<()> {
    let path = std::env::var_os("MN_EARLY_ROUTES_PACK").context("MN_EARLY_ROUTES_PACK")?;
    let pack = crate::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let mut starters = [
        data.create_pokemon("POUCHID", 5, Dv::default())?,
        data.create_pokemon("KINDLIT", 5, Dv::default())?,
        data.create_pokemon("BIRCHIT", 5, Dv::default())?,
    ];
    for (route, count, levels, arrival, gym) in [
        (1, 15, 2..=4, 12, "MnRochesterGym"),
        (2, 15, 6..=8, 17, "MnMankatoGym"),
        (3, 16, 9..=12, 22, "MnMinneapolisGym"),
        (4, 14, 13..=16, 26, "MnStPaulGym"),
    ] {
        let prefix = format!("MnR{route:02}C00R");
        let rooms: Vec<_> = data
            .maps
            .values()
            .filter(|room| room.id.starts_with(&prefix))
            .collect();
        assert_eq!(
            rooms
                .iter()
                .map(|room| room.trainer_scripts.len())
                .sum::<usize>(),
            count
        );
        for number in 1..=count {
            let id = format!("MN_R{route:02}_T{number:02}");
            let flag = format!("EVENT_MN_R{route:02}_TRAINER_{number:02}");
            let room = rooms
                .iter()
                .find(|room| room.trainer_scripts.contains_key(&id))
                .with_context(|| format!("missing {id}"))?;
            let enemies = check_encounter(data, room, &id, &flag, &starters[0])?;
            assert!((1..=2).contains(&enemies.len()), "{id}");
            assert!(
                enemies.iter().all(|enemy| levels.contains(&enemy.level)),
                "{id}"
            );
            reward_starters(data, &room.id, &mut starters, enemies)?;
        }
        for starter in &starters {
            assert_eq!(
                starter.level, arrival,
                "{} before {gym} at {} EXP",
                starter.species.id, starter.experience
            );
        }

        // Only the two aides and the first badge match count for the next route.
        // No wild encounters, rival battles, rematches or bonus items contribute.
        if route < 4 {
            for suffix in ["_TRAINER_1", "_TRAINER_2", ""] {
                let id = format!("MN_GYM_{route}{suffix}");
                let trainer = data
                    .trainers
                    .get(&id)
                    .with_context(|| format!("missing {id}"))?;
                let enemies = start::materialize_trainer_party(
                    trainer,
                    &data.pokemon,
                    &data.learnsets,
                    &data.moves,
                    &data.growth_rates,
                )?;
                reward_starters(data, gym, &mut starters, enemies)?;
            }
        }
    }
    Ok(())
}

fn check_encounter(
    data: &GameDataSet,
    room: &MapModule,
    id: &str,
    flag: &str,
    lead: &Pokemon,
) -> Result<Vec<Pokemon>> {
    let actor = room
        .objects
        .iter()
        .find(|actor| actor.script == id)
        .with_context(|| format!("missing {id}"))?;
    assert_eq!(actor.radius, if id == "MN_R03_T07" { 2 } else { 1 }, "{id}");
    let facing = actor
        .sightline_direction_override
        .as_deref()
        .and_then(crate::script_movement_direction_for_verifier)
        .with_context(|| format!("missing explicit direction for {id}"))?;
    let mut state = GameState::reset_wram_for_new_game();
    state.storage.party.pokemon[0] = Some(lead.clone());
    state.sync_party_from_storage();

    // Probe every sight tile independently, awarding the encounter only once.
    let map = room.id.as_str();
    let mut tile = object_tile_position_checked(actor).context("trainer position")?;
    let mut approaches = Vec::new();
    for _ in 0..actor.radius {
        tile = tile.moved(facing);
        let session = data.overworld_session(map, tile, 0)?;
        let sight = data
            .check_trainer_sight_after_step(&state, &session)?
            .with_context(|| format!("{id} missed {tile:?}"))?;
        assert_eq!(sight.script, id);
        approaches.push(session);
    }
    let interaction = data.resolve_map_trainer_interaction(&mut state, map, map, id, 0, false)?;
    let RuntimeMapTrainerInteractionOutcome::BattleStarted(TrainerBattleStartStatus::Started(
        battle,
    )) = interaction
    else {
        bail!("{id} failed to start");
    };
    assert_eq!(battle.trainer_id, id);
    assert_eq!(battle.event_flag, flag);
    assert_eq!(battle.callback, format!("{id}After"));
    assert!(room.scripts.contains_key(&battle.callback), "{id}");

    // Resolve fixture knockouts directly to test the real victory flag and callback.
    for (slot, enemy) in battle.enemy_party.iter().enumerate() {
        let BattleMemory::Trainer { enemy_pokemon, .. } = &mut state.battle else {
            bail!("{id} missing opponent {slot}");
        };
        assert_eq!(enemy_pokemon.species.id, enemy.species.id);
        enemy_pokemon.hp = 0;
        assert_eq!(
            start::claim_active_trainer_battle_reward_index(&mut state)?,
            slot
        );
        let result = start::advance_active_trainer_battle(&mut state)?;
        assert_eq!(
            result.trainer_defeated,
            slot + 1 == battle.enemy_party.len()
        );
    }
    data.complete_scripted_trainer_battle(
        &mut state,
        map,
        map,
        id,
        0,
        true,
        false,
        &mut ReplayDivider::new([1; 64]),
    )?;
    assert!(state.flags.is_event_flag_set(flag)?, "{id}");
    for session in approaches {
        assert!(
            data.check_trainer_sight_after_step(&state, &session)?
                .is_none(),
            "{id} repeated"
        );
    }
    let repeat = data.resolve_map_trainer_interaction(&mut state, map, map, id, 0, false)?;
    assert!(
        matches!(repeat, RuntimeMapTrainerInteractionOutcome::AlreadyDefeated { callback } if callback == battle.callback),
        "{id}"
    );
    Ok(battle.enemy_party)
}

fn reward_starters(
    data: &GameDataSet,
    map: &str,
    starters: &mut [Pokemon],
    enemies: Vec<Pokemon>,
) -> Result<()> {
    let happiness = BattleLevelUpHappinessContext {
        current_landmark: u8::try_from(data.pokegear_landmark_for_map(map)?.id)?,
        gain_level: data.happiness_change("HAPPINESS_GAINLEVEL")?,
        gain_level_at_home: data.happiness_change("HAPPINESS_GAINLEVELATHOME")?,
    };
    for mut enemy in enemies {
        enemy.hp = 0;
        for starter in starters.iter_mut() {
            battle_rewards::apply_trainer_battle_rewards(
                &data.battle_reward_rules,
                starter,
                &enemy,
                &data.pokemon,
                &data.moves,
                &data.learnsets,
                &data.growth_rates,
                &data.evolutions,
                happiness,
                TimeOfDay::Day,
            )?;
        }
    }
    Ok(())
}
