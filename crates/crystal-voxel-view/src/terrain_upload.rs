//! Publish speculative static meshes gradually, then verify render residency.
use bevy::asset::{AssetId, Assets, Handle};
use bevy::mesh::{Indices, Mesh};
use bevy::prelude::{App, Component, IntoScheduleConfigs, Query, Res};
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::mesh::RenderMesh;
use bevy::render::mesh::allocator::{MeshAllocator, MeshAllocatorSettings};
use bevy::render::render_asset::RenderAssets;
use bevy::render::{Render, RenderApp, RenderSystems};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// Shared by all native terrain queues, reset once per app frame.
// A single larger spatial batch still progresses without being split or lost.
pub(super) const BYTES_PER_FRAME: usize = 4 * 1024 * 1024;
const GPU_BUFFER_PAGE_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Component, ExtractComponent)]
#[extract_app(RenderApp)]
pub(super) struct Receipt {
    meshes: Arc<[AssetId<Mesh>]>,
    resident: Arc<AtomicBool>,
}

impl Receipt {
    fn acknowledge(&self, present: impl Fn(AssetId<Mesh>) -> bool) {
        if !self.resident.load(Ordering::Acquire) && self.meshes.iter().copied().all(present) {
            self.resident.store(true, Ordering::Release);
        }
    }
}

/// Route new meshes directly into the current scene's queue. An asset
/// already shared with a live scene never passes through this writer.
pub(super) struct SceneMeshes<'a> {
    pub(super) assets: &'a mut Assets<Mesh>,
    pub(super) pending: Option<&'a mut Pending>,
}

impl SceneMeshes<'_> {
    pub(super) fn add(&mut self, mesh: Mesh) -> Handle<Mesh> {
        match &mut self.pending {
            Some(queue) => queue.enqueue(self.assets, mesh),
            None => self.assets.add(mesh),
        }
    }

    pub(super) fn animated(
        &mut self,
        handle: &mut Option<Handle<Mesh>>,
        mesh: Mesh,
    ) -> Handle<Mesh> {
        if handle.is_some() {
            return super::update_mesh_asset(self.assets, handle, mesh);
        }
        handle.get_or_insert_with(|| self.add(mesh)).clone()
    }
}

#[derive(Default)]
pub(super) struct Pending {
    require_gpu: bool,
    pub(super) pool: crate::terrain_chunks::Pool,
    #[cfg(not(target_arch = "wasm32"))]
    budget: Option<crate::terrain_budget::Budget>,
    keys: std::collections::HashMap<AssetId<Mesh>, crate::terrain_chunks::Key>,
    // Reservations may be shared inside a single transaction only. A cancelled
    // request must never leave another scene waiting for an unpublished handle.
    reserved: std::collections::HashMap<crate::terrain_chunks::Key, Handle<Mesh>>,
    reused: Vec<AssetId<Mesh>>,
    // Batch the deallocation of duplicate CPU buffers into one background job.
    #[cfg(not(target_arch = "wasm32"))]
    discarded: Vec<Mesh>,
    meshes: VecDeque<(Handle<Mesh>, Mesh)>,
    receipt: Option<Receipt>,
}

