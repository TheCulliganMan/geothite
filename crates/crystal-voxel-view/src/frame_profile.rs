//! Native frame pacing. Freeze main-world counters at extraction so that a
//! pipelined update cannot be charged to the previous render. The full Chrome
//! trace and its argument capture are independently selectable.

pub(crate) mod allocations;
mod geometry;
mod hitches;
mod hud;
pub(crate) mod waterfall;
#[cfg(feature = "operation-trace")]
pub(crate) mod systems;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, RwLock};
use std::thread::{self, JoinHandle};

use bevy::app::App;
use bevy::camera::Camera;
use bevy::diagnostic::FrameCount;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::query::With;
use bevy::ecs::system::{Query, Res, ResMut};
use bevy::platform::time::Instant;
use bevy::render::mesh::allocator::MeshAllocator;
use bevy::render::render_resource::PipelineCache;
use bevy::render::renderer::{RenderAdapterInfo, RenderQueue};
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::time::{Real, Time};
use bevy::window::{PrimaryWindow, Window};
use crystal_render_api::{BattleLocationFrame, VisualBattleFrame, VisualWorldFrame};
use serde_json::{Value, json};

use crate::{BattleViewStatus, VoxelViewStatus};

const BUDGET_MS: f64 = 1000. / 60.;

// Only synchronous schedule work belongs here. Worker spans may outlive the
// frame that started them and are available in the separate loading waterfall.
const MAIN: &[&str] = &[
    "frame.main",
    "frame.controller",
    "frame.audio_dispatch",
    "frame.direction_routing",
    "frame.free_movement",
    "frame.departure_scene",
    "world.arrival",
    "frame.object_capture",
    "frame.world_tick",
    "frame.object_changes",
    "frame.snapshot",
    "frame.playfield",
    "frame.field_setup",
    "frame.resolve_field",
    "frame.prepare_lcd",
    "frame.project_field",
    "frame.visual_source_projection",
    "frame.visual_source_scan",
    "frame.compose_field",
    "frame.resolve_phases",
    "frame.field_actors",
    "frame.publish_world",
    "frame.publish_phases",
    "frame.sync_3d",
    "region.sync_terrain",
    "region.capture_sources",
    "region.snapshot_atlas",
    "region.rebase_atlas",
    "region.animate_atlas",
    "region.water_phases",
    "region.publish_cpu",
    "region.stream_visible_groves",
    "region.publish_static_batches",
    "region.publish_instances_and_scenery",
    "region.publish_materials_and_images",
    "world.foreground_publish",
    "world.prepare_sources",
    "world.compose_preload",
    "frame.source_atlas",
    "world.window_promote",
    "frame.modeled_actors",
    "frame.occluder_fades",
    "frame.field_lighting",
    "frame.city_lighting_materials",
    "frame.transform_propagation",
    "frame.visibility_propagation",
    "frame.check_visibility",
    "frame.check_light_visibility",
    "battle.entry",
    "battle.extract",
    "battle.terrain",
    "battle.warm_groves",
    "battle.freeze_terrain",
    "battle.collect_terrain",
    "battle.partition_terrain",
    "battle.snapshot_materials",
    "battle.retain_meshes",
    "battle.publish_terrain",
    "battle.layout",
    "battle.scene",
    "battle.spawn_actor",
    "battle.build_stage",
    "battle.targets",
    "battle.overlay",
    "battle.trainers_prepare",
    "battle.trainers_sync",
    "battle.skinning",
    "battle.lighting",
    "battle.terrain_sync",
    "battle.composite",
    "battle.actor_upload",
    "battle.publish_prefetched",
];
const RENDER: &[&str] = &[
    "render.frame",
    "render.pipeline_extract",
    "render.pipeline_prepare",
    "render.preload_material_pipeline",
    "gpu.wait_for_submission_room",
    "render.prepare_assets",
    "render.prepare_meshes",
    "render.prepare_views",
    "render.queue",
    "render.sort",
    "render.prepare_gpu",
    "render.submit",
    "render.before_graph",
    "render.graph",
    "render.after_graph",
];
// These operations can run on a worker or synchronously on a cold path.
// Keep their original time range even if they cross one or more extractions.
const OPERATIONS: &[&str] = &[
    "audio.prepare",
    "actor.prepare_appearance",
    "actor.animation_envelope",
    "battle.worker_wait",
    "battle.wild_hold",
    "battle.park_field",
    "battle.paint_overlay",
    "battle.worker",
    "battle.prepare_models",
    "battle.prepare_pictures",
    "battle.decode_sheet",
    "battle.cold_sheet",
    "battle.species_prewarm",
    "battle.preview_trainer",
    "battle.warm_view",
    "battle.species_build",
    "battle.establish_camera",
    "battle.index_terrain",
    "battle.prepare_mesh",
    "battle.prefetch_mesh",
    "battle.prepare_stage",
    "world.prepare_window",
    "world.source_atlas",
    "world.source_pixels",
    "world.publish_tiles",
    "world.release_tiles",
    "world.tileset_decode",
    "world.tileset_publish",
    "world.room_catalog",
    "world.resolve_drawings",
    "world.projection_wait",
    "world.project_preload",
    "world.bind_preload",
    "world.present_source_atlas",
    "region.worker_wait",
    "region.worker",
    "region.acquire_window",
    "region.grade",
    "region.grade_evidence",
    "region.installed_grade",
    "region.grade_connected",
    "region.grade_sources",
    "region.resolve_legacy_terraces",
    "region.build_runtime",
    "region.build_source",
    "region.prepare_render_meshes",
    "region.prepare_textured_surfaces",
    "region.prepare_solid_surfaces",
    "region.dispose_cpu_buffers",
    "region.prepare_actor_assets",
    "region.prepare_painted_assets",
];
static ACTIVE: AtomicBool = AtomicBool::new(false);
static JOBS: [AtomicU32; OPERATIONS.len()] = [const { AtomicU32::new(0) }; OPERATIONS.len()];
static LOST_EVENTS: AtomicU64 = AtomicU64::new(0);
static OPERATIONS_OUT: RwLock<Option<(Instant, SyncSender<Record>)>> = RwLock::new(None);
static APP_TIME: [AtomicU64; MAIN.len()] = [const { AtomicU64::new(0) }; MAIN.len()];
static RENDER_TIME: [AtomicU64; RENDER.len()] = [const { AtomicU64::new(0) }; RENDER.len()];

