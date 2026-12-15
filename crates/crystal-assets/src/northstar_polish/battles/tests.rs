//! Isolated party, reward and encounter checks. No saves or campaign steps.
use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_core::battle::start::{TrainerBattleRequest, TrainerBattleStartStatus};
use crystal_core::models::Dv;
use crystal_core::state::GameState;
use crystal_core::systems::battle_rewards::{self, TrainerExperience};
use crystal_core::systems::script_control::ScriptControlAction;
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::fishing::{self, ROD_GOOD, ROD_OLD, ROD_SUPER};

use crate::grand_marais_modpack::authoring::command;
use crate::minnesota_runtime_policy::CYCLE_TRAINING;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, GameDataSet};

fn candidate() -> Result<CompiledGamePack> {
    crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_POLISH_TARGET").context("external Minnesota pack")?,
    )
}

#[test]
fn only_minneapolis_riders_in_the_new_pack_taper_training() {
    let mut data = GameDataSet::default();
    let rider = "MN_EXTRA_MPLS_CYCLE_01";
    let city = "MnMinneapolis";
    assert_eq!(
        data.trainer_experience(city, rider),
        TrainerExperience::Standard
    );
    data.story_event_script_constants
        .global
        .insert(CYCLE_TRAINING.into(), 1);
    let policy = data.trainer_experience(city, rider);
    assert_eq!(policy.award(400, 18, 20), 400);
    assert_eq!(policy.award(400, 21, 20), 200);
    assert_eq!(policy.award(400, 24, 20), 25);
    for (map, id) in [(city, "MN_GYM_3"), ("MnStPaul", rider), ("Route1", rider)] {
        assert_eq!(
            data.trainer_experience(map, id),
            TrainerExperience::Standard
        );
    }
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn practice_depot_and_cyclists_use_the_new_teams_and_rewards() -> Result<()> {
    let pack = candidate()?;
    let data = pack.data();
    let state = GameState::reset_wram_for_new_game();
    let pat = &data.trainers.trainers["MN_R01_T03"];
    let request = TrainerBattleRequest::new(&pat.trainer_class, &pat.trainer_id, "");
    let TrainerBattleStartStatus::Started(lesson) = data.trainer_battle_start(&state, request)?
    else {
        anyhow::bail!("Pat should have a fresh practice battle");
    };
    let partner = &lesson.enemy_party[0];
    assert_eq!(
        (partner.species.id.as_str(), partner.level),
        ("TESSLARV", 4)
    );
    assert_eq!(
        partner
            .moves
            .iter()
            .map(|m| m.name.as_str())
            .collect::<Vec<_>>(),
        ["TACKLE", "STRING_SHOT"]
    );
    let tavel = &data.trainers.trainers["MN_GYM_1_TRAINER_1"];
    let request = TrainerBattleRequest::new(&tavel.trainer_class, &tavel.trainer_id, "");
    let TrainerBattleStartStatus::Started(race) = data.trainer_battle_start(&state, request)?
    else {
        anyhow::bail!("Tavel should have a fresh gym battle");
    };
    assert_eq!(
        race.enemy_party
            .iter()
            .map(|p| (p.species.id.as_str(), p.level))
            .collect::<Vec<_>>(),
        [("CURDLET", 5), ("BRISTUB", 3)]
    );
    for partner in &race.enemy_party {
        assert!(partner.moves.iter().any(|m| m.name == "DEFENSE_CURL"));
    }
    assert_eq!(
        data.trainers.trainers["MN_GYM_1"].party[0].species,
        "NIBBIN"
    );

    let relay = &data.trainers.trainers["MN_REED_RELAY"].party;
    let depot = &data.trainers.trainers["MN_REED_STPAUL"].party;
    assert_eq!(relay[0].species, "CROOKIT");
    assert_eq!(depot[0].species, "WRIGGLET");
    assert!(depot[0].moves.iter().any(|m| m.name == "RAIN_DANCE"));
    assert_eq!(depot[2].species, "CROOKIT");

    let mut lead = data.create_pokemon("SLIPPERINA", 18, Dv::default())?;
    let mut reserve = lead.clone();
    let city = &data.maps["MnMinneapolis"];
    let riders: BTreeSet<_> = city
        .trainer_scripts
        .values()
        .filter(|t| t.trainer_id.starts_with("MN_EXTRA_MPLS_CYCLE_"))
        .map(|t| &t.trainer_id)
        .collect();
    assert_eq!(riders.len(), 18);
    let roster = RegionalRoster::current()?;
    for id in riders {
        let policy = data.trainer_experience(&city.id, id);
        assert_eq!(policy, TrainerExperience::Diminishing);
        for slot in &data.trainers.trainers[id].party {
            assert_eq!(
                roster.target(&pack, &slot.species, Some(slot.level))?,
                slot.species
            );
            let foe = data.create_pokemon(&slot.species, slot.level, slot.dvs)?;
            let full = battle_rewards::trainer_experience_award(&data.battle_reward_rules, &foe)?;
            for (partner, share) in [(&mut lead, full), (&mut reserve, full / 2)] {
                partner.experience += policy.award(share, partner.level, foe.level);
                battle_rewards::apply_experience_level_ups(
                    partner,
                    &data.moves,
                    &data.learnsets,
                    &data.growth_rates,
                    &data.battle_reward_rules,
                )?;
            }
        }
    }
    assert_eq!([lead.level, reserve.level], [22, 21]);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn river_catches_follow_their_actual_rods_and_clock() -> Result<()> {
    let pack = candidate()?;
    let data = pack.data();
    let mut groups = BTreeSet::new();
    let mut swimmers = BTreeSet::new();
    let pond = "FISHGROUP_MN_POND";
    for (name, day, night, good, day_fish, night_fish) in [
        (
            "MnMississippiLowerWoodsC00R01",
            "RONDIVE",
            "MAYQUIP",
            "MUDNIP",
            "RAKEHORN",
            "YODELOON",
        ),
        (
            "MnMississippiConfluenceC01R00",
            "JIGLET",
            "TUGGET",
            "JIGLET",
            "CRAPPELLER",
            "TROLLURE",
        ),
        (
            "MnMississippiUpstreamWoodsC00R02",
            "KEYPOUT",
            "LEECHIMP",
            "KEYPOUT",
            "CROSSPOUT",
            "LATCHUSK",
        ),
    ] {
        let group =
            fishing::resolve_group_for_map(&data.map_attributes, name, None, Some(&data.fishing))
                .context("rod group")?;
        assert!(groups.insert(group.clone()));
        assert_eq!(
            data.fishing.groups[&group].rod_tables[ROD_OLD],
            data.fishing.groups[pond].rod_tables[ROD_OLD]
        );
        let water = data.wild_encounters[name]
            .water
            .as_ref()
            .context("river water")?;
        for (time, swimmer, fish) in [
            (TimeOfDay::Day, day, day_fish),
            (TimeOfDay::Night, night, night_fish),
        ] {
            assert_eq!(water.slots(time)[1].species, swimmer);
            assert!(swimmers.insert(swimmer));
            let catch =
                |rod, roll| fishing::resolve_fishing_slot(&data.fishing, &group, rod, time, roll);
            assert_eq!(catch(ROD_GOOD, 0)?.species, good);
            assert_eq!(catch(ROD_SUPER, 128)?.species, fish);
        }
    }
    let mut count = 0;
    for (id, room) in &data.maps {
        let Some(group) = &room.attributes.fishing_group else {
            continue;
        };
        if id.starts_with("MnMississippi") {
            assert!(groups.contains(group));
            assert_eq!(
                room.attributes.fishing_group,
                data.map_attributes[id].fishing_group
            );
            count += 1;
        } else {
            assert!(!groups.contains(group));
        }
    }
    assert_eq!(count, 17);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn title_defense_preserves_first_teams_and_caseys_choice() -> Result<()> {
    let pack = candidate()?;
    let data = pack.data();
    let mut species = BTreeSet::new();
    for (room, first, rematch, ace) in [
        ("MnLeagueRoom1", "MN_LEAGUE_1", "MN_LEAGUE_1_REMATCH", 58),
        ("MnLeagueRoom2", "MN_LEAGUE_2", "MN_LEAGUE_2_REMATCH", 59),
        ("MnLeagueRoom3", "MN_LEAGUE_3", "MN_LEAGUE_3_REMATCH", 60),
        ("MnLeagueRoom4", "MN_HALDEN_FIRST", "MN_LEAGUE_4", 61),
        ("MnLeagueChampion", "MN_CHAMPION", "MN_CHAMPION_REMATCH", 63),
    ] {
        let map = &data.maps[room];
        let battle = |id| {
            map.scripted_trainer_battles
                .iter()
                .find(|b| b.request.trainer_id == id)
        };
        let original = battle(first).context("first battle")?;
        let returning = battle(rematch).context("title defense")?;
        let invitation = &map.scripts[&format!("{room}RematchIntro")];
        assert_eq!(
            invitation.as_array().context("invitation")?.last(),
            Some(&command("sjump", &[&returning.source_script]))
        );
        let rows = |name: &str| map.scripts[name].as_array().expect("League commands");
        assert_eq!(
            rows(&original.source_script)[2..],
            rows(&returning.source_script)[2..]
        );
        let old = &data.trainers.trainers[first];
        let new = &data.trainers.trainers[rematch];
        assert_eq!(old.name, new.name);
        assert!(old.party.iter().all(|s| s.level <= 53));
        assert_eq!(new.party.last().context("ace")?.level, ace);
        for member in &new.party {
            assert!(member.item.is_some() && species.insert(&member.species));
        }
    }
    assert_eq!(species.len(), 22);
    let mut state = GameState::reset_wram_for_new_game();
    state.script_runtime.script_value = Some("0".into());
    let response = data.apply_script_control_command(
        &mut state,
        "MnLeagueChampion",
        "MnLeagueChampion",
        "MnLeagueChampionRematchIntro",
        3,
    )?;
    assert!(
        matches!(response, ScriptControlAction::Jump {target_script, ..} if target_script == "MnCaseyWaits")
    );
    Ok(())
}
