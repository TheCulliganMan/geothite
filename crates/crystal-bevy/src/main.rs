#![cfg_attr(
    all(target_os = "windows", feature = "desktop-app"),
    windows_subsystem = "windows"
)]

#[cfg(all(not(target_arch = "wasm32"), feature = "voxel-view"))]
mod profile_allocator;

use std::env;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use crystal_assets::{AssetRoot, modpack::COMPILED_GAME_PACK_EXTENSION};
use crystal_bevy::{
    BevyHostedMultiplayerConfig, BevyMeshtasticConfig, BevyMeshtasticConnection,
    BevyMultiplayerConfig, BevyShellConfig, BevyShellStart,
};
use crystal_core::save::SAVE_EXTENSION;
use crystal_runtime::CrystalRuntime;

#[cfg(all(
    feature = "standalone",
    any(target_os = "macos", test),
    not(target_arch = "wasm32")
))]
mod desktop_import;
#[cfg(not(target_arch = "wasm32"))]
use crystal_bevy::desktop_paths;
#[cfg(all(feature = "standalone", not(target_arch = "wasm32")))]
use crystal_bevy::desktop_update;
#[cfg(not(target_arch = "wasm32"))]
mod native_save_selection;

const DEFAULT_PACK_FILENAME: &str = "core-modular.crystalpack";
#[cfg(target_arch = "wasm32")]
const DEFAULT_BROWSER_PACK_FILENAME: &str = "realtime-clock.browser.crystalpack";

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<()> {
    let result = run_native();
    #[cfg(all(
        any(target_os = "windows", target_os = "macos"),
        feature = "desktop-app"
    ))]
    if let Err(error) = &result {
        #[cfg(feature = "native-2d-profile")]
        if env::var_os("GEOTHITE_2D_TRACE").is_some() {
            eprintln!("{error:#}");
            return result;
        }
        if !env::args().any(|argument| argument == "--check-installation") {
            let message = format!("Geothite could not start.\n\n{error:#}");
            #[cfg(target_os = "windows")]
            show_desktop_startup_error(&message);
            #[cfg(target_os = "macos")]
            desktop_paths::show_startup_error(&message);
        }
    }
    result
}

#[cfg(all(target_os = "windows", feature = "desktop-app"))]
fn show_desktop_startup_error(message: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            window: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            flags: u32,
        ) -> i32;
    }
    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let caption: Vec<u16> = "Geothite".encode_utf16().chain(Some(0)).collect();
    // Both buffers remain alive and null-terminated throughout the modal call.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run_native() -> Result<()> {
    #[cfg(feature = "native-2d-profile")]
    if let Some(path) = env::var_os("GEOTHITE_2D_TRACE") {
        use crystal_bevy::bevy_shell::native_profile;

        native_profile::start(path)?;
        return crystal_assets::with_compiled_pack_load_observer(native_profile::stage, run_client);
    }
    run_client()
}

#[cfg(not(target_arch = "wasm32"))]
fn run_client() -> Result<()> {
    #[cfg(feature = "operation-trace")]
    let _trace = crystal_bevy::operation_trace::start();
    let args = parse_args_from(env::args().skip(1))?;
    if args.help {
        print_usage();
        return Ok(());
    }
    #[cfg(feature = "standalone")]
    if env::args_os().len() == 1 && desktop_update::start() {
        return Ok(());
    }
    #[cfg(all(feature = "standalone", feature = "voxel-view"))]
    crystal_voxel_view::use_standalone_artwork();
    let multiplayer = if cfg!(feature = "desktop-app") {
        None
    } else {
        multiplayer_config(&args)?
    };

    let requested_pack_path = resolve_pack_path(args.pack.as_deref())?;
    let pack_path = std::fs::canonicalize(&requested_pack_path).with_context(|| {
        format!(
            "resolve compiled game pack {}",
            requested_pack_path.display()
        )
    })?;
    let pack_directory = pack_path
        .parent()
        .context("compiled game pack path has no parent directory")?
        .to_path_buf();
    let asset_root = AssetRoot::new(pack_directory.clone());
    let loaded = {
        #[cfg(feature = "operation-trace")]
        let _span = bevy::log::info_span!("crystal_pack_read_verify").entered();
        crystal_runtime::StreamingPack::open(&pack_path)
            .with_context(|| format!("load compiled game pack {}", pack_path.display()))?
    };
    let runtime = {
        #[cfg(feature = "native-2d-profile")]
        crystal_bevy::bevy_shell::native_profile::stage("runtime", true);
        #[cfg(feature = "operation-trace")]
        let _span = bevy::log::info_span!("crystal_runtime_load").entered();
        loaded.into_runtime(&asset_root)?
    };
    #[cfg(feature = "native-2d-profile")]
    crystal_bevy::bevy_shell::native_profile::stage("runtime", false);
    #[cfg(feature = "native-2d-profile")]
    if let Some(directory) = env::var_os("GEOTHITE_2D_FIXTURES") {
        return crystal_bevy::bevy_shell::native_profile::fixtures(
            &asset_root,
            runtime,
            Path::new(&directory),
        );
    }
    let runtime = {
        #[cfg(feature = "native-2d-profile")]
        crystal_bevy::bevy_shell::native_profile::stage("compact", true);
        let runtime = runtime.compact_for_play();
        #[cfg(feature = "native-2d-profile")]
        crystal_bevy::bevy_shell::native_profile::stage("compact", false);
        runtime
    };
    let automatic_save_slot = args.save_path.is_none() && args.load_save.is_none();
    let default_save_path = match args.save_path {
        Some(path) => path,
        None => default_save_path(&pack_directory, &runtime)?,
    };
    if args.check_installation {
        if let Ok(expected) = env::var("GEOTHITE_PACKAGE_VIEWS") {
            let actual = if cfg!(feature = "voxel-view") { "both" } else { "2d" };
            anyhow::ensure!(
                expected == actual,
                "expected {expected} views but executable provides {actual}. Rebuild the desktop package."
            );
        }
        anyhow::ensure!(
            cfg!(feature = "desktop-app"),
            "installation checks require a client built with desktop-app"
        );
        desktop_paths::check_save_writes(&default_save_path).with_context(|| {
            format!(
                "verify writable save location {}",
                default_save_path.display()
            )
        })?;
        let resources = desktop_resource_directory(&env::current_exe()?)?;
        #[cfg(all(feature = "voxel-view", not(feature = "standalone")))]
        if crystal_bevy::bevy_shell::runtime_supports_voxel_view(&runtime) {
            for relative in [
                "people/kenney/human-male.glb",
                "people/kenney/human-female.glb",
            ] {
                anyhow::ensure!(
                    resources
                        .join("assets/open-models")
                        .join(relative)
                        .is_file(),
                    "missing installed artwork {relative}"
                );
            }
        }
        println!(
            "Verified game pack: {}\nResources: {}\nSave: {}",
            pack_path.display(),
            resources.display(),
            default_save_path.display()
        );
        #[cfg(feature = "standalone")]
        {
            // The offline signer checks these exact markers in each native binary.
            use std::io::Write;
            #[cfg(feature = "voxel-view")]
            {
                crystal_voxel_view::check_standalone_artwork().map_err(anyhow::Error::msg)?;
                std::io::stdout().write_all(b"Northstar views: 2D + 3D\n")?;
            }
            std::io::stdout()
                .write_all(concat!(env!("NORTHSTAR_RELEASE_LABEL"), "\n").as_bytes())?;
        }
        return Ok(());
    }
    #[cfg(all(feature = "desktop-app", feature = "voxel-view", not(target_arch = "wasm32")))]
    crystal_voxel_view::terrain_worker::compiled::enable_desktop_cache();
    let destination = args.load_save.as_deref().unwrap_or(&default_save_path);
    let save_available = native_save_selection::prepare_native_save(
        &runtime,
        destination,
        &pack_directory,
        automatic_save_slot,
    )?;
    #[cfg(all(feature = "standalone", target_os = "macos"))]
    let save_available =
        save_available || (automatic_save_slot && desktop_import::import(&runtime, destination)?);
    let start = match args.load_save {
        Some(save_path) => BevyShellStart::LoadSave { save_path },
        None => BevyShellStart::Title {
            spawn_identifier: runtime.title_new_game_spawn_identifier()?,
            // Continue is offered for recovered/migrated saves. The player's
            // explicit New Game choice on the title screen remains unchanged.
            save_path: save_available.then_some(default_save_path.clone()),
        },
    };

    crystal_bevy::run_bevy_shell(
        asset_root,
        runtime,
        start,
        BevyShellConfig {
            quick_save_path: Some(default_save_path),
            window_title: Some("Northstar".into()),
            multiplayer,
            ..Default::default()
        },
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    std::panic::set_hook(Box::new(|info| {
        report_browser_error(&info.to_string());
    }));
    wasm_bindgen_futures::spawn_local(async {
        if let Err(error) = run_browser().await {
            report_browser_error(&format!("{error:#}"));
        }
    });
}

// The player keeps the first error it receives. Deliver the Rust cause to
// its error listener before a Wasm trap can replace it with "unreachable".
#[cfg(target_arch = "wasm32")]
fn report_browser_error(message: &str) {
    use wasm_bindgen::prelude::{JsValue, wasm_bindgen};

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(catch, js_namespace = window, js_name = reportError)]
        fn report_error(error: &JsValue) -> Result<(), JsValue>;
        #[wasm_bindgen(js_namespace = console, js_name = error)]
        fn log_error(message: &str);
    }
    let error = js_sys::Error::new(message);
    if report_error(error.as_ref()).is_err() {
        log_error(message);
    }
}

