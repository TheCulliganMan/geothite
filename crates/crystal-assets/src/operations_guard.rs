//! Reconcile the old Headwaters Operations guard before level scaling.
use anyhow::{Context, Result};
use crystal_core::models::{LearnedMove, Trainer};

use crate::GameDataSet;

pub(crate) const ID: &str = "MN_ICE_HQ_OPERATIONS_GUARD";

pub(crate) fn replacement(data: &GameDataSet, trainer: &Trainer) -> Result<Option<Trainer>> {
    if trainer.trainer_id != ID || !data.pokemon.contains_key("HATCHIT") {
        return Ok(None);
    }
    let [first, second] = trainer.party.as_slice() else {
        return Ok(None);
    };
    if first.species != "CINDORE" || second.species != "PIPULSE" || second.level != 20 {
        return Ok(None);
    }
    // The same four moves are legal at the journey's level 13 and at the
    // authored level 20. Normal rematch progression can replace them later.
    let mut team = trainer.clone();
    let slot = &mut team.party[1];
    slot.species = "HATCHIT".into();
    slot.moves.clear();
    for name in ["METAL_CLAW", "CUT", "FOCUS_ENERGY", "LEER"] {
        slot.moves.push(LearnedMove {
            name: name.into(),
            current_pp: data.moves.get(name).context("missing Hatchit lesson")?.pp,
            pp_ups: 0,
        });
    }
    Ok(Some(team))
}

#[test]
#[ignore = "requires MN_FRIEND_PACK"]
fn operations_guard_only_replaces_pipulse() -> Result<()> {
    use crystal_core::battle::start::{
        TrainerBattleRequest, TrainerBattleStartStatus, materialize_trainer_party,
    };
    use crystal_core::models::Dv;
    use crystal_core::state::GameState;

    let pack = crate::read_verified_compiled_game_pack(std::env::var("MN_FRIEND_PACK")?)?;
    let mut data = pack.into_parts().1;
    let mut outside = Vec::new();
    let mut changed = Vec::new();
    for (id, t) in &data.trainers.trainers {
        if replacement(&data, t)?.is_some() {
            changed.push(id.as_str());
        } else if t.party.iter().any(|p| p.species == "PIPULSE") {
            outside.push(id.as_str());
        }
    }
    assert_eq!(changed, [ID]);
    assert_eq!(
        outside,
        ["MN_GYM_3", "MN_GYM_3_TRAINER_2", "MN_MP_CLUB_RIVET"]
    );
    let mut state = GameState::reset_wram_for_new_game();
    for (scaled, level, expected) in [
        (false, 13, "HATCHIT"),
        (true, 20, "HATCHIT"),
        (true, 31, "HATCHIT"),
        (true, 32, "DOUBLEHEX"),
    ] {
        data.minnesota_trainer_scaling = scaled;
        let original = &data.trainers.trainers[ID];
        state.storage.party.pokemon[0] =
            Some(data.create_pokemon("BIRCHIT", level, Dv::default())?);
        state.sync_party_from_storage();
        let old = if scaled {
            data.rematch_trainer_at_ace(original, level)?
        } else {
            let mut team = data
                .journey_team(ID)
                .context("journey")?
                .prepare(&data, original)?;
            crate::journey_lessons::adjust(&data, original, &mut team);
            team
        };
        let before = materialize_trainer_party(
            &old,
            &data.pokemon,
            &data.learnsets,
            &data.moves,
            &data.growth_rates,
        )?;
        let request = TrainerBattleRequest::new(&original.trainer_class, ID, "");
        let TrainerBattleStartStatus::Started(battle) =
            data.trainer_battle_start(&state, request)?
        else {
            anyhow::bail!("missing guard")
        };
        let after = &battle.enemy_party;
        assert_eq!(after.len(), 2);
        assert_eq!(before[0], after[0]);
        assert_eq!(before[1].level, after[1].level);
        assert_eq!(after[1].level, level);
        assert_eq!(after[1].species.id, expected);
        for party in [&before, after] {
            data.validate_saved_trainer_enemy_party_for_script(original, party, &party[0], "")?;
        }
        if level == 13 {
            for m in &after[1].moves {
                assert!(
                    data.learnsets[expected]
                        .iter()
                        .any(|entry| entry.1 == m.name && entry.0 <= level)
                );
            }
        }
        eprintln!(
            "{ID} level {level} {} -> {expected} {:?}",
            before[1].species.id, after[1].moves
        );
    }
    Ok(())
}
