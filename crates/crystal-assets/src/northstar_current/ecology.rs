//! The three roads out of Brainerd have different common catches, even on a short visit.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_core::world::encounters::WildEncounterTable;
use crystal_core::world::fishing::{FishingCatalog, ROD_GOOD, ROD_SUPER};
use serde::Deserialize;

use crate::CompiledGamePack;
use crate::authored_town_geometry;
use crate::minnesota_biome_ecology;
use crate::northstar_cave_geometry;
use crate::northstar_regional_roster::RegionalRoster;

const SOURCE: &str = "revisions/current-v01/ecology.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Habitat {
    entry: [u16; 2],
    grass: Periods,
    surf: Option<Periods>,
    rods: Option<Rods>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Periods {
    morning: Vec<String>,
    day: Vec<String>,
    night: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rods {
    good: [Catch; 4],
    #[serde(rename = "super")]
    super_rod: [Catch; 4],
    swarm: Swarm,
}

// Only one school changes per rod during a swarm. Preserve the regular local
// catches, especially the three fish the Mille Lacs angler asks about.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Swarm {
    good: String,
    #[serde(rename = "super")]
    super_rod: String,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Catch {
    AllDay(String),
    Timed { day: String, night: String },
}

#[derive(Default)]
struct Changes {
    previous: BTreeSet<String>,
    minimum: BTreeMap<String, u8>,
}

impl Changes {
    fn replace(&mut self, species: &mut String, name: &str, level: u8) {
        self.previous
            .insert(std::mem::replace(species, name.to_owned()));
        let lowest = self.minimum.entry(name.to_owned()).or_insert(level);
        *lowest = (*lowest).min(level);
    }

    fn surface(&mut self, table: &mut WildEncounterTable, plan: Periods) -> Result<()> {
        for (slots, names) in [
            (&mut table.morning, plan.morning),
            (&mut table.day, plan.day),
            (&mut table.night, plan.night),
        ] {
            ensure!(
                slots.len() == names.len()
                    && names.iter().collect::<BTreeSet<_>>().len() == names.len(),
                "each native encounter slot needs its own species"
            );
            for (slot, name) in slots.iter_mut().zip(names) {
                self.replace(&mut slot.species, &name, slot.level);
            }
        }
        Ok(())
    }

    fn fishing(&mut self, catalog: &mut FishingCatalog, group: &str, rods: &Rods) -> Result<()> {
        let mut rules = catalog
            .swarm_rules
            .values()
            .filter(|r| r.base_group == group);
        let swarm = &rules.next().context("missing lake swarm")?.swarm_group;
        ensure!(
            rules.next().is_none() && swarm != group,
            "expected a single local swarm"
        );
        for id in [group, swarm.as_str()] {
            let school = catalog.groups.get_mut(id).context("missing rod group")?;
            for (rod, catches, school_index, arrival) in [
                (ROD_GOOD, &rods.good, 1, &rods.swarm.good),
                (ROD_SUPER, &rods.super_rod, 0, &rods.swarm.super_rod),
            ] {
                let slots = &mut school.rod_tables.get_mut(rod).context("lake rod")?.slots;
                ensure!(
                    slots.len() == catches.len(),
                    "changed {id} {rod} slot count"
                );
                for (index, (slot, catch)) in slots.iter_mut().zip(catches).enumerate() {
                    match (&mut slot.species, &slot.time_group, catch) {
                        (Some(species), None, Catch::AllDay(name)) => {
                            let name = if id == swarm && index == school_index {
                                arrival
                            } else {
                                name
                            };
                            self.replace(species, name, slot.level);
                        }
                        (None, Some(key), Catch::Timed { day, night }) => {
                            // Each of these maps owns its original timed row and group.
                            ensure!(
                                key == &format!("MN_REGION_{id}_{rod}_{index}"),
                                "shared timed catch"
                            );
                            let row = catalog
                                .time_groups
                                .get_mut(key)
                                .context("missing timed catch")?;
                            self.replace(&mut row.day_species, day, row.day_level);
                            self.replace(&mut row.night_species, night, row.night_level);
                        }
                        _ => anyhow::bail!("unexpected {id} {rod} slot {index}"),
                    }
                }
            }
        }
        Ok(())
    }
}

// A grass pocket with a local encounter zone cannot roll a resident of the
// main table. Require a patch and a casting bank reachable from a real road.
fn check_habitat(pack: &CompiledGamePack, map: &str, habitat: &Habitat) -> Result<()> {
    let room = pack.data.maps.get(map).context("lake route")?;
    let wild = pack.data.wild_encounters.get(map).context("native wilds")?;
    let width = room.attributes.width * 2;
    let height = room.attributes.height * 2;
    let [x, y] = habitat.entry;
    ensure!(
        authored_town_geometry::kind(pack, room, habitat.entry)? == "FLOOR"
            && room
                .attributes
                .connections
                .iter()
                .any(|c| match c.direction.as_str() {
                    "west" => x == 0,
                    "east" => x + 1 == width,
                    "north" => y == 0,
                    "south" => y + 1 == height,
                    _ => false,
                }),
        "missing road into {map}"
    );
    let warps: Vec<_> = room.events.warps.iter().map(|w| [w.x, w.y]).collect();
    let road =
        northstar_cave_geometry::resting_tiles_avoiding(pack, room, habitat.entry, false, &warps)?;
    let mut grass = 0;
    let mut bank = false;
    for [x, y] in road {
        match authored_town_geometry::kind(pack, room, [x, y])? {
            "TALL_GRASS" => {
                let (x, y) = (i16::try_from(x)?, i16::try_from(y)?);
                if !wild.zones.iter().any(|zone| zone.contains(x, y)) {
                    grass += 1;
                }
            }
            "FLOOR" if habitat.rods.is_some() && !bank => {
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    if let Some((a, b)) = x.checked_add_signed(dx).zip(y.checked_add_signed(dy))
                        && a < width
                        && b < height
                        && authored_town_geometry::kind(pack, room, [a, b])? == "WATER"
                    {
                        bank = true;
                        break;
                    }
                }
            }
            _ => {}
        }
        if grass >= 8 && (bank || habitat.rods.is_none()) {
            return Ok(());
        }
    }
    anyhow::bail!("missing grass or fishing bank on {map}")
}