#[cfg(target_arch = "wasm32")]
async fn run_browser() -> Result<()> {
    #[cfg(all(feature = "voxel-view", feature = "location-tester"))]
    {
        let params = web_sys::UrlSearchParams::new_with_str(
            &web_sys::window()
                .context("browser window is unavailable")?
                .location()
                .search()
                .unwrap_or_default(),
        )
        .ok();
        // Dense is a same-build QA control; authored models stay full-detail.
        let dense = params
            .as_ref()
            .and_then(|params| params.get("understory"))
            .as_deref()
            == Some("dense");
        crystal_voxel_view::configure_understory_density(dense).map_err(anyhow::Error::msg)?;
        crystal_voxel_view::configure_route_shadow_filter(
            params
                .as_ref()
                .and_then(|params| params.get("route-shadows"))
                .as_deref()
                == Some("gaussian"),
        );
        let tree_depth = params
            .as_ref()
            .and_then(|params| params.get("tree-depth-prepass"))
            .as_deref()
            == Some("on");
        crystal_voxel_view::configure_tree_depth_prepass_diagnostics(tree_depth)
            .map_err(anyhow::Error::msg)?;
        let legacy_discard = params
            .as_ref()
            .and_then(|params| params.get("surface-discard"))
            .as_deref()
            == Some("legacy");
        crystal_voxel_view::configure_surface_discard_diagnostics(legacy_discard)
            .map_err(anyhow::Error::msg)?;
        let shadow_receivers = params
            .as_ref()
            .and_then(|params| params.get("shadow-receivers"))
            .as_deref()
            == Some("on");
        crystal_voxel_view::configure_shadow_receiver_diagnostics(shadow_receivers)
            .map_err(anyhow::Error::msg)?;
        #[cfg(feature = "tree-entity-qa")]
        {
            let eager_entities = params
                .as_ref()
                .and_then(|params| params.get("tree-entities"))
                .as_deref()
                == Some("eager");
            crystal_voxel_view::configure_lazy_tree_entities_diagnostics(eager_entities);
            let legacy_vertices = params
                .as_ref()
                .and_then(|params| params.get("tree-vertices"))
                .as_deref()
                == Some("legacy");
            crystal_voxel_view::configure_tree_vertex_weld_diagnostics(legacy_vertices);
        }
        let eager = params
            .and_then(|params| params.get("loading-collision"))
            .as_deref()
            == Some("eager");
        crystal_voxel_view::configure_grove_collision_diagnostics(eager)
            .map_err(anyhow::Error::msg)?;
    }
    #[cfg(feature = "allocation-tester")]
    if web_sys::UrlSearchParams::new_with_str(
        &web_sys::window()
            .context("browser window is unavailable")?
            .location()
            .search()
            .unwrap_or_default(),
    )
    .ok()
    .and_then(|params| params.get("allocation-stacks"))
    .as_deref()
        == Some("on")
    {
        crystal_bevy::enable_loading_allocation_stacks();
    }
    #[cfg(feature = "voxel-view")]
    let trace_loading = web_sys::UrlSearchParams::new_with_str(
        &web_sys::window()
            .context("browser window is unavailable")?
            .location()
            .search()
            .unwrap_or_default(),
    )
    .ok()
    .and_then(|params| params.get("loading-trace"))
    .as_deref()
        == Some("on");
    #[cfg(feature = "voxel-view")]
    if trace_loading {
        crystal_voxel_view::loading_trace::start();
    }
    #[cfg(feature = "browser-webgpu")]
    if !crystal_bevy::browser_backend::probe().await {
        crystal_bevy::browser_backend::fallback_to_webgl()
            .map_err(|error| anyhow::anyhow!("reload compatible WebGL renderer: {error:?}"))?;
        return Ok(());
    }
    wait_for_browser_meshtastic().await?;
    let pack_bytes = {
        #[cfg(feature = "voxel-view")]
        let _trace =
            crystal_voxel_view::loading_trace::span("pack.fetch", || serde_json::json!({}));
        fetch_browser_pack().await?
    };
    let loaded = {
        #[cfg(feature = "voxel-view")]
        let _trace =
            crystal_voxel_view::loading_trace::span("pack.verify", || serde_json::json!({}));
        let load = || {
            crystal_assets::load_verified_compiled_game_pack_bytes(
                DEFAULT_BROWSER_PACK_FILENAME,
                pack_bytes,
            )
        };
        #[cfg(feature = "voxel-view")]
        let result = if trace_loading {
            crystal_assets::with_compiled_pack_load_observer(
                crystal_bevy::loading_pack_trace::observe_stage,
                load,
            )
        } else {
            load()
        };
        #[cfg(not(feature = "voxel-view"))]
        let result = load();
        result?
    };
    let asset_root = AssetRoot::new(".");
    let runtime = {
        #[cfg(feature = "voxel-view")]
        let _trace =
            crystal_voxel_view::loading_trace::span("pack.load_runtime", || serde_json::json!({}));
        CrystalRuntime::from_loaded_compiled_pack(&asset_root, loaded)
            .context("Northstar could not initialize the game data")?
            .compact_for_play()
    };
    // Complete pack decoding before installing scenery. The pack decoder's
    // temporary buffers can then be reused for artwork instead of overlapping
    // both allocation peaks in WebAssembly's non-shrinking linear memory.
    #[cfg(feature = "voxel-view")]
    if crystal_bevy::bevy_shell::runtime_supports_voxel_view(&runtime) {
        let scenery = fetch_browser_open_models("models", "open-models.json").await;
        #[cfg(feature = "terrain-worker-qa")]
        if scenery.is_err() {
            crystal_voxel_view::terrain_worker::browser_scenery_sources(None);
        }
        let _ = scenery;
        fetch_browser_open_models("people", "open-people.json").await?;
    }
    let spawn_identifier = runtime.title_new_game_spawn_identifier()?;
    let params = web_sys::UrlSearchParams::new_with_str(
        &web_sys::window()
            .context("browser window is unavailable")?
            .location()
            .search()
            .unwrap_or_default(),
    )
    .map_err(|error| anyhow::anyhow!("read browser parameters: {error:?}"))?;
    // Explicit local location-test entry, compiled out of normal browser builds.
    // This uses the same production shell and content pack as normal play.
    #[cfg(feature = "location-tester")]
    {
        let northstar_battle = params.get("preview").as_deref() == Some("northstar-battle");
        let preview = match params.get("preview").as_deref() {
            Some("northstar-battle") => Some(("MnDevilsKettle", 21, 12)),
            Some("northstar-dialogue") => Some(("MnWinonaHome2F", 2, 3)),
            Some("new-bark") => Some(("NewBarkTown", 13, 6)),
            Some("bedroom") => Some(("PlayersHouse2F", 3, 4)),
            Some("house-door") => Some(("PlayersHouse1F", 7, 6)),
            Some("goldenrod") => Some(("GoldenrodCity", 20, 18)),
            Some("saffron") => Some(("SaffronCity", 20, 24)),
            Some("department-store") => Some(("GoldenrodDeptStore1F", 8, 4)),
            Some("underground") => Some(("GoldenrodUnderground", 3, 18)),
            Some("route26") => Some(("Route26", 10, 54)),
            Some("route26-border") => Some(("Route26", 1, 94)),
            Some("route26-canyon") => Some(("Route26", 10, 28)),
            Some("ilex" | "ilex-forest") => Some(("IlexForest", 1, 37)),
            Some("route29") => Some(("Route29", 50, 9)),
            Some("route29-border") => Some(("Route29", 58, 9)),
            Some("world-stream") => Some(("Route28", 31, 16)),
            Some("cherrygrove-border") => Some(("CherrygroveCity", 16, 1)),
            Some("route29-battle") => Some(("Route29", 50, 9)),
            Some("azalea-well") => Some(("AzaleaTown", 33, 9)),
            Some("falkner-battle") => Some(("VioletGym", 4, 1)),
            Some("national-park") => Some(("NationalPark", 20, 40)),
            Some("national-park-pool") => Some(("NationalPark", 20, 24)),
            Some("union-cave") => Some(("UnionCave1F", 4, 17)),
            Some("ice-path") => Some(("IcePath1F", 15, 19)),
            Some(name @ ("whirl-islands" | "mount-silver")) => {
                let map = if name == "whirl-islands" {
                    "WhirlIslandB2F"
                } else {
                    "SilverCaveRoom2"
                };
                let (width, height) = runtime
                    .data()
                    .saved_map_tile_bounds(map)
                    .with_context(|| format!("missing preview map {map}"))?;
                let center = (i32::from(width / 2), i32::from(height / 2));
                let mut candidates: Vec<_> = (0..height)
                    .flat_map(|y| (0..width).map(move |x| (x as i16, y as i16)))
                    .collect();
                candidates.sort_by_key(|&(x, y)| {
                    (i32::from(x) - center.0).pow(2) + (i32::from(y) - center.1).pow(2)
                });
                let (x, y) = candidates
                    .into_iter()
                    .find(|&(x, y)| {
                        runtime
                            .data()
                            .overworld_session(
                                map,
                                crystal_runtime::core::world::map::TilePosition::new(x, y),
                                0,
                            )
                            .is_ok()
                    })
                    .with_context(|| format!("no walkable preview tile on {map}"))?;
                Some((map, x, y))
            }
            _ => None,
        };
        if let Some((map_name, tile_x, tile_y)) = preview {
            anyhow::ensure!(
                params.get("multiplayer").as_deref() == Some("off"),
                "Location preview requires multiplayer=off"
            );
            return crystal_bevy::run_bevy_shell(
                asset_root,
                runtime,
                BevyShellStart::NewGameAtRuntimeTile {
                    spawn_identifier,
                    map_name: map_name.to_string(),
                    tile_x,
                    tile_y,
                },
                BevyShellConfig {
                    smoke_player_name: Some("CHRIS".to_string()),
                    voxel_view_enabled: Some(params.get("view").as_deref() != Some("2d")),
                    voxel_camera: Some(match params.get("preview").as_deref() {
                        Some("azalea-well") => (1, 2),
                        Some("union-cave") => (4, 0),
                        Some("ice-path" | "mount-silver") => (1, 0),
                        Some("whirl-islands") => (0, 0),
                        Some("saffron" | "world-stream" | "cherrygrove-border") => (0, 1),
                        Some(
                            "ilex" | "ilex-forest" | "route26" | "route26-border"
                            | "route26-canyon" | "route29" | "route29-border" | "route29-battle"
                            | "national-park" | "national-park-pool",
                        ) => (0, 1),
                        _ => (0, -1),
                    }),
                    render_test_hour: Some(match params.get("preview").as_deref() {
                        Some("azalea-well") => 12,
                        Some("saffron") => 0,
                        _ => 16,
                    }),
                    render_test_walking_encounter: params.get("preview").as_deref()
                        == Some("route29-battle"),
                    render_test_falkner_encounter: params.get("preview").as_deref()
                        == Some("falkner-battle"),
                    render_test_battle: northstar_battle,
                    render_test_battle_starter: northstar_battle.then(|| "BOREALYNX".to_owned()),
                    // No persistence: an art preview must not overwrite a save.
                    quick_save_path: None,
                    ..Default::default()
                },
            );
        }
    }
    let multiplayer = browser_multiplayer_config()?;
    let player_id = multiplayer.as_ref().and_then(|config| match config {
        BevyMultiplayerConfig::Hosted(config) => Some(config.player_id),
        BevyMultiplayerConfig::Meshtastic(_) => None,
    });
    let save_path = browser_save_path_for_identity(runtime.modpack().id(), player_id);
    let (quick_save_path, continue_save_path) = browser_startup_paths(&runtime, save_path, player_id);
    // The parent frame only requests this after a successful in-game save.
    // Use the normal validated slot, never a path or state from the page.
    let resume = js_sys::Reflect::get(&js_sys::global(), &"__crystalResumeAfterSwitch".into())
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let start = match continue_save_path {
        Some(save_path) if resume => BevyShellStart::LoadSave { save_path },
        save_path => BevyShellStart::Title {
            spawn_identifier,
            save_path,
        },
    };
    let config = BevyShellConfig {
        quick_save_path,
        multiplayer,
        // Start the browser in classic mode even before display preferences bind.
        // An explicit 3D link selects the regional camera from the first frame.
        voxel_view_enabled: Some(params.get("view").as_deref() == Some("3d")),
        ..Default::default()
    };
    crystal_bevy::run_bevy_shell(asset_root, runtime, start, config)
}

