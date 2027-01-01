//! Allocation traffic across native game threads between render markers.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static COUNT: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static FREES: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
static FREED: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static IGNORE: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn ignore_thread() {
    IGNORE.set(true);
}

pub(super) fn start() {
    let _ = take();
    COUNT.store(std::env::var("GEOTHITE_FRAME_ALLOCATIONS").as_deref() == Ok("1"), Ordering::Relaxed);
}

pub(super) fn stop() {
    COUNT.store(false, Ordering::Relaxed);
}

/// Record a successful native allocation or release without allocating.
/// Pass the new and old requested sizes for reallocations, zero for an absent side.
#[inline]
pub fn record(allocated: usize, freed: usize) {
    if !COUNT.load(Ordering::Relaxed) || IGNORE.try_with(Cell::get).unwrap_or(true) {
        return;
    }
    if allocated != 0 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(allocated as u64, Ordering::Relaxed);
    }
    if freed != 0 {
        FREES.fetch_add(1, Ordering::Relaxed);
        FREED.fetch_add(freed as u64, Ordering::Relaxed);
    }
}

#[derive(serde::Serialize)]
pub(super) struct Sample {
    allocations: u64,
    allocated_bytes: u64,
    frees: u64,
    freed_bytes: u64,
}

fn take() -> Sample {
    Sample {
        allocations: ALLOCS.swap(0, Ordering::Relaxed),
        allocated_bytes: BYTES.swap(0, Ordering::Relaxed),
        frees: FREES.swap(0, Ordering::Relaxed),
        freed_bytes: FREED.swap(0, Ordering::Relaxed),
    }
}

pub(super) fn sample() -> Option<Sample> {
    COUNT.load(Ordering::Relaxed).then(take)
}
