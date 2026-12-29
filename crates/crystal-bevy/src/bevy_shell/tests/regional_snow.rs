//! Fixed-clock native sprite composites. Only the Route 13 border uses movement.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use bevy::input::{ButtonState, InputPlugin};
use bevy::prelude::{
    App, Assets, Handle, Image, IntoScheduleConfigs, Mut, PostUpdate, Projection, Rect, Sprite,
    Transform, Update, Vec2, Visibility, With,
};
use crystal_core::northstar::weather::{Region, Sky};
use crystal_core::systems::time::{GameDate, TimeState};
use crystal_core::world::map::Direction;
use crystal_runtime::RuntimeRtcSample;
use image::{RgbaImage, imageops};
use sha2::{Digest, Sha256};

use super::{
    badge_trails, interior_life, menu_render_test_app, overworld_explorer,
    pokemon_overworld_context_canvas_scaled, shore_watch_bank_walk,
};
use crate::bevy_shell::{
    BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, MainCameraMarker, NativeRtcSource,
    PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH, RenderedViewport, VisibleShellController,
    mark_runtime_presentation_dirty, mark_runtime_snapshot_dirty, minnesota_field_ink,
    outdoor_precipitation, outdoor_weather_policy, render_playfield,
};

const TOWN: &str = "MnGrandMarais";
const ROUTE: &str = "MnR13C00R00";
const PRESERVE: &str = "MnBoundaryWaters";
const DESCENT: &str = "MnR10C00R00";

/// The actual window input schedule, even with no pressed key, must
/// invalidate the semantic source cache when the civil clock freezes or
/// thaws a standing lake. Ordinary presentation ticks keep the optimization.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn native_idle_keyboard_rtc_refreshes_lake_phase_without_movement()->Result<()>{
    use crystal_core::world::map::TilePosition;
    let(root,runtime)=badge_trails::load();
    let name="MnLakeItasca";let at=TilePosition::new(21,25);
    let c=interior_life::fixture(&root,&runtime,name,(at.x,at.y));
    let mut app=menu_render_test_app(c.shell);
    let mut time=TimeState::default();
    for frozen in [false,true,false]{
        let date=(1..=12).flat_map(|month|(1..=27).map(move|day|(month,day))).find_map(|(month,day)|{
            let date=GameDate::new(2026,month,day);
            time.update_server_datetime(date,12,0,0);
            (outdoor_weather_policy::snow_cover(&time)==frozen).then_some(date)
        }).context("actual native season")?;
        app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample{date,hour:12,minute:0,second:0}));
        for _ in 0..3{app.update();}
        let shell=app.world().resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(),"{:?}",shell.last_error);
        let live=shell.shell.session().overworld();
        assert_eq!(live.map.name,name);
        assert_eq!(live.player.tile,at);
        assert_eq!(live.map.seasonal_water.frozen(),frozen);
        assert_eq!(shell.shell.session().state().time.current_date,date);
        let(revision,cached)=shell.cached_snapshot.as_ref().context("live keyboard source cache")?;
        assert_eq!(*revision,shell.snapshot_revision);
        assert_eq!(cached.overworld.tile,at);
        assert_eq!(cached.seasonal_water,live.map.seasonal_water,
            "idle host clock must refresh actual semantic phase for collision, local actors and both renderers");
    }
    Ok(())
}

