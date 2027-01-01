//! Preserve the platform allocator. Frame traffic and startup counters are independent.
use std::alloc::{GlobalAlloc, Layout};
#[cfg(not(target_os = "windows"))]
use std::alloc::System as Backend;
#[cfg(target_os = "windows")]
use mimalloc::MiMalloc as Backend;
#[cfg(feature = "performance-audit")]
use std::cell::Cell;

#[cfg(feature = "performance-audit")]
#[derive(Clone, Copy, Default)]
struct Counts {
    allocations: u64,
    frees: u64,
    bytes: u64,
    freed: u64,
}

#[cfg(feature = "performance-audit")]
thread_local! {
    static MAIN: Cell<Option<Counts>> = const { Cell::new(None) };
}

#[cfg(feature = "performance-audit")]
pub(super) fn begin() {
    MAIN.set(Some(Counts::default()));
}

#[cfg(feature = "performance-audit")]
pub(super) fn finish() {
    if let Some(c) = MAIN.take() {
        drop(crystal_voxel_view::loading_trace::span(
            "startup.entry_thread_total",
            || {
                serde_json::json!({"allocations": c.allocations, "frees": c.frees,
                "allocated_bytes": c.bytes, "freed_bytes": c.freed})
            },
        ));
    }
}

struct Counter;

#[global_allocator]
static ALLOCATOR: Counter = Counter;

// SAFETY: Forward the original layouts and pointers to the native allocator. The counters
// use only constant-initialized, destructor-free TLS and never allocate.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Preserve the native backend's zero-filled allocation path.
        let ptr = unsafe { Backend.alloc_zeroed(layout) };
        if !ptr.is_null() {
            crystal_voxel_view::record_frame_allocation(layout.size(), 0);
            #[cfg(feature = "performance-audit")]
            if let Some(mut c) = MAIN.get() {
                c.allocations += 1;
                c.bytes += layout.size() as u64;
                MAIN.set(Some(c));
            }
        }
        ptr
    }

    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller supplies a valid nonzero layout.
        let ptr = unsafe { Backend.alloc(layout) };
        if !ptr.is_null() {
            crystal_voxel_view::record_frame_allocation(layout.size(), 0);
            #[cfg(feature = "performance-audit")]
            if let Some(mut c) = MAIN.get() {
                c.allocations += 1;
                c.bytes += layout.size() as u64;
                MAIN.set(Some(c));
            }
        }
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: Forward the original backend allocation and caller's valid new size.
        let result = unsafe { Backend.realloc(ptr, layout, size) };
        if !result.is_null() {
            crystal_voxel_view::record_frame_allocation(size, layout.size());
            #[cfg(feature = "performance-audit")]
            if let Some(mut c) = MAIN.get() {
                c.allocations += 1;
                c.frees += 1;
                c.bytes += size as u64;
                c.freed += layout.size() as u64;
                MAIN.set(Some(c));
            }
        }
        result
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: All allocations originate from this backend with this layout.
        unsafe { Backend.dealloc(ptr, layout) };
        crystal_voxel_view::record_frame_allocation(0, layout.size());
        #[cfg(feature = "performance-audit")]
        if let Some(mut c) = MAIN.get() {
            c.frees += 1;
            c.freed += layout.size() as u64;
            MAIN.set(Some(c));
        }
    }
}
