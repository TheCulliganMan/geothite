//! Opt-in, bounded loading/render waterfall in Chrome trace format.
use bevy::render::renderer::{RenderGraph, RenderGraphSystems};
use bevy::{
    platform::time::Instant,
    prelude::*,
    render::{Render, RenderApp, RenderSystems},
};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};

const CAPACITY: usize = 131_072;

/// Record the interval from dispatch to the first poll of a terrain prediction.
/// Queue latency belongs on the outstanding work track, outside frame CPU time.
#[cfg(not(target_arch = "wasm32"))]
pub fn projection_started(queued: Instant, map: &str, kind: &str) {
    if let Some(mut timing) = crate::frame_profile::timing("world.projection_wait") {
        let started = Instant::now();
        timing.details(&json!({"map": map, "kind": kind}));
        timing.finish(queued, started);
    }
}

/// An interval sink for native gameplay crates using the same monotonic clock.
#[cfg(not(target_arch = "wasm32"))]
pub fn gameplay_sink() -> Option<fn(&'static str, Instant, Instant)> {
    fn record(name: &'static str, start: Instant, end: Instant) {
        if let Some(stamp) = crate::frame_profile::waterfall::Stamp::begin(name) {
            stamp.finish(start, end, None);
        }
    }
    crate::frame_profile::waterfall::enabled().then_some(record)
}

#[path = "loading_trace_filter.rs"]
mod filter;
#[cfg(target_arch = "wasm32")]
#[path = "loading_world_motion.rs"]
mod world_motion;
#[derive(Clone, serde::Serialize)]
struct TraceEvent {
    name: &'static str,
    cat: &'static str,
    ph: &'static str,
    pid: u32,
    tid: u64,
    ts: f64,
    dur: f64,
    args: Value,
    #[serde(rename = "inProgress", skip_serializing_if = "std::ops::Not::not")]
    in_progress: bool,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot<'a> {
    trace_events: Vec<&'a TraceEvent>,
    dropped_events: usize,
    display_time_unit: &'static str,
}
struct Capture {
    origin: Instant,
    events: VecDeque<Arc<TraceEvent>>,
    active: Vec<Arc<TraceEvent>>,
    dropped: usize,
}
static CAPTURE: OnceLock<Mutex<Option<Capture>>> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_arch = "wasm32"))]
static WRITING: AtomicBool = AtomicBool::new(false);
fn capture() -> &'static Mutex<Option<Capture>> {
    CAPTURE.get_or_init(|| Mutex::new(None))
}

pub fn start() {
    *capture().lock().unwrap() = Some(Capture {
        origin: Instant::now(),
        events: VecDeque::new(),
        active: Vec::new(),
        dropped: 0,
    });
    ENABLED.store(true, Ordering::Relaxed);
}
/// End collection without discarding the final snapshot. A dedicated worker
/// owns its capture and must not keep tracing later unrequested jobs.
#[cfg(feature = "terrain-worker")]
pub(crate) fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

#[cfg(feature = "terrain-worker")]
pub(crate) fn stop() {
    ENABLED.store(false, Ordering::Relaxed);
}

#[cfg(any(feature = "terrain-worker-browser", feature = "actor-worker-browser"))]
pub(crate) fn external_elapsed(name: &'static str, milliseconds: f64, args: Value) {
    if !ENABLED.load(Ordering::Relaxed) || !milliseconds.is_finite() || milliseconds < 0. {
        return;
    }
    let mut capture = capture().lock().unwrap();
    let Some(capture) = capture.as_mut() else {
        return;
    };
    if capture.events.len() + capture.active.len() >= CAPACITY {
        capture.dropped += 1;
        if capture.events.pop_front().is_none() {
            return;
        }
    }
    let end = capture.origin.elapsed().as_secs_f64() * 1_000_000.;
    capture.events.push_back(Arc::new(TraceEvent {
        name,
        cat: "geothite",
        ph: "X",
        pid: 1,
        tid: 1,
        ts: (end - milliseconds * 1000.).max(0.),
        dur: milliseconds * 1000.,
        args,
        in_progress: false,
    }));
}

