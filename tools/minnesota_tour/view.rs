//! Native scene window for the Windows tour. Build against the same game
//! crates and location-tester feature as the render_at_location example.
//! Both the picker and the scene share the same places and clock presets.
use std::{env, path::PathBuf, process::Command};

use anyhow::{Context, Result, ensure};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_bevy::{BevyShellConfig, BevyShellStart};
use crystal_runtime::CrystalRuntime;

mod stops;
use stops::{STOPS, Stop, TIMES};

fn validate(runtime: &CrystalRuntime, site: &Stop) -> Result<()> {
    let (width, height) = runtime
        .data()
        .saved_map_tile_bounds(site.map)
        .with_context(|| format!("Missing map for {}", site.name))?;
    ensure!(
        site.x < width && site.y < height,
        "Invalid starting point in {}",
        site.name
    );
    Ok(())
}

fn select(args: &[String]) -> Result<(&'static Stop, u8)> {
    let option = |name: &str| -> Result<&str> {
        args.chunks_exact(2)
            .find(|pair| pair[0] == name)
            .map(|pair| pair[1].as_str())
            .with_context(|| format!("Missing {name}"))
    };
    let map = option("--map")?;
    let site = STOPS
        .iter()
        .find(|s| s.map == map)
        .context("Unknown destination")?;
    ensure!(
        option("--x")?.parse::<u16>()? == site.x && option("--y")?.parse::<u16>()? == site.y,
        "Incorrect starting point"
    );
    let hour = option("--hour")?.parse::<u8>()?;
    ensure!(TIMES.iter().any(|&(_, h)| h == hour), "Unknown time");
    Ok((site, hour))
}

fn main() -> Result<()> {
    let dir = env::current_exe()?
        .parent()
        .context("Game directory missing")?
        .to_owned();
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        Command::new(dir.join("Tour.exe"))
            .current_dir(dir)
            .spawn()?;
        return Ok(());
    }
    let check = args == ["--check"];
    let path = if check {
        dir.join("core-modular.crystalpack")
    } else {
        PathBuf::from(
            &args
                .chunks_exact(2)
                .find(|p| p[0] == "--pack")
                .context("Pack missing")?[1],
        )
    };
    let path = path.canonicalize()?;
    let assets = AssetRoot::new(path.parent().context("No pack folder")?.to_owned());
    let pack = read_loaded_verified_compiled_game_pack(&path)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, pack)?;
    if check {
        for site in &STOPS {
            validate(&runtime, site)?;
            for (_, hour) in TIMES {
                let args = stops::arguments(site, hour);
                let (selected, selected_hour) = select(&args)?;
                ensure!(
                    selected.map == site.map && selected_hour == hour,
                    "Inconsistent tour"
                );
            }
            println!("Verified {} / {}", site.name, site.detail);
        }
        return Ok(());
    }
    let (site, hour) = select(&args)?;
    validate(&runtime, site)?;
    let start = BevyShellStart::NewGameAtRuntimeTile {
        spawn_identifier: runtime.title_new_game_spawn_identifier()?,
        map_name: site.map.to_owned(),
        tile_x: i16::try_from(site.x)?,
        tile_y: i16::try_from(site.y)?,
    };
    let town = runtime.data().map_environment(site.map)? == "TOWN";
    let camera = if town { Some((0, 1)) } else { None };
    let title = format!(
        "{}  ·  {}    |    Minnesota   /   Northstar 3D     •     Drag to look around     •     Right Shift for camera",
        site.name, site.detail
    );
    crystal_bevy::run_bevy_shell(
        assets,
        runtime,
        start,
        BevyShellConfig {
            smoke_player_name: Some("SCOUT".into()),
            window_title: Some(title),
            voxel_view_enabled: Some(true),
            voxel_camera: camera,
            render_test_party: true,
            render_test_hour: Some(hour),
            ..Default::default()
        },
    )?;
    Ok(())
}
