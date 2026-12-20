//! Opt-in native timing without location-tester or voxel dependencies.
use std::fs::File;
use std::io::{LineWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};

use anyhow::{Context, Result};
use bevy::app::{App, First, Last, PostUpdate};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::asset::Assets;
use bevy::ecs::system::{Local, Res};
use bevy::image::Image;
use crystal_assets::AssetRoot;
use crystal_core::battle::start::LinkBattleStart;
use crystal_core::models::Dv;
use crystal_core::random::LinkBattleRandomState;
use crystal_core::state::{BattleMemory, LinkSerialConnectionStatus};
use crystal_core::systems::special_routines;
use crystal_core::world::map::TilePosition;
use crystal_runtime::{CrystalRuntime, RuntimeGameShell};

use super::{BevyRuntimeShell, RenderedViewport};

struct Trace {
    origin: Instant,
    output: Mutex<LineWriter<File>>,
}

static TRACE: OnceLock<Trace> = OnceLock::new();

/// Create a private capture. Returns an error for existing paths or repeat setup.
pub fn start(path: impl AsRef<Path>) -> Result<()> {
    let mut output = LineWriter::new(File::create_new(path)?);
    let origin = Instant::now();
    let epoch = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
    writeln!(output, "origin,{}", epoch.as_nanos())?;
    TRACE
        .set(Trace { origin, output: Mutex::new(output) })
        .map_err(|_| anyhow::anyhow!("native profile already started"))
}

/// Record a pack observer boundary relative to the frame clock.
pub fn stage(name: &'static str, begin: bool) {
    if let Some(trace) = TRACE.get() {
        let elapsed = trace.origin.elapsed().as_nanos();
        if let Ok(mut output) = trace.output.lock() {
            let edge = if begin { "begin" } else { "end" };
            let _ = writeln!(output, "{edge},{elapsed},{name}");
        }
    }
}

pub(super) fn enabled() -> bool {
    TRACE.get().is_some()
}

pub(super) fn cpu_only() -> bool {
    enabled() && std::env::var_os("GEOTHITE_2D_CPU_ONLY").is_some()
}

// Only the disposable profile fixture uses these inputs. Keep them upstream
// of the normal routing, timer and command systems.
fn fixture_input(
    mut keys: bevy::prelude::ResMut<bevy::input::ButtonInput<bevy::prelude::KeyCode>>,
    viewport: Res<RenderedViewport>,
    mut step: Local<usize>,
    mut since: Local<Option<Instant>>,
    mut held: Local<bool>,
) {
    use bevy::prelude::KeyCode;
    let route = [
        ("MnDuluth", KeyCode::ArrowUp),
        ("MnDuluthHillHouse", KeyCode::ArrowDown),
        ("MnDuluth", KeyCode::ArrowUp),
    ];
    let Some(&(area, key)) = route.get(*step) else { return };
    if *held {
        if since.is_some_and(|start| start.elapsed().as_millis() >= 400) {
            keys.release(key);
            *held = false;
            *since = None;
            *step += 1;
        }
    } else if viewport.map_name.as_deref() != Some(area) {
        *since = None;
    } else if since.get_or_insert_with(Instant::now).elapsed().as_secs() >= 1 {
        stage("fixture.press", true);
        keys.press(key);
        *held = true;
        *since = Some(Instant::now());
    }
}

// Workers can change between systems. The schedule orders each timestamp
// before its reader. The two worlds have separate slots and share one clock.
static FIRST: AtomicU64 = AtomicU64::new(0);
static POST: AtomicU64 = AtomicU64::new(0);
static INPUT: AtomicU64 = AtomicU64::new(0);
static INPUT_END: AtomicU64 = AtomicU64::new(0);
static FIELD: AtomicU64 = AtomicU64::new(0);
static FIELD_END: AtomicU64 = AtomicU64::new(0);
static EXTRACT: AtomicU64 = AtomicU64::new(0);
static PREPARE: AtomicU64 = AtomicU64::new(0);
static SUBMIT: AtomicU64 = AtomicU64::new(0);

fn stamp(slot: &AtomicU64) {
    if let Some(trace) = TRACE.get() {
        slot.store(trace.origin.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}

pub(super) struct Span(&'static AtomicU64);

impl Drop for Span {
    fn drop(&mut self) {
        stamp(self.0);
    }
}

pub(super) fn input() -> Span {
    stamp(&INPUT);
    Span(&INPUT_END)
}

pub(super) fn playfield() -> Span {
    stamp(&FIELD);
    Span(&FIELD_END)
}

fn render_end() {
    let Some(trace) = TRACE.get() else { return };
    let end = trace.origin.elapsed().as_nanos();
    let [extract, prepare, submit] =
        [&EXTRACT, &PREPARE, &SUBMIT].map(|slot| slot.load(Ordering::Relaxed));
    if let Ok(mut output) = trace.output.lock() {
        let _ = writeln!(output, "render,{end},{extract},{prepare},{submit}");
    }
}

pub(super) fn install(app: &mut App) {
    if enabled() {
        if cpu_only() {
            stage("cpu.only", true);
            app.add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
                std::time::Duration::from_millis(1),
            ));
            if std::env::var("GEOTHITE_2D_CPU_ONLY").as_deref() == Ok("revisit") {
                app.add_systems(
                    bevy::app::PreUpdate,
                    fixture_input.after(bevy::input::InputSystems),
                );
            }
        }
        app.add_systems(First, || stamp(&FIRST))
            .add_systems(PostUpdate, || stamp(&POST))
            .add_systems(Last, frame);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(ExtractSchedule, || stamp(&EXTRACT));
            render.add_systems(Render, (
                (|| stamp(&PREPARE)).before(RenderSystems::ExtractCommands),
                (|| stamp(&SUBMIT)).after(RenderSystems::Prepare).before(RenderSystems::Render),
                render_end.after(RenderSystems::Render).before(RenderSystems::Cleanup),
            ));
        }
    }
}