// Frame both sides of the old x=64 snowline in one retained scroll texture.
fn descent(app: &App, dir: &Path, period: &str) -> Result<()> {
    let world = app.world();
    let view = world.resource::<RenderedViewport>();
    let images = world.resource::<Assets<Image>>();
    let (x, y) = view.viewport_origin.context("Route 10 origin")?;
    let left = 48 * 16 - i32::from(x - CLASSIC_SCROLL_HALO_TILES) * 8;
    let top = 12 * 16 - i32::from(y - CLASSIC_SCROLL_HALO_TILES) * 8;
    let mut crop = RgbaImage::new(32 * 16, 20 * 16);
    for handle in [
        &view.map_texture,
        &view.map_bridge_texture,
        &view.map_priority_texture,
    ]
    .into_iter()
    .flatten()
    {
        let layer = images.get(handle).context("Route 10 layer")?;
        let rgba = RgbaImage::from_raw(
            layer.width(),
            layer.height(),
            layer.data.clone().context("terrain pixels")?,
        )
        .context("Route 10 RGBA")?;
        imageops::overlay(&mut crop, &rgba, -i64::from(left), -i64::from(top));
    }
    ensure!(
        crop.pixels().all(|pixel| pixel[3] >= 254),
        "Route 10 coverage"
    );
    // Both halves must show the same daylight lawn, rock face and open water.
    // A single half changing to the other palette was the original seam.
    let lawn = [181, 239, 132];
    let powder = [236, 247, 254];
    let (ground, rock, opposite) = if period == "snow" {
        (powder, [173, 184, 202], lawn)
    } else {
        (lawn, [222, 165, 82], powder)
    };
    for x in [0, crop.width() / 2] {
        let side = imageops::crop_imm(&crop, x, 0, crop.width() / 2, crop.height()).to_image();
        let count = |rgb: [u8; 3]| side.pixels().filter(|p| p.0[..3] == rgb).count();
        for rgb in [ground, rock, [57, 128, 178]] {
            ensure!(count(rgb) > 256, "Route 10 {period} x={x} missing {rgb:?}");
        }
        ensure!(count(opposite) < 256, "Route 10 {period} x={x} wrong cover");
    }
    crop.save(dir.join(format!("descent-{period}.png")))?;
    Ok(())
}

// Find an actual front followed by a dry afternoon, or a dry summer noon.
// Never force rain or snow in the renderer.
fn noon(month: u8) -> Result<RuntimeRtcSample> {
    let mut time = TimeState::default();
    for year in 2026..=2035 {
        for day in 1..=31 {
            let date = GameDate::new(year, month, day);
            time.update_server_datetime(date, 12, 0, 0);
            let sky = Sky::hours_ahead(&time, Region::Superior, 0);
            if month == 1 {
                if !sky.weather.snowing() {
                    continue;
                }
                time.update_server_datetime(date, 16, 0, 0);
                if outdoor_weather_policy::sample(TOWN, "TOWN", &time).snow > 0.0 {
                    continue;
                }
            } else if outdoor_weather_policy::sample(TOWN, "TOWN", &time).rain > 0.0 {
                continue;
            }
            return Ok(RuntimeRtcSample {
                date,
                hour: 12,
                minute: 0,
                second: 0,
            });
        }
    }
    anyhow::bail!("no suitable noon in month {month}")
}

fn scene(mut c: VisibleShellController, clock: RuntimeRtcSample) -> Result<App> {
    c.shell
        .shell
        .update_clock_from_datetime(clock.date, clock.hour, clock.minute, clock.second)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    let mut app = menu_render_test_app(c.shell);
    app.add_plugins(InputPlugin)
        .insert_resource(NativeRtcSource::fixed(clock))
        .add_systems(
            Update,
            outdoor_precipitation::animate.after(render_playfield),
        )
        .add_systems(PostUpdate, minnesota_field_ink::animate);
    app.update();
    // MinimalPlugins has no window to expand the initial 2x2 projection.
    let world = app.world_mut();
    let mut cameras = world.query_filtered::<&mut Projection, With<MainCameraMarker>>();
    let mut projection = cameras.single_mut(world).expect("main camera");
    let Projection::Orthographic(camera) = &mut *projection else {
        anyhow::bail!("expected a 2D camera");
    };
    camera.area = Rect::from_center_size(Vec2::ZERO, Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT));
    app.update();
    Ok(app)
}

