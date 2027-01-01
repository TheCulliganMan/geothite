//! Bounded elevation results shared by the field, doorway and stream workers.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};

use crystal_render_api::{VisualJumpLedge, VisualTerraceDatum};

const LIMIT: usize = 4;
const MAX_CELLS: usize = 65_536;

struct Entry<T> {
    map: String,
    edges: Vec<VisualJumpLedge>,
    sources: Vec<T>,
    datum: OnceLock<Option<Arc<VisualTerraceDatum>>>,
}

pub(crate) struct Cache<T> {
    entries: Mutex<VecDeque<Arc<Entry<T>>>>,
}

impl<T: Clone + PartialEq> Cache<T> {
    pub(crate) const fn new() -> Self {
        Self { entries: Mutex::new(VecDeque::new()) }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.lock().expect("terrain cache lock").len()
    }

    pub(crate) fn get(
        &self,
        map: &str,
        edges: &[VisualJumpLedge],
        sources: &[T],
        cells: usize,
        build: impl FnOnce() -> Option<Arc<VisualTerraceDatum>>,
    ) -> Option<Arc<VisualTerraceDatum>> {
        if cells > MAX_CELLS || edges.len() > MAX_CELLS {
            return build();
        }
        let entry = self.reserve(map, edges, sources);
        // Only callers with identical ordered evidence share a solve. The
        // empty result is meaningful too, including on the first visit.
        entry.datum.get_or_init(build).clone()
    }

    fn reserve(&self, map: &str, edges: &[VisualJumpLedge], sources: &[T]) -> Arc<Entry<T>> {
        let mut candidate = None;
        loop {
            // Comparisons can touch tens of thousands of cells. Hold the lock
            // only while copying or rearranging up to four Arc pointers.
            let snapshot: [_; LIMIT] = {
                let entries = self.entries.lock().expect("terrain cache lock");
                std::array::from_fn(|i| entries.get(i).cloned())
            };
            if let Some(hit) = snapshot.iter().flatten().find(|entry| {
                entry.map == map && entry.edges == edges && entry.sources == sources
            }) {
                let mut entries = self.entries.lock().expect("terrain cache lock");
                if let Some(index) = entries.iter().position(|e| Arc::ptr_eq(e, hit)) {
                    let entry = entries.remove(index).expect("matched elevation entry");
                    entries.push_back(entry);
                }
                return Arc::clone(hit);
            }
            let new = candidate.get_or_insert_with(|| Arc::new(Entry {
                map: map.to_owned(),
                edges: edges.to_vec(),
                sources: sources.to_vec(),
                datum: OnceLock::new(),
            }));
            let mut entries = self.entries.lock().expect("terrain cache lock");
            // A concurrent insertion needs an exact comparison. LRU moves
            // alone never invalidate the miss.
            if entries.iter().any(|e| !snapshot.iter().flatten().any(|old| Arc::ptr_eq(e, old))) {
                continue;
            }
            if entries.len() == LIMIT {
                // The snapshot keeps the evicted buffers alive until unlock.
                entries.pop_front();
            }
            entries.push_back(Arc::clone(new));
            drop(entries);
            return Arc::clone(new);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::Cache;

    #[test]
    fn matching_workers_share_an_empty_result_and_leave_other_maps_available() {
        let cache = Cache::new();
        let start = Barrier::new(4);
        let builds = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    start.wait();
                    let result = cache.get("MnDuluth", &[], &[1, 2], 2, || {
                        builds.fetch_add(1, Ordering::Relaxed);
                        None
                    });
                    assert!(result.is_none());
                });
            }
        });
        assert_eq!(builds.load(Ordering::Relaxed), 1);
        let result = cache.get("MnDuluth", &[], &[2, 1], 2, || {
            // The input order changed. A fresh solve runs outside the lock.
            assert!(cache.entries.try_lock().is_ok());
            builds.fetch_add(1, Ordering::Relaxed);
            None
        });
        assert!(result.is_none());
        assert_eq!(builds.load(Ordering::Relaxed), 2);
    }
}
