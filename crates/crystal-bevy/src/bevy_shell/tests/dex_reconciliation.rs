//! Opt-in export from the same verified runtime used by the native field guide.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    mark_runtime_snapshot_dirty, open_visible_pokedex_menu, regional_dex_areas, screen, setup,
};

fn slots(data: &GameDataSet) -> BTreeMap<&str, Vec<Value>> {
    let mut result = BTreeMap::<&str, Vec<Value>>::new();
    for (map, wild) in &data.wild_encounters {
        if !map.starts_with("Mn") {
            continue;
        }
        let tables = [
            ("grass", wild.grass.as_ref(), None),
            ("water", wild.water.as_ref(), None),
        ];
        for (method, table, zone) in tables.into_iter().chain(
            wild.zones
                .iter()
                .map(|z| ("grass", Some(&z.grass), Some(&z.id))),
        ) {
            let Some(t) = table else { continue };
            for (time, entries) in [
                ("morning", &t.morning),
                ("day", &t.day),
                ("night", &t.night),
            ] {
                for slot in entries {
                    let mut entry =
                        json!({"map": map, "method": method, "time": time, "level": slot.level});
                    if let Some(zone) = zone {
                        entry["zone"] = json!(zone);
                    }
                    result.entry(&slot.species).or_default().push(entry);
                }
            }
        }
    }
    result
}

