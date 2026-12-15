//! The Mississippi keeps its familiar common swimmers. The next two slots
//! and the upgraded rods offer different catches along each reach.

use anyhow::{Context, Result, ensure};
use crystal_core::world::fishing::{ROD_GOOD, ROD_SUPER};

use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, minnesota_biome_ecology};

const POND: &str = "FISHGROUP_MN_POND";

struct Reach {
    group: &'static str,
    maps: &'static [&'static str],
    swimmers: [&'static str; 3],
    rare: &'static str,
    good: &'static str,
    super_rod: &'static str,
    timed: [&'static str; 2],
}

const RIVER: [Reach; 3] = [
    Reach {
        group: "FISHGROUP_MN_LOWER_RIVER",
        maps: &["MnMississippiWinonaMouth", "MnMississippiLowerWoodsC"],
        swimmers: ["MUDNIP", "RONDIVE", "MAYQUIP"],
        rare: "HATCHRUSH",
        good: "MUDNIP",
        super_rod: "HATCHRUSH",
        timed: ["RAKEHORN", "YODELOON"],
    },
    Reach {
        group: "FISHGROUP_MN_CONFLUENCE",
        maps: &["MnMississippiConfluenceC"],
        swimmers: ["PIKELING", "JIGLET", "TUGGET"],
        rare: "TROLLURE",
        good: "JIGLET",
        super_rod: "PIKEMAN",
        timed: ["CRAPPELLER", "TROLLURE"],
    },
    Reach {
        group: "FISHGROUP_MN_UPPER_RIVER",
        maps: &["MnMississippiUpstreamWoodsC"],
        swimmers: ["HISSIP", "KEYPOUT", "LEECHIMP"],
        rare: "LEECHURGE",
        good: "KEYPOUT",
        super_rod: "TORROUT",
        timed: ["CROSSPOUT", "LATCHUSK"],
    },
];

pub(super) fn install(pack: &mut CompiledGamePack, roster: &RegionalRoster) -> Result<()> {
    let mut count = 0;
    for reach in RIVER {
        rods(pack, roster, &reach)?;
        for (id, map) in &mut pack.data.maps {
            if !reach.maps.iter().any(|prefix| id.starts_with(prefix)) {
                continue;
            }
            ensure!(
                map.attributes.fishing_group.as_deref() == Some(POND),
                "unexpected fish group on {id}"
            );
            map.attributes.fishing_group = Some(reach.group.into());
            count += 1;
        }
        let maps: Vec<_> = pack
            .data
            .maps
            .values()
            .filter(|m| m.attributes.fishing_group.as_deref() == Some(reach.group))
            .map(|m| m.id.clone())
            .collect();
        for id in maps {
            let mut water = pack
                .data
                .wild_encounters
                .get_mut(&id)
                .and_then(|table| table.water.take())
                .with_context(|| format!("missing river encounters on {id}"))?;
            for (slots, swimmer) in [&mut water.morning, &mut water.day, &mut water.night]
                .into_iter()
                .zip(reach.swimmers)
            {
                let [common, local, rare] = slots.as_mut_slice() else {
                    anyhow::bail!("unexpected river slot count on {id}");
                };
                minnesota_biome_ecology::validate_species(
                    pack,
                    roster,
                    &common.species,
                    common.level,
                )?;
                for (slot, species) in [(local, swimmer), (rare, reach.rare)] {
                    minnesota_biome_ecology::validate_species(pack, roster, species, slot.level)?;
                    slot.species = species.into();
                }
            }
            pack.data
                .wild_encounters
                .get_mut(&id)
                .context("river map")?
                .water = Some(water);
        }
    }
    ensure!(count == 17, "Mississippi map coverage changed");
    Ok(())
}

fn rods(pack: &mut CompiledGamePack, roster: &RegionalRoster, reach: &Reach) -> Result<()> {
    // A new group owns its timed Super Rod entry. Other pond users, the
    // Old Rod, all bite and selection thresholds and every level stay intact.
    let fishing = &pack.data.fishing;
    let mut group = fishing
        .groups
        .get(POND)
        .context("original pond rods")?
        .clone();
    group.source_index = fishing
        .groups
        .values()
        .map(|g| g.source_index)
        .max()
        .and_then(|n| n.checked_add(1))
        .context("fishing group capacity")?;
    for (rod, name) in [(ROD_GOOD, reach.good), (ROD_SUPER, reach.super_rod)] {
        let slot = group
            .rod_tables
            .get_mut(rod)
            .and_then(|t| t.slots.first_mut())
            .context("ordinary rod slot")?;
        ensure!(
            slot.species.is_some() && slot.time_group.is_none(),
            "unexpected timed catch"
        );
        minnesota_biome_ecology::validate_species(pack, roster, name, slot.level)?;
        slot.species = Some(name.into());
    }
    let key = group
        .rod_tables
        .get_mut(ROD_SUPER)
        .and_then(|t| t.slots.get_mut(1))
        .and_then(|s| s.time_group.as_mut())
        .context("timed Super Rod slot")?;
    let mut time = fishing.time_groups.get(key).context("rod clock")?.clone();
    minnesota_biome_ecology::validate_species(pack, roster, reach.timed[0], time.day_level)?;
    minnesota_biome_ecology::validate_species(pack, roster, reach.timed[1], time.night_level)?;
    time.day_species = reach.timed[0].into();
    time.night_species = reach.timed[1].into();
    *key = format!("{}_SUPER", reach.group);
    let fishing = &mut pack.data.fishing;
    ensure!(
        fishing.time_groups.insert(key.clone(), time).is_none(),
        "duplicate river clock"
    );
    ensure!(
        fishing.groups.insert(reach.group.into(), group).is_none(),
        "duplicate river group"
    );
    Ok(())
}