fn capture(
    app: &mut App,
    dir: &Path,
    name: &str,
    map: &str,
    clock: RuntimeRtcSample,
) -> Result<[u8; 32]> {
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None, "{name}");
    let state = shell.shell.session().state();
    let time = &state.time;
    assert_eq!(time.current_date, clock.date);
    assert_eq!(
        (time.registers.hours, time.registers.minutes),
        (clock.hour, clock.minute)
    );
    assert_eq!(
        outdoor_weather_policy::snow_cover(time),
        clock.date.month == 1
    );
    let weather = outdoor_weather_policy::sample(map, "ROUTE", time);
    let night = outdoor_weather_policy::sky(map, time).night();
    let view = world.resource::<RenderedViewport>();
    assert_eq!(view.map_name.as_deref(), Some(map));
    let terrain = view.map_texture.as_ref().expect("native terrain");
    let ground = world
        .resource::<Assets<Image>>()
        .get(terrain)
        .expect("ground texture");
    let digest = Sha256::digest(ground.data.as_ref().expect("terrain pixels"));
    let tile = shell.shell.session().overworld().player.tile;
    if map == TOWN {
        assert_eq!((tile.x, tile.y), (12, 8), "{name} camera");
    }
    println!("{name} {map} {tile:?} {clock:?} {weather:?} ground={digest:x}");

    let mut particles =
        world.query_filtered::<(&Sprite, &Transform, &Visibility), With<outdoor_precipitation::Particle>>();
    let mut snow = 0;
    let mut rain = 0;
    let mut quadrants = [false; 4];
    for (sprite, transform, visibility) in particles.iter(world) {
        if *visibility != Visibility::Visible {
            continue;
        }
        let p = transform.translation;
        if p.x.abs() > PLAYFIELD_WIDTH / 8.0 && p.y.abs() > PLAYFIELD_HEIGHT / 8.0 {
            quadrants[usize::from(p.x > 0.0) + 2 * usize::from(p.y > 0.0)] = true;
        }
        if sprite.image == Handle::default() {
            rain += 1;
        } else {
            assert!(
                world
                    .resource::<Assets<Image>>()
                    .get(&sprite.image)
                    .is_some()
            );
            snow += 1;
        }
    }
    assert_eq!(snow > 0, weather.snow > 0.0, "{name} flakes");
    if weather.snow > 0.0 || weather.rain > 0.0 {
        assert_eq!(quadrants, [true; 4], "{name} particle spread");
    }
    if !night {
        assert_eq!(rain > 0, weather.rain > 0.0, "{name} drops");
    }
    let image = world.resource_scope(|world, images: Mut<Assets<Image>>| {
        pokemon_overworld_context_canvas_scaled(world, &images, 1)
    });
    image.save(dir.join(format!("{name}.png")))?;
    Ok(digest.into())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_SNOW_DIR"]
