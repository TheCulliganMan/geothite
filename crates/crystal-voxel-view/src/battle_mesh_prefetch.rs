//! Single-use CPU meshes for likely participants. No GPU assets are reserved
//! until the renderer confirms the identical rig and neutral palette.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use bevy::prelude::Resource;

use super::uploads::Baked;
use crate::species_rig::SpeciesRig;

const MAX_BYTES: usize = 32 * 1024 * 1024;

struct Entry {
    rig: &'static SpeciesRig,
    mesh: Baked,
    bytes: usize,
}

/// App-local staging for native, pose-independent battle meshes. Clones
/// share one bounded queue with the active renderer.
#[derive(Resource, Clone, Default)]
pub struct BattleMeshPrefetch(Arc<Mutex<VecDeque<Entry>>>);

impl BattleMeshPrefetch {
    /// Maximum number of likely participants to plan for and hold in memory.
    pub const MAX_MODELS: usize = 4;

    /// Prefer the current lead and local opponents over earlier predictions
    /// when a new area fills the queue. Skip the hint if a worker owns it.
    pub fn prioritize<'a>(&self, models: impl Iterator<Item = &'a str> + Clone) {
        let Ok(mut queue) = self.0.try_lock() else { return };
        // Workers evict from the front. Reorder handles without resolving a
        // rig or constructing geometry on the presentation thread.
        queue.make_contiguous().sort_by_key(|entry| {
            let name = entry.rig.species.name();
            let rank = models.clone().position(|id| id.eq_ignore_ascii_case(name));
            std::cmp::Reverse(rank.unwrap_or(usize::MAX))
        });
    }

    /// Bake an already prepared model on a background worker. Unavailable
    /// models and oversized buffers stay on the ordinary demand path.
    pub fn prepare(&self, model: &str) {
        let Some(rig) = crate::battle_species_models::rig(model) else { return };
        if self.contains(rig) {
            return;
        }
        let _trace = crate::loading_trace::span("battle.prefetch_mesh", || {
            serde_json::json!({"species": model})
        });
        let mesh = Baked::neutral(rig);
        let bytes = mesh.payload_bytes();
        if bytes > MAX_BYTES {
            return;
        }
        // Keep expensive work, including disposing of evicted buffers,
        // outside the lock shared with the renderer.
        let mut retired = Vec::new();
        let Ok(mut queue) = self.0.lock() else { return };
        if queue.iter().any(|entry| std::ptr::eq(entry.rig, rig)) {
            return;
        }
        let mut total = bytes + queue.iter().map(|entry| entry.bytes).sum::<usize>();
        while queue.len() >= Self::MAX_MODELS || total > MAX_BYTES {
            let Some(old) = queue.pop_front() else { break };
            total -= old.bytes;
            retired.push(old);
        }
        queue.push_back(Entry { rig, mesh, bytes });
        drop(queue);
    }

    pub(super) fn contains(&self, rig: &'static SpeciesRig) -> bool {
        self.0
            .try_lock()
            .is_ok_and(|queue| queue.iter().any(|e| std::ptr::eq(e.rig, rig)))
    }

    pub(super) fn take(&self, rig: &'static SpeciesRig) -> Option<Baked> {
        // A cache miss or concurrent insertion never stalls the main world.
        let mut queue = self.0.try_lock().ok()?;
        let index = queue.iter().position(|e| std::ptr::eq(e.rig, rig))?;
        queue.remove(index).map(|entry| entry.mesh)
    }
}

#[cfg(test)]
mod tests {
    use super::BattleMeshPrefetch;
    use crate::battle_species_models::{rig, supported_species};

    #[test]
    fn only_the_matching_rig_can_consume_a_prepared_mesh_once() {
        let mut available = supported_species().filter_map(|name| Some((name, rig(name)?)));
        let (name, first) = available.next().expect("a modeled species");
        let (other_name, other) = available
            .find(|(_, candidate)| !std::ptr::eq(*candidate, first))
            .expect("a second distinct rig");
        let renderer = BattleMeshPrefetch::default();
        let worker = renderer.clone();
        worker.prepare(name);
        worker.prepare(name);
        assert!(renderer.take(other).is_none());
        worker.prepare(other_name);
        renderer.prioritize([first.species.name()].into_iter());
        let queue = renderer.0.lock().expect("prefetch queue");
        assert_eq!(queue.len(), 2);
        assert!(std::ptr::eq(queue.back().expect("preferred rig").rig, first));
        drop(queue);
        assert!(renderer.take(first).is_some());
        assert!(renderer.take(first).is_none());
    }
}
