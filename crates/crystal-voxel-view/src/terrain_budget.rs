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
const MAX_BATCHES: usize = 48;

#[derive(Default, serde::Serialize)]
pub(super) struct Snapshot {
    pub bytes: usize,
    largest_bytes: usize,
    batches: usize,
    reused: usize,
    deferred: usize,
    in_flight: usize,
    cpu_us: u128,
}

#[derive(Default)]
struct Ledger {
    bytes: usize,
    cpu: Duration,
    largest: usize,
    batches: usize,
    reused: usize,
    deferred: usize,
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

    pub(super) fn admit(&self, size: usize, speculative: bool) -> bool {
        let pending = self.in_flight.load(Ordering::Acquire);
        // Back off before the hard gate. Keep a path for one oversized
        // spatial draw, and bound tiny batches that cost little to insert
        // but incur individual extraction, allocation and command overhead.
        let limit = if pending >= 2 { BYTES_PER_FRAME / 2 } else { BYTES_PER_FRAME };
        // A destination can run before a live rebase. Leave at least half
        // the admission window for the field, even with many tiny prop draws.
        let (limit, batches, cpu) = if speculative {
            (limit / 2, MAX_BATCHES / 2, CPU_TIME / 2)
        } else {
            (limit, MAX_BATCHES, CPU_TIME)
        };
        let mut ledger = self.ledger.lock().expect("terrain budget lock");
        if pending >= MAX_IN_FLIGHT || ledger.batches >= batches
            || (ledger.batches != 0
                && (ledger.bytes.saturating_add(size) > limit || ledger.cpu >= cpu))
        {
            ledger.deferred += 1;
            return false;
        }
        ledger.batches += 1;
        ledger.largest = ledger.largest.max(size);
        ledger.bytes += size;
        self.staged.store(true, Ordering::Release);
        true
    }

    pub(super) fn charge(&self, start: Instant) {
        self.ledger.lock().expect("terrain budget lock").cpu += start.elapsed();
    }

    pub(super) fn reused(&self) {
        self.ledger.lock().expect("terrain budget lock").reused += 1;
    }

    pub(super) fn snapshot(&self) -> Snapshot {
        let ledger = self.ledger.lock().expect("terrain budget lock");
        Snapshot {
            bytes: ledger.bytes,
            largest_bytes: ledger.largest,
            batches: ledger.batches,
            reused: ledger.reused,
            deferred: ledger.deferred,
            in_flight: self.in_flight.load(Ordering::Acquire),
            cpu_us: ledger.cpu.as_micros(),
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_budget_limits_small_draws_and_keeps_oversized_progress() {
        let budget = Budget::default();
        for _ in 0..MAX_BATCHES {
            assert!(budget.admit(2, false));
        }
        assert!(!budget.clone().admit(2, false));
        let budget = Budget::default();
        budget.in_flight.store(2, Ordering::Relaxed);
        assert!(budget.admit(BYTES_PER_FRAME / 2, false));
        assert!(!budget.admit(1, false));
        let budget = Budget::default();
        assert!(budget.admit(BYTES_PER_FRAME + 1, false));
        assert!(!budget.admit(1, false));
    }

    #[test]
    fn neighboring_uploads_leave_room_for_the_visible_field() {
        let budget = Budget::default();
        assert!(budget.admit(BYTES_PER_FRAME / 2, true));
        assert!(!budget.admit(1, true));
        assert!(budget.admit(BYTES_PER_FRAME / 2, false));
    }
}
