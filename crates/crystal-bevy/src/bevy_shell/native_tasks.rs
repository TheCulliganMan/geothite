//! Native preparation uses CPU workers rather than reserving a quarter of the
//! machine for the small amount of asynchronous filesystem work in this game.
use bevy::app::{TaskPoolOptions, TaskPoolPlugin};
use bevy::tasks::{AsyncComputeTaskPool, ComputeTaskPool, TaskPoolBuilder};

// Native map-to-battle preparation traverses deep renderer/runtime data on
// worker threads. The Windows default Rust thread stack is inadequate for
// genuine trainer entry in debug/native preview builds. Reserve more virtual
// stack without changing the game's worker count or eager physical memory.
const NATIVE_SCENE_WORKER_STACK_BYTES: usize = if cfg!(target_pointer_width = "64") {
    32 * 1024 * 1024
} else {
    8 * 1024 * 1024
};

fn scene_worker_pool(name: &str, workers: usize) -> bevy::tasks::TaskPool {
    TaskPoolBuilder::new()
        .num_threads(workers)
        .thread_name(name.to_string())
        .stack_size(NATIVE_SCENE_WORKER_STACK_BYTES)
        .build()
}

pub(super) fn plugin() -> TaskPoolPlugin {
    let task_pool_options = options(bevy::tasks::available_parallelism());
    // TaskPoolPlugin uses get_or_init internally. Install the exact same
    // half-async/half-compute assignment first with explicit stack sizes,
    // rather than relying on a process-global RUST_MIN_STACK environment.
    AsyncComputeTaskPool::get_or_init(|| {
        scene_worker_pool(
            "Async Compute Task Pool",
            task_pool_options.async_compute.min_threads,
        )
    });
    ComputeTaskPool::get_or_init(|| {
        scene_worker_pool("Compute Task Pool", task_pool_options.compute.min_threads)
    });
    TaskPoolPlugin { task_pool_options }
}

fn options(available: usize) -> TaskPoolOptions {
    let available = available.max(1);
    let asynchronous = (available / 2).max(1);
    let compute = available.saturating_sub(asynchronous + 1).max(1);
    let mut options = TaskPoolOptions::with_num_threads(available);
    options.io.min_threads = 1;
    options.io.max_threads = 1;
    options.async_compute.min_threads = asynchronous;
    options.async_compute.max_threads = asynchronous;
    options.compute.min_threads = compute;
    options.compute.max_threads = compute;
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_scene_worker_stack_is_explicit_without_changing_worker_assignment() {
        assert!(NATIVE_SCENE_WORKER_STACK_BYTES >= 8 * 1024 * 1024);
        if cfg!(target_pointer_width = "64") {
            assert_eq!(NATIVE_SCENE_WORKER_STACK_BYTES, 32 * 1024 * 1024);
        }
        let policy = options(32);
        assert_eq!(policy.async_compute.min_threads, 16);
        assert_eq!(policy.compute.min_threads, 15);
        assert_eq!(policy.io.min_threads, 1);
    }

    #[test]
    fn native_preparation_scales_without_taking_frame_compute_workers_on_ten_cores() {
        let options = options(10);
        assert_eq!(options.io.min_threads, 1);
        assert_eq!(options.async_compute.min_threads, 5);
        assert_eq!(options.compute.min_threads, 4);
    }

    #[test]
    fn pool_assignments_are_nonzero_and_bounded_by_available_cpu_capacity() {
        for available in [0, 1, 2, 3, 4, 8, 10, 16, 32, 64, 128] {
            let options = options(available);
            let pools = [&options.io, &options.async_compute, &options.compute];
            for pool in pools {
                assert!(pool.min_threads >= 1);
                assert_eq!(pool.min_threads, pool.max_threads);
            }
            // Bevy requires all three pools, including on one/two-core hosts.
            let total = pools.iter().map(|pool| pool.min_threads).sum::<usize>();
            assert_eq!(total, available.max(3));
        }
    }
}