fn native_snow_views() -> Result<()> {
    let dir = PathBuf::from(env::var("NORTHSTAR_SNOW_DIR")?);
    fs::create_dir_all(&dir)?;
    let (root, runtime) = badge_trails::load();
    let clear = noon(7)?;
    let snowy = noon(1)?;
    let after = RuntimeRtcSample { hour: 16, ..snowy };
    let night = RuntimeRtcSample { hour: 22, ..snowy };
    let mut time = TimeState::default();
    let minute = (1..60)
        .find(|&minute| {
            time.update_server_datetime(clear.date, clear.hour, minute, 0);
            outdoor_weather_policy::sample(TOWN, "TOWN", &time).rain > 0.5
        })
        .expect("a local shower in the same hour");
    let rain = RuntimeRtcSample { minute, ..clear };
    let town = || interior_life::fixture_at_tile(&root, &runtime, TOWN, (12, 8));
    let mut app = scene(town(), clear)?;
    capture(&mut app, &dir, "clear", TOWN, clear)?;
    let green_key = app.world().resource::<RenderedViewport>().map_visual_key;
    // Keep the original cached snapshot while the live clock crosses a
    // front. Local particles may change without invalidating the terrain.
    for (name, clock) in [("rain", rain), ("snow", snowy), ("after", after)] {
        app.insert_resource(NativeRtcSource::fixed(clock));
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        shell
            .shell
            .update_clock_from_datetime(clock.date, clock.hour, clock.minute, 0)?;
        mark_runtime_presentation_dirty(&mut shell);
        app.update();
        let key = app.world().resource::<RenderedViewport>().map_visual_key;
        assert_eq!(green_key == key, name == "rain", "{name} ground cache");
        if name != "after" {
            capture(&mut app, &dir, name, TOWN, clock)?;
        }
    }
    capture(&mut scene(town(), night)?, &dir, "night", TOWN, night)?;
    let mut app = scene(town(), after)?;
    let before = capture(&mut app, &dir, "after", TOWN, after)?;
    let mut c = VisibleShellController {
        shell: app.world_mut().remove_resource().expect("post-snow scene"),
    };
    let path = dir.join(format!("snow-{}.crystalsave", std::process::id()));
    let backup = path.with_extension("crystalsave.bak");
    ensure!(
        !path.exists() && !backup.exists(),
        "save fixture must be fresh"
    );
    c.save(&path)?;
    assert!(outdoor_weather_policy::snow_cover(
        &runtime.load_save(&path)?.time
    ));
    let loaded =
        VisibleShellController::load_save(root.clone(), runtime.clone(), path.clone(), None)?;
    fs::remove_file(path)?;
    if backup.exists() {
        fs::remove_file(backup)?;
    }
    // Continue samples the host clock. Supply the same civil time to both views.
    let mut resumed = scene(loaded, after)?;
    assert_eq!(
        before,
        capture(&mut resumed, &dir, "continued", TOWN, after)?
    );

    for (period, clock) in [("clear", clear), ("snow", snowy)] {
        let west = &runtime.data().maps[DESCENT];
        let here = (54..64)
            .rev()
            .flat_map(|x| (15..29).map(move |y| (x, y)))
            .find(|&p| interior_life::collision(&runtime, west, p) == Some("FLOOR"))
            .context("Route 10 camera beside the eastern connection")?;
        let road = interior_life::fixture_at_tile(&root, &runtime, DESCENT, here);
        let mut app = scene(road, clock)?;
        capture(&mut app, &dir, &format!("road-{period}"), DESCENT, clock)?;
        descent(&app, &dir, period)?;
        let route = interior_life::fixture_at_tile(&root, &runtime, ROUTE, (32, 0));
        let mut app = scene(route, clock)?;
        capture(&mut app, &dir, &format!("route-{period}"), ROUTE, clock)?;
        shore_watch_bank_walk::keyboard_event(&mut app, Direction::Up, ButtonState::Pressed);
        for _ in 0..40 {
            app.update();
            if app
                .world()
                .resource::<BevyRuntimeShell>()
                .shell
                .current_map_name()
                == PRESERVE
            {
                break;
            }
        }
        shore_watch_bank_walk::keyboard_event(&mut app, Direction::Up, ButtonState::Released);
        for _ in 0..18 {
            app.update();
        }
        let shell = app.world().resource::<BevyRuntimeShell>();
        let landing = shell.shell.session().overworld().player.tile;
        assert_eq!((landing.x, landing.y), (32, 47), "Route 13 landing");
        capture(&mut app, &dir, &format!("border-{period}"), PRESERVE, clock)?;
        let lake = interior_life::fixture_at_tile(&root, &runtime, PRESERVE, (24, 16));
        capture(
            &mut scene(lake, clock)?,
            &dir,
            &format!("lake-{period}"),
            PRESERVE,
            clock,
        )?;
    }
    overworld_explorer::review_views(
        &root,
        &runtime,
        &dir,
        &["grand-marais", "marais-cedar-approach", "route-10"],
    )
}
