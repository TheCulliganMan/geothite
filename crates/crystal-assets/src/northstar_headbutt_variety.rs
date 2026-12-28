//! Reviewed northern tree tables. Tesslarv flooded thirteen common buckets at
//! 50%; preserve the tutorial/river/rare routes and real caddis nursery sites.
//! Runtime, native Guide and standalone Dex all consume these same tables.
use crate::GameDataSet;
use anyhow::{Context, Result, ensure};
use crystal_core::{
    state::GameState,
    systems::time::GameDate,
    world::encounters::{EncounterSurface, FieldEncounterTable, TimeOfDay},
};

struct Row {
    map: &'static str,
    level: u8,
    third: &'static str,
    replacement: Option<&'static str>,
}

// Exact raw e682 and 2801 native Guide preimages. None is a weight-preserving
// swap with the original third slot, keeping the local Tesslarv nursery.
// Replacement residents are proven on the SAME map in green native grass at
// or below the existing tree encounter level (no new premature evolutions).
const ROWS: &[Row] = &[
    Row {
        map: "MnDetroitLakes",
        level: 32,
        third: "LOOBIT",
        replacement: None,
    },
    Row {
        map: "MnLayeredFen",
        level: 34,
        third: "MAYQUIP",
        replacement: None,
    },
    Row {
        map: "MnLeechLake",
        level: 33,
        third: "LOOBIT",
        replacement: None,
    },
    Row {
        map: "MnR07C00R00",
        level: 31,
        third: "LOOBIT",
        replacement: Some("MIDGEBIT"),
    },
    Row {
        map: "MnR07C00R01",
        level: 32,
        third: "LOOBIT",
        replacement: Some("BARRICANT"),
    },
    Row {
        map: "MnR08C00R00",
        level: 33,
        third: "MAYQUIP",
        replacement: Some("WRIGGLET"),
    },
    Row {
        map: "MnR08C00R01",
        level: 34,
        third: "MAYQUIP",
        replacement: Some("SKEETEREX"),
    },
    Row {
        map: "MnR08C01R00",
        level: 34,
        third: "MAYQUIP",
        replacement: Some("FLAPIP"),
    },
    Row {
        map: "MnR08C01R01",
        level: 35,
        third: "MAYQUIP",
        replacement: Some("HISSIP"),
    },
    Row {
        map: "MnR14C00R00",
        level: 32,
        third: "MAYQUIP",
        replacement: Some("DEWDANT"),
    },
    Row {
        map: "MnR14C00R01",
        level: 33,
        third: "MAYQUIP",
        replacement: Some("CROOKIT"),
    },
    Row {
        map: "MnR14C01R00",
        level: 34,
        third: "MAYQUIP",
        replacement: Some("BRISTUB"),
    },
    Row {
        map: "MnR14C01R01",
        level: 34,
        third: "MAYQUIP",
        replacement: Some("PINIT"),
    },
];

fn local_green_resident(world: &GameDataSet, row: &Row, species: &str) -> bool {
    let Some(source) = world.wild_encounters.get(row.map) else {
        return false;
    };
    let mut sources = vec![source.clone()];
    for zone in &source.zones {
        let mut local = source.clone();
        local.grass = Some(zone.grass.clone());
        local.grass_rates = Some(zone.grass_rates.clone());
        local.zones.clear();
        sources.push(local);
    }
    let mut state = GameState::reset_wram_for_new_game();
    state
        .flags
        .event_flags
        .insert("EVENT_MN_LEAGUE_CHAMPION".into(), true);
    for (time, hour) in [
        (TimeOfDay::Morning, 7),
        (TimeOfDay::Day, 12),
        (TimeOfDay::Night, 22),
    ] {
        state
            .time
            .update_server_datetime(GameDate::new(2026, 7, 1), hour, 0, 0);
        if crystal_core::northstar::winter_water::snow_cover(&state.time) {
            return false;
        }
        for source in &sources {
            if world
                .guide_encounter_snapshot(&state, source, EncounterSurface::Grass, true)
                .and_then(|table| table.grass)
                .is_some_and(|table| {
                    table
                        .slots(time)
                        .iter()
                        .any(|slot| slot.species == species && slot.level <= row.level)
                })
            {
                return true;
            }
        }
    }
    false
}

fn exact(table: &FieldEncounterTable, row: &Row, changed: bool) -> bool {
    let expected1 = if changed {
        row.replacement.unwrap_or(row.third)
    } else {
        "TESSLARV"
    };
    let expected3 = if changed && row.replacement.is_none() {
        "TESSLARV"
    } else {
        row.third
    };
    let rare = if row.third == "LOOBIT" {
        ["HATCHRUSH", "BRISTUB", "HOLLOWL"]
    } else {
        ["MOTHOSAIC", "OWLETCH", "BITTERRY"]
    };
    let same = |entries: &[crystal_core::world::encounters::FieldEncounterEntry],
                species: [&str; 3]| {
        entries.len() == 3
            && entries
                .iter()
                .zip(species)
                .zip([50, 30, 20])
                .all(|((entry, name), weight)| {
                    entry.species == name
                        && entry.weight == weight
                        && entry.level == row.level
                        && entry.sleep_turns_by_time.is_empty()
                })
    };
    same(&table.common, [expected1, "PITCHWICK", expected3]) && same(&table.rare, rare)
}

