//! Streaming native Trace Event output. Keep high-volume spans off the frame
//! summary channel. All events use the same monotonic origin as the JSONL.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, RwLock};
use std::thread::{self, JoinHandle};

use bevy::platform::time::Instant;
use serde::Serialize;
use serde_json::{Value, json};

use super::Frame;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static OUTPUT: RwLock<Option<SyncSender<Event>>> = RwLock::new(None);
static DROPPED: AtomicU64 = AtomicU64::new(0);
static NEXT_THREAD: AtomicU32 = AtomicU32::new(100);

const FRAMES: u32 = 1;
const MAIN: u32 = 2;
const EXTRACT: u32 = 3;
const RENDER: u32 = 4;
const GRAPH: u32 = 5;
const QUEUE: u32 = 6;
const READBACK: u32 = 7;
const TRANSFORM: u32 = 8;
const PROPAGATE: u32 = 9;
const VISIBILITY: u32 = 10;
const LIGHTS: u32 = 11;
const DEPENDENCIES: u32 = 12;
const WAIT_NAMES: [&str; 8] = [
    "Field held", "Terrain pending", "Battle models", "Trainers",
    "Battle terrain", "Camera", "Meshes", "Stage",
];

thread_local! {
    static WORKER: (u32, Arc<str>) = (
        NEXT_THREAD.fetch_add(1, Ordering::Relaxed),
        Arc::from(thread::current().name().unwrap_or("Worker")),
    );
}

#[inline]
pub(crate) fn enabled() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub(super) fn dropped() -> u64 {
    DROPPED.load(Ordering::Relaxed)
}

fn send(event: Event) {
    if let Ok(output) = OUTPUT.try_read()
        && output.as_ref().is_some_and(|tx| tx.try_send(event).is_ok())
    {
        return;
    }
    DROPPED.fetch_add(1, Ordering::Relaxed);
}

// A schedule envelope can open and close on different threads. Give those
// envelopes logical lanes. Ordinary CPU intervals retain their starting thread.
pub(crate) struct Stamp {
    name: &'static str,
    lane: u32,
    thread: Option<Arc<str>>,
}

impl Stamp {
    pub(crate) fn begin(name: &'static str) -> Option<Self> {
        if !enabled() {
            return None;
        }
        let lane = match name {
            "frame.main" => MAIN,
            "frame.transform_propagation" => TRANSFORM,
            "frame.visibility_propagation" => PROPAGATE,
            "frame.check_visibility" => VISIBILITY,
            "frame.check_light_visibility" => LIGHTS,
            "render.frame" | "render.prepare_assets" | "render.prepare_meshes"
            | "render.prepare_views" | "render.queue" | "render.sort"
            | "render.prepare_gpu" | "render.submit" => RENDER,
            "render.before_graph" | "render.after_graph" => GRAPH,
            s if s.starts_with("render.graph") => GRAPH,
            _ => return Some(WORKER.with(|(id, thread)| Self {
                name, lane: *id, thread: Some(thread.clone()),
            })),
        };
        Some(Self { name, lane, thread: None })
    }

    pub(crate) fn finish(self, start: Instant, end: Instant, args: Option<&Value>) {
        send(Event::Span {
            track: self, start, end, args: args.filter(|a| !a.is_null()).cloned(),
            dynamic_name: None,
        });
    }
}

#[cfg(feature = "operation-trace")]
pub(super) fn system(name: &Arc<str>, commands: bool, start: Instant, end: Instant) {
    let category = if commands { "commands" } else { "system" };
    if let Some(track) = Stamp::begin(category) {
        send(Event::Span { track, start, end, args: None, dynamic_name: Some(name.clone()) });
    }
}

enum Event {
    Span {
        track: Stamp,
        start: Instant,
        end: Instant,
        args: Option<Value>,
        dynamic_name: Option<Arc<str>>,
    },
    Latency {
        name: &'static str,
        start: Instant,
        end: Instant,
        detail: Value,
        consumer: u32,
    },
    Frame {
        id: u32, map: Arc<str>, scene: &'static str, start: Option<Instant>,
        extracted: Instant, end: Instant, pending: super::super::battle_view::EntryWaits,
        held: bool, pipelines: usize, staged: usize,
        encounter: Option<u64>, models_pending: bool, terrain_pending: bool,
        battle_models_pending: bool, battle_pending: bool,
        destination: Option<Arc<str>>, lead: f32, estimate_ms: Option<f32>,
        hits: u64, promotions: u64, mesh_bytes: u64,
    },
    Queue { id: u32, start: Instant, end: Instant },
    Passes { id: u32, when: Instant, cpu: super::BTreeMap<String, f64>, gpu: super::BTreeMap<String, f64> },
}

pub(super) fn latency(name: &'static str, start: Instant, end: Instant, detail: &Value) {
    if enabled() {
        send(Event::Latency {
            name, start, end, detail: detail.clone(),
            consumer: WORKER.with(|(id, _)| *id),
        });
    }
}