#[cfg(target_arch = "wasm32")]
fn browser_startup_paths(
    runtime: &CrystalRuntime,
    original: PathBuf,
    player_id: Option<u64>,
) -> (Option<PathBuf>, Option<PathBuf>) {
    use crystal_core::save::{save_backup_path, save_slot_exists};

    let recovery = original.with_extension("recovery.crystalsave");
    // Once the player has saved separately, keep Continue and every writer
    // on that slot, even if a later build can read the old files again.
    if matches!(save_slot_exists(&recovery), Ok(false))
        && matches!(save_slot_exists(&save_backup_path(&recovery)), Ok(false))
        && let Ok(selected) = select_browser_save(runtime, &original, player_id)
    {
        return (Some(original), selected);
    }
    let result = crystal_runtime::prepare_recovery_slot(runtime, &original, &recovery);
    let status = match result {
        Ok(true) => "continue",
        Ok(false) => "empty",
        Err(_) => "disabled",
    };
    let notice = js_sys::Array::new();
    notice.push(&status.into());
    notice.push(&format!("crystal.save.v1.{}", original.display()).into());
    let _ = js_sys::Reflect::set(&js_sys::global(), &"__crystalSaveRecovery".into(), &notice);
    match result {
        Ok(found) => (Some(recovery.clone()), found.then_some(recovery)),
        Err(_) => (None, None),
    }
}

#[cfg(target_arch = "wasm32")]
fn select_browser_save(
    runtime: &CrystalRuntime,
    save_path: &Path,
    player_id: Option<u64>,
) -> Result<Option<PathBuf>> {
    if crystal_runtime::prepare_runtime_save_slot(runtime, save_path, |source| {
        browser_save_path_for_identity(&source.modpack_id, player_id)
    })? {
        return Ok(Some(save_path.to_path_buf()));
    }
    // Retain the older, separately checked center migration only for its exact
    // destination. Unknown older releases must never prevent New Game.
    if runtime.pack_identity().content_hash
        == "d13645cf90952b8be4211918093acb7cb158afd0082226227caed1602a6e5878"
        && !crystal_core::save::save_slot_was_deleted(save_path)?
    {
        return Ok(select_legacy_northstar_save(runtime, save_path, player_id).unwrap_or(None));
    }
    Ok(None)
}

