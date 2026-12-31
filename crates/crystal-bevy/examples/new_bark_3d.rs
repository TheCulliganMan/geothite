//! Local, playable authored world preview using the production controller.

#[path = "location/clock.rs"]
mod clock;
#[path = "location/stops.rs"]
mod stops;

use anyhow::{Context, Result};
use clock::{ensure_render_hour, parse_render_date};
use crystal_assets::AssetRoot;
use crystal_bevy::{BevyShellConfig, BevyShellStart};
use crystal_runtime::StreamingPack;
use std::path::PathBuf;

#[cfg(all(target_os = "windows", not(feature = "performance-audit")))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "performance-audit")]
#[path = "location/main_allocations.rs"]
mod main_allocations;

fn main() -> Result<()> {
    #[cfg(feature = "performance-audit")]
    main_allocations::begin();
    if std::env::var("CRYSTAL_TREE_DEPTH_PREPASS").as_deref() == Ok("on") {
        crystal_voxel_view::configure_tree_depth_prepass_diagnostics(true)
            .map_err(anyhow::Error::msg)?;
    }
    if std::env::var_os("CRYSTAL_LOADING_TRACE").is_some() {
        crystal_voxel_view::loading_trace::start();
        if let Ok(origin) = std::env::var("CRYSTAL_LAUNCH_NS") {
            let elapsed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
                .checked_sub(origin.parse()?)
                .map(|ns| ns as f64 / 1e6);
            drop(crystal_voxel_view::loading_trace::span("startup.process", || {
                serde_json::json!({"launch_to_trace_ms": elapsed})
            }));
        }
    }
    let mut args = std::env::args().skip(1).peekable();
    let pack = args
        .next_if(|arg| !arg.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("content-packs/core-modular.browser.crystalpack"));
    let mut map = None;
    let mut random_stop = false;
    let mut route_stop = None;
    let mut cave_stop = false;
    let mut tile_x = None;
    let mut tile_y = None;
    let mut screenshot = None;
    let mut save_path = None;
    let mut second_screenshot = None;
    let mut modeled = true;
    let mut partner = false;
    let mut preview_flag = None;
    let mut record = None;
    let mut walk = None;
    let mut measure = None;
    let mut seconds = 30;
    let mut zoom = 0;
    let mut orbit = -1;
    let mut hour = 16;
    let mut date = None;
    let mut window_size = None;
    while let Some(flag) = args.next() {
        if flag == "--random-stop" {
            random_stop = true;
            continue;
        }
        if flag == "--cave-stop" {
            cave_stop = true;
            continue;
        }
        if flag == "--partner" {
            partner = true;
            continue;
        }
        if flag == "--classic" {
            modeled = false;
            continue;
        }
        if !flag.starts_with('-') && screenshot.is_none() {
            screenshot = Some(PathBuf::from(flag));
            continue;
        }
        let value = args
            .next()
            .with_context(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--map" => map = Some(value),
            "--route-stop" => route_stop = Some(value),
            "--preview-flag" => preview_flag = Some(value),
            "--x" => tile_x = Some(value.parse::<i16>()?),
            "--y" => tile_y = Some(value.parse::<i16>()?),
            "--screenshot" => screenshot = Some(PathBuf::from(value)),
            "--save-path" => save_path = Some(PathBuf::from(value)),
            "--second" => second_screenshot = Some(PathBuf::from(value)),
            "--record" => record = Some(PathBuf::from(value)),
            "--walk" => walk = Some(value),
            "--measure" => measure = Some(PathBuf::from(value)),
            "--seconds" => seconds = value.parse::<u32>()?,
            "--zoom" => zoom = value.parse::<u8>()?,
            "--orbit" => orbit = value.parse::<i8>()?,
            "--hour" => {
                hour = value.parse::<u8>()?;
                ensure_render_hour(hour)?;
            }
            "--date" => date = Some(parse_render_date(&value)?),
            "--size" => {
                let (width, height) = value
                    .split_once('x')
                    .context("--size expects WIDTHxHEIGHT")?;
                window_size = Some((width.parse::<u32>()?, height.parse::<u32>()?));
            }
            _ => anyhow::bail!("unknown option {flag}"),
        }
    }
    anyhow::ensure!(hour < 24, "--hour expects 0 through 23");
    anyhow::ensure!(
        second_screenshot.is_none() || screenshot.is_some(),
        "--second needs --screenshot"
    );
    anyhow::ensure!(
        [screenshot.is_some(), record.is_some(), measure.is_some()]
            .into_iter()
            .filter(|value| *value)
            .count()
            <= 1,
        "use only one of --screenshot, --record or --measure"
    );
    anyhow::ensure!(
        (date.is_none() && !partner) || save_path.is_none(),
        "--date and --partner require a fresh location without --save-path"
    );
    anyhow::ensure!(
        !random_stop || (tile_x.is_none() && tile_y.is_none() && save_path.is_none()),
        "--random-stop requires a fresh location without --x, --y or --save-path"
    );
    anyhow::ensure!(
        !(cave_stop && route_stop.is_some()),
        "choose one of --route-stop or --cave-stop"
    );
    anyhow::ensure!(
        (!cave_stop && route_stop.is_none())
            || (!random_stop && map.is_none() && tile_x.is_none()
                && tile_y.is_none() && save_path.is_none()),
        "--route-stop and --cave-stop choose a fresh map and position"
    );
    let default_position = match map.as_deref().unwrap_or("NewBarkTown") {
        "NewBarkTown" => Some((13, 6)),
        "Route29" => Some((50, 9)),
        "CherrygroveCity" => Some((29, 4)),
        "Route30" => Some((7, 40)),
        "Route31" => Some((14, 9)),
        "VioletCity" => Some((18, 18)),
        _ => None,
    };
    let pack = pack
        .canonicalize()
        .context("find compatible local Crystalpack")?;
    let root = AssetRoot::new(pack.parent().context("pack directory")?);
    let loaded = {
        let _trace = crystal_voxel_view::loading_trace::span(
            "pack.verify",
            || serde_json::json!({"path": pack}),
        );
        if std::env::var_os("CRYSTAL_LOADING_TRACE").is_some() {
            crystal_assets::with_compiled_pack_load_observer(
                crystal_bevy::loading_pack_trace::observe_stage,
                || StreamingPack::open(&pack),
            )?
        } else {
            StreamingPack::open(&pack)?
        }
    };
    let runtime = {
        let _trace =
            crystal_voxel_view::loading_trace::span("pack.load_runtime", || serde_json::json!({}));
        loaded.into_runtime(&root)?
    };
    let (map, trailhead) = match (map, route_stop) {
        (_, Some(route)) => {
            let (name, position) = stops::route(runtime.data(), &route)?;
            (name, Some(position))
        }
        (Some(name), None) => (name, None),
        (None, None) if cave_stop => {
            let (name, position) = stops::cave(runtime.data())?;
            (name, Some(position))
        }
        (None, None) if random_stop => (stops::city(runtime.data())?, None),
        (None, None) => ("NewBarkTown".to_owned(), None),
    };
    // A shuffled location starts away from the route where Flash is
    // normally obtained. Use the real lit state in this disposable session.
    // Named locations still default to their authored lighting.
    if cave_stop
        && preview_flag.is_none()
        && runtime
            .data()
            .maps
            .get(&map)
            .and_then(|room| room.attributes.time_of_day.as_deref())
            .is_some_and(|time| {
                time.eq_ignore_ascii_case("dark") || time.eq_ignore_ascii_case("darkness")
            })
    {
        preview_flag = Some("STATUSFLAGS_FLASH".to_owned());
    }
    let (width, height) = runtime
        .data()
        .saved_map_tile_bounds(&map)
        .with_context(|| format!("missing preview map {map}"))?;
    let default_position = if let Some(position) = trailhead {
        position
    } else if random_stop {
        stops::point(runtime.data(), &map)?
    } else if let Some(position) = tile_x.zip(tile_y).or(default_position) {
        position
    } else {
        let center = (i32::from(width / 2), i32::from(height / 2));
        let mut candidates: Vec<_> = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x as i16, y as i16)))
            .collect();
        candidates.sort_by_key(|&(x, y)| {
            (i32::from(x) - center.0).pow(2) + (i32::from(y) - center.1).pow(2)
        });
        candidates
            .into_iter()
            .find(|&(x, y)| {
                runtime
                    .data()
                    .overworld_session(
                        &map,
                        crystal_runtime::core::world::map::TilePosition::new(x, y),
                        0,
                    )
                    .is_ok()
            })
            .with_context(|| format!("no walkable preview tile on {map}"))?
    };
    let (tile_x, tile_y) = (
        tile_x.unwrap_or(default_position.0),
        tile_y.unwrap_or(default_position.1),
    );
    anyhow::ensure!(
        tile_x >= 0 && tile_y >= 0 && (tile_x as u16) < width && (tile_y as u16) < height,
        "preview coordinate is outside {map} ({width} by {height})"
    );
    if screenshot.is_some() && (random_stop || trailhead.is_some()) {
        println!("Location: --map {map} --x {tile_x} --y {tile_y}");
    }
    let spawn_identifier = runtime.title_new_game_spawn_identifier()?;
    let result = crystal_bevy::run_bevy_shell(
        root,
        runtime,
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier,
            map_name: map.clone(),
            tile_x,
            tile_y,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            voxel_view_enabled: Some(modeled),
            voxel_camera: Some((zoom, orbit)),
            window_title: Some(format!(
                "Geothite | {map} ({tile_x}, {tile_y}) | Q/E orbit, PgUp/PgDn zoom, F3 2D/3D"
            )),
            render_test_hour: Some(hour),
            render_test_date: date,
            render_test_party: partner,
            render_test_preview_flag: preview_flag,
            render_test_screenshot: screenshot,
            render_test_second_screenshot: second_screenshot,
            render_test_walk: walk,
            render_test_window_size: window_size,
            #[cfg(not(target_arch = "wasm32"))]
            render_test_record_field: modeled && record.is_some(),
            #[cfg(not(target_arch = "wasm32"))]
            render_test_record: record.map(|path| (path, seconds)),
            #[cfg(not(target_arch = "wasm32"))]
            render_test_measure: measure.map(|path| (path, seconds)),
            quick_save_path: save_path,
            ..Default::default()
        },
    );
    #[cfg(feature = "performance-audit")]
    main_allocations::finish();
    crystal_voxel_view::loading_trace::flush_native();
    result
}
