//! Exact released regional ecology and modest first-form balance corrections.
//! No species ID, evolution method, acquisition gate, machine, or saved move
//! is removed. Tables retain every old map/species origin and encounter rate.
use anyhow::{Context, Result, ensure};
use crystal_core::models::{BaseStats, PokemonSpecies};
use serde::Deserialize;
use std::sync::OnceLock;

use crate::GameDataSet;

#[derive(Deserialize)]
struct Plan {
    schema: u8,
    nurseries: Vec<Slot>,
    stats: Vec<Profile>,
    lessons: Vec<Lesson>,
}
#[derive(Deserialize)]
struct Slot {
    map: String,
    method: String,
    zone: Option<String>,
    phase: String,
    index: usize,
    species: String,
    before: u8,
    after: u8,
    replacement: Option<String>,
}
#[derive(Deserialize)]
struct Profile {
    species: String,
    int_id: u16,
    before: BaseStats,
    after: BaseStats,
}
#[derive(Deserialize)]
struct Lesson {
    species: String,
    move_id: String,
    before: Option<u8>,
    after: u8,
}
fn plan() -> &'static Plan {
    static PLAN: OnceLock<Plan> = OnceLock::new();
    PLAN.get_or_init(|| {
        let plan: Plan = serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/quality-progression-20261227.json"
        ))
        .expect("reviewed Northstar creature progression");
        assert_eq!(plan.schema, 1);
        plan
    })
}
impl GameDataSet {
    /// Exact prior species records are accepted for old save migration;
    /// arbitrary third-party or already changed stats are not overwritten.
    pub(crate) fn quality_creature_record(species: &mut PokemonSpecies) -> bool {
        let Some(row) = plan().stats.iter().find(|row| {
            species.id == row.species
                && species.int_id == row.int_id
                && species.base_stats == row.before
        }) else {
            return false;
        };
        species.base_stats = row.after;
        true
    }

    /// Same unambiguous learnset projection for game and standalone Dex
    /// authoring. Already learned moves on individual partners are untouched.
    pub fn quality_creature_lessons(
        species: &str,
        rows: &mut Vec<crate::LearnsetEntry>,
    ) -> Result<()> {
        for lesson in plan().lessons.iter().filter(|r| r.species == species) {
            if rows
                .iter()
                .any(|r| r.0 == lesson.after && r.1 == lesson.move_id)
            {
                continue;
            }
            if let Some(before) = lesson.before {
                let old = rows
                    .iter_mut()
                    .find(|r| r.0 == before && r.1 == lesson.move_id)
                    .with_context(|| format!("stale {species} lesson {}", lesson.move_id))?;
                old.0 = lesson.after;
            } else {
                ensure!(
                    !rows.iter().any(|r| r.1 == lesson.move_id),
                    "unexpected prior {species} lesson"
                );
                rows.push(crate::LearnsetEntry(lesson.after, lesson.move_id.clone()));
            }
            rows.sort_by_key(|r| r.0);
        }
        Ok(())
    }