#[cfg(target_arch = "wasm32")]
fn select_legacy_northstar_save(
    runtime: &CrystalRuntime,
    save_path: &Path,
    player_id: Option<u64>,
) -> Result<Option<PathBuf>> {
    use base64::Engine as _;
    use sha2::Digest as _;

    let window = web_sys::window().context("browser window is unavailable")?;
    let storage = window
        .local_storage()
        .map_err(|error| anyhow::anyhow!("open save storage: {error:?}"))?
        .context("browser save storage is unavailable")?;
    let key = format!("crystal.save.v1.{}", save_path.display());
    let is_northstar_migration = runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "minnesota-native-center-restoration-v1");
    if !is_northstar_migration {
        return Ok(runtime
            .load_save_summary(save_path)
            .is_ok()
            .then(|| save_path.to_path_buf()));
    }
    let current = storage
        .get_item(&key)
        .map_err(|error| anyhow::anyhow!("read save storage: {error:?}"))?;
    let has_backup = storage
        .get_item(&format!("{key}.bak"))
        .map_err(|error| anyhow::anyhow!("read save backup: {error:?}"))?
        .is_some();
    if current.is_some() || has_backup {
        let encoded = current.context("current browser primary save is missing")?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .context("decode current browser save")?;
        let save = crystal_core::save::read_save_game_bytes_for_modpack(
            &bytes,
            save_path.display().to_string(),
            runtime.modpack(),
            &runtime.pack_identity().content_hash,
        )
        .context("validate current browser save")?;
        runtime
            .validate_save_state_for_runtime_pack(save.state())
            .context("validate current browser state")?;
        return Ok(Some(save_path.to_path_buf()));
    }
    let suffix = player_id
        .map(|id| format!("-player-{id}.crystalsave"))
        .unwrap_or_else(|| "-local.crystalsave".into());
    let mut has_regional_save = false;
    let mut previous_id = None;
    let mut current_release_id = None;
    let mut live_release_id = None;
    let mut story_release_id = None;
    for index in 0..storage
        .length()
        .map_err(|error| anyhow::anyhow!("inspect save storage: {error:?}"))?
    {
        if let Some(existing) = storage
            .key(index)
            .map_err(|error| anyhow::anyhow!("inspect save key: {error:?}"))?
        {
            let Some(name) = existing.strip_prefix("crystal.save.v1.saves/") else {
                continue;
            };
            let name = name.strip_suffix(".bak").unwrap_or(name);
            let Some(id) = name.strip_suffix(&suffix) else {
                continue;
            };
            if !id.contains("+minnesota-") {
                continue;
            }
            has_regional_save = true;
            if format!("{:x}", sha2::Sha256::digest(id.as_bytes()))
                == "a21253e2ab29e6e736e66684d879b6dd7b29845f87c550ad11f5a380ce74228b"
            {
                story_release_id = Some(id.to_owned());
            } else if format!("{:x}", sha2::Sha256::digest(id.as_bytes()))
                == "d70761f0a31858f579c7f67f41deeb46b03e6e63152fea4cede8eaba47c67447"
            {
                previous_id = Some(id.to_owned());
            } else if format!("{:x}", sha2::Sha256::digest(id.as_bytes()))
                == "3178815e796ab334e02e6677b35174fe921cc8a8bdac300f4fd02dc95d04a7f7"
            {
                current_release_id = Some(id.to_owned());
            } else if format!("{:x}", sha2::Sha256::digest(id.as_bytes()))
                == "fe99707f044eb9151c7233be54eda89f4ca0cd48431231ccfa9ed7c449a8dc0c"
            {
                live_release_id = Some(id.to_owned());
            }
        }
    }
    if !has_regional_save {
        return Ok(None);
    }
    anyhow::ensure!(
        runtime.pack_identity().content_hash
            == "d13645cf90952b8be4211918093acb7cb158afd0082226227caed1602a6e5878",
        "unexpected Northstar migration target"
    );
    let migrating_story_release = story_release_id.is_some();
    let migrating_live_release = live_release_id.is_some();
    let migrating_current_release = current_release_id.is_some();
    let previous_id = story_release_id
        .or(live_release_id)
        .or(current_release_id)
        .or(previous_id)
        .context("existing Minnesota save is not from the expected Northstar release")?;
    let previous_path = browser_save_path_for_identity(&previous_id, player_id);
    let previous_key = format!("crystal.save.v1.{}", previous_path.display());
    let encoded = storage
        .get_item(&previous_key)
        .map_err(|error| anyhow::anyhow!("read previous save: {error:?}"))?
        .context("previous Northstar primary save is missing")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .context("decode previous Northstar save")?;
    let (previous_pack_hash, previous_content_hash) = if migrating_story_release {
        (
            "a5d9dd33b8cee59552917ef3607d801b8283602e5a3ee507e879a49aa0c10de6",
            "ab6783c50c3f20e4314d11d3214eafee3785e6dcead3aead823907305dc4b22b",
        )
    } else if migrating_live_release {
        (
            "03ad92a98538f810809e3b547fffe4642c3fadbc82a9c778da91870258486aef",
            "5af966587a79756df727318397522135b6db8c241aac1afe7d186fbb7895ffcf",
        )
    } else if migrating_current_release {
        (
            "a772fb29c9cad1da648181d5efe265012ff9e8714238452868e6614c915d4cc1",
            "e5c8e750080d98eceb3779ab058e5bb1b8a8679260e27cdeaf971b89b702693f",
        )
    } else {
        (
            "a129f66ca806cd4c9f5ed0030c622a600da86c0e748f844001898a890b9f6c91",
            "17bbf71fd2fa731036b93863bd4dceac0a1b6f18e2568d30cb1f187112ff1341",
        )
    };
    let previous_identity =
        crystal_core::save::SaveModpackIdentity::new(previous_id, previous_pack_hash)?;
    let state = crystal_core::save::read_save_game_bytes_for_modpack(
        &bytes,
        previous_path.display().to_string(),
        &previous_identity,
        previous_content_hash,
    )
    .context("validate previous Northstar save")?
    .into_state();
    let migrated = if migrating_story_release || migrating_live_release || migrating_current_release
    {
        runtime
            .validate_save_state_for_runtime_pack(&state)
            .context("validate current Northstar state for the new pack")?;
        state
    } else {
        crystal_runtime::migrate_northstar_reviewed_save(runtime, &state)
            .context("migrate Northstar save")?
    };
    anyhow::ensure!(
        storage
            .get_item(&key)
            .map_err(|error| anyhow::anyhow!("check destination save: {error:?}"))?
            .is_none()
            && storage
                .get_item(&format!("{key}.bak"))
                .map_err(|error| anyhow::anyhow!("check destination backup: {error:?}"))?
                .is_none(),
        "destination save appeared during migration"
    );
    crystal_core::save::write_migrated_save_without_backup(
        save_path,
        migrated,
        runtime.modpack(),
        &runtime.pack_identity().content_hash,
    )
    .context("write migrated Northstar save")?;
    Ok(Some(save_path.to_path_buf()))
}

fn browser_save_path_for_identity(modpack_id: &str, player_id: Option<u64>) -> PathBuf {
    let identity = player_id
        .map(|player_id| format!("player-{player_id}"))
        .unwrap_or_else(|| "local".to_string());
    PathBuf::from("saves").join(format!("{modpack_id}-{identity}.{SAVE_EXTENSION}"))
}