/// Idempotent, all rows prechecked before replacing any field table. No new
/// field-action routes or flags are invented, no tree score or rate changes.
pub(super) fn refine(world: &mut GameDataSet) -> Result<usize> {
    let mut pending = Vec::new();
    for row in ROWS {
        let room = world
            .maps
            .get(row.map)
            .context("reviewed northern tree map")?;
        let tileset = world
            .tilesets
            .get(&room.attributes.tileset_name)
            .context("reviewed tree collision")?;
        ensure!(
            room.blocks.iter().any(|block| tileset
                .collision
                .get(&format!("{block:02x}"))
                .is_some_and(|cells| cells.iter().any(|kind| kind.starts_with("HEADBUTT_TREE")))),
            "{} has no native headbutt tree",
            row.map
        );
        let current = world
            .field_encounters
            .get(row.map)
            .and_then(|f| f.tables.get("headbutt"))
            .with_context(|| format!("reviewed headbutt table {}", row.map))?;
        if let Some(species) = row.replacement {
            ensure!(
                world.pokemon.contains_key(species) && local_green_resident(world, row, species),
                "{} headbutt resident {species} lacks exact local native green source at Lv{} or lower",
                row.map,
                row.level
            );
        }
        if exact(current, row, true) {
            continue;
        }
        ensure!(
            exact(current, row, false),
            "stale northern headbutt preimage {}",
            row.map
        );
        let mut next = current.clone();
        next.common[0].species = row.replacement.unwrap_or(row.third).into();
        if row.replacement.is_none() {
            next.common[2].species = "TESSLARV".into();
        }
        ensure!(
            exact(&next, row, true),
            "revised headbutt shape {}",
            row.map
        );
        pending.push((row.map, next));
    }
    let count = pending.len();
    for (map, table) in pending {
        world
            .field_encounters
            .get_mut(map)
            .expect("verified native field map")
            .tables
            .insert("headbutt".into(), table);
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::world::encounters::{FieldEncounterData, select_headbutt_encounter};
    use std::collections::BTreeSet;

    fn receipt(table: &FieldEncounterData, id: u16) -> Result<(usize, usize)> {
        let (mut all, mut tesslarv) = (0, 0);
        for chance in 0..10 {
            for entry in 0..100 {
                if let Some(found) =
                    select_headbutt_encounter(table, 0, 0, id, chance, entry)?.resolved
                {
                    all += 1;
                    if found.encounter.species == "TESSLARV" {
                        tesslarv += 1;
                    }
                }
            }
        }
        Ok((all, tesslarv))
    }

    #[test]
    #[ignore = "requires current exact hosted Northstar pack"]
    fn northern_headbutt_variety_preserves_early_tutorial_and_native_weighted_odds() -> Result<()> {
        let pack = crate::read_verified_compiled_game_pack(
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("exact hosted pack")?,
        )?;
        let (_, mut world, _, _, _, mut files, _, _) = pack.into_parts();
        world.materialize_late_routes(&mut files)?;
        world.materialize_ely_long_shore()?;
        world.materialize_quality_creature_progression()?;
        let before = world.field_encounters.clone();
        world.materialize_local_habitat_variety()?;
        let after = &world.field_encounters;
        let changed: BTreeSet<_> = after
            .iter()
            .filter(|(map, table)| before.get(*map) != Some(*table))
            .map(|(map, _)| map.as_str())
            .collect();
        assert_eq!(changed, ROWS.iter().map(|r| r.map).collect());
        let all_species = |tables: &std::collections::BTreeMap<String, FieldEncounterData>| {
            tables
                .values()
                .flat_map(|data| data.tables.values())
                .flat_map(|t| t.common.iter().chain(&t.rare))
                .map(|e| e.species.clone())
                .collect::<BTreeSet<_>>()
        };
        assert!(all_species(&before).is_subset(&all_species(after)));
        for row in ROWS {
            let old = &before[row.map];
            let new = &after[row.map];
            assert!(exact(&old.tables["headbutt"], row, false));
            assert!(exact(&new.tables["headbutt"], row, true));
            assert_eq!(old.tables["headbutt"].rare, new.tables["headbutt"].rare);
            // Enumerate the very same score/chance/entry resolver used by
            // gameplay and Guide instead of trusting a display percentage.
            assert_eq!(receipt(old, 0)?, (800, 0));
            assert_eq!(receipt(new, 0)?, (800, 0));
            assert_eq!(receipt(old, 9)?, (500, 250));
            assert_eq!(receipt(old, 5)?, (100, 50));
            assert_eq!(
                receipt(new, 9)?,
                (500, if row.replacement.is_none() { 100 } else { 0 })
            );
            assert_eq!(
                receipt(new, 5)?,
                (100, if row.replacement.is_none() { 20 } else { 0 })
            );
        }
        for map in [
            "MnWinona",
            "MnR01C00R00",
            "MnR03C00R00",
            "MnR05C00R01",
            "MnMississippiConfluenceC01R00",
            "MnR19C00R00",
        ] {
            assert_eq!(
                before[map], after[map],
                "{map} protected original headbutt source"
            );
        }
        assert_eq!(receipt(&after["MnWinona"], 9)?, (500, 100));
        assert_eq!(receipt(&after["MnR01C00R00"], 9)?, (500, 100));
        assert_eq!(refine(&mut world)?, 0, "idempotent shared materializer");
        Ok(())
    }
}