pub fn snapshot() -> String {
    let (events, dropped) = {
        let capture = capture().lock().unwrap();
        let Some(capture) = capture.as_ref() else {
            return encode_snapshot(&[], 0);
        };
        (capture.snapshot_events(), capture.dropped)
    };
    // Serialize outside the capture lock; worker/render spans never wait for
    // a trace-file write or for the full JSON document to be encoded.
    encode_snapshot(&events, dropped)
}
fn encode_snapshot(events: &[Arc<TraceEvent>], dropped: usize) -> String {
    // Serialize borrowed typed events directly. Building a generic JSON Value
    // here clones every event/key/argument and doubles capture memory first.
    serde_json::to_string(&Snapshot {
        trace_events: events.iter().map(Arc::as_ref).collect(),
        dropped_events: dropped,
        display_time_unit: "ms",
    })
    .expect("trace events contain JSON values and finite timestamps")
}
pub struct Span {
    start: Instant,
    event: Option<Arc<TraceEvent>>,
    #[cfg(not(target_arch = "wasm32"))]
    waterfall: Option<crate::frame_profile::waterfall::Stamp>,
    #[cfg(not(target_arch = "wasm32"))]
    timing: Option<crate::frame_profile::Timing>,
}
pub fn span(name: &'static str, args: impl FnOnce() -> Value) -> Option<Span> {
    #[cfg(not(target_arch = "wasm32"))]
    let waterfall = crate::frame_profile::waterfall::Stamp::begin(name);
    #[cfg(not(target_arch = "wasm32"))]
    let mut timing = crate::frame_profile::timing(name);
    if !ENABLED.load(Ordering::Relaxed) || !filter::allows(name) {
        #[cfg(not(target_arch = "wasm32"))]
        if timing.is_some() || waterfall.is_some() {
            if let Some(timer @ crate::frame_profile::Timing::Operation { .. }) = timing.as_mut() {
                timer.details(&args());
            }
            return Some(Span { start: Instant::now(), event: None, timing, waterfall });
        }
        return None;
    }
    let start = Instant::now();
    let args = args();
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(timer) = &mut timing {
        timer.details(&args);
    }
    let mut span = Span {
        start,
        event: None,
        #[cfg(not(target_arch = "wasm32"))]
        waterfall,
        #[cfg(not(target_arch = "wasm32"))]
        timing,
    };
    let mut capture = capture().lock().unwrap();
    let capture = capture.as_mut()?;
    if capture.events.len() + capture.active.len() >= CAPACITY {
        capture.dropped += 1;
        if capture.events.pop_front().is_none() {
            return None;
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let thread = format!("{:?}", std::thread::current().id())
        .trim_start_matches("ThreadId(")
        .trim_end_matches(')')
        .parse::<u64>()
        .unwrap_or(1);
    #[cfg(target_arch = "wasm32")]
    let thread = 1;
    let event = Arc::new(TraceEvent {
        name,
        cat: "geothite",
        ph: "X",
        pid: 1,
        tid: thread,
        ts: start
            .saturating_duration_since(capture.origin)
            .as_secs_f64()
            * 1_000_000.,
        dur: 0.,
        args,
        in_progress: false,
    });
    capture.active.push(event.clone());
    span.event = Some(event);
    Some(span)
}
impl Capture {
    fn snapshot_events(&self) -> Vec<Arc<TraceEvent>> {
        let elapsed = self.origin.elapsed().as_secs_f64() * 1_000_000.;
        let mut events: Vec<_> = self.events.iter().cloned().collect();
        events.extend(self.active.iter().map(|event| {
            let mut event = (**event).clone();
            event.dur = (elapsed - event.ts).max(0.);
            event.in_progress = true;
            Arc::new(event)
        }));
        events
    }
    fn complete(&mut self, event: Arc<TraceEvent>, duration: f64) {
        let Some(index) = self
            .active
            .iter()
            .position(|active| Arc::ptr_eq(active, &event))
        else {
            // A new capture may have replaced the one that started this span.
            return;
        };
        self.active.swap_remove(index);
        let mut event = Arc::try_unwrap(event).unwrap_or_else(|event| (*event).clone());
        event.dur = duration;
        self.events.push_back(Arc::new(event));
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        let end = Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(track) = self.waterfall.take() {
            let args = self.timing.as_ref().and_then(|t| t.detail());
            track.finish(self.start, end, args);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(timing) = self.timing.take() {
            timing.finish(self.start, end);
        }
        if self.event.is_none() {
            return;
        }
        let mut capture = capture().lock().unwrap();
        let Some(capture) = capture.as_mut() else {
            return;
        };
        if let Some(event) = self.event.take() {
            capture.complete(
                event,
                end.duration_since(self.start).as_secs_f64() * 1_000_000.,
            );
        }
    }
}
/// Close the previous timing span and start a named phase on this thread.
pub fn phase(current: &mut Option<Span>, name: &'static str) {
    current.take();
    *current = span(name, || json!({}));
}
pub fn flush_native() {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = std::env::var_os("CRYSTAL_LOADING_TRACE") {
        while WRITING.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if let Err(error) = std::fs::write(&path, snapshot()) {
            bevy::log::warn!("write loading trace: {error}");
        }
    }
}
fn flush_background() {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = std::env::var_os("CRYSTAL_LOADING_TRACE") {
        if !WRITING.swap(true, Ordering::Relaxed) {
            std::thread::spawn(move || {
                if let Err(error) = std::fs::write(path, snapshot()) {
                    bevy::log::warn!("write loading trace: {error}");
                }
                WRITING.store(false, Ordering::Relaxed);
            });
        }
    }
}
// Explicit local diagnostic only. Capture IDs from the cache's public
// indexed iterator before RenderSystems::Render and after the graph. Queues
// not yet processed are internal to Bevy; newly published indices are detected
// in the post-render delta instead of claiming the earlier list is complete.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Default)]
struct PipelineInventory {
    states: Vec<&'static str>,
    sequence: u64,
}
#[cfg(not(target_arch = "wasm32"))]
fn pipeline_state(state: &bevy::render::render_resource::CachedPipelineState) -> &'static str {
    use bevy::render::render_resource::CachedPipelineState::*;
    match state { Queued => "queued", Creating(_) => "creating", Ok(_) => "ready", Err(_) => "error" }
}
#[cfg(not(target_arch = "wasm32"))]
fn pipeline_label(pipeline: &bevy::render::render_resource::CachedPipeline) -> ( &'static str, Option<&str>) {
    use bevy::material::descriptor::PipelineDescriptor::*;
    match &pipeline.descriptor {
        RenderPipelineDescriptor(p) => ("render", p.label.as_deref()),
        ComputePipelineDescriptor(p) => ("compute", p.label.as_deref()),
        MeshPipelineDescriptor(p) => ("mesh", p.label.as_deref()),
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn inventory_before(mut inventory: ResMut<PipelineInventory>, cache: Res<bevy::render::render_resource::PipelineCache>) {
    inventory.sequence += 1;
    inventory.states.clear();
    inventory.states.extend(cache.pipelines().map(|p| pipeline_state(&p.state)));
    drop(span("render.pipeline_inventory_before", || {
        let mut waiting = cache.waiting_pipelines().collect::<Vec<_>>();
        waiting.sort_unstable();
        json!({"frame":inventory.sequence,"published_count":inventory.states.len(),"waiting_count":waiting.len(),
            "waiting_ids":waiting.iter().take(128).collect::<Vec<_>>(),"waiting_truncated":waiting.len().saturating_sub(128),
            "existing_unready":inventory.states.iter().filter(|s|**s!="ready").count()})
    }));
}
#[cfg(not(target_arch = "wasm32"))]
fn inventory_after(inventory: Res<PipelineInventory>, cache: Res<bevy::render::render_resource::PipelineCache>) {
    drop(span("render.pipeline_inventory_after", || {
        let mut changes = Vec::new();
        let mut count: usize = 0;
        let mut errors = 0;
        let mut unready = 0;
        for (id, pipeline) in cache.pipelines().enumerate() {
            let state = pipeline_state(&pipeline.state);
            if state == "error" { errors += 1; }
            if state != "ready" { unready += 1; }
            let before = inventory.states.get(id).copied();
            if before != Some(state) {
                count += 1;
                if changes.len() < 128 {
                    let (kind,label) = pipeline_label(pipeline);
                    // Descriptor identity is essential: the stock PBR label covers
                    // both opaque and alpha-mask programs, among many layouts.
                    let descriptor = match &pipeline.descriptor {
                        bevy::material::descriptor::PipelineDescriptor::RenderPipelineDescriptor(p) => {
                            json!({"vertex_shader":format!("{:?}",p.vertex.shader),
                                "vertex_defs":format!("{:?}",p.vertex.shader_defs),
                                "vertex_buffers":format!("{:?}",p.vertex.buffers),
                                "fragment":p.fragment.as_ref().map(|f|json!({
                                    "shader":format!("{:?}",f.shader),"defs":format!("{:?}",f.shader_defs),
                                    "targets":format!("{:?}",f.targets)})),
                                "depth_stencil":format!("{:?}",p.depth_stencil)})
                        }
                        _ => serde_json::Value::Null,
                    };
                    changes.push(json!({"id":id,"kind":kind,"label":label,"before":before,"after":state,"descriptor":descriptor}));
                }
            }
        }
        let mut waiting = cache.waiting_pipelines().collect::<Vec<_>>();
        waiting.sort_unstable();
        json!({"frame":inventory.sequence,"published_count":cache.pipelines().count(),"changed_count":count,
            "changed":changes,"changes_truncated":count.saturating_sub(128),"waiting_count":waiting.len(),
            "waiting_ids":waiting.iter().take(128).collect::<Vec<_>>(),"waiting_truncated":waiting.len().saturating_sub(128),
            "unready_count":unready,"error_count":errors})
    }));
}
// An explicit second diagnostic: capture only freshly published real cached
// pipeline IDs, and identify which main-world entities the specialized color,
// camera-prepass and shadow caches actually associate with them. No guessed
// material ownership from generic PBR labels or vertex formats.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Default)]
struct PipelineActorOwners {
    cards: std::collections::HashMap<bevy::render::sync_world::MainEntity, (String, String)>,
    quad: Option<bevy::asset::AssetId<Mesh>>,
}
#[cfg(not(target_arch = "wasm32"))]
fn extract_pipeline_actor_owners(
    mut owners: ResMut<PipelineActorOwners>,
    frame: bevy::render::Extract<Option<Res<crystal_render_api::VisualWorldFrame>>>,
    cache: bevy::render::Extract<Option<Res<crate::ActorIdCache>>>,
    scene: bevy::render::Extract<Option<Res<crate::VoxelScene>>>,
) {
    owners.cards.clear();
    owners.quad = scene.as_ref().and_then(|scene| scene.actor_quad.as_ref().map(|mesh| mesh.id()));
    if let (Some(frame), Some(cache)) = (frame.as_ref(), cache.as_ref()) {
        for actor in &frame.actors {
            if let Some(entity) = cache.entities.get(&actor.id) {
                owners.cards.insert((*entity).into(), (format!("{:?}", actor.id), actor.source_id.to_string()));
            }
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn inventory_new_owners(
    inventory: Res<PipelineInventory>,
    cache: Res<bevy::render::render_resource::PipelineCache>,
    colors: Res<bevy::pbr::SpecializedMaterialPipelineCache>,
    prepasses: Res<bevy::pbr::SpecializedPrepassMaterialPipelineCache>,
    shadows: Res<bevy::pbr::SpecializedShadowMaterialPipelineCache>,
    meshes: Res<bevy::pbr::RenderMeshInstances>,
    materials: Res<bevy::pbr::RenderMaterialInstances>,
    actors: Res<PipelineActorOwners>,
) {
    let first = inventory.states.len();
    let count = cache.pipelines().count().saturating_sub(first);
    if count == 0 { return; }
    const MAX_IDS: usize = 128;
    const MAX_ROWS: usize = 24;
    let mut entries: Vec<(usize, Vec<Value>)> = (0..count.min(MAX_IDS)).map(|_|(0,Vec::new())).collect();
    let mut record = |pass: &'static str, id: usize, entity: bevy::render::sync_world::MainEntity| {
        let Some(entry) = id.checked_sub(first).and_then(|index| entries.get_mut(index)) else { return; };
        entry.0 += 1;
        if entry.1.len() >= MAX_ROWS { return; }
        let mesh = meshes.mesh_asset_id(entity);
        let actor = actors.cards.get(&entity);
        entry.1.push(json!({"pass":pass,"main_entity":format!("{entity:?}"),
            "mesh":mesh.map(|id|format!("{id:?}")),"material":materials.instances.get(&entity).map(|m|format!("{:?}",m.asset_id)),
            "actual_actor_card":actor.map(|(id,source)|json!({"id":id,"source":source})),
            "uses_scene_actor_quad":mesh.is_some() && mesh==actors.quad}));
    };
    for view in colors.values() { for (entity, id) in view.iter() { record("color",id.id(),*entity); } }
    for view in prepasses.values() { for (entity, (_, id, _)) in view.iter() { record("camera_prepass",id.id(),*entity); } }
    for view in shadows.values() { for (entity, (id, _, _)) in view.iter() { record("shadow",id.id(),*entity); } }
    drop(record);
    drop(span("render.pipeline_new_owners", || json!({"frame":inventory.sequence,"first_id":first,
        "new_count":count,"ids_truncated":count.saturating_sub(MAX_IDS),"owner_rows_are_cache_entries":true,
        "pipelines":entries.into_iter().enumerate().map(|(offset,(count,rows))|json!({
            "id":first+offset,"owner_entries":count,"owners_truncated":count.saturating_sub(MAX_ROWS),"owners":rows
        })).collect::<Vec<_>>() })));
}
#[cfg(not(target_arch = "wasm32"))]
fn register_pipeline_inventory(render: &mut bevy::app::SubApp) {
    render.init_resource::<PipelineInventory>().add_systems(Render, (
        inventory_before.after(RenderSystems::Prepare).before(RenderSystems::Render),
        inventory_after.after(RenderSystems::Render).before(RenderSystems::Cleanup),
    ).run_if(trace_enabled));
    if std::env::var("CRYSTAL_TRACE_PIPELINE_OWNERS").as_deref() == Ok("1") {
        render.init_resource::<PipelineActorOwners>()
            .add_systems(bevy::render::ExtractSchedule, extract_pipeline_actor_owners)
            .add_systems(Render, inventory_new_owners.after(RenderSystems::Render)
                .before(RenderSystems::Cleanup).run_if(trace_enabled));
    }
}
#[derive(Resource, Default)]
struct RenderCapture {
    frame: Option<Span>,
    stage: Option<Span>,
    submit_part: Option<Span>,
    sequence: u64,
}
/// Nested CPU schedule envelopes. GPU command execution is asynchronous, so
/// these are never GPU durations or additive to the outer render.submit span.
#[derive(Resource, Default)]
struct GraphCapture {
    frame: Option<Span>,
    stage: Option<Span>,
}
fn register_graph_boundaries(app: &mut bevy::app::SubApp) {
    app.init_resource::<RenderCapture>();
    app.init_resource::<GraphCapture>().add_systems(
        RenderGraph,
        (
            (|mut trace: ResMut<GraphCapture>, mut render: ResMut<RenderCapture>| {
                render.submit_part.take();
                trace.frame = span("render.graph", || json!({"timing":"cpu_schedule_envelope"}));
                trace.stage = span("render.graph_begin", || json!({}));
            })
            .before(RenderGraphSystems::Begin),
            (|mut trace: ResMut<GraphCapture>| {
                trace.stage.take();
                trace.stage = span("render.graph_encode", || json!({}));
            })
            .after(RenderGraphSystems::Begin)
            .before(RenderGraphSystems::Render),
            (|mut trace: ResMut<GraphCapture>| {
                trace.stage.take();
                trace.stage = span(
                    "render.graph_submit",
                    || json!({"timing":"cpu_schedule_envelope"}),
                );
            })
            .after(RenderGraphSystems::Render)
            .before(RenderGraphSystems::Submit),
            (|mut trace: ResMut<GraphCapture>| {
                trace.stage.take();
                trace.stage = span("render.graph_finish", || json!({}));
            })
            .after(RenderGraphSystems::Submit)
            .before(RenderGraphSystems::Finish),
            (|mut trace: ResMut<GraphCapture>, mut render: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.frame.take();
                if render.stage.is_some() {
                    render.submit_part = span("render.after_graph", || json!({}));
                }
            })
            .after(RenderGraphSystems::Finish),
        )
            .run_if(timings_enabled),
    );
}
#[derive(Resource, Default)]
struct MainCapture(Option<Span>);
/// Nested schedule envelopes, never additive to frame.main. Independent
/// systems may execute inside an envelope; this is not per-system self time.
#[derive(Resource, Default)]
struct PostUpdateCapture<const INDEX: usize>(Option<Span>);
const POST_UPDATE_NAMES: [&str; 4] = [
    "frame.transform_propagation",
    "frame.visibility_propagation",
    "frame.check_visibility",
    "frame.check_light_visibility",
];
fn trace_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

fn timings_enabled() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if crate::frame_profile::enabled() {
        return true;
    }
    trace_enabled()
}
fn begin_post_update<const INDEX: usize>(mut trace: ResMut<PostUpdateCapture<INDEX>>) {
    trace.0 = span(POST_UPDATE_NAMES[INDEX], || {
        json!({
            "nested_in": "frame.main", "timing": "schedule_envelope",
        })
    });
}
fn end_post_update<const INDEX: usize>(mut trace: ResMut<PostUpdateCapture<INDEX>>) {
    trace.0.take();
}
fn register_post_update_boundaries(app: &mut App) {
    use bevy::camera::visibility::VisibilitySystems as V;
    use bevy::light::SimulationLightSystems as L;
    use bevy::transform::TransformSystems as T;
    app.init_resource::<PostUpdateCapture<0>>()
        .init_resource::<PostUpdateCapture<1>>()
        .init_resource::<PostUpdateCapture<2>>()
        .init_resource::<PostUpdateCapture<3>>();
    // End markers precede consumers already ordered after their measured set.
    // Do not order unrelated engine stages against one another for profiling.
    app.add_systems(
        PostUpdate,
        (
            begin_post_update::<0>.before(T::Propagate),
            end_post_update::<0>
                .after(T::Propagate)
                .before(V::VisibilityPropagate)
                .before(V::UpdateFrusta)
                .before(V::CalculateBounds)
                .before(L::UpdateBounds)
                .before(L::UpdateDirectionalLightCascades)
                .before(L::AssignLightsToClusters),
            begin_post_update::<1>
                .after(end_post_update::<0>)
                .before(V::VisibilityPropagate),
            end_post_update::<1>
                .after(V::VisibilityPropagate)
                .before(V::CheckVisibility),
            begin_post_update::<2>
                .after(end_post_update::<1>)
                .after(V::UpdateFrusta)
                .after(V::CalculateBounds)
                .before(V::CheckVisibility),
            end_post_update::<2>
                .after(V::CheckVisibility)
                .before(L::AssignLightsToClusters)
                .before(L::UpdateLightFrusta)
                .before(L::CheckLightVisibility)
                .before(V::MarkNewlyHiddenEntitiesInvisible),
            begin_post_update::<3>
                .after(end_post_update::<2>)
                .after(V::CalculateBounds)
                .after(L::UpdateLightFrusta)
                .before(L::CheckLightVisibility),
            end_post_update::<3>
                .after(L::CheckLightVisibility)
                .before(V::MarkNewlyHiddenEntitiesInvisible),
        )
            .run_if(timings_enabled),
    );
}

pub(crate) fn register(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    world_motion::register(app);
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var_os("CRYSTAL_LOADING_TRACE").is_some() && capture().lock().unwrap().is_none() {
        start();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::frame_profile::register(app);
        // Native capture is selected before startup. Keep the timing systems
        // and their schedule barriers out of ordinary games. Browser clients
        // can still start the waterfall interactively after startup.
        if !timings_enabled() {
            return;
        }
    }
    register_post_update_boundaries(app);
    app.init_resource::<MainCapture>();
    app.add_systems(First, |mut trace: ResMut<MainCapture>| {
        trace.0 = span("frame.main", || json!({}));
    });
    app.add_systems(Last, |mut trace: ResMut<MainCapture>| {
        trace.0.take();
    });
    app.add_systems(Last, |mut elapsed: Local<f64>, time: Res<Time<Real>>| {
        if time.elapsed_secs_f64() - *elapsed >= 1. {
            *elapsed = time.elapsed_secs_f64();
            flush_background();
        }
    });
    // Browser QA needs every submitted presentation state: bridge polling can
    // miss a one-frame 2D fallback. This bounded, opt-in trace is read-only.
    app.add_systems(Last, (|world: Option<Res<crystal_render_api::VisualWorldFrame>>,
        voxel: Option<Res<crate::VoxelViewStatus>>,
        battle: Option<Res<crystal_render_api::VisualBattleFrame>>,
        battle_view: Option<Res<crate::battle_view::BattleViewStatus>>,
        entry: Option<Res<crystal_render_api::VisualWorldEntryEffect>>| {
        drop(span("presentation.frame", || json!({
            "map": world.as_ref().map(|f| f.map_id.as_ref()),
            "grid_origin": world.as_ref().map(|f| f.grid_origin.to_array()),
            "world_center": world.as_ref().map(|f| f.center.to_array()),
            "terrain_revision": world.as_ref().map(|f| f.terrain_revision),
            "scene_held": voxel.as_ref().is_some_and(|s| s.scene_held),
            "progressive": voxel.as_ref().is_some_and(|s| s.progressive),
            "world_frame_active": world.as_ref().is_some_and(|f| f.active),
            "world_3d_active": voxel.as_ref().is_some_and(|s| s.active),
            "terrain_pending": voxel.as_ref().is_some_and(|s| s.terrain_pending),
            "connected_terrain": voxel.as_ref().is_some_and(|s| s.connected_terrain),
            "terrain_builds": voxel.as_ref().map(|s| s.terrain_builds),
            "terrain_map": voxel.as_ref().and_then(|s| s.terrain_map.as_deref()),
            "entry_fx_active": entry.as_ref().is_some_and(|e| e.active),
            "battle_frame_active": battle.as_ref().is_some_and(|f| f.active),
            "battle_preparing": battle.as_ref().is_some_and(|f| f.preparing),
            "battle_source_scene": battle.as_ref().is_some_and(|f| f.use_source_scene),
            "battle_3d_active": battle_view.as_ref().is_some_and(|s| s.active),
            "battle_prepared": battle_view.as_ref().is_some_and(|s| s.prepared),
            "battle_error": battle_view.as_ref().and_then(|s| s.last_error.as_deref()),
            "scenery_error": battle_view.as_ref().and_then(|s| s.map_scenery_fallback_reason),
            "battle_cues": battle.as_ref().map(|f| f.cues.iter().map(|c|
                format!("{:?}:{}:{:?}", c.kind, c.move_id, c.side)).collect::<Vec<_>>()),
        })));
    }).run_if(trace_enabled));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        // The engine graph uses weak ordering so independent stages may
        // overlap. Diagnostic envelopes need barriers, and must never install
        // those barriers in an ordinary untraced game. Runtime trace activation
        // still has the existing outer spans; opt in before app creation for
        // these finer graph boundaries.
        let detailed_graph = trace_enabled() && filter::full_graph();
        #[cfg(not(target_arch = "wasm32"))]
        let detailed_graph = detailed_graph || crate::frame_profile::waterfall::enabled();
        if detailed_graph {
            register_graph_boundaries(render);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if trace_enabled() && std::env::var("CRYSTAL_TRACE_PIPELINE_INVENTORY").as_deref() == Ok("1") {
            register_pipeline_inventory(render);
        }
        render.init_resource::<RenderCapture>();
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.sequence += 1;
                trace.frame = span("render.frame", || json!({"frame": trace.sequence}));
                trace.stage = span("render.prepare_assets", || json!({}));
            })
            .before(RenderSystems::PrepareAssets),
        );
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.stage = span("render.prepare_meshes", || json!({}));
            })
            .after(RenderSystems::PrepareAssets)
            .before(RenderSystems::PrepareMeshes),
        );
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.stage = span("render.prepare_views", || json!({}));
            })
            .after(RenderSystems::PrepareMeshes)
            .before(RenderSystems::CreateViews),
        );
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.stage = span("render.queue", || json!({}));
            })
            .after(RenderSystems::PrepareViews)
            .before(RenderSystems::Queue),
        );
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.stage = span("render.sort", || json!({}));
            })
            .after(RenderSystems::Queue)
            .before(RenderSystems::PhaseSort),
        );
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.stage = span("render.prepare_gpu", || json!({}));
            })
            .after(RenderSystems::PhaseSort)
            .before(RenderSystems::Prepare),
        );
        render.add_systems(
            Render,
            (move |mut trace: ResMut<RenderCapture>| {
                trace.stage.take();
                trace.stage = span("render.submit", || json!({}));
                // Bevy processes queued pipelines before entering RenderGraph.
                // This envelope also includes scheduling and other pre-graph work.
                if detailed_graph {
                    trace.submit_part = span("render.before_graph", || json!({}));
                }
            })
            .before(RenderSystems::Render)
            .after(RenderSystems::Prepare),
        );
        render.add_systems(
            Render,
            (|mut trace: ResMut<RenderCapture>| {
                trace.submit_part.take();
                trace.stage.take();
                trace.frame.take();
            })
            .after(RenderSystems::Render)
            .before(RenderSystems::Cleanup),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_boundaries_preserve_stock_schedule_order_and_close_spans() {
        #[derive(Resource, Default)]
        struct Witness(Vec<&'static str>);
        let mut app = bevy::app::SubApp::new();
        app.add_schedule(RenderGraph::base_schedule());
        register_graph_boundaries(&mut app);
        app.init_resource::<Witness>();
        app.add_systems(
            RenderGraph,
            (
                (|mut witness: ResMut<Witness>| witness.0.push("begin"))
                    .in_set(RenderGraphSystems::Begin),
                (|mut witness: ResMut<Witness>| witness.0.push("encode"))
                    .in_set(RenderGraphSystems::Render),
                (|mut witness: ResMut<Witness>| witness.0.push("submit"))
                    .in_set(RenderGraphSystems::Submit),
                (|mut witness: ResMut<Witness>| witness.0.push("finish"))
                    .in_set(RenderGraphSystems::Finish),
            ),
        );
        // Repeated schedules also catch unclosed spans crossing frame boundaries.
        for _ in 0..2 {
            app.world_mut().resource_mut::<Witness>().0.clear();
            app.world_mut().run_schedule(RenderGraph);
            assert_eq!(
                app.world().resource::<Witness>().0,
                ["begin", "encode", "submit", "finish"]
            );
            let capture = app.world().resource::<GraphCapture>();
            assert!(capture.frame.is_none() && capture.stage.is_none());
        }
    }
    #[test]
    fn post_update_boundaries_preserve_engine_dependencies_and_close_nested_spans() {
        use bevy::camera::visibility::VisibilitySystems as V;
        use bevy::light::SimulationLightSystems as L;
        use bevy::transform::TransformSystems as T;
        #[derive(Resource, Default)]
        struct Witness(Vec<&'static str>);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin))
            .init_resource::<Witness>();
        register_post_update_boundaries(&mut app);
        // Reproduce the installed engine prerequisites, plus the production
        // fade->asset->bounds path, without starting a GPU or window.
        app.configure_sets(
            PostUpdate,
            (
                (V::UpdateFrusta, V::VisibilityPropagate)
                    .after(T::Propagate)
                    .before(V::CheckVisibility),
                V::CalculateBounds
                    .after(T::Propagate)
                    .after(bevy::asset::AssetEventSystems)
                    .before(V::CheckVisibility),
                V::MarkNewlyHiddenEntitiesInvisible
                    .after(V::CheckVisibility)
                    .after(L::CheckLightVisibility),
                L::UpdateBounds.after(T::Propagate).before(V::UpdateFrusta),
                L::AssignLightsToClusters
                    .after(T::Propagate)
                    .after(V::CheckVisibility),
                L::UpdateDirectionalLightCascades.after(T::Propagate),
                L::UpdateLightFrusta
                    .after(L::AssignLightsToClusters)
                    .after(L::UpdateDirectionalLightCascades)
                    .after(V::CheckVisibility),
                L::CheckLightVisibility
                    .after(V::CalculateBounds)
                    .after(T::Propagate)
                    .after(L::UpdateLightFrusta)
                    .after(V::CheckVisibility),
            ),
        );
        app.add_systems(
            PostUpdate,
            (
                (|capture: Res<PostUpdateCapture<1>>, mut witness: ResMut<Witness>| {
                    assert_eq!(capture.0.is_some(), trace_enabled());
                    witness.0.push("visibility_propagation");
                })
                .in_set(V::VisibilityPropagate),
                (|capture: Res<PostUpdateCapture<2>>, mut witness: ResMut<Witness>| {
                    assert_eq!(capture.0.is_some(), trace_enabled());
                    witness.0.push("visibility");
                })
                .in_set(V::CheckVisibility),
                (|capture: Res<PostUpdateCapture<3>>, mut witness: ResMut<Witness>| {
                    assert_eq!(capture.0.is_some(), trace_enabled());
                    witness.0.push("lights");
                })
                .in_set(L::CheckLightVisibility),
                (|| {})
                    .after(T::Propagate)
                    .before(bevy::asset::AssetEventSystems)
                    .before(V::VisibilityPropagate),
                (|| {}).after(L::CheckLightVisibility),
            ),
        );
        let root = app
            .world_mut()
            .spawn(Transform::from_xyz(17., 3., -8.))
            .id();
        let child = app.world_mut().spawn(Transform::from_xyz(2., 1., 5.)).id();
        app.world_mut().entity_mut(root).add_child(child);
        app.update();
        assert_eq!(
            app.world()
                .get::<GlobalTransform>(child)
                .unwrap()
                .translation(),
            Vec3::new(19., 4., -3.)
        );
        assert_eq!(
            app.world().resource::<Witness>().0,
            ["visibility_propagation", "visibility", "lights"]
        );
        assert!(app.world().resource::<PostUpdateCapture<0>>().0.is_none());
        assert!(app.world().resource::<PostUpdateCapture<1>>().0.is_none());
        assert!(app.world().resource::<PostUpdateCapture<2>>().0.is_none());
        assert!(app.world().resource::<PostUpdateCapture<3>>().0.is_none());
    }

    #[test]
    fn typed_snapshot_keeps_chrome_fields_arguments_and_drop_count() {
        let event = Arc::new(TraceEvent {
            name: "region.build_source",
            cat: "geothite",
            ph: "X",
            pid: 1,
            tid: 3,
            ts: 123.25,
            dur: 456.75,
            args: json!({"map":"NewBarkTown", "nested":{"trees":1303}}),
            in_progress: false,
        });
        let expected = json!({"traceEvents":[{"name":"region.build_source", "cat":"geothite",
            "ph":"X", "pid":1, "tid":3, "ts":123.25, "dur":456.75,
            "args":{"map":"NewBarkTown", "nested":{"trees":1303}}}],
            "droppedEvents":7, "displayTimeUnit":"ms"});
        for _ in 0..2 {
            let encoded: Value =
                serde_json::from_str(&encode_snapshot(&[event.clone()], 7)).unwrap();
            assert_eq!(encoded, expected);
            assert_eq!(
                Arc::strong_count(&event),
                1,
                "snapshot must not retain event ownership"
            );
        }
        let empty: Value = serde_json::from_str(&encode_snapshot(&[], 0)).unwrap();
        assert_eq!(
            empty,
            json!({"traceEvents":[],"droppedEvents":0,"displayTimeUnit":"ms"})
        );
    }
    #[test]
    fn snapshot_exposes_unfinished_stage_and_completion_replaces_it() {
        let event = Arc::new(TraceEvent {
            name: "region.prepare_render_meshes",
            cat: "geothite",
            ph: "X",
            pid: 1,
            tid: 3,
            ts: 0.,
            dur: 0.,
            args: json!({"map":"AzaleaTown"}),
            in_progress: false,
        });
        let mut capture = Capture {
            origin: Instant::now(),
            events: VecDeque::new(),
            active: vec![event.clone()],
            dropped: 0,
        };
        let events = capture.snapshot_events();
        assert_eq!(events.len(), 1);
        assert!(events[0].in_progress);
        assert!(events[0].dur >= 0.);
        assert_eq!(events[0].args["map"], "AzaleaTown");
        capture.complete(event, 1200.);
        let events = capture.snapshot_events();
        assert_eq!(
            events.len(),
            1,
            "complete and active events must not duplicate a stage"
        );
        assert!(!events[0].in_progress);
        assert_eq!(events[0].dur, 1200.);
        assert!(capture.active.is_empty());
    }
}
