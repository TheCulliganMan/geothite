//! Repeat Sivren's fight after one ordinary daytime catch north of Brainerd.
use std::env;

use anyhow::{Context, Result};
use crystal_core::battle::turn::{BattleAction, BattleSide, battle_action_locked_before_menu};
use crystal_core::models::{Dv, Pokemon};
use crystal_core::state::GameState;
use crystal_core::world::encounters::{self, EncounterSurface, TimeOfDay};

use super::{attack, badge_battle_parties, challenge_with_party};
use crate::{GameDataSet, authored_town_geometry, northstar_cave_geometry};

const NORTH_ROAD: &str = "MnR07C00R01";

fn north_road_reedraft(data: &GameDataSet, party: &[Pokemon]) -> Pokemon {
    let catch = encounters::select_wild_encounter(
        &data.wild_encounters[NORTH_ROAD],
        &data.encounter_slot_tables,
        EncounterSurface::Grass,
        TimeOfDay::Day,
        30,
        0,
    )
    .expect("ordinary Route 7 grass table")
    .expect("daytime catch north of Brainerd");
    let slot = &catch.encounter;
    assert_eq!((slot.species.as_str(), slot.level), ("REEDRAFT", 29));
    let mut state = GameState::reset_wram_for_new_game();
    for member in party {
        assert!(state.storage.party.add_pokemon(member.clone()));
    }
    // A normal step with this rate roll retains the authored encounter level.
    let level = data.ordinary_challenge_level(&state, NORTH_ROAD, catch.level, 2, 0);
    assert_eq!(level, 29);
    let mut reedraft = data
        .create_pokemon(&slot.species, level, Dv::from_non_hp(8, 8, 8, 8))
        .expect("native encounter partner");
    data.equip_wild_challenge_moves(&mut reedraft, NORTH_ROAD)
        .expect("same moves equipped on a live wild encounter");
    assert!(
        reedraft
            .moves
            .iter()
            .any(|m| matches!(m.name.as_str(), "MEGA_DRAIN" | "GIGA_DRAIN")),
        "the catch actually carries a draining Grass move: {:?}",
        reedraft.moves,
    );
    reedraft
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn brainerd_north_grass_offers_the_recommended_daytime_catch() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    let data = pack.data();
    let guide = &data.maps["MnBrainerdGym"].script_text_bodies["MnBrainerdGymGuideText"];
    let advice = guide
        .commands
        .iter()
        .flat_map(|cmd| &cmd.args)
        .map(|line| line.trim_matches('"'))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        advice.contains("REEDRAFT just north of town on ROUTE 7 by day"),
        "{advice}"
    );
    let town = &data.maps["MnBrainerd"];
    let route = &data.maps[NORTH_ROAD];
    assert!(
        town.attributes
            .connections
            .iter()
            .any(|c| { c.direction == "north" && c.target_map == NORTH_ROAD && c.offset == 6 })
    );
    assert!(
        route
            .attributes
            .connections
            .iter()
            .any(|c| { c.direction == "south" && c.target_map == town.id && c.offset == -6 })
    );
    assert_eq!(authored_town_geometry::kind(&pack, town, [32, 0])?, "FLOOR");
    let entry = [20, 47];
    let grass = [17, 44];
    let reachable = northstar_cave_geometry::resting_tiles(&pack, route, entry, false)?;
    assert!(reachable.contains(&grass));
    assert_eq!(
        authored_town_geometry::kind(&pack, route, grass)?,
        "TALL_GRASS"
    );
    let wild = &data.wild_encounters[NORTH_ROAD];
    assert!(wild.zones.is_empty());
    assert!(encounters::base_encounter_rate(wild, EncounterSurface::Grass, TimeOfDay::Day)? > 0);
    let mut hits = 0;
    for roll in 1..=100 {
        let catch = encounters::select_wild_encounter(
            wild,
            &data.encounter_slot_tables,
            EncounterSurface::Grass,
            TimeOfDay::Day,
            roll,
            0,
        )?
        .context("daytime grass encounter")?;
        if catch.encounter.species == "REEDRAFT" {
            assert_eq!(catch.level, 29);
            hits += 1;
        }
    }
    assert_eq!(hits, 30);
    north_road_reedraft(data, &[]);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_MINNESOTA_BATTLE_TEST_PACK and runs 27 full production battles"]
fn brainerd_north_road_catch_and_paid_switch_against_sivren() {
    let file = env::var_os("CRYSTAL_MINNESOTA_BATTLE_TEST_PACK").expect("Minnesota pack");
    let pack = crate::read_verified_compiled_game_pack(file).expect("verified archive");
    let data = pack.data();
    let mut total_switches = 0;
    for starter in 0..3 {
        let party = badge_battle_parties::party(data, starter, 6);
        assert_eq!(party.len(), 5, "one free slot after the Route 6 catch");
        let reedraft = north_road_reedraft(data, &party);
        if starter == 0 {
            let moves: Vec<_> = reedraft.moves.iter().map(|m| m.name.as_str()).collect();
            println!("north-road catch,REEDRAFT,29,{}", moves.join(","));
        }
        for seed in [1701, 4242, 9001] {
            for policy in ["ordinary", "sixth", "save-for-bankmaw"] {
                let mut team = party.clone();
                if policy != "ordinary" {
                    team.push(reedraft.clone());
                }
                let mut switched = false;
                let mut bankmaw_seen = false;
                let mut faceoffs = 0;
                let finish =
                    challenge_with_party(data, 6, "MN_GYM_6", team, seed, |data, combat| {
                        if combat.enemy.species.id == "BANKMAW" {
                            bankmaw_seen = true;
                            if combat.player.species.id == "REEDRAFT" {
                                faceoffs += 1;
                            } else if policy == "save-for-bankmaw"
                                && !switched
                                && !battle_action_locked_before_menu(combat, BattleSide::Player)
                                && combat.player_party[5].hp > 0
                            {
                                switched = true;
                                return BattleAction::Switch { party_index: 5 };
                            }
                        }
                        attack(data, combat)
                    });
                assert_eq!(
                    if finish.won {
                        finish.enemy_left
                    } else {
                        finish.player_left
                    },
                    0
                );
                total_switches += usize::from(switched);
                println!(
                    "lake-retry,{starter},{seed},{policy},{},{},{},{},{bankmaw_seen},{switched},{faceoffs}",
                    finish.won, finish.turns, finish.player_left, finish.enemy_left
                );
            }
        }
    }
    assert!(total_switches > 0, "no paid switch occurred in any retry");
}