pub(super) fn frame(sample: &Frame, start: Option<Instant>, end: Instant) {
    if !enabled() {
        return;
    }
    let update = &sample.update;
    send(Event::Frame {
        id: update.id, map: update.map.clone(), scene: update.scene, start,
        extracted: update.extracted, end, pending: update.battle_waits, held: update.field_held,
        pipelines: sample.pipelines_waiting, staged: update.uploads.bytes,
        encounter: update.encounter, models_pending: update.models_pending,
        battle_models_pending: update.battle_models_pending, battle_pending: update.battle_pending,
        terrain_pending: update.terrain_pending, destination: update.destination.clone(),
        lead: update.stream_lead, estimate_ms: update.stream_estimate_ms,
        hits: update.preload_hits, promotions: update.stream_promotions,
        mesh_bytes: sample.mesh_buffer_bytes,
    });
}

pub(super) fn queue(id: u32, start: Instant, end: Instant) {
    if enabled() {
        send(Event::Queue { id, start, end });
    }
}

pub(super) fn passes(id: u32, cpu: &super::BTreeMap<String, f64>, gpu: &super::BTreeMap<String, f64>) {
    if enabled() {
        send(Event::Passes { id, when: Instant::now(), cpu: cpu.clone(), gpu: gpu.clone() });
    }
}

pub(super) struct Writer(JoinHandle<()>);

impl Writer {
    pub(super) fn open(profile: &Path, origin: Instant, threshold: f64) -> Option<Self> {
        if std::env::var("GEOTHITE_WATERFALL").as_deref() != Ok("1") {
            return None;
        }
        let mut path = profile.as_os_str().to_owned();
        path.push(".trace.json");
        let (tx, rx) = mpsc::sync_channel(16_384);
        let writer = File::create_new(&path).and_then(|file| {
            thread::Builder::new().name("frame-waterfall".into()).spawn(move || {
                super::allocations::ignore_thread();
                if let Err(error) = write_events(file, rx, origin, threshold) {
                    ACTIVE.store(false, Ordering::Relaxed);
                    bevy::log::warn!("Frame waterfall stopped: {error}");
                }
            })
        });
        let Ok(writer) = writer else {
            bevy::log::warn!("Cannot open waterfall {path:?}: {:?}", writer.err());
            return None;
        };
        DROPPED.store(0, Ordering::Relaxed);
        *OUTPUT.write().unwrap_or_else(|e| e.into_inner()) = Some(tx);
        ACTIVE.store(true, Ordering::Relaxed);
        Some(Self(writer))
    }

    pub(super) fn close(self) {
        ACTIVE.store(false, Ordering::Relaxed);
        OUTPUT.write().unwrap_or_else(|e| e.into_inner()).take();
        let _ = self.0.join();
    }
}

#[derive(Serialize)]
struct Slice<'a> {
    ph: &'static str,
    pid: u32,
    tid: u32,
    cat: &'static str,
    name: &'a str,
    ts: f64,
    dur: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    args: Option<&'a Value>,
}

