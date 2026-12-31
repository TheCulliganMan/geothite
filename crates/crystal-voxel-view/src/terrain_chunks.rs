//! Content-addressed native terrain draws shared by adjacent coverage requests.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use bevy::prelude::{Handle, IVec2, Mesh, Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;
use sha2::{Digest, Sha256};

use crate::mesh::SurfaceMeshData;
use crate::terrain_batches::{AuthenticBounds, PreparedBatch, separate_authentic_domains};

const CELL_COUNT: f32 = 16.;
const MAX_BYTES: usize = 192 * 1024 * 1024;

#[derive(Clone, Hash, PartialEq, Eq)]
pub(super) struct Key {
    owner: Arc<str>,
    origin: IVec2,
    content: [u8; 32],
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
        cache.preparation_seconds = Some(previous * 0.75 + observed * 0.25);
    }

    pub(super) fn find(&self, key: &Key) -> Option<Handle<Mesh>> {
        let mut cache = self.0.lock().expect("terrain pool lock");
        cache.generation += 1;
        let used = cache.generation;
        let entry = cache.items.get_mut(key)?;
        entry.used = used;
        Some(entry.mesh.clone())
    }

    // Called only after Assets insertion. A cancelled reservation must never
    // become a dependency of another request.
    pub(super) fn insert(&self, key: Key, mesh: Handle<Mesh>, bytes: usize) {
        let mut cache = self.0.lock().expect("terrain pool lock");
        if bytes > MAX_BYTES || cache.items.contains_key(&key) {
            return;
        }
        while cache.bytes + bytes > MAX_BYTES || cache.items.len() >= 1024 {
            let Some(old) = cache
                .items
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(entry) = cache.items.remove(&old) {
                cache.bytes -= entry.bytes;
            }
        }
        cache.generation += 1;
        let used = cache.generation;
        cache.items.insert(key, Entry { mesh, bytes, used });
        cache.bytes += bytes;
    }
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
        let origin = cell * CELL_COUNT;
        let translation = (cell + 0.5) * step - half * frame.tile_size;
        let sample = (origin + CELL_COUNT * 0.5).as_uvec2();
        let region = frame.source_region_at(sample.x, sample.y);
        let owner = region.map_or_else(|| frame.map_id.clone(), |r| r.map_id.clone());
        let offset = region.map_or(IVec2::ZERO, |r| r.origin);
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
        let mut batch = PreparedBatch::from(mesh);
        batch.authentic_domain = domain;
        batch.placement = Some(Placement {
            key: Key {
                owner,
                origin: frame.grid_origin + origin.as_ivec2() - offset,
                content: digest.finalize().into(),
            },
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
