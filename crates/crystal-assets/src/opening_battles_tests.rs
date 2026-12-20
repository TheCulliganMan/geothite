//! Build individual opponents directly from the release pack. No player saves.
use std::collections::BTreeSet;

use anyhow::{Context, Result};
use crystal_core::battle::start::{
    TrainerBattleRequest, TrainerBattleStartStatus, materialize_trainer_party,
};
use crystal_core::battle::turn::{BattleAction, BattleCombatState};
use crystal_core::models::Dv;
use crystal_core::random::BattleRandomSource;
use crystal_core::state::GameState;

use crate::GameDataSet;

struct Draw(u8);

impl BattleRandomSource for Draw {
    fn battle_random_byte(&mut self) -> u8 {
        self.0
    }
}

#[test]
#[ignore = "requires MN_FRIEND_PACK with the Halls campaign"]
fn opening_battles_scale_at_five_and_resume_prior_teams() -> Result<()> {
    let path = std::env::var_os("MN_FRIEND_PACK").context("external campaign pack")?;
    let pack = crate::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let mut state = GameState::reset_wram_for_new_game();
    let starter = data.create_pokemon("KINDLIT", 5, Dv::default())?;
    state.storage.party.pokemon[0] = Some(starter);
    state.sync_party_from_storage();
    for (id, levels) in [
        ("MN_REED_WINONA", &[3][..]),
        ("MN_R01_T01", &[2]),
        ("MN_R01_T02", &[3, 3]),
        ("MN_R01_T03", &[4]),
        ("MN_CAVE_DRIFTLESS_ROOKIE", &[4, 4]),
        ("MN_JOSIE_FARM_BIRCHIT", &[3, 5]),
        ("MN_JOSIE_FARM_KINDLIT", &[3, 5]),
        ("MN_JOSIE_FARM_POUCHID", &[3, 5]),
        ("MN_REED_ROCHESTER", &[5, 4]),
        ("MN_GYM_1_TRAINER_1", &[5, 3]),
        ("MN_GYM_1_TRAINER_2", &[5, 3]),
        ("MN_GYM_1", &[4, 6]),
        ("MN_R02_T01", &[6, 6]),
        ("MN_R02_T02", &[6]),
        ("MN_R02_T03", &[5, 6]),
    ] {
        let trainer = data.trainers.get(id).context("opening trainer")?;
        let request = TrainerBattleRequest::new(&trainer.trainer_class, id, "");
        let TrainerBattleStartStatus::Started(battle) =
            data.trainer_battle_start(&state, request)?
        else {
            anyhow::bail!("unexpected victory flag for {id}");
        };
        let team = &battle.enemy_party;
        assert_eq!(
            team.iter().map(|p| p.level).collect::<Vec<_>>(),
            levels,
            "{id}"
        );
        for (member, authored) in team.iter().zip(&trainer.party) {
            assert_eq!(member.species.id, authored.species, "{id}");
            assert!(
                member
                    .moves
                    .iter()
                    .any(|m| data.moves[&m.name].power > 1 && m.current_pp > 0),
                "no attack for {id}: {}",
                authored.species
            );
            for learned in &member.moves {
                assert_eq!(learned.current_pp, data.moves[&learned.name].pp, "{id}");
            }
        }
        let previous = materialize_trainer_party(
            trainer,
            &data.pokemon,
            &data.learnsets,
            &data.moves,
            &data.growth_rates,
        )?;
        for party in [team, &previous] {
            data.validate_saved_trainer_enemy_party_for_player(
                trainer,
                party,
                &party[0],
                "",
                &state.storage.party,
            )?;
        }
        let mut forged = team.clone();
        forged[0].level = 99;
        assert!(
            data.validate_saved_trainer_enemy_party_for_player(
                trainer,
                &forged,
                &forged[0],
                "",
                &state.storage.party
            )
            .is_err()
        );
    }
    assert!(data.opening_battle("MN_GYM_2").is_some());
    assert!(data.opening_battle("MN_GYM_3").is_none());
    assert!(data.opening_battle("MN_REED_BOUNDARY").is_none());
    check_move_choices(data)?;
    Ok(())
}

