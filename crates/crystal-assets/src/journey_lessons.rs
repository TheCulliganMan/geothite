//! A level reduction on the first journey can cross a natural lesson.
//! Preserve taught coverage, boss demonstrations and the compiled roster.

use crystal_core::models::{Pokemon, Trainer};

use crate::GameDataSet;

fn ordinary(id: &str) -> bool {
    id.strip_prefix("MN_R").is_some_and(|route| {
        route.starts_with(|c: char| c.is_ascii_digit()) && route.contains("_T")
    }) || (id.starts_with("MN_GYM_") && id.contains("_TRAINER_"))
        || id.starts_with("MN_ICE_HQ_")
        || id.starts_with("MN_LODE_ARC_")
        || id.starts_with("MN_ICE_ARC_")
        || matches!(
            id,
            "MN_ICE_CARGO_GUARD" | "MN_ICE_RELAY_GUARD" | "MN_LODE_COURIER"
        )
}

pub(crate) fn adjust(data: &GameDataSet, authored: &Trainer, team: &mut Trainer) {
    if !ordinary(&team.trainer_id) {
        return;
    }
    for (old, slot) in authored.party.iter().zip(&mut team.party) {
        if slot.level >= old.level || old.species != slot.species {
            continue;
        }
        let Some(lessons) = data.learnsets.get(&slot.species) else {
            continue;
        };
        // Preserve explicit teaching (including machines known before the
        // natural lesson), new story overrides, and any earlier repeat.
        for i in (0..slot.moves.len()).rev() {
            let name = &slot.moves[i].name;
            if !old.moves.iter().any(|m| &m.name == name)
                || !lessons
                    .iter()
                    .find(|row| &row.1 == name)
                    .is_some_and(|row| slot.level < row.0 && row.0 <= old.level)
            {
                continue;
            }
            let Some(later) = data.moves.get(name) else {
                continue;
            };
            // Prefer the same role, e.g. Absorb before Mega Drain. Never
            // substitute a fixed-damage trick or a multi-hit surprise.
            let earlier = lessons
                .iter()
                .filter(|row| row.0 <= slot.level && !slot.moves.iter().any(|m| m.name == row.1))
                .filter_map(|row| data.moves.get(&row.1))
                .filter(|m| {
                    m.move_type == later.move_type
                        && m.power > 1
                        && ((m.power <= later.power
                            && (m.effect == later.effect || m.effect == "NORMAL_HIT"))
                            || matches!(
                                (name.as_str(), m.name.as_str()),
                                (
                                    "IRON_HEAD" | "IRON_TAIL" | "RAIL_SPIKE" | "IRON_RANGE",
                                    "METAL_CLAW"
                                ) | ("X_SCISSOR", "LEECH_LIFE" | "NEEDLE_SIP")
                                    | ("ICE_SHARD" | "ICY_WIND", "POWDER_SNOW")
                                    | ("CRUNCH", "BITE")
                            ))
                })
                .max_by_key(|m| (m.effect == later.effect, m.power));
            if let Some(m) = earlier {
                slot.moves[i].name.clone_from(&m.name);
                slot.moves[i].current_pp = m.pp;
                slot.moves[i].pp_ups = 0;
            } else if slot.moves.iter().enumerate().any(|(j, m)| {
                j != i
                    && data
                        .moves
                        .get(&m.name)
                        .is_some_and(|attack| attack.power > 1)
            }) {
                slot.moves.remove(i);
            }
        }
    }
}

pub(crate) fn resume(
    data: &GameDataSet,
    authored: &Trainer,
    team: &mut Trainer,
    saved: &[Pokemon],
) {
    // Pick one complete version before the caller's normal identity check.
    // Never copy a move out of the save or accept mixed old/new slots.
    if team.party.iter().zip(saved).any(|(old, mon)| {
        old.moves
            .iter()
            .map(|m| &m.name)
            .ne(mon.moves.iter().map(|m| &m.name))
    }) {
        adjust(data, authored, team);
    }
}

#[test]
#[ignore = "requires Headwaters in MN_FRIEND_PACK"]
fn downscaled_lessons_preserve_both_save_rosters() -> anyhow::Result<()> {
    use anyhow::Context;
    use crystal_core::battle::start::{
        TrainerBattleRequest, TrainerBattleStartStatus, materialize_trainer_party,
    };
    use crystal_core::models::Dv;
    use crystal_core::state::GameState;

    let path = std::env::var_os("MN_FRIEND_PACK").context("Headwaters pack")?;
    let pack = crate::read_verified_compiled_game_pack(path)?;
    let mut data = pack.into_parts().1;
    crate::lakecountry_lessons::apply(&mut data);
    let mut state = GameState::reset_wram_for_new_game();
    let mut checked = 0;
    let mut changed = 0;
    for (id, trainer) in &data.trainers.trainers {
        if !ordinary(id) {
            continue;
        }
        let levels = match id.as_str() {
            "MN_GYM_1_TRAINER_1" => 5..=6,
            "MN_GYM_1_TRAINER_2" => 5..=7,
            "MN_GYM_2_TRAINER_1" => 8..=11,
            "MN_GYM_2_TRAINER_2" => 9..=12,
            _ if id.starts_with("MN_R02_") => 5..=8,
            _ if id.starts_with("MN_R03_") => 9..=11,
            _ if data.journey_team(id).is_some() => 5..=5,
            _ => continue,
        };
        for level in levels {
            state.storage.party.pokemon[0] =
                Some(data.create_pokemon("KINDLIT", level, Dv::default())?);
            state.sync_party_from_storage();
            let party = &state.storage.party;
            let old = if let Some(journey) = data.journey_team(id) {
                journey.prepare(&data, trainer)?
            } else {
                let lesson = data.opening_battle(id).context("opening lesson")?;
                let mut previous = trainer.clone();
                lesson.prepare(&data, &mut previous, lesson.ace(party))?;
                previous
            };
            let before = materialize_trainer_party(
                &old,
                &data.pokemon,
                &data.learnsets,
                &data.moves,
                &data.growth_rates,
            )?;
            let request = TrainerBattleRequest::new(&trainer.trainer_class, id, "");
            let TrainerBattleStartStatus::Started(battle) =
                data.trainer_battle_start(&state, request)?
            else {
                anyhow::bail!("unexpected trainer result for {id}");
            };
            let after = &battle.enemy_party;
            for roster in [&before, after] {
                data.validate_saved_trainer_enemy_party_for_player(
                    trainer, roster, &roster[0], "", party,
                )?;
            }
            checked += 1;
            changed += usize::from(before != *after);
            for (mon, original) in after.iter().zip(&trainer.party) {
                let species = &mon.species.id;
                assert!(
                    mon.moves.len() >= 2 && mon.moves.iter().any(|m| data.moves[&m.name].power > 1),
                    "{id} {species} lacks a usable set"
                );
                for m in &mon.moves {
                    assert_eq!(m.current_pp, data.moves[&m.name].pp);
                    if let Some(row) = data.learnsets[species].iter().find(|row| row.1 == m.name) {
                        assert!(
                            row.0 <= mon.level || row.0 > original.level,
                            "{id} {species} {}",
                            m.name
                        );
                    }
                }
                if matches!(
                    (id.as_str(), species.as_str()),
                    ("MN_R09_T06", "TAPACITOR") | ("MN_GYM_7_TRAINER_1", "BURROOT")
                ) {
                    assert!(mon.moves.iter().any(|m| m.name == "MEGA_DRAIN"));
                }
            }
        }
    }
    eprintln!("checked {checked} team variants, {changed} adjusted");
    assert!(checked > 100 && changed > 0);
    Ok(())
}