fn kind(value: &str) -> &str {
    match value {
        "PSYCHIC_TYPE" => "PSYCHIC",
        other => other,
    }
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK and POKEDEX_RENDER_DIR"]
fn northstar_effective_dex_records_and_water_starter() -> Result<()> {
    let mut c = setup()?;
    let out = PathBuf::from(std::env::var("POKEDEX_RENDER_DIR")?);
    fs::create_dir_all(&out)?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)?;
    for id in ["BIRCHIT", "PORTABEAU", "VOYAGEAR"] {
        c.shell.shell.record_pokedex_caught(id)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    open_visible_pokedex_menu(&mut c.shell)?;
    let s = c.shell.shell.presentation_snapshot()?;
    c.shell.pokedex_detail_open = true;
    for (number, id, secondary) in [
        (7, "BIRCHIT", "WATER"),
        (8, "PORTABEAU", "WATER"),
        (9, "VOYAGEAR", "FIGHTING"),
    ] {
        c.shell.pokedex_cursor = s
            .pokemon
            .iter()
            .position(|p| p.species_id == id)
            .context("starter")?;
        let mon = &s.pokemon[c.shell.pokedex_cursor];
        assert_eq!(mon.minnesota_dex_number, Some(number));
        assert_eq!(
            (mon.type1.as_str(), mon.type2.as_str()),
            ("WATER", secondary)
        );
        c.shell.pokedex_controls.stats_open = false;
        let detail = screen(&c, id, true)?;
        assert!(!detail.contains("NORMAL"), "{detail}");
        c.shell.pokedex_controls.stats_open = true;
        screen(&c, &format!("{id}-stats"), false)?;
    }
    let runtime = &c.shell.runtime;
    let data = runtime.data();
    // A label-only regression could still misapply the old Fighting matchup.
    // Run the actual battle damage module against the effective runtime types.
    use crystal_core::battle::damage::calculate_type_effectiveness_multiplier;
    for (id, expected, attack, numerator, denominator) in [
        ("PIKELING", ["WATER", "WATER"], "POISON", 1, 1),
        ("PIKEMAN", ["WATER", "STEEL"], "POISON", 0, 1),
        ("MUSKETUNGE", ["WATER", "STEEL"], "POISON", 0, 1),
        ("PORTABEAU", ["WATER", "WATER"], "GHOST", 1, 1),
        ("VOYAGEAR", ["WATER", "FIGHTING"], "GHOST", 1, 1),
    ] {
        let p = &data.pokemon[id];
        assert_eq!([p.type1.as_str(), p.type2.as_str()], expected);
        let mut types = vec![p.type1.clone(), p.type2.clone()];
        types.dedup();
        let damage =
            calculate_type_effectiveness_multiplier(&data.type_effectiveness, attack, &types)
                .expect("effective damage chart");
        assert_eq!(
            damage.numerator * denominator,
            numerator * damage.denominator,
            "{id} vs {attack}"
        );
    }
    let roster: Value = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/pokemon/roster.json"
    ))?;
    let names: BTreeMap<_, _> = roster["families"]
        .as_array()
        .context("families")?
        .iter()
        .flat_map(|family| family["members"].as_array().into_iter().flatten())
        .map(|member| {
            (
                member["name"].as_str().expect("name").to_ascii_uppercase(),
                member,
            )
        })
        .collect();
    let mut encounters = slots(data);
    let mut records = BTreeMap::new();
    let mut areas = Vec::new();
    for mon in s.pokemon.iter() {
        let Some(number) = mon.minnesota_dex_number else {
            continue;
        };
        let k = &mon.species_id;
        let species = &data.pokemon[k];
        assert_eq!(mon.base_stats, species.base_stats);
        assert_eq!(mon.type1, species.type1);
        assert_eq!(mon.type2, species.type2);
        let d = &data.pokedex_entries[k];
        let mut types = vec![kind(&mon.type1), kind(&mon.type2)];
        types.dedup();
        let mut evolutions = json!(
            data.evolutions
                .0
                .get(k)
                .map(Vec::as_slice)
                .unwrap_or_default()
        );
        for evolution in evolutions.as_array_mut().expect("evolution array") {
            evolution
                .as_object_mut()
                .expect("evolution")
                .retain(|_, v| !v.is_null());
        }
        let member = names[k];
        // Release the same typing in the native and web dex; the authored
        // active evolution lines deliberately add or retain types, not swap
        // them out midway. No cut-proposal type is imposed on the live roster.
        assert_eq!(json!(types), member["types"], "{k} canonical types");
        for evolution in data.evolutions.0.get(k).into_iter().flatten() {
            let next = &data.pokemon[&evolution.species];
            assert!(
                types
                    .iter()
                    .all(|t| *t == kind(&next.type1) || *t == kind(&next.type2)),
                "{k} drops a type on evolution to {}",
                evolution.species
            );
        }
        let record = json!({
            "id": member["id"], "name": member["name"], "runtime_name": k, "number": number,
            "types": types, "base_stats": mon.base_stats, "evolutions": evolutions,
            "level_moves": data.learnsets[k], "tmhm_moves": mon.tmhm_learnset,
            "egg_moves": data.egg_moves.get(k).cloned().unwrap_or_else(|| json!([])),
            "encounters": encounters.remove(k.as_str()).unwrap_or_default(),
            "classification": d.classification, "height_inches": d.height_digits / 100 * 12 + d.height_digits % 100,
            "weight_tenths_lb": d.weight_digits, "dex_pages": d.pages,
            "catch_rate": mon.catch_rate, "growth_rate": mon.growth_rate, "base_exp": mon.base_exp,
            "held_items": [mon.item1, mon.item2], "gender_ratio": mon.gender_ratio,
            "egg_groups": [mon.egg_group1, mon.egg_group2], "hatch_cycles": mon.step_cycles_to_hatch,
        });
        assert!(records.insert(number, record).is_none());
        let sites = regional_dex_areas::collect(data, k, &s.roaming_pokemon)?;
        let entries: Vec<_> = sites.iter().map(|a| json!({
            "name": a.name, "method": a.method, "time": a.availability(), "chance": a.chance,
        })).collect();
        areas.push(json!({"id": member["id"], "areas": entries}));
    }
    assert!(records.keys().copied().eq(1..=225));
    let mut moves = BTreeMap::new();
    for (id, mov) in &data.moves {
        let mut row = json!(mov);
        row["category"] = json!(data.type_categories.moves.get(id));
        row["display_name"] = json!(data.move_names[usize::from(mov.source_index) - 1]);
        row["type"] = json!(kind(row["type"].as_str().context("move type")?));
        moves.insert(id, row);
    }
    let mut pack = fs::File::open(std::env::var("CRYSTAL_KEEPSAKES_PACK")?)?;
    let mut hash = Sha256::new();
    std::io::copy(&mut pack, &mut hash)?;
    let provenance = json!({
        "pack_sha256": format!("{:x}", hash.finalize()), "pack_content_hash": runtime.pack_identity().content_hash,
        "species": records.len(), "moves": moves.len(),
        "encounters": "Raw Minnesota grass and surf slots including patches. Areas use the native field guide and default starter access.",
    });
    eprintln!("{provenance}");
    for (name, value) in [
        ("records", json!(records.into_values().collect::<Vec<_>>())),
        ("moves", json!(moves)),
        ("areas", json!(areas)),
        ("provenance", provenance),
    ] {
        fs::write(
            out.join(format!("{name}.json")),
            serde_json::to_vec_pretty(&value)?,
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK and POKEDEX_RENDER_DIR; disposable prior type records"]
fn older_type_records_continue_without_changing_learned_moves() -> Result<()> {
    use super::super::super::VisibleShellController;
    use crystal_core::models::Dv;
    let mut c = setup()?;
    let root = c.shell.asset_root.clone();
    let runtime = c.shell.runtime.clone();
    let real = PathBuf::from(std::env::var("NORTHSTAR_OLD2601_PIKE_DIR")?);
    let mut found = 0;
    for p in std::fs::read_dir(real)? {
        let path = p?.path();
        if path.extension().and_then(|x| x.to_str()) != Some("crystalsave") {
            continue;
        }
        let old = runtime.load_save(path)?;
        let mon = old
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .find(|p| p.species.id == "PIKEMAN")
            .context("original 2601 Pike")?;
        assert_eq!(mon.species.type2, "STEEL");
        assert!(mon.moves.iter().any(|m| m.name == "SURF"));
        found += 1;
    }
    assert_eq!(found, 2, "two genuine previous-version Pike checkpoints");
    let expected = [
        ("PIKEMAN", "FIGHTING", "STEEL"),
        ("PORTABEAU", "NORMAL", "WATER"),
    ];
    let mut saved = Vec::new();
    for (id, before, after) in expected {
        let mut mon = runtime.data().create_pokemon(id, 33, Dv::default())?;
        assert_eq!(mon.species.type2, after);
        mon.species.type2 = before.to_string();
        saved.push(mon.clone());
        let state = c.shell.shell.session_mut().state_mut();
        assert!(state.storage.party.add_pokemon(mon));
        state.sync_party_from_storage();
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let path = PathBuf::from(std::env::var("POKEDEX_RENDER_DIR")?)
        .join("legacy-typing-disposable.crystalsave");
    // A current runtime intentionally refuses to write obsolete species records.
    // Encode the exact historical records with the unchanged core save schema.
    crystal_core::save::write_save_game_for_modpack(
        &path,
        c.shell.shell.session().state().clone(),
        runtime.modpack(),
        &runtime.pack_identity().content_hash,
    )?;
    let loaded = VisibleShellController::load_save(root, runtime, path, None)?;
    let state = loaded.shell.shell.session().state();
    for ((id, _, after), prior) in expected.into_iter().zip(saved) {
        let mon = state
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .find(|p| p.species.id == id)
            .context("continued partner")?;
        assert_eq!(mon.species.type2, after);
        assert_eq!(mon.moves, prior.moves);
        assert_eq!(mon.hp, prior.hp);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK and POKEDEX_RENDER_DIR"]
fn northstar_quality_creature_effective_dex_and_young_habitats() -> Result<()> {
    let mut c = setup()?;
    let out = PathBuf::from(std::env::var("POKEDEX_RENDER_DIR")?);
    fs::create_dir_all(&out)?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)?;
    for species in ["MAYQUIP", "CINDORE", "DEEPULSE", "RILLBOW"] {
        c.shell.shell.record_pokedex_caught(species)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    open_visible_pokedex_menu(&mut c.shell)?;
    let s = c.shell.shell.presentation_snapshot()?;
    c.shell.pokedex_detail_open = true;
    // Native stats and trackable local habitats from the very same runtime
    // catalogs used by map clicks. No detached mockups or full progression run.
    let catalog = s
        .pokemon
        .iter()
        .filter(|p| p.minnesota_dex_number.is_some())
        .map(|p| (p.species_id.as_str(), p))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(catalog.len(), 225);
    let data = c.shell.runtime.data();
    for (from, edges) in &data.evolutions.0 {
        let Some(a) = catalog.get(from.as_str()) else {
            continue;
        };
        for edge in edges {
            let Some(b) = catalog.get(edge.species.as_str()) else {
                continue;
            };
            for typ in [&a.type1, &a.type2] {
                assert!(
                    typ == &b.type1 || typ == &b.type2,
                    "lost type: {from} → {}",
                    edge.species
                );
            }
        }
    }
    let stats = &data.pokemon["MAYQUIP"].base_stats;
    assert_eq!(
        [
            stats.hp,
            stats.attack,
            stats.defense,
            stats.speed,
            stats.special_attack,
            stats.special_defense
        ],
        [41, 39, 35, 70, 58, 47]
    );
    assert!(
        data.learnsets["RILLBOW"]
            .iter()
            .any(|e| e.0 == 16 && e.1 == "LOW_KICK")
    );
    let ore = data.wild_encounters["MnR09C00R00"]
        .zones
        .iter()
        .find(|z| z.id == "MN_HABITAT_ORE_AIR")
        .context("native ore nursery")?;
    assert!(
        ore.grass
            .day
            .iter()
            .any(|s| s.species == "CINDORE" && s.level == 13)
    );
    let bats = &data.wild_encounters["MnR09Cave1F"]
        .grass
        .as_ref()
        .context("native cave")?
        .night;
    assert_eq!((&bats[3].species[..], bats[3].level), ("DEEPULSE", 33));
    assert_eq!(
        (&data.wild_encounters["MnDuluth"]
            .water
            .as_ref()
            .context("Duluth harbor")?
            .day[1]
            .species[..]),
        "TUGGET"
    );
    let encounters = slots(data);
    let receipt = json!({
      "active":catalog.len(),
      "mayquipStats":stats,
      "cindoreHabitat":encounters["CINDORE"],
      "deepulseHabitat":encounters["DEEPULSE"],
      "tuggetHabitat":encounters["TUGGET"],
    });
    fs::write(
        out.join("quality-creature-native-receipt.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    for id in ["MAYQUIP", "CINDORE", "DEEPULSE", "RILLBOW"] {
        c.shell.pokedex_cursor = s
            .pokemon
            .iter()
            .position(|p| p.species_id == id)
            .context("native dex row")?;
        c.shell.pokedex_controls.stats_open = true;
        screen(&c, &format!("quality-{id}-stats"), false)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK, POKEDEX_RENDER_DIR and NORTHSTAR_DEX_LEGACY_SAVE"]
fn regional_dex_order_keeps_earned_save_identity() -> Result<()> {
    use super::super::super::VisibleShellController;
    let c = setup()?;
    let runtime = c.shell.runtime.clone();
    let root = c.shell.asset_root.clone();
    let data = runtime.data();
    let old_path = PathBuf::from(std::env::var("NORTHSTAR_DEX_LEGACY_SAVE")?);
    let bytes = fs::read(&old_path)?;
    let raw = crystal_core::save::read_save_game_bytes_for_modpack(
        &bytes, "prior earned checkpoint", runtime.modpack(), &runtime.pack_identity().content_hash
    )?;
    let before = raw.state();
    assert!(!before.pokedex.caught_species.is_empty(), "earned Dex ownership required");
    let owned = before.pokedex.caught_species.clone();
    let party = |state: &crystal_core::state::GameState| {
        state.storage.party.pokemon.iter().flatten().map(|p| (
            p.species.id.clone(), p.species.int_id, p.nickname.clone(), p.level, p.moves.clone()
        )).collect::<Vec<_>>()
    };
    let before_party = party(before);
    assert!(!before_party.is_empty(), "earned party required");
    let out = PathBuf::from(std::env::var("POKEDEX_RENDER_DIR")?);
    fs::create_dir_all(&out)?;
    let disposable = out.join("regional-order-disposable.crystalsave");
    fs::write(&disposable, &bytes)?;
    let mut continued = VisibleShellController::load_save(root, runtime.clone(), disposable, None)?;
    let state = continued.shell.shell.session().state();
    assert_eq!(party(state), before_party, "all earned party identities and moves preserved");
    assert_eq!(state.pokedex.caught_species, owned, "caught species names are stable");
    assert_eq!(state.pokedex.seen_species, before.pokedex.seen_species);
    let effective = data.minnesota_dex_numbers();
    let canonical = data.authored_regional_dex_numbers()?;
    assert_eq!(effective.iter().map(|(s,n)| (s.to_string(),*n)).collect::<BTreeMap<_,_>>(), canonical);
    assert_eq!(effective.len(), 225);
    for (id, number) in [("NIBBIN",10),("PODLET",13),("MIDGEBIT",26),
        ("HUSHBAT",33),("TACTUNNEL",36),("CLINKLAW",37),("SNUGSLUG",41),
        ("KNOTLET",72),("HISSIP",86),("VELVAWN",89),("BURROWBILL",93),
        ("BIRCHIT",7),("WRIGGLET",218),("VERGLOOM",225)] {
        assert_eq!(effective[id], number, "{id}");
    }
    mark_runtime_snapshot_dirty(&mut continued.shell);
    let snapshot = continued.shell.shell.presentation_snapshot()?;
    for record in snapshot.pokemon.iter().filter(|r| r.minnesota_dex_number.is_some()) {
        assert_eq!(record.minnesota_dex_number, canonical.get(&record.species_id).copied());
    }
    assert_eq!(fs::read(&old_path)?, bytes, "source save unchanged");
    eprintln!("225 native/web regional numbers; {} caught records and {} party identities preserved", owned.len(), before_party.len());
    Ok(())
}
