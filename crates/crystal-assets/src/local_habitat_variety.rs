//! Local timed habitat alternatives. Preserve classic odds, authored encounter
//! levels, original map/species/level origins, zone boundaries, rare events,
//! encounter acquisition gates and rod groups. Ordinary copies in another
//! period give room for geographically meaningful residents without deleting
//! an existing catch. The explicit plan is derived from the released Guide.
use crate::GameDataSet;
use anyhow::{Context, Result, ensure};
use crystal_core::world::{
    encounters::{TimeOfDay, WildEncounterTable},
    fishing::{ROD_GOOD, ROD_SUPER, TimeFishEntry, resolve_fishing_slot},
};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::sync::OnceLock;

#[path = "northstar_headbutt_variety.rs"]
mod northstar_headbutt_variety;

#[derive(Deserialize)]
struct Plan {
    schema: u8,
    slots: Vec<Slot>,
    rods: Vec<Rod>,
}
#[derive(Deserialize)]
struct Slot {
    map: String,
    method: String,
    zone: Option<String>,
    phase: String,
    index: usize,
    before: String,
    level: u8,
    after: String,
}
#[derive(Deserialize)]
struct Rod {
    group: String,
    candidates: Vec<String>,
}
fn plan() -> &'static Plan {
    static PLAN: OnceLock<Plan> = OnceLock::new();
    PLAN.get_or_init(|| {
        let p: Plan = serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/local-habitats-20261227.json"
        ))
        .expect("reviewed local habitats");
        assert_eq!(p.schema, 1);
        p
    })
}
fn all(
    table: &WildEncounterTable,
) -> impl Iterator<Item = &crystal_core::world::encounters::WildEncounter> {
    table.morning.iter().chain(&table.day).chain(&table.night)
}
fn phase<'a>(
    table: &'a mut WildEncounterTable,
    name: &str,
) -> Result<&'a mut Vec<crystal_core::world::encounters::WildEncounter>> {
    Ok(match name {
        "morning" => &mut table.morning,
        "day" => &mut table.day,
        "night" => &mut table.night,
        _ => anyhow::bail!("invalid habitat phase {name}"),
    })
}
fn add_slot(table: &mut WildEncounterTable, row: &Slot) -> Result<bool> {
    ensure!(
        (row.method == "grass" && (4..=6).contains(&row.index))
            || (row.method == "water" && (1..=2).contains(&row.index)),
        "not an uncommon habitat slot"
    );
    let old_count = all(table)
        .filter(|e| e.species == row.before && e.level == row.level)
        .count();
    let current = phase(table, &row.phase)?
        .get(row.index)
        .context("local encounter slot index")?;
    if current.species == row.after && current.level == row.level {
        ensure!(old_count >= 1, "old exact habitat origin lost");
        return Ok(false);
    }
    ensure!(
        current.species == row.before && current.level == row.level,
        "stale local habitat {}/{}/{:?}/{}[{}]: expected {}@{}, got {}@{}",
        row.map,
        row.method,
        row.zone,
        row.phase,
        row.index,
        row.before,
        row.level,
        current.species,
        current.level
    );
    ensure!(
        old_count >= 2,
        "would remove original habitat origin {}/{}@{}",
        row.map,
        row.before,
        row.level
    );
    ensure!(
        !all(table).any(|e| e.species == row.after),
        "already a resident in this habitat"
    );
    phase(table, &row.phase)?[row.index]
        .species
        .clone_from(&row.after);
    Ok(true)
}
impl GameDataSet {
    /// The same overlay is used by the game runtime and standalone Pokédex
    /// locations exporter. Nothing relies on UI-only prospecting data.
    pub fn materialize_local_habitat_variety(&mut self) -> Result<()> {
        // Mirror the established runtime thaw ecology for the standalone Dex.
        // The route's original table (pre-variation) is the lake's baseline.
        let rainy = self
            .wild_encounters
            .get("MnR20C00R00")
            .map(|r| (r.water_rate, r.water.clone()));
        if let Some((rate, water)) = rainy {
            if let Some(r) = self.wild_encounters.get_mut("MnRainyRiverIcefields") {
                if r.water.is_none() {
                    r.water_rate = rate;
                    r.water = water;
                }
            }
        }
        let rainy_group = self
            .maps
            .get("MnR20C00R00")
            .and_then(|m| m.attributes.fishing_group.clone());
        if let Some(m) = self.maps.get_mut("MnRainyRiverIcefields") {
            m.attributes.fishing_group = rainy_group.clone();
        }
        if let Some(m) = self.map_attributes.get_mut("MnRainyRiverIcefields") {
            m.fishing_group = rainy_group;
        }
        let mut changed = 0;
        for row in &plan().slots {
            ensure!(
                self.pokemon.contains_key(&row.after),
                "unknown local resident {}",
                row.after
            );
            let habitat = self
                .wild_encounters
                .get_mut(&row.map)
                .with_context(|| format!("local habitat {}", row.map))?;
            let table = if let Some(zone) = row.zone.as_deref() {
                ensure!(row.method == "grass", "zone surface");
                &mut habitat
                    .zones
                    .iter_mut()
                    .find(|z| z.id == zone)
                    .with_context(|| format!("local zone {zone}"))?
                    .grass
            } else {
                match row.method.as_str() {
                    "grass" => habitat.grass.as_mut().context("walking habitat")?,
                    "water" => habitat.water.as_mut().context("swimming habitat")?,
                    _ => anyhow::bail!("unreviewed local method"),
                }
            };
            if add_slot(table, row)? {
                changed += 1;
            }
        }
        let mut fish = 0;
        for row in &plan().rods {
            if self.add_local_rod(row)? {
                fish += 1;
            }
        }
        let trees = northstar_headbutt_variety::refine(self)?;
        if changed > 0 || fish > 0 || trees > 0 {
            eprintln!(
                "Northstar local habitat variety: {changed} timed walking/swimming slots, {fish} nighttime rod alternatives, {trees} reviewed tree tables"
            );
        }
        Ok(())
    }
    fn add_local_rod(&mut self, row: &Rod) -> Result<bool> {
        let Some(group) = self.fishing.groups.get(&row.group) else {
            // A few old regional groups can be superseded by later map
            // publications; never recreate an unused header.
            return Ok(false);
        };
        ensure!(
            row.group.starts_with("FISHGROUP_MN_"),
            "nonregional fishing source"
        );
        let marker = format!("MN_LOCAL_NIGHT_{}", row.group);
        if self.fishing.time_groups.contains_key(&marker) {
            return Ok(false);
        }
        if group.bite_threshold == 0 {
            return Ok(false);
        }
        let mut species = BTreeSet::new();
        for table in group.rod_tables.values() {
            for slot in &table.slots {
                species.extend(slot.species.iter().cloned());
                if let Some(clock) = slot
                    .time_group
                    .as_deref()
                    .and_then(|key| self.fishing.time_groups.get(key))
                {
                    species.insert(clock.day_species.clone());
                    species.insert(clock.night_species.clone());
                }
            }
        }
        let Some(new) = row
            .candidates
            .iter()
            .find(|s| !species.contains(*s) && self.pokemon.contains_key(*s))
        else {
            return Ok(false);
        };
        // Add diversity to earned GOOD/SUPER rods only. Preserve Old Rod,
        // bite chance, group index, swarm schedule, threshold and day catch.
        let mut pick = None;
        for rod in [ROD_SUPER, ROD_GOOD] {
            if let Some(table) = group.rod_tables.get(rod) {
                for (i, slot) in table.slots.iter().enumerate().skip(1).rev() {
                    if let Some(old) = slot
                        .species
                        .as_ref()
                        .filter(|_| slot.time_group.is_none() && slot.level > 0)
                    {
                        pick = Some((rod, i, old.clone(), slot.level, slot.threshold));
                        break;
                    }
                }
            }
            if pick.is_some() {
                break;
            }
        }
        let Some((rod, index, old, level, roll)) = pick else {
            return Ok(false);
        };
        self.fishing.time_groups.insert(
            marker.clone(),
            TimeFishEntry {
                day_species: old.clone(),
                day_level: level,
                night_species: new.clone(),
                night_level: level,
            },
        );
        let slot = &mut self
            .fishing
            .groups
            .get_mut(&row.group)
            .unwrap()
            .rod_tables
            .get_mut(rod)
            .unwrap()
            .slots[index];
        slot.species = None;
        slot.time_group = Some(marker);
        // Exact production landing lookup verifies both periods; no new RNG
        // or changes to the normal catch probability/level.
        let day = resolve_fishing_slot(&self.fishing, &row.group, rod, TimeOfDay::Day, roll)?;
        let night = resolve_fishing_slot(&self.fishing, &row.group, rod, TimeOfDay::Night, roll)?;
        ensure!(
            day.species == old
                && night.species == *new
                && day.level == level
                && night.level == level,
            "native rod clock alternative"
        );
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_habitat_plan_covers_twenty_routes_without_conflicting_slots() {
        let p = plan();
        let mut keys = BTreeSet::new();
        for row in &p.slots {
            assert_ne!(row.before, row.after);
            assert!(keys.insert((&row.map, &row.method, &row.zone, &row.phase, row.index)));
        }
        assert!(p.slots.len() >= 250);
        for n in 1..=20 {
            assert!(
                p.slots
                    .iter()
                    .any(|r| r.map.starts_with(&format!("MnR{n:02}")) && r.method == "grass"),
                "route {n}"
            );
        }
        assert!(p.rods.len() >= 40);
    }
    #[test]
    #[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
    fn local_habitat_native_tables_retain_exact_origins_rates_and_rods() -> Result<()> {
        use crystal_core::world::fishing::FISHING_RODS;
        let pack = crate::read_verified_compiled_game_pack(
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("native pack")?,
        )?;
        let mut data = pack.data().clone();
        let mut files = pack.runtime_files().clone();
        data.materialize_late_routes(&mut files)?;
        data.normalize_northstar_species();
        data.materialize_quality_creature_progression()?;
        let baseline = data.wild_encounters.clone();
        let original_fishing = data.fishing.clone();
        data.materialize_local_habitat_variety()?;
        // Route 1's repeated caddis larvae in the optional return-by-Surf
        // pool now make space for a genuinely younger aquatic siphon grub.
        // Test every native percentile, both seasons, and every period; the
        // same source feeds the Guide. Retain the old exact night and
        // morning captures, all grass/cave/rod habitats and unchanged odds.
        {
            use crystal_core::{state::GameState, systems::time::GameDate, world::encounters::{EncounterSurface, select_wild_encounter}};
            let old=&baseline["MnR01C00R00"];
            let now=&data.wild_encounters["MnR01C00R00"];
            let before=old.water.as_ref().context("old local Surf table")?;
            let after=now.water.as_ref().context("new local Surf table")?;
            assert_eq!((&before.day[1].species,before.day[1].level),(&"TESSLARV".to_owned(),22));
            assert_eq!((&after.day[1].species,after.day[1].level),(&"WRIGGLET".to_owned(),22));
            assert_eq!(before.morning,after.morning);
            assert_eq!(before.night[1],after.night[1]);
            assert_eq!(before.day[0],after.day[0]);
            assert_eq!(before.day[2],after.day[2]);
            assert_eq!(old.water_rate,now.water_rate);
            assert!(data.evolutions.0["WRIGGLET"].iter().any(|e|e.level==Some(30)),"return-by-Surf nursery precedes evolution");
            for date in [GameDate::new(2026,7,1),GameDate::new(2026,1,3)] {
                for (period,hour,tess,grub) in [(TimeOfDay::Morning,7,10,0),(TimeOfDay::Day,12,0,30),(TimeOfDay::Night,22,30,0)] {
                    let mut state=GameState::reset_wram_for_new_game();
                    state.time.update_server_datetime(date,hour,0,0);
                    let guide=data.guide_encounter_snapshot(&state,now,EncounterSurface::Water,true).context("actual local water preview")?;
                    assert_eq!(guide.water_rate,now.water_rate);
                    assert_eq!(guide.water,now.water);
                    let mut counts=(0,0);
                    for roll in 1..=100 {
                        let catch=select_wild_encounter(&guide,&data.encounter_slot_tables,EncounterSurface::Water,period,roll,0)?.context("actual native Surf slot")?;
                        match catch.encounter.species.as_str() {
                            "TESSLARV"=>counts.0+=1,
                            "WRIGGLET"=>{counts.1+=1; assert_eq!(catch.level,22);},
                            _=>{},
                        }
                    }
                    assert_eq!(counts,(tess,grub),"preserve exact timed Surf odds");
                }
            }
            assert!(data.saved_wild_encounter_exists("MnR01C00R00","TESSLARV",22));
            assert!(data.saved_wild_encounter_exists("MnR01C00R00","TESSLARV",24));
        }
        let mut habitats = BTreeSet::new();
        for row in &plan().slots {
            assert!(
                data.saved_wild_encounter_exists(&row.map, &row.before, row.level),
                "old origin {}",
                row.map
            );
            assert!(
                data.saved_wild_encounter_exists(&row.map, &row.after, row.level),
                "new origin {}",
                row.map
            );
            use crystal_core::world::encounters::{
                EncounterSurface, choose_slot_from_percent, select_wild_encounter,
            };
            let mut native = data.wild_encounters[&row.map].clone();
            if let Some(zone) = &row.zone {
                native.grass = Some(
                    native
                        .zones
                        .iter()
                        .find(|z| &z.id == zone)
                        .unwrap()
                        .grass
                        .clone(),
                );
            }
            let surface = if row.method == "water" {
                EncounterSurface::Water
            } else {
                EncounterSurface::Grass
            };
            let time = match row.phase.as_str() {
                "morning" => TimeOfDay::Morning,
                "day" => TimeOfDay::Day,
                "night" => TimeOfDay::Night,
                _ => unreachable!(),
            };
            let count = if row.method == "water" { 3 } else { 7 };
            let roll = (1..=100)
                .find(|&roll| {
                    choose_slot_from_percent(&data.encounter_slot_tables, surface, count, roll).ok()
                        == Some(row.index)
                })
                .context("native slot probability")?;
            let catch = select_wild_encounter(
                &native,
                &data.encounter_slot_tables,
                surface,
                time,
                roll,
                0,
            )?
            .context("native catch selection")?;
            assert_eq!(catch.encounter.species, row.after);
            assert_eq!(catch.level, row.level);
            habitats.insert(&row.map);
        }
        assert!(habitats.len() >= 100);
        for (name, old) in &baseline {
            let new = &data.wild_encounters[name];
            assert_eq!(old.grass_rates, new.grass_rates);
            if name != "MnRainyRiverIcefields" {
                assert_eq!(old.water_rate, new.water_rate);
            }
            assert_eq!(old.swarm_overrides, new.swarm_overrides);
            let preserve = |before: &WildEncounterTable, after: &WildEncounterTable| {
                for encounter in all(before) {
                    assert!(
                        all(after).any(|e| e == encounter),
                        "lost origin {name}/{}",
                        encounter.species
                    );
                }
                for (a, b) in [
                    (&before.morning, &after.morning),
                    (&before.day, &after.day),
                    (&before.night, &after.night),
                ] {
                    assert_eq!(a.len(), b.len());
                    assert!(a.iter().zip(b).all(|(a, b)| a.level == b.level));
                }
            };
            if let Some(t) = &old.grass {
                preserve(t, new.grass.as_ref().unwrap());
            }
            if let Some(t) = &old.water {
                preserve(t, new.water.as_ref().unwrap());
            }
            for (a, b) in old.zones.iter().zip(&new.zones) {
                assert_eq!(a.id, b.id);
                assert_eq!(a.grass_rates, b.grass_rates);
                preserve(&a.grass, &b.grass);
            }
        }
        let nights = data
            .fishing
            .time_groups
            .keys()
            .filter(|k| k.starts_with("MN_LOCAL_NIGHT_"))
            .count();
        assert!(nights >= 20, "meaningful local rod variety: {nights}");
        for (id, old) in &original_fishing.groups {
            let new = &data.fishing.groups[id];
            assert_eq!(old.source_index, new.source_index);
            assert_eq!(old.bite_threshold, new.bite_threshold);
            for rod in FISHING_RODS {
                if let (Some(a), Some(b)) = (old.rod_tables.get(*rod), new.rod_tables.get(*rod)) {
                    assert_eq!(a.slots.len(), b.slots.len());
                    for (a, b) in a.slots.iter().zip(&b.slots) {
                        assert_eq!(a.threshold, b.threshold);
                        assert_eq!(a.level, b.level);
                    }
                    if *rod == "OLD_ROD" {
                        assert_eq!(a, b);
                    }
                }
            }
        }
        assert_eq!(original_fishing.swarm_rules, data.fishing.swarm_rules);
        let after = data.wild_encounters.clone();
        let fish = data.fishing.clone();
        data.materialize_local_habitat_variety()?;
        assert_eq!(after, data.wild_encounters);
        assert_eq!(fish, data.fishing);
        Ok(())
    }
}