#[cfg(target_arch = "wasm32")]
fn browser_multiplayer_config() -> Result<Option<BevyMultiplayerConfig>> {
    let window = web_sys::window().context("browser window is unavailable")?;
    let location = window.location();
    // The public player hands over only the decimal ID confirmed by the
    // session endpoint. The browser attaches its HttpOnly cookie on upgrade.
    // Keep the save path, Web Lock and Hello bound to this same ID.
    let identity = js_sys::Reflect::get(&js_sys::global(), &"__crystalHostedPlayerId".into())
        .map_err(|_| anyhow::anyhow!("read hosted player identity"))?;
    if !identity.is_undefined() {
        let identity = identity.as_string().context("invalid hosted identity")?;
        if identity == "local" {
            return Ok(None);
        }
        let player_id = identity.parse::<u64>().context("invalid hosted player ID")?;
        anyhow::ensure!(player_id > 0, "hosted player ID must be nonzero");
        let protocol = location
            .protocol()
            .map_err(|_| anyhow::anyhow!("read hosted player protocol"))?;
        let host = location
            .host()
            .map_err(|_| anyhow::anyhow!("read hosted player host"))?;
        let scheme = match protocol.as_str() {
            "https:" => "wss",
            "http:" => {
                let name = location
                    .hostname()
                    .map_err(|_| anyhow::anyhow!("read preview hostname"))?;
                anyhow::ensure!(
                    matches!(name.as_str(), "localhost" | "127.0.0.1" | "[::1]"),
                    "online play requires HTTPS"
                );
                "ws"
            }
            _ => anyhow::bail!("unsupported online player protocol"),
        };
        return Ok(Some(BevyMultiplayerConfig::Hosted(
            BevyHostedMultiplayerConfig {
                server_url: format!("{scheme}://{host}/v1/ws"),
                server_token: None,
                world_id: "main".to_owned(),
                player_id,
                display_name: format!("PLAYER{:04}", player_id % 10_000),
                rating: 1000,
                rating_range: 200,
            },
        )));
    }
    // Standalone development pages can still use named fixture servers and
    // the local radio bridge. These paths are independent of browser cookies.
    let params = web_sys::UrlSearchParams::new_with_str(&location.search().unwrap_or_default())
        .map_err(|error| anyhow::anyhow!("parse browser multiplayer query: {error:?}"))?;
    if params.get("multiplayer").as_deref() == Some("off") {
        return Ok(None);
    }
    if params.get("multiplayer").as_deref() == Some("meshtastic") {
        let channel = params
            .get("meshtastic_channel")
            .map(|value| value.parse::<u8>())
            .transpose()
            .context("Meshtastic channel must be an integer from 0 through 7")?
            .unwrap_or(0);
        anyhow::ensure!(channel <= 7, "Meshtastic channel must be from 0 through 7");
        return Ok(Some(BevyMultiplayerConfig::Meshtastic(
            BevyMeshtasticConfig {
                connection: BevyMeshtasticConnection::Browser,
                channel,
                display_name: params.get("player_name").unwrap_or_else(|| "PLAYER".into()),
            },
        )));
    }
    let server_url = match params.get("multiplayer_server") {
        Some(value) => value,
        None => {
            let scheme = if location.protocol().unwrap_or_default() == "https:" {
                "wss"
            } else {
                "ws"
            };
            format!("{scheme}://{}/v1/ws", location.host().unwrap_or_default())
        }
    };
    // The page selects and locks this tab's identity before starting WASM.
    let storage = window
        .session_storage()
        .map_err(|error| anyhow::anyhow!("access browser session storage: {error:?}"))?
        .context("browser session storage is unavailable")?;
    let player_id = storage
        .get_item("crystal.multiplayer.player_id")
        .map_err(|error| anyhow::anyhow!("read browser player identity: {error:?}"))?
        .context("browser player identity was not initialized")?
        .parse::<u64>()
        .context("browser player identity is invalid")?;
    anyhow::ensure!(player_id > 0, "browser player identity must be nonzero");
    let server_token = storage
        .get_item("crystal.multiplayer.token")
        .map_err(|error| anyhow::anyhow!("read browser authentication: {error:?}"))?;
    let display_name = params
        .get("player_name")
        .unwrap_or_else(|| format!("PLAYER{:04}", player_id % 10_000));
    Ok(Some(BevyMultiplayerConfig::Hosted(
        BevyHostedMultiplayerConfig {
            server_url,
            server_token,
            world_id: params.get("world").unwrap_or_else(|| "main".into()),
            player_id,
            display_name,
            rating: params
                .get("rating")
                .and_then(|value| value.parse().ok())
                .unwrap_or(1000),
            rating_range: params
                .get("rating_range")
                .and_then(|value| value.parse().ok())
                .unwrap_or(200),
        },
    )))
}

#[cfg(target_arch = "wasm32")]
async fn wait_for_browser_meshtastic() -> Result<()> {
    let window = web_sys::window().context("browser window is unavailable")?;
    if !window
        .location()
        .search()
        .unwrap_or_default()
        .contains("multiplayer=meshtastic")
    {
        return Ok(());
    }
    let ready = js_sys::Reflect::get(&js_sys::global(), &"__crystalMeshtasticReady".into())
        .map_err(|error| anyhow::anyhow!("read browser Meshtastic readiness: {error:?}"))?;
    anyhow::ensure!(
        !ready.is_undefined(),
        "browser Meshtastic bridge was not initialized"
    );
    wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&ready))
        .await
        .map_err(|error| anyhow::anyhow!("connect browser Meshtastic radio: {error:?}"))?;
    Ok(())
}

/// Optional same-origin scenery is external to the game pack and source bundle.
/// Missing scenery keeps the authored catalog; it never prevents normal play.
#[cfg(all(target_arch = "wasm32", feature = "voxel-view"))]
async fn fetch_browser_open_models(key: &str, fallback: &str) -> Result<()> {
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen_futures::JsFuture;
    let people = key == "people";
    let pinned = js_sys::Reflect::get(&js_sys::global(), &"__crystalRendererBundle".into())
        .ok()
        .and_then(|bundle| js_sys::Reflect::get(&bundle, &key.into()).ok())
        .and_then(|value| value.as_string());
    let url = pinned.as_deref().unwrap_or(fallback);
    let _trace = crystal_voxel_view::loading_trace::span(
        "asset.fetch_install_bundle",
        || serde_json::json!({"url":url}),
    );
    let window = web_sys::window().context("browser window is unavailable")?;
    let mut callback = None;
    let mut timer = None;
    let timeout = js_sys::Promise::new(&mut |resolve, _| {
        let done = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
            let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
        });
        timer = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                done.as_ref().unchecked_ref(),
                120_000,
            )
            .ok();
        callback = Some(done);
    });
    let download = async {
        let window = web_sys::window().context("browser window is unavailable")?;
        // Only unversioned development artwork needs revalidation. The
        // release selector pins immutable artwork to the renderer pair.
        let options = web_sys::RequestInit::new();
        if pinned.is_none() {
            options.set_cache(web_sys::RequestCache::NoCache);
        }
        let response = JsFuture::from(window.fetch_with_str_and_init(url, &options))
            .await
            .map_err(|e| anyhow::anyhow!("fetch artwork: {e:?}"))?
            .dyn_into::<web_sys::Response>()
            .map_err(|e| anyhow::anyhow!("decode artwork response: {e:?}"))?;
        if response.status() == 404 && !people {
            #[cfg(feature = "terrain-worker-qa")]
            crystal_voxel_view::terrain_worker::browser_scenery_sources(None);
            return Ok(());
        }
        anyhow::ensure!(response.ok(), "artwork: HTTP {}", response.status());
        let text_value = JsFuture::from(
            response
                .text()
                .map_err(|e| anyhow::anyhow!("read artwork: {e:?}"))?,
        )
        .await
        .map_err(|e| anyhow::anyhow!("read artwork: {e:?}"))?;
        let text = text_value
            .as_string()
            .context("artwork response is not text")?;
        if people {
            crystal_voxel_view::install_open_people_bundle(&text)
        } else {
            crystal_voxel_view::install_open_model_bundle(&text)
        }
        .map_err(anyhow::Error::msg)?;
        if people {
            #[cfg(feature = "actor-worker-qa")]
            crystal_voxel_view::actor_worker::browser_people_sources_value(text_value, text.len());
        } else {
            #[cfg(feature = "terrain-worker-qa")]
            crystal_voxel_view::terrain_worker::browser_scenery_sources_value(
                text_value,
                text.len(),
            );
        }
        Ok(())
    };
    let result: Result<()> = if timer.is_some() {
        bevy::tasks::futures_lite::future::or(download, async {
            let _ = JsFuture::from(timeout).await;
            anyhow::bail!("artwork download timed out");
        })
        .await
    } else {
        download.await
    };
    if let Some(timer) = timer {
        window.clear_timeout_with_handle(timer);
    }
    drop(callback);
    result
}

