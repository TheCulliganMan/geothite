//! AREA must include time-specific local grass habitats, not just fallback slots.
use crystal_core::world::encounters::{
    WildEncounter, WildEncounterData, WildEncounterTable, WildEncounterZone,
};

#[test]
fn pokedex_habitats_area_includes_zone_only_species_and_keeps_base_water() {
    let entry = |species: &str| WildEncounter {
        species: species.into(),
        level: 10,
    };
    let mut data = WildEncounterData {
        map_name: "MnR09C00R00".into(),
        grass: Some(WildEncounterTable {
            day: vec![entry("AGATOT")],
            ..Default::default()
        }),
        water: Some(WildEncounterTable {
            morning: vec![entry("GILLPUP")],
            ..Default::default()
        }),
        ..Default::default()
    };
    assert!(!super::super::wild_encounters_include_species(
        &data, "CINDORE"
    ));
    data.zones.push(WildEncounterZone {
        id: "ORE_AIR".into(),
        min_x: 40,
        max_x: 41,
        min_y: 24,
        max_y: 33,
        grass_rates: Default::default(),
        grass: WildEncounterTable {
            night: vec![entry("CINDORE")],
            ..Default::default()
        },
    });
    for species in ["CINDORE", "AGATOT", "GILLPUP"] {
        assert!(
            super::super::wild_encounters_include_species(&data, species),
            "{species}"
        );
    }
    assert!(!super::super::wild_encounters_include_species(
        &data, "KETTLURK"
    ));
}

#[test]
#[ignore = "requires a Minnesota Fair Table or later pack in MN_FIELD_GUIDE_PACK"]
fn pokedex_habitats_show_real_rod_and_tree_sites_on_the_regional_atlas() {
    let path = std::env::var_os("MN_FIELD_GUIDE_PACK").expect("regional pack path");
    let pack =
        crystal_assets::read_verified_compiled_game_pack(path).expect("verified regional pack");
    let rows = |species| {
        super::super::regional_dex_areas::collect(pack.data(), species, &[])
            .expect("regional habitats")
    };
    let ray = rows("PADDARRAY");
    assert!(
        ray.iter()
            .any(|a| a.name == "WINONA" && a.method == "SUPER ROD")
    );
    let fox = rows("PATHFANG");
    assert!(
        fox.iter()
            .any(|a| a.name == "BOUNDARY WATERS" && a.method == "HEADBUTT")
    );
    assert!(
        fox.iter()
            .any(|a| a.name == "ROUTE 13" && a.method == "HEADBUTT")
    );
    assert!(
        rows("KRABBY").is_empty(),
        "dry lodge rooms cannot be rod locations"
    );
    assert!(
        rows("KETTLURK").is_empty(),
        "a scripted discovery is not a random nest"
    );
    for (species, place, method) in [
        ("WRIGGLET", "REED MARSH", "SAFARI GRASS"),
        ("MUDNIP", "REED MARSH", "SAFARI WATER"),
        ("PINIT", "PINE THICKET", "SAFARI GRASS"),
    ] {
        assert!(
            rows(species)
                .iter()
                .any(|a| a.name == place && a.method == method && a.time.is_empty()),
            "{species} can be found at {place} throughout the day"
        );
    }
    let loobit = rows("LOOBIT");
    assert!(
        loobit.iter()
            .any(|a| a.name == "PINE PORTAGE" && a.method == "SAFARI WATER")
    );
    assert!(
        !loobit
            .iter()
            .any(|a| a.name == "PINE THICKET" && a.method == "SAFARI WATER"),
        "Pine Thicket has a configured water table but no water tiles"
    );
}

