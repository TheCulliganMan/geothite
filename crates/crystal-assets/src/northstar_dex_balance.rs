//! Role-based regional Dex balance, projected identically into native gameplay
//! and web Pokédex. Exact active 2603 species identities and 6075a9b5 prior
//! changes were audited; no old move is taken from a saved individual partner.
use crate::{GameDataSet, LearnsetEntry};
use anyhow::{Context, Result, ensure};
use crystal_core::models::{BaseStats, PokemonSpecies};
use serde::Deserialize;
use std::{collections::BTreeSet, sync::OnceLock};

#[derive(Deserialize)]
struct Plan {
    schema: u8,
    records: Vec<Record>,
}
#[derive(Deserialize)]
struct Record {
    species: String,
    int_id: u16,
    types: Vec<String>,
    successor: Option<String>,
    before: BaseStats,
    after: BaseStats,
    learn_before: Option<Vec<LearnsetEntry>>,
    learn_after: Option<Vec<LearnsetEntry>>,
}
fn plan() -> &'static Plan {
    static PLAN: OnceLock<Plan> = OnceLock::new();
    PLAN.get_or_init(|| {
        let p: Plan = serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/dex-balance-20261227.json"
        ))
        .expect("audited Northstar Dex plan");
        assert_eq!(p.schema, 1);
        assert_eq!(p.records.len(), 225);
        p
    })
}
fn bst(b: BaseStats) -> u16 {
    b.hp + b.attack + b.defense + b.speed + b.special_attack + b.special_defense
}
fn display_type(t: &str) -> &str {
    if t == "PSYCHIC_TYPE" { "PSYCHIC" } else { t }
}

