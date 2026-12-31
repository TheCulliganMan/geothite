//! One native mesh admission ledger for the visible, connection and door queues.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::prelude::{App, First, IntoScheduleConfigs, Res, ResMut, Resource};
use bevy::render::renderer::{RenderGraph, RenderGraphSystems, RenderQueue};
use bevy::render::{Extract, ExtractSchedule, RenderApp};

use super::terrain_upload::BYTES_PER_FRAME;

const CPU_TIME: Duration = Duration::from_micros(450);
const MAX_IN_FLIGHT: usize = 3;

#[derive(Default)]
struct Ledger {
    bytes: usize,
    cpu: Duration,
}

#[derive(Clone, Default, Resource)]
pub(super) struct Budget {
    ledger: Arc<Mutex<Ledger>>,
    in_flight: Arc<AtomicUsize>,
    staged: Arc<std::sync::atomic::AtomicBool>,
}

impl Budget {
    pub(super) fn install(app: &mut App) -> Self {
        let budget = Self::default();
        app.insert_resource(budget.clone())
            .add_systems(First, reset);
        app.sub_app_mut(RenderApp)
            .insert_resource(budget.clone())
            .init_resource::<Batch>()
            .add_systems(ExtractSchedule, extract)
            .add_systems(
                RenderGraph,
                submitted
                    .after(RenderGraphSystems::Submit)
                    .before(RenderGraphSystems::Finish),
            );
        budget
    }

    pub(super) fn admit(&self, size: usize) -> bool {
        if self.in_flight.load(Ordering::Acquire) >= MAX_IN_FLIGHT {
            return false;
        }
        let mut ledger = self.ledger.lock().expect("terrain budget lock");
        if ledger.bytes != 0
            && (ledger.bytes.saturating_add(size) > BYTES_PER_FRAME || ledger.cpu >= CPU_TIME)
        {
            return false;
        }
        ledger.bytes += size;
        self.staged.store(true, Ordering::Release);
        true
    }

    pub(super) fn charge(&self, start: Instant) {
        self.ledger.lock().expect("terrain budget lock").cpu += start.elapsed();
    }
}

fn reset(budget: Res<Budget>) {
    let previous = std::mem::take(&mut *budget.ledger.lock().expect("terrain budget lock"));
    if previous.bytes != 0 {
        drop(crate::loading_trace::span("region.mesh_budget", || {
            serde_json::json!({"bytes": previous.bytes, "cpu_us":previous.cpu.as_micros(),
                "outstanding":budget.in_flight.load(Ordering::Acquire)})
        }));
    }
}

#[derive(Resource, Default)]
struct Batch(bool);

// Snapshot the corresponding main-world publication before the pipelined
// app can begin publishing the following frame.
fn extract(budget: Extract<Res<Budget>>, mut batch: ResMut<Batch>) {
    batch.0 = budget.staged.swap(false, Ordering::AcqRel);
}

fn submitted(budget: Res<Budget>, mut batch: ResMut<Batch>, queue: Res<RenderQueue>) {
    if std::mem::take(&mut batch.0) {
        let in_flight = budget.in_flight.clone();
        in_flight.fetch_add(1, Ordering::AcqRel);
        queue.on_submitted_work_done(move || {
            in_flight.fetch_sub(1, Ordering::AcqRel);
        });
    }
}