pub(super) fn enabled() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub(super) enum Timing {
    Frame(&'static AtomicU64),
    Operation { index: usize, detail: Value },
}

fn send(record: Record) {
    if let Ok(sink) = OPERATIONS_OUT.try_read()
        && let Some((_, output)) = sink.as_ref()
        && output.try_send(record).is_ok()
    {
        return;
    }
    LOST_EVENTS.fetch_add(1, Ordering::Relaxed);
}

pub(super) fn passes(id: u32, cpu: BTreeMap<String, f64>, gpu: BTreeMap<String, f64>) {
    waterfall::passes(id, &cpu, &gpu);
    hud::gpu(&gpu);
    send(Record::Passes { id, cpu, gpu });
}

pub(super) fn gpu_support(supported: bool) {
    send(Record::GpuSupport(supported));
}

impl Timing {
    pub(super) fn detail(&self) -> Option<&Value> {
        match self {
            Self::Operation { detail, .. } => Some(detail),
            Self::Frame(_) => None,
        }
    }

    pub(super) fn details(&mut self, args: &Value) {
        if let Self::Operation { detail, .. } = self {
            // Keep resource identities without copying arbitrary trace payloads.
            for key in [
                "species", "lineup", "map", "map_id", "kind", "model", "asset", "slot", "side",
                "trainer", "draw", "doubles", "kettle", "vertex_lighting", "width", "height",
                "cells", "updated", "images", "frame", "reveal",
            ] {
                if let Some(value) = args.get(key) {
                    detail[key] = value.clone();
                }
            }
        }
    }

    pub(super) fn finish(self, start: Instant, end: Instant) {
        let duration = end.duration_since(start);
        match self {
            Self::Frame(counter) => {
                counter.fetch_add(duration.as_nanos() as u64, Ordering::Relaxed);
            }
            Self::Operation { index, detail } => {
                JOBS[index].fetch_sub(1, Ordering::Relaxed);
                let name = OPERATIONS[index];
                if matches!(
                    name,
                    "battle.worker_wait" | "world.prepare_window" | "world.projection_wait" | "region.worker_wait"
                ) {
                    waterfall::latency(name, start, end, &detail);
                }
                if let Ok(sink) = OPERATIONS_OUT.try_read()
                    && let Some((origin, output)) = sink.as_ref()
                    && start >= *origin
                    && output.try_send(Record::Operation {
                        name: OPERATIONS[index],
                        detail,
                        start_ms: (start - *origin).as_secs_f64() * 1000.,
                        duration_ms: duration.as_secs_f64() * 1000.,
                    }).is_ok()
                {
                    return;
                }
                LOST_EVENTS.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

pub(super) fn timing(name: &'static str) -> Option<Timing> {
    if !enabled() {
        return None;
    }
    if name.starts_with("render.") || name.starts_with("gpu.") {
        RENDER
            .iter()
            .position(|&key| key == name)
            .map(|i| Timing::Frame(&RENDER_TIME[i]))
    } else if let Some(i) = MAIN.iter().position(|&key| key == name) {
        Some(Timing::Frame(&APP_TIME[i]))
    } else {
        let index = OPERATIONS.iter().position(|&key| key == name)?;
        JOBS[index].fetch_add(1, Ordering::Relaxed);
        Some(Timing::Operation { index, detail: Value::Null })
    }
}

fn take<const N: usize>(counters: &[AtomicU64; N]) -> [u64; N] {
    std::array::from_fn(|i| counters[i].swap(0, Ordering::Relaxed))
}

struct Update {
    id: u32,
    extracted: Instant,
    interval_ms: f64,
    map: Arc<str>,
    scene: &'static str,
    window_px: Option<[u32; 2]>,
    battle_target_px: Option<[u32; 2]>,
    encounter: Option<u64>,
    terrain_builds: u64,
    preload_hits: u64,
    stream_promotions: u64,
    stream_lead: f32,
    stream_estimate_ms: Option<f32>,
    destination: Option<Arc<str>>,
    stream_origin: Option<[i32; 2]>,
    terrain_pending: bool,
    field_held: bool,
    field_camera_active: bool,
    models_pending: bool,
    battle_models_pending: bool,
    battle_pending: bool,
    battle_waits: crate::battle_view::EntryWaits,
    uploads: crate::terrain_budget::Snapshot,
    jobs: [u32; OPERATIONS.len()],
    phases: [u64; MAIN.len()],
}

struct Frame {
    update: Update,
    elapsed_ms: f64,
    interval_ms: Option<f64>,
    extract_to_end_ms: f64,
    phases: [u64; RENDER.len()],
    dropped: u64,
    lost_events: u64,
    waterfall_dropped: u64,
    allocations: Option<allocations::Sample>,
    pipelines_waiting: usize,
    geometry: geometry::Geometry,
    mesh_buffer_bytes: u64,
}

enum Record {
    Adapter { name: String, backend: String },
    Frame(Frame),
    Queue { id: u32, delay_ms: f64 },
    Operation { name: &'static str, detail: Value, start_ms: f64, duration_ms: f64 },
    Passes { id: u32, cpu: BTreeMap<String, f64>, gpu: BTreeMap<String, f64> },
    GpuSupport(bool),
    #[cfg(feature = "operation-trace")]
    System { name: Arc<str>, start: Instant, duration_ms: f64, commands: bool },
    Stop,
}

#[derive(Resource)]
struct Profile {
    start: Instant,
    previous: Option<Instant>,
    update: Option<Update>,
    output: SyncSender<Record>,
    writer: Option<JoinHandle<()>>,
    waterfall: Option<waterfall::Writer>,
    probe: Arc<AtomicBool>,
    dropped: u64,
}

impl Drop for Profile {
    fn drop(&mut self) {
        ACTIVE.store(false, Ordering::Relaxed);
        if let Some(writer) = self.waterfall.take() {
            writer.close();
        }
        allocations::stop();
        OPERATIONS_OUT.write().unwrap_or_else(|e| e.into_inner()).take();
        // Only shutdown waits for the writer. A GPU callback may still own
        // another sender, so don't rely on the channel disconnecting.
        let _ = self.output.send(Record::Stop);
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

pub(super) fn register(app: &mut App) {
    let Some(path) = std::env::var_os("GEOTHITE_FRAME_PROFILE").filter(|p| !p.is_empty()) else {
        return;
    };
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let threshold = std::env::var("GEOTHITE_STALL_MS")
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|ms| ms.is_finite() && *ms > 0.)
        .unwrap_or(25.);
    let start = Instant::now();
    let (output, input) = mpsc::sync_channel(512);
    let writer = File::create_new(&path).and_then(|file| {
        thread::Builder::new().name("frame-profile".into()).spawn(move || {
            allocations::ignore_thread();
            if let Err(error) = write_profile(file, input, threshold, start) {
                bevy::log::warn!("Frame profile stopped: {error}");
            }
        })
    });
    let writer = match writer {
        Ok(writer) => writer,
        Err(error) => {
            bevy::log::warn!("Cannot create frame profile {path:?}: {error}");
            return;
        }
    };
    take(&APP_TIME);
    take(&RENDER_TIME);
    LOST_EVENTS.store(0, Ordering::Relaxed);
    allocations::start();
    *OPERATIONS_OUT.write().unwrap_or_else(|e| e.into_inner()) = Some((start, output.clone()));
    ACTIVE.store(true, Ordering::Relaxed);
    render.insert_resource(Profile {
        start,
        waterfall: waterfall::Writer::open(std::path::Path::new(&path), start, threshold),
        previous: None,
        update: None,
        output,
        writer: Some(writer),
        probe: Arc::new(AtomicBool::new(false)),
        dropped: 0,
    });
    render.add_systems(ExtractSchedule, extract);
    // The existing render.frame envelope closes before Cleanup.
    render.add_systems(Render, finish.in_set(RenderSystems::Cleanup));
    hud::install(app);
}

fn extract(
    mut profile: ResMut<Profile>,
    frame: Extract<Res<FrameCount>>,
    time: Extract<Res<Time<Real>>>,
    world: Extract<Res<VisualWorldFrame>>,
    view: Extract<Res<VoxelViewStatus>>,
    battle: Extract<Res<VisualBattleFrame>>,
    arena: Extract<Res<BattleViewStatus>>,
    location: Extract<Res<BattleLocationFrame>>,
    windows: Extract<Query<&Window, With<PrimaryWindow>>>,
    field_cameras: Extract<Query<&Camera, With<crate::VoxelWorldCamera>>>,
    budget: Extract<Option<Res<crate::terrain_budget::Budget>>>,
    waits: Extract<Res<crate::battle_view::EntryWaits>>,
    preload: Extract<Option<Res<crate::DestinationPreload>>>,
    stream: Extract<Option<Res<crate::WorldStreamStatus>>>,
) {
    let scene = if battle.preparing {
        if arena.prepared { "battle_ready" } else { "battle_entry" }
    } else if arena.active {
        "battle"
    } else if battle.active {
        "battle_source"
    } else if view.active {
        "field"
    } else {
        "other"
    };
    profile.update = Some(Update {
        id: frame.0,
        extracted: Instant::now(),
        interval_ms: time.delta_secs_f64() * 1000.,
        map: if battle.active {
            battle.map_id.clone()
        } else {
            world.map_id.clone()
        },
        scene,
        window_px: windows.single().ok().map(|w| [w.physical_width(), w.physical_height()]),
        battle_target_px: arena.prepared.then(|| arena.render_size.to_array()),
        encounter: location.location.as_ref().map(|origin| origin.generation),
        terrain_builds: view.terrain_builds,
        preload_hits: preload.as_ref().map_or(0, |p| p.hits),
        stream_promotions: stream.as_ref().map_or(0, |s| s.promotions),
        stream_lead: stream.as_ref().map_or(0., |s| s.lookahead),
        stream_estimate_ms: stream.as_ref().and_then(|s| s.preparation_seconds).map(|s| s * 1000.),
        destination: preload.as_ref().and_then(|p| p.frame.as_ref()).map(|f| f.map_id.clone()),
        stream_origin: preload.as_ref().and_then(|p| p.stream_frame.as_ref()).map(|f| f.grid_origin.to_array()),
        terrain_pending: view.terrain_pending,
        field_held: view.scene_held,
        field_camera_active: field_cameras.iter().any(|camera| camera.is_active),
        models_pending: battle.models_pending || view.models_pending,
        battle_models_pending: battle.models_pending,
        battle_pending: arena.preparation_pending,
        battle_waits: **waits,
        uploads: budget.as_ref().map_or_else(Default::default, |ledger| ledger.snapshot()),
        jobs: std::array::from_fn(|i| JOBS[i].load(Ordering::Relaxed)),
        phases: take(&APP_TIME),
    });
}

fn finish(
    mut profile: ResMut<Profile>,
    queue: Res<RenderQueue>,
    adapter: Option<Res<RenderAdapterInfo>>,
    cache: Option<Res<PipelineCache>>,
    meshes: Option<Res<MeshAllocator>>,
    geometry: geometry::Phases,
) {
    let end = Instant::now();
    let phases = take(&RENDER_TIME);
    let Some(update) = profile.update.take() else {
        return;
    };
    let id = update.id;
    let previous = profile.previous.replace(end);
    let interval_ms = previous.map(|last| (end - last).as_secs_f64() * 1000.);
    if interval_ms.is_none()
        && let Some(adapter) = adapter
    {
        let _ = profile.output.try_send(Record::Adapter {
            name: adapter.name.clone(),
            backend: format!("{:?}", adapter.backend),
        });
    }
    let sample = Frame {
        interval_ms,
        elapsed_ms: (end - profile.start).as_secs_f64() * 1000.,
        extract_to_end_ms: (end - update.extracted).as_secs_f64() * 1000.,
        update,
        phases,
        dropped: profile.dropped,
        lost_events: LOST_EVENTS.load(Ordering::Relaxed),
        waterfall_dropped: waterfall::dropped(),
        allocations: allocations::sample(),
        pipelines_waiting: cache.map_or(0, |cache| cache.waiting_pipelines().count()),
        geometry: geometry.sample(),
        mesh_buffer_bytes: meshes.map_or(0, |mesh| mesh.slabs_size() as u64),
    };
    waterfall::frame(&sample, previous, end);
    hud::push(&sample);
    if profile.output.try_send(Record::Frame(sample)).is_err() {
        profile.dropped += 1;
    }
    // At most one outstanding callback. This includes driver and callback
    // scheduling latency. No device poll, fence wait or timestamp support needed.
    if !profile.probe.swap(true, Ordering::Relaxed) {
        let probe = profile.probe.clone();
        let output = profile.output.clone();
        queue.on_submitted_work_done(move || {
            let completed = Instant::now();
            let delay_ms = (completed - end).as_secs_f64() * 1000.;
            waterfall::queue(id, end, completed);
            if output.try_send(Record::Queue { id, delay_ms }).is_err() {
                LOST_EVENTS.fetch_add(1, Ordering::Relaxed);
            }
            probe.store(false, Ordering::Relaxed);
        });
    }
}

fn ms(ns: u64) -> f64 {
    (ns as f64 / 1000.).round() / 1000.
}

fn phases(names: &[&str], values: &[u64]) -> Value {
    let mut result = serde_json::Map::new();
    for (&name, &value) in names.iter().zip(values) {
        if value > 0 {
            result.insert(name.into(), ms(value).into());
        }
    }
    Value::Object(result)
}

fn longest(names: &[&'static str], values: &[u64]) -> Option<&'static str> {
    names.iter().copied().zip(values).skip(1)
        .filter(|(_, ns)| **ns > 0)
        .max_by_key(|(_, ns)| **ns)
        .map(|(name, _)| name)
}

impl Frame {
    fn jobs(&self) -> impl Iterator<Item = (&'static str, u32)> + '_ {
        OPERATIONS.iter().copied().zip(self.update.jobs).filter(|(_, count)| *count > 0)
    }

    fn row(&self, threshold: f64) -> Value {
        let update = &self.update;
        let render_ms = ms(self.phases[0]);
        let mut row = json!({
            "type": "frame", "id": update.id, "elapsed_ms": self.elapsed_ms,
            "map": update.map.as_ref(), "scene": update.scene, "encounter": update.encounter,
            "window_px": update.window_px, "battle_target_px": update.battle_target_px,
            "interval_ms": self.interval_ms, "main_interval_ms": update.interval_ms,
            "stall": self.interval_ms.is_some_and(|ms| ms >= threshold),
            "outside_render_ms": self.interval_ms.map(|gap| (gap - render_ms).max(0.)),
            "extract_to_end_ms": self.extract_to_end_ms,
            "main_ms": ms(update.phases[0]), "render_ms": render_ms,
            "longest_main": longest(MAIN, &update.phases),
            "longest_render": longest(RENDER, &self.phases),
            "main_phases_ms": phases(MAIN, &update.phases),
            "render_phases_ms": phases(RENDER, &self.phases),
            "terrain_builds": update.terrain_builds, "terrain_pending": update.terrain_pending,
            "held": update.field_held, "models_pending": update.models_pending,
            "battle_models_pending": update.battle_models_pending,
            "battle_pending": update.battle_pending, "dropped_frames": self.dropped,
        });
        row["budget_miss"] = json!(self.interval_ms.is_some_and(|gap| gap > BUDGET_MS));
        row["over_budget_ms"] = json!(self.interval_ms.map(|gap| (gap - BUDGET_MS).max(0.)));
        row["field_camera_active"] = json!(update.field_camera_active);
        row["terrain_uploads"] = json!(update.uploads);
        row["prefetch"] = json!({
            "hits":update.preload_hits, "destination":update.destination.as_deref(),
            "stream_origin":update.stream_origin,
            "stream_promotions": update.stream_promotions,
            "lead_cells": update.stream_lead,
            "preparation_estimate_ms": update.stream_estimate_ms,
        });
        row["active_operations"] = json!(self.jobs().collect::<BTreeMap<_, _>>());
        row["battle_waits"] = json!(update.battle_waits);
        row["allocations"] = json!(self.allocations);
        row["mesh_buffer_bytes"] = json!(self.mesh_buffer_bytes);
        row["pipelines_waiting"] = json!(self.pipelines_waiting);
        row["draws_3d"] = json!(self.geometry);
        row["dropped_events"] = json!(self.lost_events);
        if self.waterfall_dropped > 0 {
            row["waterfall_dropped"] = json!(self.waterfall_dropped);
        }
        row
    }
}

/// A slow reveal can consist entirely of well-paced frames. Track elapsed
/// entry time and the subset still waiting for work separately from hitches.
struct Entry {
    map: Arc<str>,
    first: u32,
    start_ms: f64,
    waiting_ms: f64,
    models_ms: f64,
    trainers_ms: f64,
    terrain_ms: f64,
    camera_ms: f64,
    meshes_ms: f64,
    stage_ms: f64,
    ready_field_on_ms: f64,
    ready_field_off_ms: f64,
    stalls: usize,
    worst: (f64, u32),
}

fn observe_entry(entry: &mut Option<Entry>, frame: &Frame, threshold: f64) -> Option<Value> {
    let update = &frame.update;
    let gap = frame.interval_ms.unwrap_or_default();
    let preparing = matches!(update.scene, "battle_entry" | "battle_ready");
    if preparing && entry.is_none() {
        *entry = Some(Entry {
            map: update.map.clone(),
            first: update.id,
            start_ms: frame.elapsed_ms - gap,
            waiting_ms: 0.,
            models_ms: 0.,
            trainers_ms: 0.,
            terrain_ms: 0.,
            camera_ms: 0.,
            meshes_ms: 0.,
            stage_ms: 0.,
            ready_field_on_ms: 0.,
            ready_field_off_ms: 0.,
            stalls: 0,
            worst: (gap, update.id),
        });
    }
    let active = entry.as_mut()?;
    if gap > active.worst.0 {
        active.worst = (gap, update.id);
    }
    if gap >= threshold {
        active.stalls += 1;
    }
    if preparing {
        if update.scene == "battle_ready" {
            if update.field_camera_active {
                active.ready_field_on_ms += gap;
            } else {
                active.ready_field_off_ms += gap;
            }
        }
        let waits = update.battle_waits;
        if waits.trainers { active.trainers_ms += gap; }
        if waits.terrain { active.terrain_ms += gap; }
        if waits.camera { active.camera_ms += gap; }
        if waits.meshes { active.meshes_ms += gap; }
        if waits.stage { active.stage_ms += gap; }
        if update.battle_pending {
            active.waiting_ms += gap;
        }
        if update.battle_models_pending {
            active.models_ms += gap;
        }
        return None;
    }
    let active = entry.take()?;
    Some(json!({
        "type": "battle_entry", "map": active.map.as_ref(), "outcome": update.scene,
        "first_frame": active.first, "end_frame": update.id,
        "duration_ms": frame.elapsed_ms - active.start_ms,
        "pending_ms": active.waiting_ms, "models_pending_ms": active.models_ms,
        "trainers_ms": active.trainers_ms, "terrain_ms": active.terrain_ms,
        "camera_ms": active.camera_ms, "meshes_ms": active.meshes_ms,
        "stage_ms": active.stage_ms,
        "ready_field_on_ms": active.ready_field_on_ms,
        "ready_field_off_ms": active.ready_field_off_ms,
        "stalls": active.stalls, "max_ms": active.worst.0, "worst_frame": active.worst.1,
    }))
}

fn summary(window: &mut [(f64, u32)], threshold: f64) -> Value {
    let mut run = 0usize;
    let mut longest_run = 0;
    let mut over = 0.;
    let mut previous = None;
    for &(gap, id) in window.iter() {
        if previous != Some(id) || gap <= BUDGET_MS {
            run = 0;
        }
        if gap > BUDGET_MS {
            run += 1;
            longest_run = longest_run.max(run);
            over += gap - BUDGET_MS;
        }
        previous = Some(id.wrapping_add(1));
    }
    window.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let percentile = |rank: usize| window[(window.len() * rank).div_ceil(100) - 1].0;
    let (worst, id) = window[window.len() - 1];
    json!({
        "type":"summary", "intervals":window.len(), "stall_ms":threshold,
        "budget_ms":BUDGET_MS, "over_budget_ms":over, "longest_miss_run":longest_run,
        "missed_deadlines":window.iter().filter(|(ms, _)| *ms > BUDGET_MS).count(),
        "over_50_ms":window.iter().filter(|(ms, _)| *ms > 50.).count(),
        "stalls":window.iter().filter(|(ms, _)| *ms >= threshold).count(),
        "p50_ms":percentile(50), "p95_ms":percentile(95), "p99_ms":percentile(99),
        "max_ms":worst, "worst_frame":id,
    })
}

fn write_profile(file: File, input: Receiver<Record>, threshold: f64, _origin: Instant) -> io::Result<()> {
    const WINDOW: usize = 300;
    let mut writer = BufWriter::new(file);
    let mut window = Vec::with_capacity(WINDOW);
    let mut entry = None;
    let mut captures = hitches::Captures::default();
    for record in input {
        match record {
            Record::Adapter { name, backend } => {
                let row = json!({
                    "type": "adapter", "name": name, "backend": backend, "stall_ms": threshold,
                });
                writeln!(writer, "{row}")?;
            }
            #[cfg(feature = "operation-trace")]
            Record::System { name, start, duration_ms, commands } => {
                let start_ms = start.saturating_duration_since(_origin).as_secs_f64() * 1000.;
                let row = json!({"type":"system", "name":name.as_ref(), "commands":commands,
                    "start_ms":start_ms, "duration_ms":duration_ms});
                writeln!(writer, "{row}")?;
            }
            Record::GpuSupport(supported) => {
                writeln!(writer, "{}", json!({"type":"gpu_support","pass_timestamps":supported}))?;
            }
            Record::Passes { id, cpu, gpu } => {
                let row = json!({"type":"passes","id":id,"cpu_ms":cpu,"gpu_ms":gpu});
                writeln!(writer, "{row}")?;
            }
            Record::Operation { name, detail, start_ms, duration_ms } => {
                let row = json!({
                    "type": "operation", "name": name, "detail": detail,
                    "start_ms": start_ms, "duration_ms": duration_ms,
                });
                writeln!(writer, "{row}")?;
            }
            Record::Queue { id, delay_ms } => {
                writeln!(writer, "{}", json!({"type":"queue","id":id,"callback_ms":delay_ms}))?;
            }
            Record::Frame(sample) => {
                writeln!(writer, "{}", sample.row(threshold))?;
                if let Some(row) = captures.observe(&sample, threshold) {
                    writeln!(writer, "{row}")?;
                    writer.flush()?;
                }
                if let Some(row) = observe_entry(&mut entry, &sample, threshold) {
                    writeln!(writer, "{row}")?;
                    writer.flush()?;
                }
                if let Some(gap) = sample.interval_ms {
                    window.push((gap, sample.update.id));
                    if window.len() == WINDOW {
                        writeln!(writer, "{}", summary(&mut window, threshold))?;
                        window.clear();
                    }
                    if gap >= threshold || window.is_empty() {
                        writer.flush()?;
                    }
                }
            }
            Record::Stop => break,
        }
    }
    if let Some(row) = captures.close() {
        writeln!(writer, "{row}")?;
    }
    if !window.is_empty() {
        writeln!(writer, "{}", summary(&mut window, threshold))?;
    }
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::{Frame, Instant, Update, hitches, longest, observe_entry, summary};

    fn frame(id: u32, gap: f64) -> Frame {
        Frame {
            update: Update {
                id,
                extracted: Instant::now(),
                interval_ms: gap,
                map: "field".into(),
                scene: "field",
                window_px: None,
                battle_target_px: None,
                encounter: None,
                terrain_builds: 0,
                preload_hits: 0,
                stream_promotions: 0,
                stream_lead: 0.,
                stream_estimate_ms: None,
                destination: None,
                stream_origin: None,
                terrain_pending: false,
                field_held: false,
                field_camera_active: false,
                models_pending: false,
                battle_models_pending: false,
                battle_pending: false,
                battle_waits: Default::default(),
                uploads: Default::default(),
                jobs: [0; super::OPERATIONS.len()],
                phases: [0; super::MAIN.len()],
            },
            elapsed_ms: f64::from(id) * 100.,
            interval_ms: Some(gap),
            extract_to_end_ms: 5.,
            phases: [0; super::RENDER.len()],
            dropped: 0,
            lost_events: 0,
            waterfall_dropped: 0,
            allocations: None,
            pipelines_waiting: 0,
            geometry: Default::default(),
            mesh_buffer_bytes: 0,
        }
    }

    #[test]
    fn consecutive_stalls_share_their_lead_and_tail() {
        let mut captures = hitches::Captures::default();
        for id in 1..16 {
            let gap = match id { 9 => 25., 10 => 54., _ => 12. };
            assert!(captures.observe(&frame(id, gap), 25.).is_none());
        }
        let row = captures.observe(&frame(16, 12.), 25.).expect("six tail frames");
        assert_eq!(row["frames"][0]["id"], 3);
        assert_eq!(row["frames"][13]["id"], 16);
        assert_eq!(row["worst_frame"], 10);
        assert_eq!(row["stalls"], 2);
        assert_eq!(row["partial_tail"], false);
        assert!(captures.close().is_none());
    }

    #[test]
    fn simultaneous_entry_dependencies_and_the_first_visible_gap_are_reported() {
        let mut entry = None;
        let mut first = frame(1, 12.);
        first.update.scene = "battle_entry";
        first.update.battle_waits.meshes = true;
        first.update.battle_waits.camera = true;
        first.update.battle_waits.stage = true;
        first.update.battle_pending = true;
        assert!(observe_entry(&mut entry, &first, 25.).is_none());
        let mut visible = frame(2, 42.);
        visible.elapsed_ms = first.elapsed_ms + 42.;
        visible.update.scene = "battle";
        let row = observe_entry(&mut entry, &visible, 25.).expect("reveal");
        assert_eq!(row["duration_ms"], 54.);
        assert_eq!(row["pending_ms"], 12.);
        assert_eq!(row["meshes_ms"], 12.);
        assert_eq!(row["camera_ms"], 12.);
        assert_eq!(row["stage_ms"], 12.);
        assert_eq!(row["worst_frame"], 2);
    }

    #[test]
    fn ready_camera_totals_exclude_preparation_and_reveal() {
        let mut entry = None;
        let mut sample = frame(1, 10.);
        sample.update.scene = "battle_entry";
        assert!(observe_entry(&mut entry, &sample, 25.).is_none());
        sample.update.scene = "battle_ready";
        sample.update.field_camera_active = true;
        assert!(observe_entry(&mut entry, &sample, 25.).is_none());
        sample.update.field_camera_active = false;
        sample.interval_ms = Some(14.);
        assert!(observe_entry(&mut entry, &sample, 25.).is_none());
        sample.update.scene = "battle";
        let row = observe_entry(&mut entry, &sample, 25.).expect("reveal");
        assert_eq!(row["ready_field_on_ms"], 10.);
        assert_eq!(row["ready_field_off_ms"], 14.);
    }

    #[test]
    fn summary_includes_threshold_and_retains_frame_id_after_sort() {
        let row = summary(&mut [(41., 8), (16., 9), (25., 10), (12., 11)], 25.);
        assert_eq!(row["stalls"], 2);
        assert_eq!(row["p50_ms"], 16.);
        assert_eq!(row["p99_ms"], 41.);
        assert_eq!(row["worst_frame"], 8);
        assert_eq!(summary(&mut [(8., 1)], 25.)["p95_ms"], 8.);
    }

    #[test]
    fn missed_refresh_runs_use_arrival_order_and_stop_at_dropped_frames() {
        let row = summary(&mut [(20., 2), (18., 3), (33., 5), (8., 6), (51., 7)], 25.);
        assert_eq!(row["longest_miss_run"], 2);
        assert_eq!(row["missed_deadlines"], 4);
        assert_eq!(row["over_50_ms"], 1);
        assert_eq!(row["stalls"], 2);
    }

    #[test]
    fn longest_excludes_envelope_and_absent_phases() {
        let names = ["frame.main", "frame.controller", "battle.layout"];
        assert_eq!(longest(&names, &[10, 2, 7]), Some("battle.layout"));
        assert_eq!(longest(&names, &[10, 0, 0]), None);
    }
}
