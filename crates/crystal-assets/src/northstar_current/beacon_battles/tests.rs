use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::path::Path;

use anyhow::{Context, Result};
use crystal_core::models::Dv;
use crystal_core::systems::battle_rewards::{self, TrainerExperience};
use crystal_core::systems::experience;
use crystal_core::world::encounters::TimeOfDay;

use crate::GameDataSet;
use crate::minnesota_runtime_policy::SHORE_TRAINING;
use crate::northstar_battle_balance::{self, AuthoredMember};
use crate::northstar_regional_roster::RegionalRoster;

fn teams() -> Result<BTreeMap<String, Vec<AuthoredMember>>> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../planning/minnesota")
        .join(super::SOURCE);
    super::teams(&source)
}

#[test]
fn each_road_partner_has_an_individual_role() -> Result<()> {
    let teams = teams()?;
    let roster = RegionalRoster::current()?;
    let mut north_bank = BTreeSet::new();
    let mut peat_to_duluth = BTreeSet::new();
    let mut detours = BTreeSet::new();
    let mut moves = BTreeSet::new();
    for (id, team) in &teams {
        let route = id.get(..6).context("road trainer ID")?;
        for partner in team {
            assert!(roster.allowed.contains(&partner.species));
            let unique = match route {
                "MN_R07" => north_bank.insert(&partner.species),
                "MN_R08" | "MN_R09" | "MN_R10" => peat_to_duluth.insert(&partner.species),
                _ => detours.insert((route, &partner.species)),
            };
            assert!(unique, "repeated {} on {id}", partner.species);
            let set = partner.moves.iter().collect::<BTreeSet<_>>();
            assert_eq!(set.len(), 4);
            assert!(moves.insert(set), "{}", partner.species);
        }
    }
    assert_eq!(teams.len(), 64);
    assert_eq!(north_bank.len(), 8);
    assert_eq!(peat_to_duluth.len(), 52);
    assert_eq!(detours.len(), 114);
    assert_eq!(teams["MN_R08_T05"][0].species, "VELVAWN");
    assert_eq!(teams["MN_R10_T02"][0].species, "KINDLIT");
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn detour_trainers_introduce_their_actual_lead_and_keep_legal_teams() -> Result<()> {
    let mut pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    // Exercise optional evolution scaling without changing the published rules.
    pack.data.minnesota_trainer_scaling = true;
    let data = pack.data();
    let roster = RegionalRoster::current()?;
    let teams = teams()?;
    let mut checked = BTreeSet::new();
    for room in data.maps.values() {
        for script in room.trainer_scripts.values() {
            let id = &script.trainer_id;
            if !matches!(
                id.get(..6),
                Some("MN_R16" | "MN_R17" | "MN_R18" | "MN_R19" | "MN_R20")
            ) {
                continue;
            }
            assert!(checked.insert(id), "{id}");
            let trainer = &data.trainers.trainers[id];
            assert_eq!(trainer.party.len(), 3);
            let lead = &trainer.party[0].species;
            let speech = &room.scripts[&format!("{id}Seen")];
            assert!(speech.to_string().contains(lead.as_str()), "{id}/{lead}");
            for (member, design) in trainer.party.iter().zip(&teams[id]) {
                let expected =
                    northstar_battle_balance::build_member(&pack, &roster, design, member.dvs)?;
                assert_eq!(*member, expected, "{id}");
            }
            let ace = trainer.party.iter().map(|p| p.level).max().context("ace")?;
            for peak in ace..=100 {
                let scaled = data.rematch_trainer_at_ace(trainer, peak)?;
                for member in scaled.party {
                    assert_eq!(
                        roster.target(&pack, &member.species, Some(member.level))?,
                        member.species,
                        "{id} at {peak}"
                    );
                }
            }
        }
    }
    assert_eq!(checked.len(), 38);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn early_catches_and_north_shore_grass_vary_by_habitat() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    let data = pack.data();
    let mut shore = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    for map in [
        "MnR02C00R00",
        "MnR04C00R00",
        "MnR05C00R02",
        "MnR06C00R00",
        "MnR11C00R00",
        "MnR11C00R01",
        "MnR11C00R02",
        "MnR11C00R03",
    ] {
        let grass = data.wild_encounters[map]
            .grass
            .as_ref()
            .context("road grass")?;
        for (common, slots) in shore
            .iter_mut()
            .zip([&grass.morning, &grass.day, &grass.night])
        {
            let species: BTreeSet<_> = slots.iter().map(|s| &s.species).collect();
            assert_eq!(species.len(), 7, "{map}");
            if map.starts_with("MnR11") {
                for slot in &slots[..2] {
                    assert!(common.insert(&slot.species), "{map}/{}", slot.species);
                }
            }
        }
    }
    for (map, period, slot, name, level) in [
        ("MnR02C00R00", TimeOfDay::Day, 0, "CRISPIP", 8),
        ("MnR02C00R00", TimeOfDay::Day, 2, "PIPBOOM", 9),
        ("MnR04C00R00", TimeOfDay::Day, 0, "CLICKIT", 17),
        ("MnR05C00R02", TimeOfDay::Morning, 2, "AGATOT", 23),
        ("MnR06C00R00", TimeOfDay::Day, 5, "REEDRAFT", 29),
    ] {
        let grass = data.wild_encounters[map]
            .grass
            .as_ref()
            .context("road grass")?;
        let catch = &grass.slots(period)[slot];
        assert_eq!(
            (catch.species.as_str(), catch.level),
            (name, level),
            "{map}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn circuit_gives_each_leader_a_distinct_team_and_preserves_aces() -> Result<()> {
    let mut pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    pack.data.minnesota_trainer_scaling = true;
    let data = pack.data();
    let roster = RegionalRoster::current()?;
    let mut experience = 0;
    let mut species = BTreeSet::new();
    for (badge, ace, level) in [
        (1, "CROOKVEIL", 57),
        (2, "THUNDRAZE", 57),
        (3, "BEETYNAMO", 57),
        (4, "LATCHQUILL", 57),
        (5, "SILOHAWK", 58),
        (6, "PADDARRAY", 58),
        (7, "CYPRIELLE", 58),
        (8, "VERNACAPE", 60),
    ] {
        let id = format!("MN_GYM_{badge}_REMATCH");
        let trainer = &data.trainers.trainers[&id];
        assert_eq!(trainer.party.len(), 5, "{id}");
        let last = &trainer.party[4];
        assert_eq!((last.species.as_str(), last.level), (ace, level));
        assert_eq!(last.item.as_deref(), Some("GOLD_BERRY"));
        for slot in &trainer.party {
            assert!(species.insert(&slot.species), "{id}/{}", slot.species);
            let foe = data.create_pokemon(&slot.species, slot.level, slot.dvs)?;
            experience +=
                battle_rewards::trainer_experience_award(&data.battle_reward_rules, &foe)?;
        }
        for peak in [level, 75, 100] {
            for slot in data.rematch_trainer_at_ace(trainer, peak)?.party {
                assert_eq!(
                    roster.target(&pack, &slot.species, Some(slot.level))?,
                    slot.species,
                    "{id}"
                );
            }
        }
    }
    assert_eq!(species.len(), 40);
    assert_eq!(experience, 100_497, "circuit EXP before bonuses");
    for (id, slot, expected) in [
        ("MN_R04_T02", 0, "VELVAWN"),
        ("MN_R14_T04", 0, "TRAILPUP"),
        ("MN_R15_T02", 1, "RONDIVE"),
    ] {
        assert_eq!(data.trainers.trainers[id].party[slot].species, expected);
    }
    Ok(())
}

#[test]
fn training_is_limited_to_marked_road_trainers() {
    let mut data = GameDataSet::default();
    let road = "MnR11C00R00";
    let trainer = "MN_R11_T01";
    assert_eq!(
        data.trainer_experience(road, trainer),
        TrainerExperience::Standard
    );
    data.story_event_script_constants
        .global
        .insert(SHORE_TRAINING.into(), 1);
    assert_eq!(
        data.trainer_experience(road, trainer),
        TrainerExperience::Diminishing
    );
    for (map, id) in [
        ("Route11", trainer),
        (road, "MN_LODE_CHIEF"),
        ("MnR12Cave1F", "MN_CAVE_GUNFLINT_ANGLER"),
        ("MnR10C00R00", "MN_R10_T01"),
    ] {
        assert_eq!(
            data.trainer_experience(map, id),
            TrainerExperience::Standard
        );
    }
}

// Trainer numbers on Route 8 cross both branches. Check the actual banks
// so the strongest pair cannot move to the southern entrance unnoticed.
fn check_lake_training(data: &GameDataSet) -> Result<()> {
    let mut finisher = 0;
    let mut reserve = 0;
    for (map, count, levels) in [
        ("MnR07C00R01", 4, 30..=30),
        ("MnR07C00R00", 4, 31..=33),
        ("MnR08C00R01", 2, 32..=34),
        ("MnR08C01R01", 2, 32..=34),
        ("MnR08C00R00", 3, 34..=37),
        ("MnR08C01R00", 1, 35..=36),
    ] {
        let trainers = &data.maps[map].trainer_scripts;
        assert_eq!(trainers.len(), count, "{map}");
        let mut seen = BTreeSet::new();
        for script in trainers.values() {
            let id = &script.trainer_id;
            assert_eq!(
                data.trainer_experience(map, id),
                TrainerExperience::Standard
            );
            let party = &data.trainers.trainers[id].party;
            assert_eq!(party.len(), 2, "{map}/{id}");
            for slot in party {
                seen.insert(slot.level);
                let foe = data.create_pokemon(&slot.species, slot.level, slot.dvs)?;
                let xp = battle_rewards::trainer_experience_award(&data.battle_reward_rules, &foe)?;
                finisher += xp;
                reserve += xp / 2;
            }
        }
        assert!(seen.into_iter().eq(levels), "{map}");
    }
    let growth = &data.pokemon["SLIPPERINA"].growth_rate;
    assert_eq!(growth, &data.pokemon["CYPRIELLE"].growth_rate);
    let threshold = |level| experience::calculate_experience(&data.growth_rates, growth, level);
    for (award, level) in [(finisher, 40), (reserve, 37)] {
        let total = threshold(35)? + award;
        assert!((threshold(level)?..threshold(level + 1)?).contains(&total));
    }
    Ok(())
}

// Check the reward budget alone. No battle inputs, travel, save or controller.
#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn compiled_road_parties_and_grass_reward_detours() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    let data = pack.data();
    check_lake_training(data)?;
    let mut common = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    let mut shore = BTreeMap::new();
    for room in data.maps.values() {
        if matches!(room.id.get(..7), Some("MnR08C0" | "MnR09C0" | "MnR10C0")) {
            let grass = data.wild_encounters[&room.id]
                .grass
                .as_ref()
                .context("grass")?;
            for (seen, period) in
                common
                    .iter_mut()
                    .zip([TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night])
            {
                for slot in grass.slots(period).iter().take(2) {
                    assert!(seen.insert(&slot.species), "{}/{}", room.id, slot.species);
                }
            }
        }
        if !matches!(room.id.get(..7), Some("MnR11C0" | "MnR12C0" | "MnR13C0")) {
            continue;
        }
        for script in room.trainer_scripts.values() {
            let id = &script.trainer_id;
            let policy = data.trainer_experience(&room.id, id);
            if policy == TrainerExperience::Diminishing {
                shore.insert(id, policy);
            }
        }
    }
    assert!(common.iter().all(|seen| seen.len() == 20));
    assert_eq!(shore.len(), 27);
    let coast = &["MN_R11_T", "MN_R12_T"][..];
    let ely = &["MN_R13_T"][..];
    for (routes, start, count, divisor, target) in [
        (coast, 44, 2, 1, 45),
        (coast, 44, 5, 1, 46),
        (coast, 44, 10, 1, 48),
        (coast, 44, 10, 2, 47),
        (ely, 46, 7, 1, 49),
        (ely, 46, 7, 2, 48),
    ] {
        let mut partner = data.create_pokemon("CYPRIELLE", start, Dv::default())?;
        let mut offers = Vec::new();
        for &route in routes {
            let trainers = shore
                .iter()
                .filter(|(id, _)| id.starts_with(route))
                .take(count);
            for (&id, &policy) in trainers {
                for slot in &data.trainers.trainers[id].party {
                    let foe = data.create_pokemon(&slot.species, slot.level, slot.dvs)?;
                    let xp =
                        battle_rewards::trainer_experience_award(&data.battle_reward_rules, &foe)?;
                    partner.experience += policy.award(xp / divisor, partner.level, foe.level);
                    let level_up = battle_rewards::apply_experience_level_ups(
                        &mut partner,
                        &data.moves,
                        &data.learnsets,
                        &data.growth_rates,
                        &data.battle_reward_rules,
                    )?;
                    offers.extend(level_up.pending_move_learns.into_iter().map(|m| m.name));
                }
            }
        }
        assert_eq!(partner.level, target);
        assert_eq!(
            offers.iter().any(|m| m == "MOONBLAST"),
            start < 46 && target >= 46
        );
        assert_eq!(offers.iter().any(|m| m == "PSYCHIC_M"), target >= 48);
    }
    Ok(())
}
