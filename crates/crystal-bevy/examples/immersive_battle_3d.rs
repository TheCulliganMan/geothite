//! Disposable native battle preview using the real production controller.
//! Starts at battle commands, or at a real field interaction for scenery QA.
use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_bevy::{BevyShellConfig, BevyShellStart};
use crystal_runtime::CrystalRuntime;
use std::path::PathBuf;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let pack = args
        .next_if(|arg| !arg.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("content-packs/core-modular.browser.crystalpack"));
    let mut screenshot = None;
    let mut second = None;
    let mut walk = None;
    let mut record = None;
    let mut measure = None;
    let mut record_on_move = false;
    let mut record_on_capture = false;
    let mut seconds = 20;
    let mut live = false;
    let mut catalog_only = false;
    let mut enabled = true;
    let mut route36_encounter = false;
    let mut fishing_encounter = false;
    let mut walking_encounter = false;
    let mut surf_encounter = false;
    let mut cave_encounter = false;
    let mut gym_encounter = false;
    let mut falkner_encounter = false;
    let mut rival_encounter = false;
    let mut ice_encounter = false;
    let mut shadow_ball = false;
    let mut psychic = false;
    let mut hyper_beam = false;
    let mut surf = false;
    let mut size_comparison = false;
    let mut pidgeotto = false;
    let mut enemy_gust = false;
    let mut wild_species = false;
    let mut regional_opponent: Option<String> = None;
    let mut regional_lead_level: Option<u8> = None;
    let mut regional_trainer: Option<(String, String)> = None;
    let mut starter = None;
    let mut study_move = None;
    let mut controller_move = None;
    let mut shiny = false;
    let mut unown_form = None;
    let mut poke_ball_failure = false;
    let mut window_size = None;
    let mut reduced_flashes = false;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--controller-move" => {
                anyhow::ensure!(controller_move.is_none(), "choose only one --controller-move");
                controller_move = Some(args.next().context("--controller-move MOVE_ID")?.to_ascii_uppercase());
            }
            "--study-move" => {
                study_move = Some(
                    args.next()
                        .context("--study-move MOVE_ID")?
                        .to_ascii_uppercase(),
                );
            }
            "--live" => live = true,
            "--catalog" => catalog_only = true,
            "--record-on-move" => record_on_move = true,
            "--record-on-capture" => record_on_capture = true,
            "--classic" => enabled = false,
            "--route36-encounter" => route36_encounter = true,
            "--fishing-encounter" => fishing_encounter = true,
            "--walking-encounter" => walking_encounter = true,
            "--surf-encounter" => surf_encounter = true,
            "--cave-encounter" => cave_encounter = true,
            "--gym-encounter" => gym_encounter = true,
            "--falkner-encounter" => falkner_encounter = true,
            "--rival-encounter" => rival_encounter = true,
            "--ice-encounter" => ice_encounter = true,
            "--shadow-ball" => shadow_ball = true,
            "--psychic" => psychic = true,
            "--hyper-beam" => hyper_beam = true,
            "--surf" => surf = true,
            "--size-comparison" => size_comparison = true,
            "--pidgeotto" => pidgeotto = true,
            "--enemy-gust" => enemy_gust = true,
            "--shiny" => shiny = true,
            "--unown-form" => {
                let letter = args
                    .next()
                    .context("--unown-form A..Z")?
                    .to_ascii_uppercase();
                anyhow::ensure!(
                    letter.len() == 1 && letter.as_bytes()[0].is_ascii_uppercase(),
                    "--unown-form expects A..Z"
                );
                unown_form = Some(letter.as_bytes()[0] - b'A' + 1);
            }
            "--starter" => {
                anyhow::ensure!(starter.is_none(), "choose only one --starter or --species");
                let name = args
                    .next()
                    .context("--starter chikorita|bayleef|meganium|cyndaquil|totodile")?
                    .to_ascii_uppercase();
                anyhow::ensure!(
                    matches!(
                        name.as_str(),
                        "CHIKORITA" | "BAYLEEF" | "MEGANIUM" | "CYNDAQUIL" | "TOTODILE"
                    ),
                    "--starter expects chikorita, bayleef, meganium, cyndaquil or totodile"
                );
                starter = Some(name);
            }
            "--regional-lead-level" => {
                anyhow::ensure!(regional_lead_level.is_none(), "choose only one --regional-lead-level");
                let level: u8 = args.next().context("--regional-lead-level LEVEL")?.parse()?;
                anyhow::ensure!((1..=60).contains(&level), "regional preview lead level must be 1..=60");
                regional_lead_level = Some(level);
            }
            "--regional-opponent" => {
                anyhow::ensure!(regional_opponent.is_none(), "choose only one --regional-opponent");
                let name = args.next().context("--regional-opponent SPECIES")?.to_ascii_uppercase();
                anyhow::ensure!(crystal_voxel_view::is_regional_species(&name),
                    "--regional-opponent requires a regional species");
                regional_opponent = Some(name);
            }
            "--regional-trainer" => {
                let value = args.next().context("--regional-trainer MAP:SCRIPT")?;
                let (map, script) = value
                    .split_once(':')
                    .context("--regional-trainer expects MAP:SCRIPT")?;
                anyhow::ensure!(
                    map.starts_with("Mn") && !script.is_empty() && regional_trainer.is_none(),
                    "use one native Minnesota trainer map and script"
                );
                regional_trainer = Some((map.into(), script.into()));
            }
            "--species" | "--wild-species" => {
                wild_species = flag == "--wild-species";
                let name = args
                    .next()
                    .context("--species authored Pokémon name")?
                    .to_ascii_uppercase();
                anyhow::ensure!(starter.is_none(), "choose only one --starter or --species");
                anyhow::ensure!(
                    crystal_voxel_view::has_authored_battle_species(&name)
                        || crystal_voxel_view::is_regional_species(&name),
                    "--species requires an authored battle model"
                );
                starter = Some(name);
            }
            "--poke-ball-failure" => poke_ball_failure = true,
            "--size" => {
                let value = args.next().context("--size WIDTHxHEIGHT")?;
                let (width, height) = value
                    .split_once('x')
                    .context("--size expects WIDTHxHEIGHT")?;
                window_size = Some((width.parse::<u32>()?, height.parse::<u32>()?));
            }
            "--reduced-flashes" => reduced_flashes = true,
            "--screenshot" => {
                screenshot = Some(PathBuf::from(args.next().context("--screenshot path")?))
            }
            "--walk" => walk = Some(args.next().context("--walk R,L,U,D route")?),
            "--second" => second = Some(PathBuf::from(args.next().context("--second path")?)),
            "--record" => record = Some(PathBuf::from(args.next().context("--record directory")?)),
            "--measure" => {
                measure = Some(PathBuf::from(args.next().context("--measure directory")?))
            }
            "--seconds" => seconds = args.next().context("--seconds duration")?.parse::<u32>()?,
            _ => anyhow::bail!("unknown option {flag}"),
        }
    }
    anyhow::ensure!(
        [
            route36_encounter,
            fishing_encounter,
            walking_encounter,
            surf_encounter,
            cave_encounter,
            gym_encounter,
            falkner_encounter,
            rival_encounter,
            ice_encounter,
            shadow_ball,
            psychic,
            hyper_beam,
            surf,
            size_comparison,
            pidgeotto,
            enemy_gust,
            wild_species,
            regional_trainer.is_some(),
            poke_ball_failure
        ]
        .into_iter()
        .filter(|active| *active)
        .count()
            <= 1,
        "choose only one encounter or move fixture, --enemy-gust, --wild-species, or --poke-ball-failure"
    );
    anyhow::ensure!(
        starter.is_none() || enemy_gust || wild_species || regional_trainer.is_some(),
        "--starter/--species requires --enemy-gust, --wild-species or --regional-trainer"
    );
    anyhow::ensure!(
        regional_opponent.is_none() || (wild_species && !catalog_only),
        "--regional-opponent requires --wild-species and a disposable battle preview"
    );
    anyhow::ensure!(
        regional_lead_level.is_none() || (wild_species && regional_opponent.is_some()
            && !catalog_only && regional_trainer.is_none() && study_move.is_none()),
        "--regional-lead-level requires a disposable explicit regional wild preview with normal controller moves"
    );
    anyhow::ensure!(
        !shiny || enemy_gust || wild_species || regional_trainer.is_some(),
        "--shiny requires --enemy-gust or --wild-species"
    );
    anyhow::ensure!(
        [screenshot.is_some(), record.is_some(), measure.is_some()]
            .into_iter()
            .filter(|active| *active)
            .count()
            <= 1
            || (screenshot.is_some()
                && record.is_some()
                && measure.is_none()
                && std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_TARGET")
                    .is_ok_and(|value| value == "image")),
        "choose screenshot, recording or measurement; image recording may also supply its capture target"
    );
    anyhow::ensure!(
        second.is_none() || screenshot.is_some(),
        "--second needs --screenshot"
    );
    anyhow::ensure!(
        !record_on_move || record.is_some(),
        "--record-on-move needs --record"
    );
    anyhow::ensure!(
        !record_on_capture || record.is_some(),
        "--record-on-capture needs --record"
    );
    anyhow::ensure!(
        !(record_on_move && record_on_capture),
        "choose only one of --record-on-move or --record-on-capture"
    );
    let pack = pack
        .canonicalize()
        .context("find compatible external Crystalpack")?;
    let root = AssetRoot::new(pack.parent().context("pack directory")?);
    let loaded = read_loaded_verified_compiled_game_pack(&pack)?;
    if catalog_only && loaded.pack().data().maps.contains_key("MnDevilsKettle") {
        let bank = loaded.pack().runtime_files();
        let mut count = 0;
        for name in loaded
            .pack()
            .data()
            .pokemon
            .keys()
            .filter(|name| crystal_voxel_view::is_regional_species(name))
        {
            anyhow::ensure!(
                crystal_voxel_view::prepare_regional_species(name, |key| bank.get(key).cloned()),
                "missing or invalid regional skin for {name}"
            );
            count += 1;
        }
        anyhow::ensure!(count > 0, "no active regional species found");
        println!("{count} regional species with pack-backed articulated models");
        return Ok(());
    }
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    if catalog_only {
        let missing: Vec<_> = runtime
            .data()
            .pokemon
            .keys()
            .filter(|name| !crystal_voxel_view::has_authored_battle_species(name))
            .map(String::as_str)
            .collect();
        println!(
            "{} packed species; {} dedicated catalog bodies; {} outside this catalog",
            runtime.data().pokemon.len(),
            runtime.data().pokemon.len() - missing.len(),
            missing.len()
        );
        println!("Shared or fallback bodies: {}", missing.join(", "));
        return Ok(());
    }
    let spawn_identifier = runtime.title_new_game_spawn_identifier()?;
    let regional = runtime.data().maps.contains_key("MnDevilsKettle");
    anyhow::ensure!(
        regional_trainer.is_none() || regional,
        "--regional-trainer requires a Minnesota runtime pack"
    );
    if let Some(opponent) = &regional_opponent {
        anyhow::ensure!(regional && runtime.data().pokemon.contains_key(opponent.as_str()),
            "--regional-opponent requires an active species in the Minnesota pack");
    }
    if let Some(id) = &controller_move {
        anyhow::ensure!(id == "BUBBLEBEAM"
            && enabled && wild_species && starter.as_deref() == Some("KETTLURK")
            && regional_opponent.as_deref() == Some("MOTHOSAIC")
            && regional_lead_level == Some(40) && regional_trainer.is_none()
            && study_move.is_none() && record.is_some() && !record_on_move && !record_on_capture
            && screenshot.is_none() && walk.is_none() && !live && !catalog_only
            && std::env::var("CRYSTAL_RENDER_TEST_HEADLESS").as_deref() == Ok("1")
            && std::env::var("CRYSTAL_RENDER_TEST_CAPTURE_TARGET").as_deref() == Ok("image"),
            "--controller-move is the isolated headless Kettlurk40/Mothosaic genuine-turn recording only");
    }
    if let Some(id) = &study_move {
        anyhow::ensure!(regional_opponent.as_deref().is_none_or(|name| name == "KETTLURK"),
            "move study requires the original Kettlurk arena");
        anyhow::ensure!(
            enabled
                && record.is_some()
                && !record_on_capture
                && screenshot.is_none()
                && walk.is_none(),
            "--study-move requires a 3D --record without screenshots, walking or capture triggers"
        );
        let user = starter
            .as_deref()
            .context("specify --wild-species for a move study")?;
        anyhow::ensure!(
            regional
                && wild_species
                && runtime
                    .data()
                    .learnsets
                    .get(user)
                    .is_some_and(|moves| moves.iter().any(|entry| entry.0 <= 60 && &entry.1 == id)),
            "use --wild-species and a move the Minnesota lead learns by level 60"
        );
    }
    let (map_name, tile_x, tile_y) = if regional {
        let lead = starter.get_or_insert_with(|| "KINDLIT".into());
        anyhow::ensure!(
            crystal_voxel_view::is_regional_species(lead)
                && runtime.data().pokemon.contains_key(lead.as_str())
                && ![
                    route36_encounter,
                    fishing_encounter,
                    walking_encounter,
                    surf_encounter,
                    cave_encounter,
                    gym_encounter,
                    falkner_encounter,
                    rival_encounter,
                    ice_encounter,
                    shadow_ball,
                    psychic,
                    hyper_beam,
                    surf,
                    size_comparison,
                    pidgeotto,
                    enemy_gust,
                    poke_ball_failure
                ]
                .into_iter()
                .any(|active| active),
            "Minnesota battle preview supports --wild-species with an active regional species"
        );
        if let Some((map_name, script)) = &regional_trainer {
            use crystal_runtime::core::world::collision::{permissions, sample_collision};
            use crystal_runtime::core::world::map::TilePosition;
            let data = runtime.data();
            let module = data
                .maps
                .get(map_name)
                .context("native regional trainer map")?;
            let object = module.objects.iter().find(|o| o.script == *script && o.object_type == "OBJECTTYPE_TRAINER")
                .context("native ordinary trainer object; scripted story battles require their own scene")?;
            let map = data.overworld_map(map_name)?;
            let tileset = data.tileset_collision(data.map_tileset_name(map_name)?)?;
            data.scripted_trainer_battle_request(map_name, script, 0)?;
            let (x, y) = [(0, 1), (0, -1), (-1, 0), (1, 0)]
                .into_iter()
                .find_map(|(dx, dy)| {
                    let x = object.x as i16 + dx;
                    let y = object.y as i16 + dy;
                    let tile = TilePosition::new(x, y);
                    (x >= 0
                        && y >= 0
                        && !module
                            .objects
                            .iter()
                            .any(|o| (o.x as i16, o.y as i16) == (x, y))
                        && !module
                            .events
                            .warps
                            .iter()
                            .any(|w| (w.x as i16, w.y as i16) == (x, y))
                        && !module
                            .events
                            .coord_events
                            .iter()
                            .any(|e| (e.x as i16, e.y as i16) == (x, y))
                        && sample_collision(&map, &tileset, tile)
                            .is_some_and(|s| s.permission == permissions::FLOOR))
                    .then_some((x, y))
                })
                .context("ordinary trainer needs adjacent native floor")?;
            (map_name.as_str(), x, y)
        } else if let Some(opponent) = regional_opponent.as_deref().filter(|name| *name != "KETTLURK") {
            // Choose an actual daytime grass table and an unoccupied native
            // grass tile. No artificial encounters or off-map battle sources.
            use crystal_runtime::core::world::collision::{is_grass_encounter_permission, sample_collision};
            use crystal_runtime::core::world::map::TilePosition;
            let data = runtime.data();
            let mut location = None;
            'maps: for (name, module) in &data.maps {
                if !name.starts_with("Mn") { continue; }
                let Some(encounters) = data.wild_encounters_for_map(name) else { continue; };
                let valid_table = |table: &crystal_runtime::core::world::encounters::WildEncounterTable,
                    rates: &std::collections::BTreeMap<String, u8>| {
                    rates.get("day").is_some_and(|rate| *rate > 0)
                        && table.day.iter().any(|slot| slot.species == opponent)
                };
                let base_matches = encounters.grass.as_ref().zip(encounters.grass_rates.as_ref())
                    .is_some_and(|(table, rates)| valid_table(table, rates));
                if !base_matches && !encounters.zones.iter().any(|zone| valid_table(&zone.grass, &zone.grass_rates)) {
                    continue;
                }
                let map = data.overworld_map(name)?;
                let tileset = data.tileset_collision(data.map_tileset_name(name)?)?;
                let Some((width, height)) = data.saved_map_tile_bounds(name) else { continue; };
                for y in 1..height.saturating_sub(1) {
                    for x in 1..width.saturating_sub(1) {
                        let tile = TilePosition::new(x as i16, y as i16);
                        if !encounters.zone_at(tile.x, tile.y)
                            .map_or(base_matches, |zone| valid_table(&zone.grass, &zone.grass_rates))
                            || !sample_collision(&map, &tileset, tile)
                                .is_some_and(|sample| is_grass_encounter_permission(sample.permission))
                            || module.objects.iter().any(|o| (o.x, o.y) == (x, y))
                            || module.events.warps.iter().any(|w| (w.x, w.y) == (x, y))
                            || module.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
                            || module.events.coord_events.iter().any(|e| (e.x, e.y) == (x, y))
                        { continue; }
                        location = Some((name.as_str(), tile.x, tile.y));
                        break 'maps;
                    }
                }
            }
            location.context("opponent must have a genuine daytime regional land encounter")?
        } else {
            ("MnDevilsKettle", 21, 12)
        }
    } else if rival_encounter {
        ("CherrygroveCity", 32, 7)
    } else if surf_encounter {
        ("Route44", 38, 3)
    } else if falkner_encounter {
        ("VioletGym", 4, 1)
    } else if gym_encounter {
        ("VioletGym", 5, 11)
    } else if route36_encounter {
        ("Route36", 35, 10)
    } else if size_comparison || enemy_gust {
        let map_name = if enemy_gust { "Route44" } else { "UnionCave1F" };
        let (width, height) = runtime
            .data()
            .saved_map_tile_bounds(map_name)
            .context("find battle preview map bounds")?;
        let (x, y) = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x as i16, y as i16)))
            .find(|&(x, y)| {
                runtime
                    .data()
                    .overworld_session(
                        map_name,
                        crystal_runtime::core::world::map::TilePosition::new(x, y),
                        0,
                    )
                    .is_ok()
            })
            .context("find a walkable battle preview tile")?;
        (map_name, x, y)
    } else {
        ("Route36", 20, 8)
    };
    // Own the selected map before moving the runtime into the fresh shell.
    let map_name = map_name.to_owned();
    runtime
        .data()
        .overworld_session(
            &map_name,
            crystal_runtime::core::world::map::TilePosition::new(tile_x, tile_y),
            0,
        )
        .context("validate the disposable battle preview location")?;
    crystal_bevy::run_bevy_shell(
        root,
        runtime,
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier,
            map_name,
            tile_x,
            tile_y,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            voxel_view_enabled: Some(enabled),
            window_title: Some(if surf_encounter {
                "Geothite | Route44 Surf | Z / Yes / Down into water / Arrows / F3 view".into()
            } else if falkner_encounter {
                "Geothite | Falkner | X talk / confirm / F3 view".into()
            } else if ice_encounter {
                "Geothite | Ice Path | Walk on floor / X confirm / F3 view".into()
            } else if gym_encounter {
                "Geothite | Violet Gym | Up into trainer sight / X confirm / F3 view".into()
            } else if cave_encounter {
                "Geothite | UnionCave1F | Walk on floor / X confirm / F3 view".into()
            } else if walking_encounter {
                "Geothite | Route29 | Right into grass / X confirm / F3 view".into()
            } else if fishing_encounter {
                "Geothite | Route32 fishing | Backspace rod / X confirm / F3 view".into()
            } else if route36_encounter {
                "Geothite | Route36 | Backspace bottle / X confirm / F3 view".into()
            } else {
                "Geothite | 3D battle | Arrows / X confirm / Z cancel / F3 view / F4 flashes".into()
            }),
            render_test_battle: !(route36_encounter
                || fishing_encounter
                || walking_encounter
                || surf_encounter
                || cave_encounter
                || gym_encounter
                || falkner_encounter
                || rival_encounter
                || ice_encounter),
            render_test_route36_encounter: route36_encounter,
            render_test_fishing_encounter: fishing_encounter,
            render_test_walking_encounter: walking_encounter,
            render_test_surf_encounter: surf_encounter,
            render_test_cave_encounter: cave_encounter,
            render_test_gym_encounter: gym_encounter,
            render_test_falkner_encounter: falkner_encounter,
            render_test_rival_encounter: rival_encounter,
            render_test_ice_encounter: ice_encounter,
            render_test_shadow_ball: shadow_ball,
            render_test_psychic: psychic,
            render_test_hyper_beam: hyper_beam,
            render_test_surf: surf,
            render_test_size_comparison: size_comparison,
            render_test_pidgeotto: pidgeotto,
            render_test_enemy_gust: enemy_gust,
            render_test_battle_starter: starter,
            render_test_regional_opponent: regional_opponent,
            render_test_regional_lead_level: regional_lead_level,
            render_test_regional_trainer: regional_trainer
                .as_ref()
                .map(|(_, script)| script.clone()),
            render_test_study_move: study_move,
            render_test_controller_move: controller_move,
            render_test_battle_shiny: shiny,
            render_test_unown_form: unown_form,
            render_test_poke_ball_failure: poke_ball_failure,
            render_test_window_size: window_size,
            battle_reduced_flashes: reduced_flashes,
            render_test_hour: Some(16),
            render_test_screenshot: screenshot,
            render_test_second_screenshot: second,
            render_test_live: live,
            render_test_walk: walk,
            #[cfg(not(target_arch = "wasm32"))]
            render_test_record: record.map(|path| (path, seconds)),
            #[cfg(not(target_arch = "wasm32"))]
            render_test_record_on_move: record_on_move,
            #[cfg(not(target_arch = "wasm32"))]
            render_test_record_on_capture: record_on_capture,
            #[cfg(not(target_arch = "wasm32"))]
            render_test_measure: measure.map(|path| (path, seconds)),
            quick_save_path: None,
            ..Default::default()
        },
    )
}
