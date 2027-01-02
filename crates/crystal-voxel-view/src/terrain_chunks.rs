//! Content-addressed native terrain draws shared by adjacent coverage requests.
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};

use bevy::camera::primitives::Aabb;
use bevy::prelude::{Handle, Mesh, Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;
use sha2::{Digest, Sha256};

use crate::mesh::SurfaceMeshData;
use crate::terrain_batches::{AuthenticBounds, PreparedBatch, separate_authentic_domains};

const CELL_COUNT: f32 = 16.;
const MAX_BYTES: usize = 192 * 1024 * 1024;

// The draw's transform, source domain and material belong to the placement.
// A mesh and its local bounds depend only on its normalized vertex/index streams.
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "terrain-worker", derive(Debug, serde::Serialize, serde::Deserialize))]
pub(super) struct Key {
    content: [u8; 32],
    // Original coverage can be shared even when the upload excludes
    // undersides. Keep those two render handles distinct in the pool.
    pub(super) trimmed: bool,
    pub(super) packed_normals: bool,
}

pub(super) struct Placement {
    pub key: Key,
    pub translation: Vec3,
}

struct Entry {
    mesh: Handle<Mesh>,
    bytes: usize,
    used: u64,
}

#[derive(Default)]
struct Cache {
    items: HashMap<Key, Entry>,
    oldest: BTreeMap<u64, Key>,
    bytes: usize,
    generation: u64,
    preparation_seconds: Option<f32>,
}

#[derive(Clone, Default)]
pub(super) struct Pool(Arc<Mutex<Cache>>);

impl Pool {
    pub(super) fn preparation_seconds(&self) -> Option<f32> {
        self.0.lock().expect("terrain pool lock").preparation_seconds
    }

    pub(super) fn record_preparation(&self, seconds: f32) {
        let mut cache = self.0.lock().expect("terrain pool lock");
        let observed = seconds.clamp(0.05, 3.);
        let previous = cache.preparation_seconds.unwrap_or(observed);
        // React to a slow window before the next full stride. Decay the
        // lead gently on cheap windows to avoid repeated late requests.
        let weight = if observed > previous { 0.75 } else { 0.125 };
        cache.preparation_seconds = Some(previous + (observed - previous) * weight);
    }

    pub(super) fn find(&self, key: &Key) -> Option<Handle<Mesh>> {
        let mut cache = self.0.lock().expect("terrain pool lock");
        cache.generation += 1;
        let used = cache.generation;
        let entry = cache.items.get_mut(key)?;
        let previous = entry.used;
        entry.used = used;
        let mesh = entry.mesh.clone();
        cache.oldest.remove(&previous);
        cache.oldest.insert(used, *key);
        Some(mesh)
    }

    // Called only after Assets insertion. A cancelled reservation must never
    // become a dependency of another request.
    pub(super) fn insert(&self, key: Key, mesh: Handle<Mesh>, bytes: usize) {
        let mut cache = self.0.lock().expect("terrain pool lock");
        if bytes > MAX_BYTES || cache.items.contains_key(&key) {
            return;
        }
        while cache.bytes + bytes > MAX_BYTES || cache.items.len() >= 1024 {
            let Some((_, old)) = cache.oldest.pop_first() else {
                break;
            };
            if let Some(entry) = cache.items.remove(&old) {
                cache.bytes -= entry.bytes;
            }
        }
        cache.generation += 1;
        let used = cache.generation;
        cache.oldest.insert(used, key);
        cache.items.insert(key, Entry { mesh, bytes, used });
        cache.bytes += bytes;
    }
}

// A separate byte cap bounds the original triangle evidence. Weak slice
// references would still retain the backing allocations after a scene retires.
const MAX_EVIDENCE_BYTES: usize = 16 * 1024 * 1024;

struct Evidence {
    bounds: Option<Aabb>,
    rooted_grass: bool,
    coverage: Option<Arc<[Aabb]>>,
    sight: Option<Arc<[Aabb]>>,
    grass: Option<Arc<[Aabb]>>,
}

impl Evidence {
    fn bytes(&self) -> usize {
        [&self.coverage, &self.sight, &self.grass].into_iter()
            .flatten().map(|items| std::mem::size_of_val(items.as_ref())).sum()
    }

    fn reuse(&self, mesh: Mesh) -> PreparedBatch {
        PreparedBatch {
            mesh,
            coverage: self.coverage.clone(),
            sight_coverage: self.sight.clone(),
            grass_coverage: self.grass.clone(),
            rooted_grass: self.rooted_grass,
            bounds: self.bounds,
            authentic_domain: Default::default(),
            placement: None,
        }
    }
}