#[cfg(target_arch = "wasm32")]
async fn fetch_browser_pack() -> Result<Vec<u8>> {
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen_futures::JsFuture;

    let window = web_sys::window().context("browser window is unavailable")?;
    // The page supplies streamed transport with real byte progress. Standalone
    // embedders without that presentation hook retain the native fetch path.
    if let Ok(value) = js_sys::Reflect::get(&window, &"__crystalFetchPack".into()) {
        if let Some(fetch) = value.dyn_ref::<js_sys::Function>() {
            let pending = fetch
                .call1(&window, &DEFAULT_BROWSER_PACK_FILENAME.into())
                .map_err(|error| anyhow::anyhow!("start pack download: {error:?}"))?;
            let bytes = JsFuture::from(js_sys::Promise::resolve(&pending))
                .await
                .map_err(|error| anyhow::anyhow!("download pack: {error:?}"))?;
            // The production transport already owns a Uint8Array. Constructing
            // another typed array from it copies the complete pack before the
            // required transfer into WASM; retain its existing view instead.
            let bytes = if bytes.is_instance_of::<js_sys::Uint8Array>() {
                bytes.unchecked_into::<js_sys::Uint8Array>()
            } else {
                js_sys::Uint8Array::new(&bytes)
            };
            return Ok(bytes.to_vec());
        }
    }
    let response = JsFuture::from(window.fetch_with_str(DEFAULT_BROWSER_PACK_FILENAME))
        .await
        .map_err(|error| anyhow::anyhow!("fetch {DEFAULT_BROWSER_PACK_FILENAME}: {error:?}"))?
        .dyn_into::<web_sys::Response>()
        .map_err(|error| {
            anyhow::anyhow!("decode {DEFAULT_BROWSER_PACK_FILENAME} response: {error:?}")
        })?;
    if !response.ok() {
        bail!(
            "fetch {DEFAULT_BROWSER_PACK_FILENAME}: HTTP {} {}",
            response.status(),
            response.status_text()
        );
    }
    let buffer = response.array_buffer().map_err(|error| {
        anyhow::anyhow!("read {DEFAULT_BROWSER_PACK_FILENAME} response: {error:?}")
    })?;
    let buffer = JsFuture::from(buffer).await.map_err(|error| {
        anyhow::anyhow!("read {DEFAULT_BROWSER_PACK_FILENAME} bytes: {error:?}")
    })?;
    let bytes = js_sys::Uint8Array::new(&buffer);
    let mut pack = vec![0; bytes.length() as usize];
    bytes.copy_to(&mut pack);
    Ok(pack)
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Args {
    help: bool,
    check_installation: bool,
    pack: Option<String>,
    load_save: Option<PathBuf>,
    save_path: Option<PathBuf>,
    multiplayer_server: Option<String>,
    multiplayer_token: Option<String>,
    multiplayer_world: Option<String>,
    multiplayer_player_id: Option<u64>,
    multiplayer_player_name: Option<String>,
    multiplayer_rating: Option<i32>,
    multiplayer_rating_range: Option<u32>,
    meshtastic_serial: Option<String>,
    meshtastic_tcp: Option<String>,
    meshtastic_ble: Option<String>,
    meshtastic_channel: Option<u8>,
}

fn parse_args_from(values: impl IntoIterator<Item = String>) -> Result<Args> {
    let mut args = Args::default();
    let mut values = values.into_iter();
    while let Some(arg) = values.next() {
        if cfg!(feature = "desktop-app")
            && (arg.starts_with("--multiplayer") || arg.starts_with("--meshtastic"))
        {
            bail!("Northstar desktop is single-player only");
        }
        match arg.as_str() {
            "-h" | "--help" => args.help = true,
            "--check-installation" => args.check_installation = true,
            "--pack" => {
                let value = values
                    .next()
                    .context("--pack requires a .crystalpack path")?;
                if args.pack.is_some() {
                    bail!("--pack may be provided only once");
                }
                args.pack = Some(parse_pack_arg("--pack", value)?);
            }
            "--load-save" => {
                let value = values.next().context("--load-save requires a path")?;
                if args.load_save.is_some() {
                    bail!("--load-save may be provided only once");
                }
                args.load_save = Some(parse_save_path_arg("--load-save", value)?);
            }
            "--save-path" => {
                let value = values.next().context("--save-path requires a path")?;
                if args.save_path.is_some() {
                    bail!("--save-path may be provided only once");
                }
                args.save_path = Some(parse_save_path_arg("--save-path", value)?);
            }
            "--multiplayer-server" => {
                let value = values
                    .next()
                    .context("--multiplayer-server requires a WebSocket URL")?;
                if args.multiplayer_server.is_some() {
                    bail!("--multiplayer-server may be provided only once");
                }
                args.multiplayer_server = Some(value);
            }
            "--multiplayer-token" => {
                let value = values
                    .next()
                    .context("--multiplayer-token requires a token")?;
                if args.multiplayer_token.is_some() {
                    bail!("--multiplayer-token may be provided only once");
                }
                args.multiplayer_token = Some(value);
            }
            "--multiplayer-world" => {
                let value = values
                    .next()
                    .context("--multiplayer-world requires a world id")?;
                if args.multiplayer_world.is_some() {
                    bail!("--multiplayer-world may be provided only once");
                }
                args.multiplayer_world = Some(value);
            }
            "--multiplayer-player-id" => {
                let value = values
                    .next()
                    .context("--multiplayer-player-id requires a positive integer")?;
                if args.multiplayer_player_id.is_some() {
                    bail!("--multiplayer-player-id may be provided only once");
                }
                args.multiplayer_player_id = Some(
                    value
                        .parse::<u64>()
                        .with_context(|| format!("invalid multiplayer player id '{value}'"))?,
                );
            }
            "--multiplayer-player-name" => {
                let value = values
                    .next()
                    .context("--multiplayer-player-name requires a display name")?;
                if args.multiplayer_player_name.is_some() {
                    bail!("--multiplayer-player-name may be provided only once");
                }
                args.multiplayer_player_name = Some(value);
            }
            "--multiplayer-rating" => {
                let value = values
                    .next()
                    .context("--multiplayer-rating requires an integer")?;
                args.multiplayer_rating = Some(
                    value
                        .parse()
                        .with_context(|| format!("invalid multiplayer rating '{value}'"))?,
                );
            }
            "--multiplayer-rating-range" => {
                let value = values
                    .next()
                    .context("--multiplayer-rating-range requires an integer")?;
                args.multiplayer_rating_range = Some(
                    value
                        .parse()
                        .with_context(|| format!("invalid multiplayer rating range '{value}'"))?,
                );
            }
            "--meshtastic-serial" => {
                let value = values
                    .next()
                    .context("--meshtastic-serial requires a port")?;
                anyhow::ensure!(
                    args.meshtastic_serial.is_none(),
                    "--meshtastic-serial may be provided only once"
                );
                args.meshtastic_serial = Some(value);
            }
            "--meshtastic-tcp" => {
                let value = values
                    .next()
                    .context("--meshtastic-tcp requires a host:port address")?;
                anyhow::ensure!(
                    args.meshtastic_tcp.is_none(),
                    "--meshtastic-tcp may be provided only once"
                );
                args.meshtastic_tcp = Some(value);
            }
            "--meshtastic-ble" => {
                let value = values
                    .next()
                    .context("--meshtastic-ble requires a device name or MAC")?;
                anyhow::ensure!(
                    args.meshtastic_ble.is_none(),
                    "--meshtastic-ble may be provided only once"
                );
                args.meshtastic_ble = Some(value);
            }
            "--meshtastic-channel" => {
                let value = values
                    .next()
                    .context("--meshtastic-channel requires an index from 0 through 7")?;
                let channel = value
                    .parse::<u8>()
                    .with_context(|| format!("invalid Meshtastic channel '{value}'"))?;
                anyhow::ensure!(
                    channel <= 7,
                    "--meshtastic-channel must be from 0 through 7"
                );
                args.meshtastic_channel = Some(channel);
            }
            other => bail!("unknown argument '{other}'"),
        }
    }
    validate_multiplayer_flags(&args)?;
    Ok(args)
}

fn validate_multiplayer_flags(args: &Args) -> Result<()> {
    let meshtastic_modes = [
        args.meshtastic_serial.is_some(),
        args.meshtastic_tcp.is_some(),
        args.meshtastic_ble.is_some(),
    ]
    .into_iter()
    .filter(|selected| *selected)
    .count();
    anyhow::ensure!(
        meshtastic_modes <= 1,
        "choose exactly one Meshtastic connection: serial, TCP, or BLE"
    );
    anyhow::ensure!(
        args.multiplayer_server.is_none() || meshtastic_modes == 0,
        "hosted and Meshtastic multiplayer options are mutually exclusive"
    );
    let mode_selected = args.multiplayer_server.is_some() || meshtastic_modes == 1;
    let details_selected = args.multiplayer_token.is_some()
        || args.multiplayer_world.is_some()
        || args.multiplayer_player_id.is_some()
        || args.multiplayer_player_name.is_some()
        || args.multiplayer_rating.is_some()
        || args.multiplayer_rating_range.is_some()
        || args.meshtastic_channel.is_some();
    if !mode_selected && details_selected {
        bail!("multiplayer options require --multiplayer-server");
    }
    if args.multiplayer_server.is_some() {
        if args.multiplayer_player_id.is_none() {
            bail!("multiplayer requires --multiplayer-player-id");
        }
        if args.multiplayer_player_name.is_none() {
            bail!("multiplayer requires --multiplayer-player-name");
        }
    }
    if meshtastic_modes == 1 && args.multiplayer_player_name.is_none() {
        bail!("Meshtastic multiplayer requires --multiplayer-player-name");
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn multiplayer_config(args: &Args) -> Result<Option<BevyMultiplayerConfig>> {
    validate_multiplayer_flags(args)?;
    if let Some(connection) = args
        .meshtastic_serial
        .clone()
        .map(BevyMeshtasticConnection::Serial)
        .or_else(|| {
            args.meshtastic_tcp
                .clone()
                .map(BevyMeshtasticConnection::Tcp)
        })
        .or_else(|| {
            args.meshtastic_ble
                .clone()
                .map(BevyMeshtasticConnection::Ble)
        })
    {
        return Ok(Some(BevyMultiplayerConfig::Meshtastic(
            BevyMeshtasticConfig {
                connection,
                channel: args.meshtastic_channel.unwrap_or(0),
                display_name: args
                    .multiplayer_player_name
                    .clone()
                    .context("validated Meshtastic player name")?,
            },
        )));
    }
    let Some(server_url) = &args.multiplayer_server else {
        return Ok(None);
    };
    Ok(Some(BevyMultiplayerConfig::Hosted(
        BevyHostedMultiplayerConfig {
            server_url: server_url.clone(),
            server_token: args.multiplayer_token.clone(),
            world_id: args
                .multiplayer_world
                .clone()
                .unwrap_or_else(|| "main".into()),
            player_id: args
                .multiplayer_player_id
                .context("validated multiplayer player id")?,
            display_name: args
                .multiplayer_player_name
                .clone()
                .context("validated multiplayer player name")?,
            rating: args.multiplayer_rating.unwrap_or(1000),
            rating_range: args.multiplayer_rating_range.unwrap_or(200),
        },
    )))
}

fn resolve_pack_path(explicit_pack: Option<&str>) -> Result<PathBuf> {
    let executable = env::current_exe().context("resolve current executable path")?;
    resolve_pack_path_from(explicit_pack, &executable)
}

fn resolve_pack_path_from(explicit_pack: Option<&str>, executable: &Path) -> Result<PathBuf> {
    if let Some(explicit_pack) = explicit_pack {
        return Ok(PathBuf::from(explicit_pack));
    }
    let executable_directory = desktop_resource_directory(executable)?;
    Ok(executable_directory.join(DEFAULT_PACK_FILENAME))
}

fn desktop_resource_directory(executable: &Path) -> Result<PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    return desktop_paths::resources(executable)
        .context("current executable path has no parent directory");
    #[cfg(target_arch = "wasm32")]
    Ok(executable
        .parent()
        .context("executable directory")?
        .to_path_buf())
}

fn parse_pack_arg(flag: &str, value: String) -> Result<String> {
    if Path::new(&value)
        .extension()
        .and_then(|value| value.to_str())
        != Some(COMPILED_GAME_PACK_EXTENSION)
    {
        bail!("{flag} path must end in .{COMPILED_GAME_PACK_EXTENSION}");
    }
    Ok(value)
}

fn parse_save_path_arg(flag: &str, value: String) -> Result<PathBuf> {
    let path = PathBuf::from(value);
    if path.extension().and_then(|value| value.to_str()) != Some(SAVE_EXTENSION) {
        bail!("{flag} path must end in .{SAVE_EXTENSION}");
    }
    Ok(path)
}

#[cfg(not(target_arch = "wasm32"))]
fn default_save_path(pack_directory: &Path, runtime: &CrystalRuntime) -> Result<PathBuf> {
    let filename = format!(
        "{}-{}-{}.{}",
        runtime.modpack().id(),
        runtime.modpack().hash(),
        runtime.pack_identity().content_hash,
        SAVE_EXTENSION
    );
    let legacy = pack_directory.join("saves").join(&filename);
    #[cfg(feature = "desktop-app")]
    let directory = desktop_paths::save_root().context("user data directory is unavailable")?;
    #[cfg(not(feature = "desktop-app"))]
    let directory = pack_directory.join("saves");
    let preferred = directory.join(format!(
        "{}.{}",
        desktop_paths::save_stem(
            runtime.modpack().id(),
            runtime.modpack().hash(),
            &runtime.pack_identity().content_hash
        ),
        SAVE_EXTENSION
    ));
    if preferred.exists() || crystal_core::save::save_backup_path(&preferred).exists() {
        return Ok(preferred);
    }
    if legacy.exists() || crystal_core::save::save_backup_path(&legacy).exists() {
        // Keep usable portable paths; move overly long names to a bounded
        // name without deleting or overwriting either recovery generation.
        if filename.len() <= 200 {
            return Ok(legacy);
        }
        for (source, destination) in [
            (legacy.clone(), preferred.clone()),
            (
                crystal_core::save::save_backup_path(&legacy),
                crystal_core::save::save_backup_path(&preferred),
            ),
        ] {
            if source.exists() {
                desktop_paths::copy_save_if_missing(&source, &destination)?;
            }
        }
    }
    Ok(preferred)
}

fn print_usage() {
    if cfg!(feature = "desktop-app") {
        println!("Northstar [--check-installation] [--load-save <path.{SAVE_EXTENSION}>]");
        return;
    }
    println!(
        "crystal-bevy [--check-installation] [--pack <path.crystalpack>] [--load-save <path.{SAVE_EXTENSION}>] [--save-path <path.{SAVE_EXTENSION}>] [--multiplayer-server <ws-url> --multiplayer-player-id <id> --multiplayer-player-name <name>] [--multiplayer-token <token>] [--multiplayer-world <id>] [--meshtastic-serial <port> | --meshtastic-tcp <host:port> | --meshtastic-ble <name-or-mac>] [--meshtastic-channel <0..7>]"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_save_paths_are_stable_and_scoped_to_multiplayer_identity() {
        assert_eq!(
            browser_save_path_for_identity("core-modular", Some(42)),
            PathBuf::from("saves/core-modular-player-42.crystalsave")
        );
        assert_eq!(
            browser_save_path_for_identity("core-modular", None),
            PathBuf::from("saves/core-modular-local.crystalsave")
        );
    }

    #[test]
    fn release_argument_surface_accepts_pack_save_and_multiplayer_configuration() {
        let args = parse_args_from([
            "--pack".to_string(),
            "/tmp/game.crystalpack".to_string(),
            "--load-save".to_string(),
            "/tmp/input.crystalsave".to_string(),
            "--save-path".to_string(),
            "/tmp/output.crystalsave".to_string(),
        ])
        .expect("release arguments");
        assert_eq!(
            args,
            Args {
                help: false,
                check_installation: false,
                pack: Some("/tmp/game.crystalpack".to_string()),
                load_save: Some(PathBuf::from("/tmp/input.crystalsave")),
                save_path: Some(PathBuf::from("/tmp/output.crystalsave")),
                multiplayer_server: None,
                multiplayer_token: None,
                multiplayer_world: None,
                multiplayer_player_id: None,
                multiplayer_player_name: None,
                multiplayer_rating: None,
                multiplayer_rating_range: None,
                meshtastic_serial: None,
                meshtastic_tcp: None,
                meshtastic_ble: None,
                meshtastic_channel: None,
            }
        );

        for forbidden in [
            "--spawn",
            "--smoke-shop",
            "--smoke-visible-overworld",
            "--list-spawns",
            "--list-script",
        ] {
            let error = parse_args_from([forbidden.to_string()])
                .expect_err("debug argument must not be accepted");
            assert_eq!(error.to_string(), format!("unknown argument '{forbidden}'"));
        }
    }

    #[cfg(feature = "desktop-app")]
    #[test]
    fn desktop_rejects_network_sessions() {
        for flag in ["--multiplayer-server", "--meshtastic-tcp"] {
            let error = parse_args_from([flag.to_owned(), "localhost".to_owned()]).err();
            assert_eq!(
                error.expect("rejected").to_string(),
                "Northstar desktop is single-player only"
            );
        }
    }

    #[cfg(not(feature = "desktop-app"))]
    #[test]
    fn multiplayer_arguments_require_a_hosted_server_and_complete_identity() {
        let args = parse_args_from([
            "--multiplayer-server".to_string(),
            "ws://127.0.0.1:3003/v1/ws".to_string(),
            "--multiplayer-player-id".to_string(),
            "1".to_string(),
            "--multiplayer-player-name".to_string(),
            "CHRIS".to_string(),
        ])
        .expect("hosted multiplayer arguments");
        assert_eq!(
            multiplayer_config(&args).expect("hosted multiplayer config"),
            Some(BevyMultiplayerConfig::Hosted(BevyHostedMultiplayerConfig {
                server_url: "ws://127.0.0.1:3003/v1/ws".to_string(),
                server_token: None,
                world_id: "main".to_string(),
                player_id: 1,
                display_name: "CHRIS".to_string(),
                rating: 1000,
                rating_range: 200,
            }))
        );

        assert!(parse_args_from(["--multiplayer-world".to_string(), "main".to_string(),]).is_err());
        assert!(
            parse_args_from([
                "--multiplayer-server".to_string(),
                "ws://127.0.0.1:3003/v1/ws".to_string(),
            ])
            .is_err()
        );

        let mesh = parse_args_from([
            "--meshtastic-serial".to_string(),
            "/dev/ttyACM0".to_string(),
            "--meshtastic-channel".to_string(),
            "2".to_string(),
            "--multiplayer-player-name".to_string(),
            "KRIS".to_string(),
        ])
        .expect("Meshtastic arguments");
        assert_eq!(
            multiplayer_config(&mesh).unwrap(),
            Some(BevyMultiplayerConfig::Meshtastic(BevyMeshtasticConfig {
                connection: BevyMeshtasticConnection::Serial("/dev/ttyACM0".into()),
                channel: 2,
                display_name: "KRIS".into(),
            }))
        );
        assert!(
            parse_args_from([
                "--meshtastic-serial".to_string(),
                "/dev/ttyACM0".to_string(),
                "--meshtastic-tcp".to_string(),
                "radio:4403".to_string(),
                "--multiplayer-player-name".to_string(),
                "KRIS".to_string(),
            ])
            .is_err()
        );
    }

    #[test]
    fn wasm_loads_the_pack_at_runtime_instead_of_embedding_it() {
        let source = include_str!("main.rs");
        let embedded_bytes_macro = ["include", "_bytes!"].concat();
        assert!(
            !source.contains(&embedded_bytes_macro),
            "the compiled pack must not be copied into the WASM binary"
        );
        assert!(source.contains("fetch_browser_pack().await"));
        assert!(source.contains("window.fetch_with_str(DEFAULT_BROWSER_PACK_FILENAME)"));
    }

    #[test]
    fn default_pack_is_adjacent_to_the_executable() {
        assert_eq!(
            resolve_pack_path_from(None, Path::new("/opt/crystal/crystal-bevy"))
                .expect("default pack path"),
            PathBuf::from("/opt/crystal/core-modular.crystalpack")
        );
        assert_eq!(
            resolve_pack_path_from(
                None,
                Path::new("/Applications/Geothite.app/Contents/MacOS/Geothite")
            )
            .unwrap(),
            PathBuf::from("/Applications/Geothite.app/Contents/Resources/core-modular.crystalpack")
        );
    }

    #[test]
    fn pack_and_save_extensions_are_required() {
        assert!(parse_pack_arg("--pack", "/tmp/game.json".to_string()).is_err());
        assert!(parse_save_path_arg("--load-save", "/tmp/save.json".to_string()).is_err());
    }

    #[test]
    fn release_cli_keeps_debug_spawns_gated_with_shared_runtime() {
        let runtime_source = include_str!("../../crystal-runtime/src/lib.rs");
        let shell_source = include_str!("bevy_shell.rs");
        let asset_source = concat!(
            include_str!("../../crystal-assets/src/lib.rs"),
            include_str!("../../crystal-assets/src/content_pack.rs"),
            include_str!("../../crystal-assets/src/map_modules.rs"),
            include_str!("../../crystal-assets/src/runtime_pack.rs"),
            include_str!("../../crystal-assets/src/verification.rs"),
            include_str!("../../crystal-assets/src/runtime_commands.rs"),
            include_str!("../../crystal-assets/src/game_data.rs"),
            include_str!("../../crystal-assets/src/mutation_protocol.rs"),
            include_str!("../../crystal-assets/src/merge.rs"),
            include_str!("../../crystal-assets/src/script_parsing.rs"),
        );
        assert!(runtime_source.contains("pub fn new_game("));
        for entry in [
            "new_game_at_runtime_tile",
            "start_overworld_session_at_runtime_tile",
        ] {
            assert!(runtime_source.contains(&format!(
                "#[cfg(any(test, feature = \"test-fixtures\", feature = \"location-tester\"))]\n    pub fn {entry}("
            )));
        }
        assert!(
            shell_source
                .contains("#[cfg(any(test, feature = \"location-tester\"))]\n    NewGame {\n        spawn_identifier: u16,\n    }")
        );
        assert!(
            shell_source.contains(
                "#[cfg(any(test, feature = \"location-tester\"))]\n    NewGameAtRuntimeTile {\n        spawn_identifier: u16,"
            )
        );
        assert!(asset_source.contains(
            "#[cfg(any(test, feature = \"test-fixtures\"))]\n    pub fn start_overworld_session_at_runtime_tile("
        ));
        let core_state_source = include_str!("../../crystal-core/src/state.rs");
        assert!(core_state_source.contains(
            "#[cfg(any(test, feature = \"test-fixtures\"))]\nimpl Default for GameState"
        ));
        for source in [
            include_str!("../../crystal-assets/src/lib.rs"),
            include_str!("../../crystal-assets/src/content_pack.rs"),
            include_str!("../../crystal-assets/src/map_modules.rs"),
            include_str!("../../crystal-assets/src/runtime_pack.rs"),
            include_str!("../../crystal-assets/src/verification.rs"),
            include_str!("../../crystal-assets/src/runtime_commands.rs"),
            include_str!("../../crystal-assets/src/game_data.rs"),
            include_str!("../../crystal-assets/src/mutation_protocol.rs"),
            include_str!("../../crystal-assets/src/merge.rs"),
            include_str!("../../crystal-assets/src/script_parsing.rs"),
        ] {
            let production_source = source
                .split("\n#[cfg(test)]\nmod ")
                .next()
                .expect("production asset source");
            assert!(!production_source.contains("GameState::default()"));
        }
        assert!(asset_source.contains("GameState::reset_wram_for_new_game()"));
    }
}
