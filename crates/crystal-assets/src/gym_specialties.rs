//! Correct the shipped Northstar teams at battle creation. The compiled
//! trainer remains available for battles already in progress at upgrade.
use crate::GameDataSet;
use anyhow::{Context, Result};
use crystal_core::models::{LearnedMove, Trainer};

struct Partner {
    old: &'static str,
    new: &'static str,
    moves: &'static [&'static str],
}

fn partners(data: &GameDataSet, id: &str) -> &'static [Partner] {
    if !data.competitive_battles || data.minnesota_trainer_scaling || data.trainer_rematches {
        return &[];
    }
    match id {
        // Native by level seven, below Torven's minimum second slot (nine).
        "MN_GYM_2" => &[Partner {
            old: "BURRBUD",
            new: "TRAILPUP",
            moves: &["MUD_SLAP", "TAIL_WHIP", "TACKLE"],
        }],
        "MN_GYM_1_REMATCH" => &[Partner {
            old: "CROOKVEIL",
            new: "CASTANAKE",
            moves: &["CRUNCH", "HEADBUTT", "SLAM", "SCREECH"],
        }],
        "MN_GYM_2_REMATCH" => &[
            Partner {
                old: "CASTOROAR",
                new: "TALURSA",
                moves: &["ROCK_SLIDE", "DRIFTLESS", "CRUNCH", "PROTECT"],
            },
            Partner {
                old: "FORTIGARD",
                new: "TACTUNNEL",
                moves: &["DRIFTLESS", "PSYCHIC_M", "DEFENSE_CURL", "SLASH"],
            },
        ],
        "MN_GYM_6_REMATCH" => &[Partner {
            old: "PADDARRAY",
            new: "REVERLOON",
            moves: &["SURF", "LOON_ECHO", "ICY_WIND", "RAIN_DANCE"],
        }],
        "MN_GYM_7_REMATCH" => &[Partner {
            old: "PARAFLOSS",
            new: "CIDERMAW",
            moves: &["SLUDGE_BOMB", "GIGA_DRAIN", "POISONPOWDER", "SWEET_SCENT"],
        }],
        _ => &[],
    }
}

pub(crate) fn applies(data: &GameDataSet, id: &str) -> bool {
    !partners(data, id).is_empty()
}

pub(crate) fn prepare(data: &GameDataSet, team: &mut Trainer) -> Result<()> {
    for partner in partners(data, &team.trainer_id) {
        let Some(slot) = team.party.iter_mut().find(|p| p.species == partner.old) else {
            continue;
        };
        slot.species = partner.new.into();
        slot.moves = partner
            .moves
            .iter()
            .map(|&name| {
                let current_pp = data
                    .moves
                    .get(name)
                    .with_context(|| format!("missing gym move {name}"))?
                    .pp;
                Ok(LearnedMove {
                    name: name.into(),
                    current_pp,
                    pp_ups: 0,
                })
            })
            .collect::<Result<_>>()?;
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_MINNESOTA_BATTLE_TEST_PACK"]
fn leader_slots_use_their_specialty_and_resume_both_rosters() {
    use crystal_core::battle::start::{
        TrainerBattleStartStatus, trainer_battle_start_from_trainer,
    };
    use crystal_core::state::GameState;

    let path = std::env::var_os("CRYSTAL_MINNESOTA_BATTLE_TEST_PACK").unwrap();
    let pack = crate::read_verified_compiled_game_pack(path).unwrap();
    let data = pack.data();
    let roster = crate::northstar_regional_roster::RegionalRoster::current().unwrap();
    let types = [
        "NORMAL", "GROUND", "ELECTRIC", "STEEL", "FLYING", "WATER", "GRASS", "ICE",
    ];
    for (index, kind) in types.into_iter().enumerate() {
        let gym = index + 1;
        let mut ids = vec![format!("MN_GYM_{gym}"), format!("MN_GYM_{gym}_REMATCH")];
        if gym == 4 {
            ids.push("MN_GYM_4_WORKSHOP".into());
        }
        for id in ids {
            let request = data
                .maps
                .values()
                .flat_map(|map| &map.scripted_trainer_battles)
                .find(|entry| entry.request.trainer_id == id)
                .unwrap_or_else(|| panic!("no script for {id}"))
                .request
                .clone();
            let original = &data.trainers.trainers[&id];
            let levels: &[u8] = match id.as_str() {
                "MN_GYM_1" => &[5, 6, 7, 8, 9],
                "MN_GYM_2" => &[9, 10, 11, 12, 16],
                _ => &[16],
            };
            for &level in levels {
                let mut state = GameState::reset_wram_for_new_game();
                assert!(
                    state.storage.party.add_pokemon(
                        data.create_pokemon("BIRCHIT", level, Default::default())
                            .unwrap()
                    )
                );
                state.sync_party_from_storage();
                let TrainerBattleStartStatus::Started(start) =
                    data.trainer_battle_start(&state, request.clone()).unwrap()
                else {
                    panic!("{id}")
                };
                let party = &state.storage.party;
                let validate = |battle: &crystal_core::battle::start::TrainerBattleStart| {
                    data.validate_saved_trainer_enemy_party_for_player(
                        original,
                        &battle.enemy_party,
                        &battle.enemy_pokemon,
                        &request.source_script,
                        party,
                    )
                    .unwrap();
                };
                validate(&start);
                assert_eq!(start.enemy_party.len(), original.party.len());
                for mon in &start.enemy_party {
                    let p = &mon.species;
                    assert!(roster.allowed.contains(&p.id));
                    assert!(p.type1 == kind || p.type2 == kind, "{id} {}", p.id);
                    assert!(
                        mon.moves.iter().any(|m| {
                            let attack = &data.moves[&m.name];
                            attack.move_type == kind && attack.power > 1 && m.current_pp > 0
                        }),
                        "{id} {} needs a {kind} attack",
                        p.id
                    );
                }
                if applies(data, &id) {
                    let mut previous = original.clone();
                    if let Some(lesson) = data.campaign_battle(&id) {
                        lesson
                            .prepare(data, &mut previous, lesson.ace(party))
                            .unwrap();
                    }
                    let old = trainer_battle_start_from_trainer(
                        &previous,
                        &data.pokemon,
                        &data.learnsets,
                        &data.moves,
                        &data.growth_rates,
                        request.clone(),
                    )
                    .unwrap();
                    validate(&old);
                    for (before, after) in old.enemy_party.iter().zip(&start.enemy_party) {
                        assert_eq!((before.level, &before.item), (after.level, &after.item));
                    }
                }
            }
        }
    }
}
