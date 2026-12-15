//! Isolate trainer rewards from travel, random encounters and battle outcomes.

use std::env;

use anyhow::{Context, Result};
use crystal_core::systems::battle_rewards::{self, TrainerExperience};

use crate::GameDataSet;
use crate::minnesota_runtime_policy::EXPEDITION_TRAINING;

#[test]
fn only_regular_trainers_in_the_updated_pack_use_the_taper() {
    let mut data = GameDataSet::default();
    let guards = [
        ("MnIceRelayFloor", "MN_ICE_RELAY_GUARD"),
        ("MnIronDrillCore", "MN_LODE_ARC_CORE_WEST"),
        ("MnR20C00R00", "MN_R20_T01"),
    ];
    for (map, id) in guards {
        assert_eq!(
            data.trainer_experience(map, id),
            TrainerExperience::Standard
        );
    }
    data.story_event_script_constants
        .global
        .insert(EXPEDITION_TRAINING.into(), 1);
    for (map, id) in guards {
        let policy = data.trainer_experience(map, id);
        assert_eq!(policy, TrainerExperience::Diminishing);
        assert_eq!(policy.award(400, 18, 20), 400);
        assert_eq!(policy.award(400, 22, 20), 100);
    }
    for (map, id) in [
        ("MnIceRelayFloor", "MN_REED_RELAY"),
        ("MnIceRelayFloor", "MN_ICE_ENFORCER"),
        ("MnIronDrillCore", "MN_REED_MINE"),
        ("MnIronDrillCore", "MN_LODE_FOREMAN"),
        ("MnR20Cave1F", "MN_EXTRA_R20_WAYFINDER"),
        ("MnR19C00R00", "MN_R20_T01"),
    ] {
        assert_eq!(
            data.trainer_experience(map, id),
            TrainerExperience::Standard
        );
    }
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn guard_rewards_keep_the_relay_and_mine_close_to_reeds_level() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    let data = pack.data();
    let guards = [
        (
            20,
            "MN_REED_RELAY",
            [
                "MnIceCargoBasement",
                "MnIceOperations",
                "MnIceRecords",
                "MnIceMaintenance",
                "MnIceTransfer",
                "MnIceRelayFloor",
            ],
            14,
            [21, 22, 23],
            22,
        ),
        (
            40,
            "MN_REED_MINE",
            [
                "MnIronDrillApproach",
                "MnIronHaulage",
                "MnIronPumpGallery",
                "MnIronSump",
                "MnIronVentilation",
                "MnIronDrillCore",
            ],
            12,
            [40, 41, 41],
            41,
        ),
    ];
    for (start, boss, maps, count, levels, reserve) in guards {
        let starter = if start == 20 {
            "SLIPPERINA"
        } else {
            "CYPRIELLE"
        };
        let mut lead = data.create_pokemon(starter, start, Default::default())?;
        let mut bench = lead.clone();
        let mut wins = 0;
        for map in maps {
            for script in data.maps[map].trainer_scripts.values() {
                let id = &script.trainer_id;
                let policy = data.trainer_experience(map, id);
                assert_eq!(policy, TrainerExperience::Diminishing, "{map}/{id}");
                for slot in &data.trainers.trainers[id].party {
                    let foe = data.create_pokemon(&slot.species, slot.level, slot.dvs)?;
                    let xp =
                        battle_rewards::trainer_experience_award(&data.battle_reward_rules, &foe)?;
                    for (partner, share) in [(&mut lead, xp), (&mut bench, xp / 2)] {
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
                wins += 1;
                if wins == count / 2 {
                    assert_eq!(lead.level, levels[0], "{boss}, half");
                } else if wins == count - 2 {
                    assert_eq!(lead.level, levels[1], "{boss}, before final floor");
                }
            }
        }
        assert_eq!(wins, count);
        assert_eq!((lead.level, bench.level), (levels[2], reserve), "{boss}");
        let ace = data.trainers.trainers[boss]
            .party
            .iter()
            .map(|member| member.level)
            .max()
            .context("Reed's party")?;
        assert!(lead.level <= ace + 1, "{boss}");
    }
    let road_count = data
        .maps
        .values()
        .filter(|room| {
            matches!(
                room.id.get(..7),
                Some("MnR16C0" | "MnR17C0" | "MnR18C0" | "MnR19C0" | "MnR20C0")
            )
        })
        .flat_map(|room| {
            room.trainer_scripts
                .values()
                .map(|s| data.trainer_experience(&room.id, &s.trainer_id))
        })
        .filter(|policy| *policy == TrainerExperience::Diminishing)
        .count();
    assert_eq!(road_count, 38);
    Ok(())
}