/// Write isolated field and link battle saves into a new directory.
/// Returns an error if the directory exists or the pack lacks fixture content.
pub fn fixtures(root: &AssetRoot, runtime: CrystalRuntime, directory: &Path) -> Result<()> {
    std::fs::create_dir(directory)?;
    let spawn = runtime.title_new_game_spawn_identifier()?;
    let data = runtime.data();
    let city = data.runtime_map_metadata.values()
        .find(|map| map.name == "MnDuluth")
        .context("missing Duluth")?;
    let house = data.runtime_map_metadata.values()
        .find(|map| map.name == "MnDuluthHillHouse")
        .context("missing Duluth Hill House")?;
    let warp = data.maps[&city.name].events.warps.iter()
        .find(|warp| warp.target_map_constant == house.constant)
        .context("missing Duluth Hill House entrance")?;
    let door = special_routines::runtime_spawn_point_from_runtime_tile(
        spawn,
        city.constant.clone(),
        city.name.clone(),
        city.group_id.try_into()?,
        city.map_id.try_into()?,
        city.group_name.clone(),
        TilePosition::new(warp.x.try_into()?, i16::try_from(warp.y)? + 1),
    ).context("invalid Duluth approach")?;
    let (mut state, _) = data.start_overworld_session_from_spawn(&door, &runtime.music_ids())?;
    state.last_spawn_map_constant = Some(data.runtime_spawn_point(spawn)?.map_constant.clone());
    state.set_game_timer_counting(true);
    let session = runtime.resume_overworld_session(root, state)?;
    let mut shell = RuntimeGameShell::new_game(root.clone(), runtime, spawn)?;
    *shell.session_mut() = session;
    let dvs = Dv::from_non_hp(8, 9, 10, 11);
    shell.set_trainer_identity("PROFILE", 1)?;
    shell.add_party_pokemon("BIRCHIT", 30, None, None, "PROFILE", 1, dvs)?;
    shell.save(directory.join("warp.crystalsave"))?;
    let enemy = shell.runtime().data().create_pokemon("KINDLIT", 30, dvs)?;
    let random = LinkBattleRandomState {
        seeds: [31, 127, 223, 54, 118, 77, 159, 229, 86, 213],
        count: 0,
    };
    let link = &mut shell.session_mut().state_mut().link_session;
    link.link_mode = 3;
    link.serial_connection_status = LinkSerialConnectionStatus::UsingInternalClock;
    link.battle_random = Some(random.clone());
    shell.start_link_battle(&LinkBattleStart {
        opponent_player_id: 2,
        opponent_name: "PROFILE".into(),
        enemy_party: vec![enemy],
        random_state: random,
    })?;
    shell.save(directory.join("battle.crystalsave"))?;
    Ok(())
}

fn frame(
    runtime: Res<BevyRuntimeShell>,
    viewport: Res<RenderedViewport>,
    images: Res<Assets<Image>>,
    mut index: Local<u64>,
) {
    let Some(trace) = TRACE.get() else { return };
    let elapsed = trace.origin.elapsed().as_nanos();
    let scene = if runtime.splash_screen.is_some() || runtime.intro_screen.is_some() {
        "intro"
    } else if runtime.title_menu.is_some() {
        "title"
    } else if !matches!(runtime.shell.session().state().battle, BattleMemory::Inactive) {
        "battle"
    } else {
        "field"
    };
    let map = viewport.map_name.as_deref().unwrap_or_default();
    // Count CPU pixel payloads periodically without retaining any asset handles.
    let pixels = if *index % 60 == 0 {
        images
            .iter()
            .filter_map(|(_, image)| image.data.as_ref())
            .map(|data| data.len())
            .sum::<usize>()
    } else {
        0
    };
    let [first, input, input_end, field, field_end, post] =
        [&FIRST, &INPUT, &INPUT_END, &FIELD, &FIELD_END, &POST]
            .map(|slot| slot.load(Ordering::Relaxed));
    if let Ok(mut output) = trace.output.lock() {
        let _ = writeln!(
            output,
            "main,{elapsed},{first},{input},{input_end},{field},{field_end},{post}"
        );
        let _ = writeln!(
            output,
            "frame,{elapsed},{scene},{map},{},{pixels},{}",
            images.len(),
            *index
        );
    }
    *index += 1;
}
