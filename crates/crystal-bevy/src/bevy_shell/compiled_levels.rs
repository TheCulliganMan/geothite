//! Offline native level compilation uses the same source composer as doors
//! and connected arrivals. This path never creates an App or ticks gameplay.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, IVec2, Image};
use crystal_assets::AssetRoot;
use crystal_core::systems::time::{GameDate, TimeState};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::map::TilePosition;
use crystal_runtime::CrystalRuntime;

use super::{
    BevyShellConfig, BevyShellStart, RenderedTilesetArt, Request, compose_window,
    connection_composite_viewport_origin, initialize_bevy_runtime_shell, render_tile_bounds_i16,
    visual_world_map_window,
};

/// Build exact source windows or the normal stream grid of each named level.
/// Without an explicit date, create the leafed and snow-covered variants.
/// Returns an error on unknown sources, unavailable art or a failed write.
pub fn compile_levels(
    root: AssetRoot,
    runtime: CrystalRuntime,
    start: impl Fn(&CrystalRuntime, &str) -> Result<BevyShellStart>,
    directory: &Path,
    origins: Vec<(String, i32, i32)>,
    maps: &[String],
    tile: Option<(String, TilePosition)>,
    hour: u8,
    date: Option<GameDate>,
) -> Result<()> {
    let dates = match date {
        Some(date) => vec![date],
        None => {
            // January can be snow-free. Use the same accumulated depth
            // forecast as the renderer and the frozen-water controller.
            let mut time = TimeState::default();
            let winter = [1, 2, 12]
                .into_iter()
                .find_map(|month| {
                    (1..=28).find_map(|day| {
                        let date = GameDate::new(2026, month, day);
                        time.update_server_datetime(date, hour, 0, 0);
                        super::outdoor_weather_policy::snow_cover(&time).then_some(date)
                    })
                })
                .context("no snowy winter date for the requested hour")?;
            vec![GameDate::new(2026, 7, 15), winter]
        }
    };
    let mut groups = BTreeMap::<String, BTreeSet<(i32, i32)>>::new();
    for (name, x, y) in origins {
        groups.entry(name).or_default().insert((x, y));
    }
    for name in maps.iter().chain(tile.iter().map(|(name, _)| name)) {
        groups.entry(name.clone()).or_default();
    }
    ensure!(
        !groups.is_empty(),
        "provide --map with --x/--y, --maps or --windows"
    );
    let mut total = 0_u64;
    let mut written = 0;
    // A remote sheet can have different water and terrace heights from
    // the active map. Project every owner in its own disposable context.
    // Share the loaded pack and drop all per-map assets before the next.
    for (name, mut windows) in groups {
        let mut shell = initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            start(&runtime, &name)?,
            BevyShellConfig {
                render_test_hour: Some(hour),
                render_test_date: Some(dates[0]),
                smoke_player_name: Some("CHRIS".into()),
                ..Default::default()
            },
        )?;
        for (season, &sample) in dates.iter().enumerate() {
            shell.shell.update_clock_from_datetime(sample, hour, 0, 0)?;
            println!("Compiling {sample:?} at hour {hour}");
            let snapshot = shell.shell.snapshot()?;
            let period = match snapshot.progression.time.time_of_day {
                TimeOfDay::Morning => "morn",
                TimeOfDay::Day => "day",
                TimeOfDay::Night => "nite",
            };
            let map = snapshot
                .maps
                .iter()
                .find(|m| m.map_name == name)
                .with_context(|| format!("unknown map {name}"))?;
            if season == 0
                && (maps.contains(&name) || tile.as_ref().is_some_and(|(id, _)| id == &name))
            {
                let (width, height) =
                    render_tile_bounds_i16(&name, map.attributes.width, map.attributes.height)?;
                let mut select = |x: i16, y: i16| -> Result<()> {
                    ensure!(
                        x >= 0 && y >= 0 && x < width / 2 && y < height / 2,
                        "outside {name}"
                    );
                    let (x, y) = connection_composite_viewport_origin(
                        &snapshot,
                        map,
                        x * 2,
                        y * 2,
                        width,
                        height,
                    )
                    .context("level viewport")?;
                    let window = visual_world_map_window(true, IVec2::new(x.into(), y.into()), map);
                    windows.insert((window.origin.x, window.origin.y));
                    Ok(())
                };
                if maps.contains(&name) {
                    for y in (0..height / 2).step_by(8) {
                        for x in (0..width / 2).step_by(8) {
                            select((x + 4).min(width / 2 - 1), (y + 4).min(height / 2 - 1))?;
                        }
                    }
                }
                if let Some((id, point)) = &tile
                    && id == &name
                {
                    select(point.x, point.y)?;
                }
            }
            ensure!(!windows.is_empty(), "no level windows selected");
            let mut art = RenderedTilesetArt::default();
            let mut images = Assets::<Image>::default();
            for (index, (x, y)) in windows.iter().enumerate() {
                let mut window = visual_world_map_window(true, IVec2::ZERO, map);
                window.origin = IVec2::new(*x, *y);
                ensure!(x % 4 == 0 && y % 4 == 0, "unaligned origin on {name}");
                let placement = (i16::try_from(*x)?, i16::try_from(*y)?);
                let frame = compose_window(
                    &snapshot,
                    &shell,
                    map,
                    period,
                    &mut art,
                    &mut images,
                    Request::Door,
                    window,
                    placement,
                )?
                .context("offline compilation must run before starting the renderer")?;
                if date.is_none() {
                    ensure!(
                        frame.snow_ground == Some(season == 1),
                        "unexpected snow cover at {name} on {sample:?}"
                    );
                }
                let bytes = crystal_voxel_view::terrain_worker::compiled::compile(
                    directory, &frame, &images,
                )
                .map_err(anyhow::Error::msg)
                .with_context(|| format!("compiling {name} at {x},{y}"))?;
                images.remove(frame.map_texture.id());
                total += bytes;
                written += 1;
                println!(
                    "{}/{} {name} {x} {y} {:?} snow={:?} {bytes} bytes",
                    index + 1,
                    windows.len(),
                    frame.canopy_stage,
                    frame.snow_ground
                );
            }
        }
    }
    println!("Restored {written} compiled windows, {total} logical bytes including shared blocks");
    Ok(())
}
