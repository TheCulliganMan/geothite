//! Optional fairground and river battles. Preserve each trainer's flag and prize.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use super::battles;
use crate::CompiledGamePack;
use crate::minnesota_runtime_policy::FIELD_TRAINING;
use crate::northstar_battle_balance::AuthoredMember;

const TEAMS: &str = "revisions/fieldwork-v07/river-battles.json";

fn river_teams(root: &Path) -> Result<BTreeMap<String, Vec<AuthoredMember>>> {
    let teams: BTreeMap<String, Vec<AuthoredMember>> =
        serde_json::from_slice(&fs::read(root.join(TEAMS))?)?;
    let mut sets = BTreeSet::new();
    for (id, team) in &teams {
        ensure!(team.len() == 2, "expected two river partners for {id}");
        for member in team {
            let mut moves: Vec<_> = member.moves.iter().map(String::as_str).collect();
            moves.sort_unstable();
            ensure!(sets.insert(moves), "repeated river moveset on {id}");
        }
    }
    Ok(teams)
}

pub(super) fn install(pack: &mut CompiledGamePack, root: &Path) -> Result<()> {
    let teams = river_teams(root)?;
    let mut river = BTreeSet::new();
    for room in pack.data.maps.values() {
        if room.id.starts_with("MnMississippiLowerWoodsC")
            || room.id.starts_with("MnMississippiUpstreamWoodsC")
        {
            river.extend(room.trainer_scripts.values().map(|t| &t.trainer_id));
        }
    }
    ensure!(
        river.into_iter().eq(teams.keys()),
        "river trainer coverage changed"
    );
    for (id, team) in &teams {
        let trainer = pack.data.trainers.get(id).context("river trainer")?;
        for (prior, next) in trainer.party.iter().zip(team) {
            ensure!(
                prior.level == next.level && prior.item == next.item,
                "unexpected river level or item on {id}"
            );
        }
    }
    battles::install_teams(pack, teams)?;
    ensure!(
        pack.data
            .story_event_script_constants
            .global
            .insert(FIELD_TRAINING.into(), 1)
            .is_none(),
        "field training already installed"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::env;
    use std::path::Path;

    use anyhow::{Context, Result};
    use crystal_core::models::Dv;
    use crystal_core::systems::battle_rewards::{self, TrainerExperience};

    use super::FIELD_TRAINING;
    use crate::GameDataSet;
    use crate::minnesota_runtime_policy::{EXPEDITION_TRAINING, SHORE_TRAINING};
    use crate::northstar_regional_roster::RegionalRoster;

    #[test]
    fn river_partners_fit_the_region_and_their_dialogue() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
        let teams = super::river_teams(&root)?;
        assert_eq!(teams.len(), 40);
        let roster = RegionalRoster::current()?;
        let mut species = BTreeSet::new();
        for (id, team) in &teams {
            for slot in team {
                assert!(roster.allowed.contains(&slot.species), "{id}");
                species.insert(&slot.species);
                assert_eq!(slot.moves.iter().collect::<BTreeSet<_>>().len(), 4, "{id}");
            }
            if id == "MN_RIVER_FUN_LOWER_IVY" {
                assert!(
                    team.iter().all(|slot| slot.species == "BOOMRUFF"),
                    "Cam's pair"
                );
            } else {
                assert_ne!(team[0].species, team[1].species, "{id}");
            }
        }
        assert_eq!(species.len(), 75);
        for (id, name) in [
            ("MN_RIVER_FUN_LOWER_REED", "BANKWING"),
            ("MN_RIVER_FUN_LOWER_BROOK", "PIKEMAN"),
            ("MN_RIVER_FUN_LOWER_LARK", "AGATOT"),
            ("MN_RIVER_FUN_LOWER_FERN", "BRISTUB"),
            ("MN_RIVER_FUN_LOWER_WADE", "TORROUT"),
            ("MN_RIVER_FUN_LOWER_CLAY", "BURROOT"),
            ("MN_RIVER_FUN_UPSTREAM_JET", "SCUTLET"),
            ("MN_RIVER_UPSTREAM_WOODS_KEEPER", "BANKWING"),
            ("MN_RIVER_UPSTREAM_WOODS_KEEPER", "BOOMRUFF"),
            ("MN_RIVER_FUN_UPSTREAM_ALDER", "BRISTUB"),
            ("MN_RIVER_FUN_UPSTREAM_PETAL", "SODCALF"),
        ] {
            assert!(teams[id].iter().any(|slot| slot.species == name), "{id}");
        }
        Ok(())
    }

    #[test]
    fn only_marked_detours_taper_each_recipients_award() {
        let mut data = GameDataSet::default();
        for marker in [SHORE_TRAINING, EXPEDITION_TRAINING] {
            data.story_event_script_constants
                .global
                .insert(marker.into(), 1);
        }
        let detours = [
            ("MnStateFairgrounds", "MN_FAIR_BAKER_TRAINER"),
            ("MnMississippiLowerWoodsC01R02", "MN_RIVER_FUN_LOWER_BANKS"),
            (
                "MnMississippiUpstreamWoodsC00R00",
                "MN_RIVER_FUN_UPSTREAM_GUS",
            ),
        ];
        for (map, id) in detours {
            assert_eq!(
                data.trainer_experience(map, id),
                TrainerExperience::Standard
            );
        }
        data.story_event_script_constants
            .global
            .insert(FIELD_TRAINING.into(), 1);
        for (map, id) in detours {
            let policy = data.trainer_experience(map, id);
            assert_eq!(policy.award(400, 25, 23), 100);
            assert_eq!(policy.award(200, 20, 23), 200);
        }
        for (map, id) in [
            ("MnStateFairgrounds", "MN_GYM_5"),
            ("MnR05C00R02", "MN_FAIR_BAKER_TRAINER"),
            (
                "MnMississippiConfluenceC01R00",
                "MN_RIVER_CONFLUENCE_FISHER",
            ),
            ("MnMississippiLowerWoodsC01R02", "MN_RIVER_FUN_UPSTREAM_GUS"),
        ] {
            assert_eq!(
                data.trainer_experience(map, id),
                TrainerExperience::Standard
            );
        }
    }

    #[test]
    #[ignore = "requires CRYSTAL_BEACON_TARGET"]
    fn optional_trainer_rewards_leave_room_for_the_next_gym() -> Result<()> {
        let pack = crate::read_verified_compiled_game_pack(
            env::var_os("CRYSTAL_BEACON_TARGET").context("field battles pack")?,
        )?;
        let data = pack.data();
        for (area, count, start, levels) in [
            ("MnStateFairgrounds", 35, 25, [27, 26]),
            ("MnMississippiLowerWoods", 20, 30, [33, 32]),
            ("MnMississippiUpstreamWoods", 20, 30, [35, 34]),
        ] {
            let mut trainers = BTreeMap::new();
            for room in data.maps.values().filter(|room| room.id.starts_with(area)) {
                for script in room.trainer_scripts.values() {
                    let id = &script.trainer_id;
                    let policy = data.trainer_experience(&room.id, id);
                    assert_eq!(policy, TrainerExperience::Diminishing, "{id}");
                    trainers.insert(id, policy);
                }
            }
            assert_eq!(trainers.len(), count, "{area}");
            let mut lead = data.create_pokemon("SLIPPERINA", start, Dv::default())?;
            let mut reserve = lead.clone();
            for (id, policy) in trainers {
                for slot in &data.trainers.trainers[id].party {
                    let foe = data.create_pokemon(&slot.species, slot.level, slot.dvs)?;
                    let full =
                        battle_rewards::trainer_experience_award(&data.battle_reward_rules, &foe)?;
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
            assert_eq!([lead.level, reserve.level], levels, "{area}");
        }
        Ok(())
    }
}