impl Pending {
    pub(super) fn share(&mut self, source: &Self) {
        self.require_gpu = source.require_gpu;
        self.pool = source.pool.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.budget = source.budget.clone();
        }
    }

    pub(super) fn fork(&self) -> Self {
        let mut next = Self::default();
        next.share(self);
        next
    }

    pub(super) fn chunk(
        &mut self,
        assets: &Assets<Mesh>,
        mesh: Mesh,
        key: crate::terrain_chunks::Key,
    ) -> Handle<Mesh> {
        if let Some(handle) = self.reserved.get(&key).cloned().or_else(|| self.pool.find(&key)) {
            #[cfg(not(target_arch = "wasm32"))]
            {
                if let Some(budget) = &self.budget {
                    budget.reused();
                }
                self.discarded.push(mesh);
            }
            self.reused.push(handle.id());
            return handle;
        }
        let handle = self.enqueue(assets, mesh);
        self.reserved.insert(key, handle.clone());
        self.keys.insert(handle.id(), key);
        handle
    }

    pub(super) fn require_gpu(&mut self, required: bool) {
        self.require_gpu = required;
    }

    pub(super) fn gpu_required(&self) -> bool {
        self.require_gpu
    }

    pub(super) fn enqueue(&mut self, assets: &Assets<Mesh>, mesh: Mesh) -> Handle<Mesh> {
        let handle = assets.reserve_handle();
        self.meshes.push_back((handle.clone(), mesh));
        handle
    }

    pub(super) fn seal(&mut self) -> Receipt {
        self.reserved.clear();
        #[cfg(not(target_arch = "wasm32"))]
        if !self.discarded.is_empty() {
            let discarded = std::mem::take(&mut self.discarded);
            if bevy::tasks::AsyncComputeTaskPool::try_get().is_some() {
                crate::terrain_disposal::retire(discarded);
            }
        }
        drop(crate::loading_trace::span("region.chunk_residency", || {
            serde_json::json!({"reused":self.reused.len(),"new":self.keys.len()})
        }));
        let receipt = Receipt {
            meshes: self.meshes.iter().map(|(handle, _)| handle.id())
                .chain(self.reused.drain(..)).collect(),
            resident: Arc::new(AtomicBool::new(false)),
        };
        self.receipt = Some(receipt.clone());
        receipt
    }

    pub(super) fn advance(&mut self, assets: &mut Assets<Mesh>) {
        self.advance_with_priority(assets, false);
    }

    pub(super) fn advance_with_priority(&mut self, assets: &mut Assets<Mesh>, speculative: bool) {
        let _stage = crate::loading_trace::span("region.publish_cpu", || {
            serde_json::json!({"pending": self.meshes.len(), "speculative": speculative})
        });
        let mut bytes = 0;
        let mut largest_batch_bytes = 0;
        while let Some((_, mesh)) = self.meshes.front() {
            let size = mesh.get_vertex_buffer_size()
                + match mesh.indices() {
                    Some(Indices::U16(indices)) => indices.len() * 2,
                    Some(Indices::U32(indices)) => indices.len() * 4,
                    None => 0,
                };
            if bytes > 0 && bytes + size > BYTES_PER_FRAME {
                break;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if self.budget.as_ref().is_some_and(|budget| !budget.admit(size, speculative)) {
                break;
            }
            #[cfg(not(target_arch = "wasm32"))]
            let start = std::time::Instant::now();
            let (handle, mesh) = self.meshes.pop_front().expect("front mesh is present");
            assets
                .insert(handle.id(), mesh)
                .expect("reserved upload handle remains live");
            if let Some(key) = self.keys.remove(&handle.id()) {
                self.pool.insert(key, handle, size);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(budget) = &self.budget {
                budget.charge(start);
            }
            bytes += size;
            largest_batch_bytes = largest_batch_bytes.max(size);
        }
        if bytes > 0 {
            let _trace = crate::loading_trace::span("region.stage_gpu_meshes", || {
                serde_json::json!({"bytes": bytes, "largest_batch_bytes": largest_batch_bytes,
                    "remaining_batches": self.meshes.len()})
            });
        }
    }

    pub(super) fn ready(&self) -> bool {
        self.meshes.is_empty()
            && (!self.require_gpu
                || self
                    .receipt
                    .as_ref()
                    .is_none_or(|receipt| receipt.resident.load(Ordering::Acquire)))
    }
}

pub(super) fn register(app: &mut App) {
    #[cfg(not(target_arch = "wasm32"))]
    crate::gpu_retirement::register(app);
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let budget = crate::terrain_budget::Budget::install(app);
        app.world_mut().resource_mut::<crate::TerrainRevisionCache>().uploads.budget = Some(budget);
    }
    app.world_mut()
        .resource_mut::<crate::TerrainRevisionCache>()
        .uploads
        .require_gpu(true);
    app.add_plugins(ExtractComponentPlugin::<Receipt>::default());
    let render = app.sub_app_mut(RenderApp);
    // Growing Bevy's default slabs can copy hundreds of resident megabytes
    // during one small terrain upload. Fixed-size pages avoid that unbounded
    // relocation; the allocator creates more pages as content arrives. This
    // changes allocation granularity, not total terrain or memory residency.
    let mut allocation = render.world_mut().resource_mut::<MeshAllocatorSettings>();
    allocation.min_slab_size = GPU_BUFFER_PAGE_BYTES;
    allocation.max_slab_size = GPU_BUFFER_PAGE_BYTES;
    allocation.large_threshold = GPU_BUFFER_PAGE_BYTES;
    render.add_systems(Render, acknowledge.after(RenderSystems::PrepareAssets));
}