pub(super) fn install(pack: &mut CompiledGamePack, root: &Path) -> Result<()> {
    install_habitats(pack, serde_json::from_slice(&fs::read(root.join(SOURCE))?)?)
}

pub(super) fn install_habitats(
    pack: &mut CompiledGamePack,
    plans: BTreeMap<String, Habitat>,
) -> Result<()> {
    let roster = RegionalRoster::current()?;
    let mut changes = Changes::default();
    for (map, habitat) in plans {
        ensure!(
            map.starts_with("Mn") && habitat.rods.is_some() == habitat.surf.is_some(),
            "incomplete habitat {map}"
        );
        check_habitat(pack, &map, &habitat)?;
        let wild = pack
            .data
            .wild_encounters
            .get_mut(&map)
            .context("encounter map")?;
        changes
            .surface(wild.grass.as_mut().context("lake grass")?, habitat.grass)
            .with_context(|| format!("{map} grass"))?;
        if let (Some(water), Some(rods)) = (habitat.surf, habitat.rods) {
            changes
                .surface(wild.water.as_mut().context("lake water")?, water)
                .with_context(|| format!("{map} Surf"))?;
            let group = format!("FISHGROUP_MN_ECO_{}", map.to_ascii_uppercase());
            ensure!(
                pack.data.maps[&map].attributes.fishing_group.as_ref() == Some(&group)
                    && pack
                        .data
                        .maps
                        .values()
                        .filter(|m| m.attributes.fishing_group.as_ref() == Some(&group))
                        .count()
                        == 1,
                "{map} must own its fishing group"
            );
            changes.fishing(&mut pack.data.fishing, &group, &rods)?;
        }
    }
    // An evolution or paid Safari slot cannot replace a lost ordinary catch.
    for name in changes.previous {
        ensure!(
            changes.minimum.contains_key(&name),
            "lost repeatable catch {name}"
        );
    }
    for (species, level) in changes.minimum {
        minnesota_biome_ecology::validate_species(pack, &roster, &species, level)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