fn check_move_choices(data: &GameDataSet) -> Result<()> {
    let trainer = data.trainers.get("MN_R01_T03").context("Pat")?;
    let mut combat = BattleCombatState::new(
        data.create_pokemon("BIRCHIT", 5, Dv::default())?,
        data.create_pokemon(&trainer.party[0].species, 4, Dv::default())?,
    );
    combat.enemy.moves = trainer.party[0].moves[..2].to_vec();
    for (draw, slot) in [(0, 0), (255, 1)] {
        let chosen = data.select_trainer_enemy_move_for_battle(
            &combat,
            &trainer.trainer_id,
            &trainer.trainer_class,
            trainer.ai_move_flags,
            &mut Draw(draw),
        )?;
        assert_eq!(chosen.slot, slot);
        assert_eq!(
            data.select_wild_enemy_move_for_battle(&combat, "BATTLETYPE_NORMAL", &mut Draw(draw))?
                .slot,
            slot
        );
        assert_eq!(
            data.select_trainer_post_order_action_for_class(
                &combat,
                &trainer.trainer_id,
                &trainer.trainer_class,
                "BATTLETYPE_NORMAL",
                trainer.ai_item_switch_flags,
                &mut BTreeSet::new(),
                slot,
                &mut Draw(draw)
            )?,
            BattleAction::Move { slot }
        );
    }
    combat.enemy.moves[0].current_pp = 0;
    assert_eq!(data.practice_move(&combat, &mut Draw(0)).slot, 1);
    Ok(())
}

#[test]
#[ignore = "requires MN_FRIEND_PACK with the Headwaters campaign"]
fn campaign_teams_resume_both_recorded_curves() -> Result<()> {
    let path = std::env::var_os("MN_FRIEND_PACK").context("external campaign pack")?;
    let pack = crate::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let mut state = GameState::reset_wram_for_new_game();
    for (id, species, level, ace) in [
        ("MN_JOSIE_PRAIRIE_BIRCHIT", "KINDLIT", 9, 7),
        ("MN_JOSIE_PRAIRIE_KINDLIT", "POUCHID", 7, 7),
        ("MN_JOSIE_PRAIRIE_POUCHID", "BIRCHIT", 5, 5),
        ("MN_GYM_2", "KINDLIT", 11, 12),
        ("MN_GYM_4_WORKSHOP", "RIMEPELT", 23, 24),
        ("MN_JOSIE_LAKE_BIRCHIT", "RIMEPELT", 24, 24),
        ("MN_JOSIE_HARBOR_BIRCHIT", "BOREALYNX", 38, 36),
        ("MN_JOSIE_LEAGUE_BIRCHIT", "BOREALYNX", 43, 43),
        ("MN_HALDEN_FIRST", "BOREALYNX", 48, 49),
        ("MN_CHAMPION", "BOREALYNX", 49, 50),
    ] {
        let trainer = data.trainers.get(id).context("campaign trainer")?;
        let mut solo = None;
        for extra in [false, true] {
            state.storage.party.pokemon[0] =
                Some(data.create_pokemon(species, level, Dv::default())?);
            state.storage.party.pokemon[1] = extra
                .then(|| data.create_pokemon("NIBBIN", 3, Dv::default()))
                .transpose()?;
            state.sync_party_from_storage();
            let request = TrainerBattleRequest::new(&trainer.trainer_class, id, "");
            let TrainerBattleStartStatus::Started(battle) =
                data.trainer_battle_start(&state, request)?
            else {
                anyhow::bail!("unexpected defeat flag for {id}");
            };
            let team = battle.enemy_party;
            assert_eq!(team.iter().map(|p| p.level).max(), Some(ace), "{id}");
            if let Some(starter) = id.strip_prefix("MN_JOSIE_PRAIRIE_") {
                assert_eq!(team.len(), 2);
                assert_eq!(team[0].species.id, "TAPDUCK");
                assert_eq!(team[1].species.id, starter);
            }
            if let Some(first) = &solo {
                assert_eq!(first, &team, "weak catch changed {id}");
            }

            let party = &mut state.storage.party;
            let mut previous = trainer.clone();
            if id.starts_with("MN_JOSIE_") {
                data.adapt_friend_team(&mut previous, party)?;
            }
            let prior = materialize_trainer_party(
                &previous,
                &data.pokemon,
                &data.learnsets,
                &data.moves,
                &data.growth_rates,
            )?;
            party.pokemon[0].as_mut().context("starter")?.level += 1;
            for saved in [&team, &prior] {
                data.validate_saved_trainer_enemy_party_for_player(
                    trainer, saved, &saved[0], "", party,
                )?;
            }
            solo = Some(team);
        }
    }
    Ok(())
}