    /// Apply on effective 2603 regional data after terrain/encounter overlays.
    /// Exact slots are projected into the Guide and saved-battle validation.
    pub fn materialize_quality_creature_progression(&mut self) -> Result<()> {
        for p in &plan().stats {
            let species = self
                .pokemon
                .get_mut(&p.species)
                .with_context(|| p.species.clone())?;
            ensure!(
                species.int_id == p.int_id,
                "stale species identity {}",
                p.species
            );
            Self::quality_creature_record(species);
            ensure!(
                species.base_stats == p.after,
                "stale stat preimage {}",
                p.species
            );
        }
        for l in &plan().lessons {
            ensure!(
                self.moves.contains_key(&l.move_id),
                "unknown native lesson {}",
                l.move_id
            );
            let rows = self
                .learnsets
                .get_mut(&l.species)
                .with_context(|| l.species.clone())?;
            Self::quality_creature_lessons(&l.species, rows)?;
        }
        for slot in &plan().nurseries {
            ensure!(
                self.pokemon.contains_key(&slot.species),
                "unknown resident {}",
                slot.species
            );
            let new = slot.replacement.as_ref().unwrap_or(&slot.species);
            ensure!(self.pokemon.contains_key(new), "unknown new resident {new}");
            let habitat = self
                .wild_encounters
                .get_mut(&slot.map)
                .with_context(|| format!("native habitat {}", slot.map))?;
            let table = if let Some(zone) = &slot.zone {
                ensure!(slot.method == "grass", "non-grass zone");
                &mut habitat
                    .zones
                    .iter_mut()
                    .find(|z| z.id == *zone)
                    .with_context(|| format!("native habitat zone {zone}"))?
                    .grass
            } else {
                match slot.method.as_str() {
                    "grass" => habitat.grass.as_mut().context("native grass")?,
                    "water" => habitat.water.as_mut().context("native water")?,
                    _ => anyhow::bail!("unknown ecology method"),
                }
            };
            let row = match slot.phase.as_str() {
                "morning" => &mut table.morning,
                "day" => &mut table.day,
                "night" => &mut table.night,
                _ => anyhow::bail!("unknown ecology phase"),
            }
            .get_mut(slot.index)
            .context("native ecology slot")?;
            if row.species == *new && row.level == slot.after {
                continue;
            }
            ensure!(
                row.species == slot.species && row.level == slot.before,
                "stale ecology preimage {}/{}:{}[{}]: {:?}",
                slot.map,
                slot.method,
                slot.phase,
                slot.index,
                row
            );
            row.species = new.clone();
            row.level = slot.after;
        }
        for slot in &plan().nurseries {
            // Prior battle/resume origins are retained, as are the new
            // young native levels. No blanket allowance for unrelated fauna.
            ensure!(
                self.saved_wild_encounter_exists(&slot.map, &slot.species, slot.before),
                "lost prior save origin {} {}",
                slot.map,
                slot.species
            );
            ensure!(
                self.saved_wild_encounter_exists(
                    &slot.map,
                    slot.replacement.as_ref().unwrap_or(&slot.species),
                    slot.after
                ),
                "missing new ecology origin {}",
                slot.map
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::{models::Dv, state::GameState};
    use std::collections::BTreeSet;
    #[test]
    fn quality_creature_plan_is_precise_and_has_real_first_form_gains() {
        let p = plan();
        assert_eq!(p.nurseries.len(), 72);
        assert_eq!(p.stats.len(), 16);
        assert_eq!(p.lessons.len(), 6);
        let distinct: BTreeSet<_> = p
            .nurseries
            .iter()
            .map(|r| (&r.map, &r.method, &r.zone, &r.phase, r.index))
            .collect();
        assert_eq!(
            distinct.len(),
            p.nurseries.len(),
            "no competing edits of one physical slot"
        );
        for row in &p.stats {
            let total = |v: BaseStats| {
                v.hp + v.attack + v.defense + v.speed + v.special_attack + v.special_defense
            };
            assert!((20..=40).contains(&(total(row.after) - total(row.before))));
            let mut exact = PokemonSpecies::new_for_tests(&row.species, row.before);
            exact.int_id = row.int_id;
            assert!(GameDataSet::quality_creature_record(&mut exact));
            assert_eq!(exact.base_stats, row.after);
            assert!(!GameDataSet::quality_creature_record(&mut exact));
        }
    }

    /// The lower-level Rainy River nursery is Lv29, but a physical Steel
    /// Scraplow previously forgot both native Steel attacks before that
    /// catch. Re-time the modest 45-power spike, not a stronger attack.
    #[test]
    #[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
    fn scraplow_native_steel_lesson_survives_first_form_refuge_and_old_partner() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("verified native pack")?;
        let pack=crate::read_verified_compiled_game_pack(path)?;
        let mut data=pack.data().clone();
        data.normalize_northstar_species();
        let old_rows=data.learnsets["SCRAPLOW"].clone();
        assert!(old_rows.iter().any(|r|r.0==16 && r.1=="RAIL_SPIKE"));
        let old=data.create_pokemon("SCRAPLOW",16,Dv::default())?;
        assert!(old.moves.iter().any(|m|m.name=="RAIL_SPIKE"));
        let untouched=old.clone();
        data.materialize_quality_creature_progression()?;
        assert_eq!(data.pokemon["SCRAPLOW"],old.species);
        assert_eq!(data.moves["RAIL_SPIKE"].source_index,330);
        assert_eq!(data.moves["RAIL_SPIKE"].move_type,"STEEL");
        assert_eq!(data.moves["RAIL_SPIKE"].power,45);
        let actual=&data.learnsets["SCRAPLOW"];
        let mut expected=old_rows;
        expected.iter_mut().find(|r|r.0==16 && r.1=="RAIL_SPIKE").expect("exact legacy lesson").0=24;
        expected.sort_by_key(|r|r.0);
        assert_eq!(actual,&expected);
        for level in 16..=23 {
            let mon=data.create_pokemon("SCRAPLOW",level,Dv::default())?;
            assert!(mon.moves.iter().any(|m|m.name=="METAL_CLAW"),"early Steel attack at Lv{level}");
        }
        for level in 24..=29 {
            let mut mon=data.create_pokemon("SCRAPLOW",level,Dv::default())?;
            data.equip_wild_challenge_moves(&mut mon,"MnRainyRiverIcefields")?;
            assert!(mon.moves.iter().any(|m|m.name=="RAIL_SPIKE"),"native wild Steel attack Lv{level}");
            if level==29 {
                assert_eq!(mon.moves.iter().map(|m|m.name.as_str()).collect::<Vec<_>>(),
                    ["ICE_SHARD","RAPID_SPIN","RAIL_SPIKE","ICY_WIND"]);
            }
        }
        assert!(data.saved_wild_encounter_exists("MnRainyRiverIcefields","SCRAPLOW",29));
        // Exact prior partner remains valid with the earlier learned move;
        // neither serialization-facing identity nor move state is rewritten.
        data.validate_saved_pokemon_reference("old_scraplow",&old)?;
        assert_eq!(old,untouched);
        data.materialize_quality_creature_progression()?;
        assert_eq!(data.learnsets["SCRAPLOW"],expected);
        Ok(())
    }

    #[test]
    #[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
    fn quality_creature_native_pack_habitats_preserve_young_scaling_and_old_origins() -> Result<()>
    {
        let path =
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("verified native pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let mut data = pack.data().clone();
        data.normalize_northstar_species();
        data.materialize_quality_creature_progression()?;
        let mut state = GameState::default();
        for mon in ["VOYAGEAR", "FORTIGARD", "MUDMENDER"] {
            assert!(state.storage.party.add_pokemon(data.create_pokemon(
                mon,
                80,
                Dv::default()
            )?));
        }
        state.sync_party_from_storage();
        state.badges.johto = [true; 8];
        let mut young = BTreeSet::new();
        for slot in &plan().nurseries {
            let mon = slot.replacement.as_ref().unwrap_or(&slot.species);
            assert!(data.saved_wild_encounter_exists(&slot.map, &slot.species, slot.before));
            let native = data.ordinary_challenge_level(&state, &slot.map, slot.after, 2, 0);
            let scaled = data.ordinary_challenge_level(&state, &slot.map, slot.after, 2, 1);
            assert_eq!(native, slot.after);
            assert!(scaled >= 77);
            assert!(data.saved_wild_encounter_exists(&slot.map, mon, native));
            assert!(data.saved_wild_encounter_exists(&slot.map, mon, scaled));
            if data
                .evolutions
                .0
                .get(mon)
                .into_iter()
                .flatten()
                .any(|e| e.method == "LEVEL" && e.level.is_some_and(|l| native < l))
            {
                young.insert(mon.clone());
            }
            assert_eq!(
                data.create_pokemon(mon, native, Dv::default())?.species.id,
                *mon
            );
            assert_eq!(
                data.create_pokemon(mon, scaled, Dv::default())?.species.id,
                *mon
            );
        }
        assert!(
            young.len() >= 35,
            "35 first/middle forms now have authentic lower-level native slots"
        );
        // Idempotence matters for distinct exporter and runtime composition.
        let before = data.wild_encounters.clone();
        data.materialize_quality_creature_progression()?;
        assert_eq!(data.wild_encounters, before);
        for p in &plan().stats {
            assert_eq!(data.pokemon[&p.species].base_stats, p.after);
            assert_eq!(
                data.create_pokemon(&p.species, 20, Dv::default())?
                    .species
                    .base_stats,
                p.after
            );
        }
        Ok(())
    }
}