fn write_events(file: impl Write, rx: Receiver<Event>, origin: Instant, threshold: f64) -> io::Result<()> {
    let mut out = BufWriter::with_capacity(256 * 1024, file);
    let us = |time: Instant| time.saturating_duration_since(origin).as_secs_f64() * 1e6;
    let mut threads = std::collections::HashSet::new();
    let mut waits: Vec<Instant> = Vec::new();
    write!(out, "{{\"traceEvents\":[")?;
    let mut label = |tid, name: &str| -> io::Result<()> {
        let row = json!({"ph":"M","pid":1,"tid":tid,"name":"thread_name","args":{"name":name}});
        writeln!(out, "{row},")
    };
    for (id, name) in [
        (FRAMES, "Render intervals"), (MAIN, "Main schedule"), (EXTRACT, "Extraction to cleanup"),
        (RENDER, "Render schedule"), (GRAPH, "Graph encoding"), (QUEUE, "Submission callbacks"),
        (READBACK, "Pass readback"), (TRANSFORM, "Transforms"),
        (PROPAGATE, "Visibility propagation"), (VISIBILITY, "Visibility checks"),
        (LIGHTS, "Light visibility"),
    ] {
        label(id, name)?;
    }
    for (index, name) in WAIT_NAMES.iter().enumerate() {
        label(DEPENDENCIES + index as u32, name)?;
    }
    let mut last_flush = Instant::now();
    for event in rx {
        let mut emit = |tid, cat, name: &str, start, end, args: Option<&Value>| -> io::Result<()> {
            let ts = us(start);
            let slice = Slice { ph: "X", pid: 1, tid, cat, name, ts, dur: (us(end) - ts).max(0.), args };
            serde_json::to_writer(&mut out, &slice)?;
            writeln!(out, ",")
        };
        match event {
            Event::Span { track, start, end, args, dynamic_name } => {
                let cat = if dynamic_name.is_some() { track.name } else { "geothite" };
                let name = dynamic_name.as_deref().unwrap_or(track.name);
                emit(track.lane, cat, name, start, end, args.as_ref())?;
                if let Some(thread) = track.thread && threads.insert(track.lane) {
                    let label = json!({"ph":"M","pid":1,"tid":track.lane,"name":"thread_name",
                        "args":{"name":format!("{} · {}",thread,track.lane)}});
                    writeln!(out, "{label},")?;
                }
            }
            Event::Latency { name, start, end, mut detail, consumer } => {
                // Dispatch and residency waits overlap real execution. Place
                // them on independent tracks instead of charging a CPU thread.
                let lane = waits.iter().position(|&t| t <= start).unwrap_or(waits.len());
                let tid = 1_000_000 + lane as u32;
                detail["consumer_tid"] = json!(consumer);
                emit(tid, "latency", name, start, end, Some(&detail))?;
                if lane == waits.len() {
                    waits.push(end);
                    let label = json!({"ph":"M","pid":1,"tid":tid,"name":"thread_name",
                        "args":{"name":format!("Outstanding work {}",lane + 1)}});
                    writeln!(out, "{label},")?;
                } else {
                    waits[lane] = end;
                }
            }
            Event::Frame {
                id, map, scene, start, extracted, end, pending, held, pipelines, staged,
                encounter, models_pending, terrain_pending, battle_models_pending, battle_pending,
                destination, lead, estimate_ms,
                hits, promotions, mesh_bytes,
            } => {
                let args = json!({"id":id, "map":map.as_ref(), "scene":scene,
                    "battle_waits":pending, "held":held, "pipelines":pipelines,
                    "terrain_bytes":staged, "encounter":encounter, "models_pending":models_pending,
                    "terrain_pending":terrain_pending, "destination":destination.as_deref(),
                    "battle_pending":battle_pending, "battle_models_pending":battle_models_pending,
                    "lead_cells":lead, "preparation_estimate_ms":estimate_ms,
                    "preload_hits":hits, "stream_promotions":promotions});
                if let Some(start) = start {
                    let stall = us(end) - us(start) >= threshold * 1000.;
                    emit(FRAMES, "pacing", if stall { "Stall" } else { scene }, start, end, Some(&args))?;
                    // These are independent frame observations. Several can
                    // overlap, even on frames that meet the display budget.
                    let flags = [
                        held, terrain_pending, battle_models_pending, pending.trainers,
                        pending.terrain, pending.camera, pending.meshes, pending.stage,
                    ];
                    for (index, waiting) in flags.into_iter().enumerate() {
                        if waiting {
                            emit(DEPENDENCIES + index as u32, "dependency", WAIT_NAMES[index],
                                start, end, Some(&json!({"id":id,"encounter":encounter})))?;
                        }
                    }
                }
                emit(EXTRACT, "pacing", "Extract to cleanup", extracted, end, Some(&args))?;
                let counters = json!({"ph":"C","pid":1,"tid":FRAMES,"ts":us(end),
                    "name":"Renderer","args":{"pipelines_waiting":pipelines,
                    "terrain_upload_bytes":staged,"mesh_buffer_bytes":mesh_bytes}});
                writeln!(out, "{counters},")?;
            }
            Event::Queue { id, start, end } => {
                emit(QUEUE, "latency", "Queue callback", start, end, Some(&json!({"id":id})))?;
            }
            Event::Passes { id, when, cpu, gpu } => {
                let row = json!({"ph":"i","s":"t","pid":1,"tid":READBACK,"ts":us(when),
                    "name":"Pass readback","args":{"id":id,"cpu_ms":cpu,"gpu_ms":gpu}});
                writeln!(out, "{row},")?;
            }
        }
        if last_flush.elapsed().as_secs() >= 1 {
            out.flush()?;
            last_flush = Instant::now();
        }
    }
    let end = json!({"ph":"i","s":"g","pid":1,"tid":FRAMES,"ts":us(Instant::now()),
        "name":"Capture closed","args":{"dropped_events":dropped()}});
    writeln!(out, "{end}]}}")?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn overlapping_waits_keep_their_original_times_and_separate_tracks() {
        let origin = Instant::now();
        let (tx, rx) = mpsc::sync_channel(2);
        for (start, end) in [(2, 4), (1, 5)] {
            tx.send(Event::Latency {
                name: "region.worker_wait",
                start: origin + Duration::from_millis(start),
                end: origin + Duration::from_millis(end),
                detail: json!({"map":"river\"bank"}),
                consumer: 103,
            }).expect("send trace interval");
        }
        drop(tx);
        let mut bytes = Vec::new();
        write_events(&mut bytes, rx, origin, 25.).expect("write trace");
        let trace: Value = serde_json::from_slice(&bytes).expect("closed trace");
        let events = trace["traceEvents"].as_array().expect("event sequence");
        let slices: Vec<_> = events.iter().filter(|event| event["ph"] == "X").collect();
        assert_ne!(slices[0]["tid"], slices[1]["tid"]);
        assert_eq!(slices[1]["ts"], 1000.0);
        assert_eq!(slices[1]["dur"], 4000.0);
        assert_eq!(slices[1]["args"]["map"], "river\"bank");
        assert_eq!(events.last().expect("final event")["name"], "Capture closed");
    }
}