#[derive(Default)]
struct EvidenceCache {
    bytes: usize,
    entries: HashMap<Key, Evidence>,
    order: VecDeque<Key>,
}

fn prepare_chunk(key: &Key, mesh: Mesh) -> PreparedBatch {
    static CACHE: LazyLock<Mutex<EvidenceCache>> = LazyLock::new(Default::default);
    {
        let cache = CACHE.lock().expect("chunk coverage lock");
        if let Some(evidence) = cache.entries.get(key) {
            return evidence.reuse(mesh);
        }
    }
    // Compute all three domains on the worker, outside the cache lock.
    let batch = PreparedBatch::from(mesh);
    let evidence = Evidence {
        bounds: batch.bounds,
        rooted_grass: batch.rooted_grass,
        coverage: batch.coverage.clone(),
        sight: batch.sight_coverage.clone(),
        grass: batch.grass_coverage.clone(),
    };
    let bytes = evidence.bytes();
    if bytes > MAX_EVIDENCE_BYTES { return batch; }
    let mut cache = CACHE.lock().expect("chunk coverage lock");
    if !cache.entries.contains_key(key) {
        while cache.order.len() >= 512 || cache.bytes + bytes > MAX_EVIDENCE_BYTES {
            let Some(old) = cache.order.pop_front() else { break };
            if let Some(entry) = cache.entries.remove(&old) {
                cache.bytes -= entry.bytes();
            }
        }
        cache.bytes += bytes;
        cache.order.push_back(*key);
        cache.entries.insert(*key, evidence);
    }
    batch
}

pub(super) fn prepare(
    source: SurfaceMeshData,
    frame: &VisualWorldFrame,
    bounds: Option<AuthenticBounds>,
) -> Vec<PreparedBatch> {
    use crate::terrain_batches::{self, AuthenticDomain};
    let half = frame.grid_size.as_vec2() * 0.5;
    let step = frame.tile_size * CELL_COUNT;
    let parts = separate_authentic_domains(source, bounds)
        .into_iter()
        .flat_map(|(domain, data)| {
            terrain_batches::partition_chunks(data, frame.tile_size)
                .into_iter()
                .map(move |data| (domain, data))
        })
        .filter(|(_, part)| part.indices.len() >= 3)
        .collect::<Vec<_>>();
    let convert = |domain: AuthenticDomain, mut part: SurfaceMeshData| {
        let triangle = &part.indices[..3];
        let center = triangle
            .iter()
            .map(|&i| {
                let [x, _, z] = part.positions[i as usize];
                Vec2::new(x, z)
            })
            .sum::<Vec2>()
            / 3.;
        let cell = ((center / frame.tile_size + half) / CELL_COUNT)
            .floor()
            .clamp(Vec2::ZERO, Vec2::splat(4.));
        let translation = (cell + 0.5) * step - half * frame.tile_size;
        for point in &mut part.positions {
            point[0] -= translation.x;
            point[2] -= translation.y;
        }
        let mesh = part.into_compact_mesh();
        let mut digest = Sha256::new();
        for (attribute, values) in mesh.attributes() {
            digest.update(attribute.name.as_bytes());
            digest.update(values.get_bytes().len().to_le_bytes());
            digest.update(values.get_bytes());
        }
        digest.update([u8::from(matches!(
            mesh.indices(),
            Some(bevy::mesh::Indices::U32(_))
        ))]);
        digest.update(mesh.get_index_buffer_bytes().unwrap_or_default());
        let key = Key {
            content: digest.finalize().into(),
            trimmed: false,
            packed_normals: false,
        };
        let mut batch = prepare_chunk(&key, mesh);
        batch.authentic_domain = domain;
        batch.placement = Some(Placement {
            key,
            translation: Vec3::new(translation.x, 0., translation.y),
        });
        batch
    };
    #[cfg(not(target_arch = "wasm32"))]
    if parts.len() >= 4
        && let Some(background) = bevy::tasks::AsyncComputeTaskPool::try_get()
    {
        let pool = terrain_batches::conversion_pool((background.thread_num() / 2).clamp(1, 4));
        return terrain_batches::convert_on_pool(parts, pool, convert);
    }
    parts
        .into_iter()
        .map(|(domain, part)| convert(domain, part))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Pool;

    #[test]
    fn slow_windows_increase_prefetch_lead_faster_than_fast_windows_reduce_it() {
        let pool = Pool::default();
        pool.record_preparation(0.5);
        pool.record_preparation(1.5);
        assert_eq!(pool.preparation_seconds(), Some(1.25));
        pool.record_preparation(0.5);
        assert!(pool.preparation_seconds().is_some_and(|s| s > 1. && s < 1.25));
    }
}