fn acknowledge(
    receipts: Query<&Receipt>,
    meshes: Res<RenderAssets<RenderMesh>>,
    allocator: Res<MeshAllocator>,
) {
    let _trace = crate::loading_trace::span("gpu.mesh_buffers", || {
        serde_json::json!({
            "allocator_owned_bytes": allocator.slabs_size(),
            "pages": allocator.slab_count(),
            "relocated_meshes": allocator.meshes_displaced_by_slab_growth().count(),
            "meaning": "mesh allocator-owned GPU buffers; excludes in-flight retirements, textures, and CPU memory",
        })
    });
    for receipt in &receipts {
        receipt.acknowledge(|id| meshes.get(id).is_some());
    }
}

#[cfg(test)]
mod tests {
    use super::{BYTES_PER_FRAME, Pending, SceneMeshes};
    use bevy::asset::{Assets, RenderAssetUsages};
    use bevy::mesh::Mesh;
    use bevy::render::render_resource::PrimitiveTopology;

    fn mesh(bytes: usize) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.; 3]; bytes / 12 + 1]);
        mesh
    }

    #[test]
    fn staged_scene_waits_for_every_asset_and_render_receipt() {
        let mut assets = Assets::<Mesh>::default();
        let mut pending = Pending::default();
        pending.require_gpu(true);
        let first = pending.enqueue(&assets, mesh(BYTES_PER_FRAME));
        let second = pending.enqueue(&assets, mesh(48));
        let receipt = pending.seal();
        pending.advance(&mut assets);
        assert!(assets.contains(first.id()));
        assert!(
            !assets.contains(second.id()),
            "oversized first batch must not starve or upload its neighbor"
        );
        receipt.acknowledge(|id| assets.contains(id));
        assert!(
            !pending.ready(),
            "a partially resident scene cannot replace live terrain"
        );
        pending.advance(&mut assets);
        assert!(assets.contains(second.id()));
        assert!(
            !pending.ready(),
            "CPU insertion alone cannot prove GPU residency"
        );
        receipt.acknowledge(|id| assets.contains(id));
        assert!(pending.ready());
    }

    #[test]
    fn scenery_meshes_keep_their_handles_and_wait_in_the_same_upload_queue() {
        let mut assets = Assets::<Mesh>::default();
        let shared = assets.add(mesh(48));
        let mut pending = Pending::default();
        let first = pending.enqueue(&assets, mesh(BYTES_PER_FRAME));
        let scenery = SceneMeshes {
            assets: &mut assets,
            pending: Some(&mut pending),
        }.add(mesh(48));
        assert!(assets.contains(shared.id()));
        assert!(!assets.contains(scenery.id()));
        pending.seal();
        pending.advance(&mut assets);
        assert!(assets.contains(first.id()));
        assert!(!assets.contains(scenery.id()));
        assert!(!pending.ready());
        pending.advance(&mut assets);
        assert!(assets.contains(scenery.id()));
        assert!(pending.ready());
    }

    #[test]
    fn canceled_scene_does_not_publish_its_reserved_assets() {
        let assets = Assets::<Mesh>::default();
        let mut pending = Pending::default();
        let handle = pending.enqueue(&assets, mesh(48));
        drop(pending);
        assert!(!assets.contains(handle.id()));
    }
}