#[test]
#[ignore = "requires a Minnesota pack in MN_FIELD_GUIDE_PACK"]
fn regional_area_tracks_only_the_current_native_roaming_slots() -> anyhow::Result<()> {
    use super::super::regional_dex_areas;
    use crystal_core::state::RoamingPokemonState;

    let path = std::env::var_os("MN_FIELD_GUIDE_PACK").expect("regional pack path");
    let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let at = |species: &str, name: &str| {
        let map = data
            .runtime_map_metadata
            .values()
            .find(|m| m.name == name)
            .expect("pack map");
        RoamingPokemonState {
            species: Some(species.into()),
            level: 40,
            map_group: u8::try_from(map.group_id).expect("roaming map group"),
            map_number: u8::try_from(map.map_id).expect("roaming map number"),
            ..Default::default()
        }
    };
    let locations = |species: &str, slots: &[RoamingPokemonState]| -> anyhow::Result<Vec<String>> {
        Ok(regional_dex_areas::collect(data, species, slots)?
            .into_iter()
            .filter(|area| area.method == "ROAMING")
            .map(|area| area.name)
            .collect())
    };
    let mut slots = [
        RoamingPokemonState::default(),
        RoamingPokemonState::default(),
        at("LOOBIT", "MnR01C00R00"),
    ];
    assert!(
        locations("LOOBIT", &slots)?.is_empty(),
        "slot three is not tracked"
    );
    slots[0] = at("LOOBIT", "MnR01C00R00");
    assert_eq!(locations("LOOBIT", &slots)?, ["ROUTE 1"]);
    slots[0] = at("LOOBIT", "MnR02C00R00");
    assert_eq!(locations("LOOBIT", &slots)?, ["ROUTE 2"]);
    slots[0] = at("LOOBIT", "Route29");
    assert!(
        locations("LOOBIT", &slots)?.is_empty(),
        "Johto sightings stay off the Minnesota atlas"
    );
    slots[1] = at("LOOBIT", "MnR01C00R00");
    assert_eq!(locations("LOOBIT", &slots)?, ["ROUTE 1"]);
    slots[1] = at("RAIKOU", "MnR01C00R00");
    assert!(locations("LOOBIT", &slots)?.is_empty());
    assert!(
        locations("RAIKOU", &slots)?.is_empty(),
        "foreign species do not become regional entries"
    );
    Ok(())
}

