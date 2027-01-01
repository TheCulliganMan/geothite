//! Native jobs on the critical path from a confirmed encounter to reveal.

use std::sync::OnceLock;

use bevy::platform::time::Instant;
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, TaskPoolBuilder};

use crate::frame_profile;

/// Shared by the host's loading jobs and the renderer's camera and mesh jobs.
/// Leave predictive work on the ordinary pool so it cannot fill this queue.
#[derive(Clone, Copy)]
pub struct BattleWorkers(&'static TaskPool);

impl BattleWorkers {
    /// Returns None before Bevy initializes its task pools. Small pools share
    /// the existing workers. Larger ones get two workers independent of scenery.
    pub fn get() -> Option<Self> {
        static WORKERS: OnceLock<TaskPool> = OnceLock::new();
        let background = AsyncComputeTaskPool::try_get()?;
        if background.thread_num() < 4 {
            return Some(Self(background));
        }
        Some(Self(WORKERS.get_or_init(|| {
            TaskPoolBuilder::new()
                .thread_name("Battle preparation".to_owned())
                .num_threads(2)
                .stack_size(32 * 1024 * 1024)
                .build()
        })))
    }

    /// Maximum number of simultaneous lineup jobs.
    pub fn lineup_parallelism(self) -> usize {
        self.0.thread_num().clamp(1, 2)
    }

    /// Schedules confirmed encounter work and times dispatch separately from
    /// execution. A task canceled before its first poll produces no wait sample.
    pub fn spawn<T: Send + 'static>(
        self,
        kind: &'static str,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Task<T> {
        let queued = frame_profile::enabled().then(Instant::now);
        self.0.spawn(async move {
            if let Some(start) = queued {
                let end = Instant::now();
                if let Some(mut timing) = frame_profile::timing("battle.worker_wait") {
                    timing.details(&serde_json::json!({"kind": kind}));
                    timing.finish(start, end);
                }
            }
            let _work = crate::loading_trace::span("battle.worker", || {
                serde_json::json!({"kind":kind})
            });
            work()
        })
    }
}
