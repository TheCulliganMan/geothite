//! Opt-in native timing without location-tester or voxel dependencies.
use std::fs::File;
use std::io::{LineWriter, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};

use anyhow::{Context, Result};
use bevy::app::{App, Last, Update};
use bevy::asset::Assets;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::image::Image;
use bevy::input::keyboard::KeyCode;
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

pub(super) fn install(app: &mut App) {
    if enabled() {
        app.add_systems(Last, frame);
        if std::env::var_os("GEOTHITE_2D_WARP").is_some() {
            app.add_systems(
                Update,
                enter_house
                    .after(super::handheld_input::gather_input)
                    .before(super::apply_keyboard_input),
            );
        }
    }
}

fn enter_house(
    runtime: Res<BevyRuntimeShell>,
    mut input: ResMut<super::handheld_input::HandheldInput>,
    mut index: Local<u32>,
) {
    *index += 1;
    if *index == 120 {
        stage("warp", true);
    }
    if (120..180).contains(&*index) {
        if runtime.shell.current_map_name() == "MnDuluth" {
            input.keys.press(KeyCode::ArrowUp);
        } else {
            stage("warp", false);
            *index = 180;
        }
    }
    if *index == 180 {
        input.keys.release(KeyCode::ArrowUp);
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
    let door = special_routines::runtime_spawn_point_from_runtime_tile(
        spawn,
        city.constant.clone(),
        city.name.clone(),
        city.group_id.try_into()?,
        city.map_id.try_into()?,
        city.group_name.clone(),
        TilePosition::new(9, 12),
    ).context("invalid Duluth approach")?;
    let (mut state, _) = data.start_overworld_session_from_spawn(&door, &runtime.music_ids())?;
    state.last_spawn_map_constant = Some(data.runtime_spawn_point(spawn)?.map_constant.clone());
    state.set_game_timer_counting(true);
    let session = runtime.resume_overworld_session(root, state)?;
    let mut shell = RuntimeGameShell::new_game(root.clone(), runtime, spawn)?;
    *shell.session_mut() = session;
    let dvs = Dv::from_non_hp(8, 9, 10, 11);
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
    if let Ok(mut output) = trace.output.lock() {
        let _ = writeln!(
            output,
            "frame,{elapsed},{scene},{map},{},{pixels},{}",
            images.len(),
            *index
        );
    }
    *index += 1;
}
