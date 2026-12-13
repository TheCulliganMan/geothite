//! Isolated trainer sight and reward checks against a compiled Route 1.

use anyhow::{Context, Result, bail};
use crystal_core::battle::start::TrainerBattleStartStatus;
use crystal_core::models::Dv;
use crystal_core::systems::battle_rewards;
use crystal_core::world::session::object_tile_position_checked;

use crate::RuntimeMapTrainerInteractionOutcome;

#[test]
#[ignore = "requires an external campaign pack in MN_ROUTE_ONE_PACK"]
fn route_one_trainers_trigger_once_and_prepare_each_starter_for_rochester() -> Result<()> {
    let path = std::env::var_os("MN_ROUTE_ONE_PACK").context("MN_ROUTE_ONE_PACK")?;
    let pack = crate::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let route = &data.maps["MnR01C00R00"];
    let music = pack.audio_manifest.music.keys().cloned().collect();
    assert_eq!(route.trainer_scripts.len(), 15);

    // Each starter is the sole active recipient in its own reward calculation.
    let mut starters = [
        data.create_pokemon("POUCHID", 5, Dv::default())?,
        data.create_pokemon("KINDLIT", 5, Dv::default())?,
        data.create_pokemon("BIRCHIT", 5, Dv::default())?,
    ];
    let mut opponents = 0;
    for number in 1..=15 {
        let id = format!("MN_R01_T{number:02}");
        let flag = format!("EVENT_MN_R01_TRAINER_{number:02}");
        let actor = route
            .objects
            .iter()
            .find(|actor| actor.script == id)
            .with_context(|| format!("missing {id}"))?;
        assert_eq!(actor.radius, 1, "{id}");
        let facing = actor
            .sightline_direction_override
            .as_deref()
            .and_then(crate::script_movement_direction_for_verifier)
            .with_context(|| format!("missing explicit direction for {id}"))?;
        let tile = object_tile_position_checked(actor)
            .context("trainer position")?
            .moved(facing);
        let (mut state, session) =
            data.start_overworld_session_at_runtime_tile(&route.id, tile, &music)?;
        state.storage.party.pokemon[0] = Some(starters[0].clone());
        state.sync_party_from_storage();
        let sight = data
            .check_trainer_sight_after_step(&state, &session)?
            .with_context(|| format!("{id} missed {tile:?}"))?;
        assert_eq!(sight.script, id);
        let request = &route.trainer_scripts[&sight.script];
        let TrainerBattleStartStatus::Started(start) =
            data.trainer_battle_start(&state, request.clone())?
        else {
            bail!("{id} did not start");
        };
        assert_eq!(start.trainer_id, id);
        assert_eq!(start.event_flag, flag);
        assert!((1..=2).contains(&start.enemy_party.len()), "{id}");
        let happiness = data.level_up_happiness_context(&state)?;
        for mut enemy in start.enemy_party {
            assert!((2..=4).contains(&enemy.level), "{id}");
            enemy.hp = 0;
            for starter in &mut starters {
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
                    state.time.time_of_day,
                )?;
            }
            opponents += 1;
        }

        state.flags.set_event_flag(&flag, true)?;
        assert!(
            data.check_trainer_sight_after_step(&state, &session)?
                .is_none(),
            "{id} repeated"
        );
        let repeat =
            data.resolve_map_trainer_interaction(&mut state, &route.id, &route.id, &id, 0, false)?;
        assert!(
            matches!(repeat, RuntimeMapTrainerInteractionOutcome::AlreadyDefeated { callback } if callback == request.callback),
            "{id}"
        );
    }
    assert_eq!(opponents, 20);
    for starter in starters {
        assert_eq!(
            starter.level, 12,
            "{} at {} EXP",
            starter.species.id, starter.experience
        );
    }
    Ok(())
}