impl GameDataSet {
    /// Accept only an exact prior Northstar species profile, after the older
    /// typing and first-form migration. Unknown data and custom mods are not
    /// silently changed, and already-updated saves are idempotent.
    pub fn normalize_dex_balance_record(species: &mut PokemonSpecies) -> bool {
        let Some(r) = plan().records.iter().find(|r| {
            r.species == species.id
                && r.int_id == species.int_id
                && r.before != r.after
                && r.before == species.base_stats
        }) else {
            return false;
        };
        species.base_stats = r.after;
        true
    }
    /// Same precise deterministic learned-move projection for runtime and web
    /// exporter. Actual old move IDs remain in the global move catalog.
    pub fn normalize_dex_balance_learnset(
        species: &str,
        rows: &mut Vec<LearnsetEntry>,
    ) -> Result<()> {
        let Some(r) = plan().records.iter().find(|r| r.species == species) else {
            return Ok(());
        };
        let (Some(before), Some(after)) = (&r.learn_before, &r.learn_after) else {
            return Ok(());
        };
        if rows == after {
            return Ok(());
        }
        ensure!(
            rows == before,
            "stale native Dex learnset preimage {species}"
        );
        *rows = after.clone();
        Ok(())
    }
    /// Run after the previous quality creature progression overlay so the
    /// first-form gains and local habitat corrections remain authoritative.
    pub fn materialize_dex_balance(&mut self) -> Result<()> {
        for r in &plan().records {
            let s = self
                .pokemon
                .get_mut(&r.species)
                .with_context(|| format!("active Dex species {}", r.species))?;
            ensure!(
                s.int_id == r.int_id,
                "stale Dex species identity {}",
                r.species
            );
            Self::normalize_dex_balance_record(s);
            ensure!(
                s.base_stats == r.after,
                "stale Dex base stat preimage {}",
                r.species
            );
            let first = display_type(&s.type1);
            let second = display_type(&s.type2);
            let tags = if first == second {
                vec![first]
            } else {
                vec![first, second]
            };
            ensure!(
                tags == r.types.iter().map(String::as_str).collect::<Vec<_>>(),
                "unexpected native types {}",
                r.species
            );
            let rows = self
                .learnsets
                .get_mut(&r.species)
                .with_context(|| format!("active learnset {}", r.species))?;
            Self::normalize_dex_balance_learnset(&r.species, rows)?;
            let mut seen = BTreeSet::new();
            let mut last = 0;
            let mut count = 0;
            for move_row in rows.iter() {
                ensure!(
                    self.moves.contains_key(&move_row.1),
                    "unknown natural move {}/{}",
                    r.species,
                    move_row.1
                );
                ensure!(
                    seen.insert(&move_row.1),
                    "duplicate natural move {}/{}",
                    r.species,
                    move_row.1
                );
                ensure!(move_row.0 >= last, "unsorted native lesson {}", r.species);
                if move_row.0 == last {
                    count += 1
                } else {
                    last = move_row.0;
                    count = 1
                };
                ensure!(
                    last == 1 || count <= 2,
                    "too many simultaneous lessons {}/{}",
                    r.species,
                    last
                );
            }
        }
        // Check actual family continuity after every profile was installed.
        for r in &plan().records {
            if let Some(next) = &r.successor {
                let a = &self.pokemon[&r.species];
                let b = &self.pokemon[next];
                ensure!(
                    bst(b.base_stats) > bst(a.base_stats),
                    "evolution BST must rise {} -> {next}",
                    r.species
                );
                ensure!(
                    [a.type1.as_str(), a.type2.as_str()]
                        .iter()
                        .all(|t| *t == b.type1 || *t == b.type2),
                    "evolution cannot discard a type {} -> {next}",
                    r.species
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::models::Dv;
    #[test]
    fn dex_balance_covers_every_original_species_and_real_role_tiers() {
        let p = plan();
        assert_eq!(p.records.len(), 225);
        assert_eq!(
            p.records
                .iter()
                .map(|r| r.int_id)
                .collect::<BTreeSet<_>>()
                .len(),
            225
        );
        assert_eq!(p.records.iter().filter(|r| r.before != r.after).count(), 61);
        assert_eq!(
            p.records.iter().filter(|r| r.learn_after.is_some()).count(),
            43
        );
        let find = |n: &str| p.records.iter().find(|r| r.species == n).unwrap();
        assert_eq!(bst(find("TUSSNIP").after), 230);
        assert_eq!(bst(find("SILKSOD").after), 310);
        assert_eq!(bst(find("DAKOTASKIP").after), 420);
        assert_eq!(bst(find("POUCHID").after), 318);
        assert_eq!(bst(find("PORTABEAU").after), 405);
        assert_eq!(bst(find("VOYAGEAR").after), 530);
        let porter = find("PORTABEAU").after;
        let final_form = find("VOYAGEAR").after;
        assert_eq!(porter.speed - final_form.speed, 12);
        assert_eq!(final_form.attack - porter.attack, 45);
        assert_eq!(final_form.defense - porter.defense, 36);
        assert_eq!(bst(find("WRIGGLET").after), 300);
        assert_eq!(bst(find("PUPUMP").after), 420);
        assert_eq!(bst(find("MOSQUITAN").after), 600);
        assert!(find("CLOISTERRA").after.defense >= 140 && find("CLOISTERRA").after.speed <= 30);
        for r in &p.records {
            let mut species = PokemonSpecies::new_for_tests(&r.species, r.before);
            species.int_id = r.int_id;
            assert_eq!(
                GameDataSet::normalize_dex_balance_record(&mut species),
                r.before != r.after
            );
            assert_eq!(species.base_stats, r.after);
            assert!(!GameDataSet::normalize_dex_balance_record(&mut species));
            if let (Some(before), Some(after)) = (&r.learn_before, &r.learn_after) {
                let mut rows = before.clone();
                GameDataSet::normalize_dex_balance_learnset(&r.species, &mut rows).unwrap();
                assert_eq!(&rows, after);
                GameDataSet::normalize_dex_balance_learnset(&r.species, &mut rows).unwrap();
                assert_eq!(&rows, after);
            }
        }
    }
    #[test]
    fn caught_move_identity_receipt_is_narrow_and_preserves_old_profiles() {
        let get = |id: &str| plan().records.iter().find(|r| r.species == id).unwrap();
        for (id, mv, level) in [
            ("TESSLARV", "LEECH_LIFE", 1),
            ("TESSLARV", "HATCH_CLOUD", 33),
            ("CRISPIP", "MEGA_DRAIN", 18),
            ("POTHOLLOW", "WATER_PULSE", 32),
            ("PIKELING", "WATER_PULSE", 36),
            ("LOOBIT", "WATER_PULSE", 39),
            ("CLINKLAW", "FURY_CUTTER", 1),
            ("KNOTLET", "TWISTER", 7),
            ("HUSHBAT", "GUST", 1),
            ("DEEPULSE", "GALE_ARC", 31),
        ] {
            let r = get(id);
            assert!(
                r.learn_after
                    .as_ref()
                    .unwrap()
                    .iter()
                    .any(|x| x.0 == level && x.1 == mv)
            );
        }
    }

    #[test]
    #[ignore = "requires exact external native Northstar pack"]
    fn dex_caught_moves_cover_real_authored_wild_slots_without_battle_rewrites() -> Result<()> {
        use crystal_core::world::encounters::WildEncounterTable;
        let path =
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("verified native pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let mut data = pack.data().clone();
        crate::lakecountry_lessons::apply(&mut data);
        data.normalize_northstar_species();
        data.materialize_quality_creature_progression()?;
        const TARGETS: [&str; 8] = [
            "TESSLARV",
            "CRISPIP",
            "POTHOLLOW",
            "PIKELING",
            "LOOBIT",
            "CLINKLAW",
            "KNOTLET",
            "HUSHBAT",
        ];
        let mut samples = Vec::new();
        let mut table = |t: &WildEncounterTable| {
            for slot in t.morning.iter().chain(&t.day).chain(&t.night) {
                if TARGETS.contains(&slot.species.as_str()) {
                    samples.push((slot.species.clone(), slot.level));
                }
            }
        };
        for map in data.wild_encounters.values() {
            if let Some(t) = &map.grass {
                table(t);
            }
            if let Some(t) = &map.water {
                table(t);
            }
            for z in &map.zones {
                table(&z.grass);
            }
            for swarm in map.swarm_overrides.values() {
                table(&swarm.grass);
            }
        }
        let bad = |d: &GameDataSet| -> Result<usize> {
            let mut count = 0;
            for (id, level) in &samples {
                let mon = d.create_pokemon(id, *level, Dv::default())?;
                if !mon.moves.iter().any(|m| {
                    let def = &d.moves[&m.name];
                    def.power > 0
                        && (def.move_type == mon.species.type1
                            || def.move_type == mon.species.type2)
                }) {
                    count += 1;
                }
            }
            Ok(count)
        };
        let before = bad(&data)?;
        data.materialize_dex_balance()?;
        let after = bad(&data)?;
        assert!(
            before >= 100,
            "source-pack fixtures must actually contain the audited gap: {before}"
        );
        assert_eq!(
            after, 0,
            "every selected authored catch slot has a damaging same-type move"
        );
        let bat = data.create_pokemon("DEEPULSE", 39, Dv::default())?;
        assert!(bat.moves.iter().any(|m| m.name == "GALE_ARC"));
        assert!(bat.moves.iter().any(|m| m.name == "PSYCHIC_M"));
        eprintln!(
            "actual native authored wild slots {}: no STAB {before} -> {after}; Deepulse {:?}",
            samples.len(),
            bat.moves
        );
        Ok(())
    }
    #[test]
    #[ignore = "requires exact external native Northstar pack"]
    fn dex_balance_all_225_native_stats_learnsets_and_installed_types() -> Result<()> {
        let path =
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("verified native pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let mut data = pack.data().clone();
        crate::lakecountry_lessons::apply(&mut data);
        data.normalize_northstar_species();
        data.materialize_quality_creature_progression()?;
        data.materialize_dex_balance()?;
        for r in &plan().records {
            let native = &data.pokemon[&r.species];
            assert_eq!(native.base_stats, r.after);
            for level in [8, 30, 50, 65] {
                let mon = data.create_pokemon(&r.species, level, Dv::default())?;
                assert_eq!(mon.species, native.clone());
                assert!(
                    !mon.moves.is_empty(),
                    "{} has usable learned moves",
                    r.species
                );
                assert!(mon.moves.iter().all(|m| data.moves.contains_key(&m.name)));
            }
            if let Some(after) = &r.learn_after {
                assert_eq!(&data.learnsets[&r.species], after);
            }
        }
        let snapshot = data.learnsets.clone();
        data.materialize_dex_balance()?;
        assert_eq!(data.learnsets, snapshot);
        Ok(())
    }
}
