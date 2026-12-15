use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::fishing::{self, FISHING_RODS, ROD_GOOD, ROD_SUPER};

use super::{Habitat, SOURCE};
use crate::GameDataSet;
use crate::northstar_regional_roster::RegionalRoster;

#[test]
fn lake_roads_offer_distinct_common_encounters_in_each_period() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
    let plans: BTreeMap<String, Habitat> = serde_json::from_slice(&fs::read(path.join(SOURCE))?)?;
    let roster = RegionalRoster::current()?;
    assert_eq!(plans.len(), 9);
    for north in ["MnR07C00R01", "MnR07C00R00"] {
        let mut common = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
        for map in [north, "MnR15C00R00", "MnR18C00R00"] {
            let habitat = &plans[map];
            assert!(habitat.rods.is_some() && habitat.surf.is_some(), "{map}");
            let grass = &habitat.grass;
            for (seen, slots) in common
                .iter_mut()
                .zip([&grass.morning, &grass.day, &grass.night])
            {
                assert_eq!(slots.len(), 7);
                for species in slots.iter().take(2) {
                    assert!(roster.allowed.contains(species));
                    assert!(seen.insert(species), "repeated 30% slot {species} on {map}");
                }
            }
        }
    }
    Ok(())
}

// Check each period and every possible rod result through the native resolver.
// Count only ordinary sources, so a scheduled swarm cannot mask a lost catch.
fn catches(data: &GameDataSet, maps: &[&str]) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for &map in maps {
        let wild = &data.wild_encounters[map];
        let group = data.maps[map]
            .attributes
            .fishing_group
            .as_deref()
            .context("lake rod group")?;
        for time in [TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night] {
            for table in [
                wild.grass.as_ref().context("grass")?,
                wild.water.as_ref().context("Surf")?,
            ] {
                found.extend(table.slots(time).iter().map(|slot| slot.species.clone()));
            }
            for &rod in FISHING_RODS {
                for roll in 0..=u8::MAX {
                    found.insert(
                        fishing::resolve_fishing_slot(&data.fishing, group, rod, time, roll)?
                            .species,
                    );
                }
            }
        }
    }
    Ok(found)
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn mille_lacs_study_matches_native_rod_rolls_even_during_a_swarm() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_CURRENT_TARGET").context("Returning Current pack")?,
    )?;
    let catalog = &pack.data.fishing;
    let north = catches(&pack.data, &["MnR07C00R00", "MnR07C00R01"])?;
    let west = catches(&pack.data, &["MnR15C00R00"])?;
    let east = catches(&pack.data, &["MnR18C00R00", "MnR18C01R00", "MnMilleLacs"])?;
    for (branch, a, b) in [
        (&north, &west, &east),
        (&west, &north, &east),
        (&east, &north, &west),
    ] {
        let local = branch
            .iter()
            .filter(|name| !a.contains(*name) && !b.contains(*name))
            .count();
        assert!(local >= 8, "only {local} distinct species on this branch");
    }
    let group = pack.data.maps["MnMilleLacs"]
        .attributes
        .fishing_group
        .as_deref()
        .context("lake rod group")?;
    let swarm = catalog
        .swarm_rules
        .values()
        .find(|r| r.base_group == group)
        .context("lake swarm")?;
    for id in [group, &swarm.swarm_group] {
        for period in [TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night] {
            let night = period == TimeOfDay::Night;
            for (rod, species, level, expected) in [
                (ROD_GOOD, "KEYPOUT", 20, if night { 115 } else { 90 }),
                (ROD_SUPER, "LATCHUSK", 40, if night { 76 } else { 0 }),
                (ROD_SUPER, "CRAPPELLER", 40, 52),
            ] {
                let mut count = 0;
                for roll in 0..=u8::MAX {
                    let catch = fishing::resolve_fishing_slot(catalog, id, rod, period, roll)?;
                    if catch.species == species {
                        assert_eq!(catch.level, level);
                        count += 1;
                    }
                }
                assert_eq!(count, expected, "{id}/{period:?}/{species}");
            }
        }
    }
    Ok(())
}