// Local native regression for the reported level-11 Pinit healing surprise.
// The RNG input is deterministic; the actual mounted habitat, encounter
// chooser, scaling, battle materializer and active enemy state are not mocked.
#[test]
#[ignore = "requires integrated Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn pinit_actual_route_one_wild_battle_respects_level_37_giga_drain() -> anyhow::Result<()> {
    use anyhow::Context;
    use crystal_core::models::Dv;
    use crystal_core::random::{CrystalRandom, ReplayDivider};
    use crystal_core::state::BattleMemory;
    use crystal_core::systems::map_context::SpawnMemoryUpdate;
    use crystal_core::world::encounters::{EncounterSurface, TimeOfDay};
    use crystal_core::world::map::TilePosition;

    let (_, runtime) = super::winona::load();
    let data = runtime.data();
    const MAP: &str = "MnR01C00R00";
    let lessons = &data.learnsets["PINIT"];
    assert_eq!(
        lessons.iter().filter(|row| row.1 == "GIGA_DRAIN")
            .map(|row| row.0).collect::<Vec<_>>(),
        [37],
        "actual installed natural debut"
    );
    for level in 1..37 {
        assert!(!data.create_pokemon("PINIT", level, Dv::default())?
            .moves.iter().any(|m| m.name == "GIGA_DRAIN"));
    }
    let (width, height) = data.saved_map_tile_bounds(MAP).context("early Route 1")?;
    let habitat = &data.wild_encounters[MAP];
    let world = (0..height).find_map(|y| {
        (0..width).find_map(|x| {
            let tile = TilePosition::new(x as i16, y as i16);
            if habitat.zone_at(tile.x, tile.y).is_some() {
                return None;
            }
            if super::interior_life::collision(
                &runtime, &data.maps[MAP], (tile.x, tile.y),
            ) != Some("TALL_GRASS") {
                return None;
            }
            let mut world = data.overworld_session(MAP, tile, 0).ok()?;
            world.set_time(12, TimeOfDay::Day);
            (world.current_encounter_surface_checked_with_land_encounters(false).ok()?
                == Some(EncounterSurface::Grass)).then_some(world)
        })
    }).context("native unzoned Route 1 grass")?;
    assert!(habitat.grass.as_ref().context("R01 grass table")?
        .day.iter().any(|slot| slot.species == "PINIT" && slot.level <= 4));
    let music = data.audio_ids().into_iter().map(str::to_owned).collect();
    for (target, starter, badges) in [(4, 5, false), (11, 12, true), (36, 37, true), (37, 38, true)] {
        let (mut state, _) = data.start_overworld_session_from_spawn(
            data.runtime_spawn_point(0).context("actual HOME spawn")?, &music,
        )?;
        assert!(state.storage.party.add_pokemon(
            data.create_pokemon("POUCHID", starter, Dv::default())?
        ));
        state.sync_party_from_storage();
        state.time.registers.hours = 12;
        state.time.time_of_day = TimeOfDay::Day;
        if badges {
            // Explicit return visit after badge 1: ordinary scaling may reach
            // level 11 even though the authored species slot is level 4.
            state.badges.johto[0] = true;
            state.flags.set_engine_flag("ENGINE_ZEPHYRBADGE", true)?;
        }
        data.commit_overworld_snapshot(&mut state, &world, SpawnMemoryUpdate::Preserve);
        // A repeatable hardware divider stream varies each rate/slot draw.
        // We do not construct a result or adjust any generated enemy level.
        let mut seed = 0x4e4f_5254u32;
        let samples = std::iter::repeat_with(move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        }).take(250_000);
        let mut divider = ReplayDivider::new(samples);
        let mut rng = CrystalRandom::new(state.random_state, &mut divider);
        let mut chosen = None;
        for _ in 0..8192 {
            let roll = data.check_wild_encounter_after_step(&mut state, &world, &mut rng)?;
            if roll.as_ref().and_then(|r| r.resolved.as_ref())
                .is_some_and(|r| r.encounter.species == "PINIT" && r.level == target) {
                chosen = roll;
                break;
            }
        }
        let roll = chosen.with_context(|| format!("native Pinit L{target} roll"))?;
        assert_eq!(roll.surface, EncounterSurface::Grass);
        assert_eq!(roll.map_name, MAP);
        assert_eq!(roll.tile, world.player.tile);
        assert!(roll.roaming_slot.is_none());
        let battle = data.start_resolved_wild_encounter_after_step(
            &mut state, &world, &Some(roll), &mut rng,
        )?.context("actual ordinary wild battle")?;
        assert_eq!(battle.battle_type, "BATTLETYPE_NORMAL");
        let enemy = &battle.enemy_pokemon;
        assert_eq!(enemy.species.id, "PINIT");
        assert_eq!(enemy.level, target);
        let natural = data.create_pokemon("PINIT", target, Dv::default())?;
        assert_eq!(enemy.moves, natural.moves, "no fabricated competitive kit at L{target}");
        let names = enemy.moves.iter().map(|m| m.name.as_str()).collect::<Vec<_>>();
        if target == 4 {
            assert_eq!(names, ["TACKLE", "GROWTH"]);
        }
        if target == 11 {
            assert_eq!(names, ["TACKLE", "GROWTH", "ABSORB", "EMBER"]);
        }
        assert_eq!(names.contains(&"GIGA_DRAIN"), target == 37);
        match &state.battle {
            BattleMemory::Wild { battle_type, map_name, enemy_pokemon, enemy_party, .. } => {
                assert_eq!(battle_type, "BATTLETYPE_NORMAL");
                assert_eq!(map_name, MAP);
                assert_eq!(enemy_pokemon, enemy);
                assert_eq!(enemy_party.as_slice(), std::slice::from_ref(enemy));
            }
            other => anyhow::bail!("expected active native wild battle, got {other:?}"),
        }
        assert_eq!(state.battle_active_enemy_party_index, Some(0));
        println!("native {MAP} {:?} Pinit L{target}: {names:?}", world.player.tile);
    }
    Ok(())
}
