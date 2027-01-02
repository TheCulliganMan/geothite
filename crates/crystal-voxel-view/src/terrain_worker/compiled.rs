//! Local native terrain compilation. The desktop client learns from real
//! asynchronous builds. Offline profiling uses the same format read-only.
mod cache;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;

use bevy::asset::Assets;
use bevy::image::Image;
use bevy::tasks::AsyncComputeTaskPool;
use crystal_render_api::VisualWorldFrame;
use sha2::{Digest, Sha256};

use super::{TERRAIN_KERNEL_ID, blobs, profiles, request, response};
use crate::{BuiltTerrain, live_profiles, loading_trace, mesh, occluder_fade};

const MAGIC: &[u8; 8] = b"GLEVEL02";
static DESKTOP: OnceLock<PathBuf> = OnceLock::new();
static WRITING: AtomicBool = AtomicBool::new(false);
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
static HITS: AtomicUsize = AtomicUsize::new(0);

/// Return successful and requested native level reads for a single-process
/// measurement. Count requests before I/O so a cancelled load cannot pass.
pub fn coverage() -> (usize, usize) {
    (
        HITS.load(Ordering::Relaxed),
        REQUESTS.load(Ordering::Relaxed),
    )
}

/// Allow native desktop terrain jobs to populate the user's cache. No
/// directory is created until the first eligible 3D build has completed.
pub fn enable_desktop_cache() {
    let absolute = |var: &str| {
        std::env::var_os(var)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    #[cfg(target_os = "windows")]
    let root = absolute("LOCALAPPDATA");
    #[cfg(target_os = "macos")]
    let root = absolute("HOME").map(|p| p.join("Library/Caches"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = absolute("XDG_CACHE_HOME").or_else(|| absolute("HOME").map(|p| p.join(".cache")));
    if let Some(root) = root {
        let _ = DESKTOP.set(root.join("Geothite/terrain"));
    }
}

// Adjacent windows share a complete immutable elevation grid. Hash it once
// per allocation without extending its lifetime or trusting reused addresses.
fn elevations(levels: &Arc<[[f32; 4]]>) -> [u8; 32] {
    type Entry = (Weak<[[f32; 4]]>, [u8; 32]);
    static RECENT: Mutex<Vec<Entry>> = Mutex::new(Vec::new());
    let weak = Arc::downgrade(levels);
    if let Ok(recent) = RECENT.lock()
        && let Some((_, digest)) = recent.iter().find(|(v, _)| v.ptr_eq(&weak))
    {
        return *digest;
    }
    let bytes: &[u8] = bytemuck::cast_slice(levels.as_ref());
    let digest = Sha256::digest(bytes).into();
    if let Ok(mut recent) = RECENT.lock() {
        recent.retain(|(v, _)| v.strong_count() != 0);
        if recent.len() == 16 {
            recent.remove(0);
        }
        recent.push((weak, digest));
    }
    digest
}

fn eligible(frame: &VisualWorldFrame) -> bool {
    frame.map_id.starts_with("Mn")
        && frame.pending_terrace.is_none()
        && !crate::interior_cutaway::is_cave(frame)
}

struct Level {
    file: PathBuf,
    local: bool,
    bindings: request::TextureBindings,
}

impl Level {
    fn root(&self) -> &Path {
        self.file.parent().expect("cache file inside root")
    }

    fn identify(
        path: &Path,
        local: bool,
        frame: &VisualWorldFrame,
        samples: &mesh::TerrainImageSamples,
        document: &live_profiles::Document,
    ) -> Result<Self, String> {
        // Dense texture slots remove allocator IDs. Moving actors, viewport
        // scroll and the session's revision counter never select a level.
        let mut bindings = request::TextureBindings::default();
        let source = request::Frame::capture_frame(frame, &mut bindings, false);
        let art = mesh::worker_wire::SamplesWire::capture_level(samples, &mut bindings, frame);
        let detail = [
            crate::new_bark_models::scenery_full_detail(),
            crate::forest_instances::dense_understory(),
            occluder_fade::field_lod::enabled(),
            std::env::var("CRYSTAL_FIELD_NORMALS").as_deref() != Ok("full"),
            std::env::var("CRYSTAL_TREE_LOD").as_deref() != Ok("off"),
        ];
        let mut hash = Sha256::new();
        hash.update(MAGIC);
        hash.update(TERRAIN_KERNEL_ID);
        if let Some(datum) = &frame.terrace_datum {
            hash.update(elevations(&datum.levels));
        }
        hash.update(super::encode(&(
            source,
            art,
            detail,
            profiles::capture(document),
        ))?);
        let digest = hash.finalize();
        Ok(Self {
            file: path.join(format!("{digest:x}.glev")),
            local,
            bindings,
        })
    }

    fn save(&self, response: response::Response) -> Result<u64, String> {
        let (header, pages) = blobs::encode_header(0, &response)?;
        drop(response);
        cache::save(self, &header, pages).map_err(|e| e.to_string())
    }

    fn read(&self) -> Result<(BuiltTerrain, u64), String> {
        let mut input = cache::Reader::open(self).map_err(|e| e.to_string())?;
        let mut size = [0; 4];
        input.read_exact(&mut size).map_err(|e| e.to_string())?;
        let size = u32::from_le_bytes(size) as usize;
        if size > 16 * 1024 * 1024 {
            return Err("oversized terrain header".into());
        }
        let mut header = vec![0; size];
        input.read_exact(&mut header).map_err(|e| e.to_string())?;
        let (response, mut store) = blobs::decode_header::<response::Response>(0, &header)?;
        drop(header);
        store.read_from(&mut input).map_err(|e| e.to_string())?;
        if !input.complete() {
            return Err("trailing native terrain data".into());
        }
        let mut restore = response::Restore::new(response)?;
        let deadline = bevy::platform::time::Instant::now() + Duration::from_secs(60);
        if !restore.advance(&mut store, &self.bindings, deadline, usize::MAX)?
            || !store.all_consumed()
        {
            return Err("incomplete compiled level".into());
        }
        Ok((restore.finish(), input.bytes))
    }

    fn remember(mut self, frame: &VisualWorldFrame, built: &BuiltTerrain) {
        // Reserve before copying anything. Never queue a second window's
        // geometry, block a streaming job on disk, or mesh a second time.
        if WRITING.swap(true, Ordering::AcqRel) {
            return;
        }
        struct Permit;
        impl Drop for Permit {
            fn drop(&mut self) {
                WRITING.store(false, Ordering::Release);
            }
        }
        let permit = Permit;
        let count = self.bindings.len();
        let Ok(response) = response::Response::capture(0, built, frame, &mut self.bindings) else {
            return;
        };
        if count != self.bindings.len() {
            return;
        }
        AsyncComputeTaskPool::get()
            .spawn(async move {
                let _permit = permit;
                if let Err(error) = self.save(response) {
                    bevy::log::debug!("Skipping native terrain cache write {error}");
                }
            })
            .detach();
    }
}

/// Compile one fully projected, camera-independent map window. Returns its
/// logical compressed size including shared blocks, or a build or I/O error.
pub fn compile(
    root: &Path,
    frame: &VisualWorldFrame,
    images: &Assets<Image>,
) -> Result<u64, String> {
    if !eligible(frame) {
        return Err("requires a resolved Minnesota field or room".into());
    }
    if !occluder_fade::field_lod::enabled()
        || std::env::var("CRYSTAL_FIELD_NORMALS").as_deref() == Ok("full")
        || std::env::var("CRYSTAL_TREE_LOD").as_deref() == Ok("off")
    {
        return Err("remove geometry profiling overrides before compiling native levels".into());
    }
    let samples = mesh::TerrainImageSamples::capture(frame, images);
    let profiles = live_profiles::LiveProfiles::default();
    let mut level = Level::identify(root, false, frame, &samples, &profiles.document)?;
    if let Ok((_, size)) = level.read() {
        return Ok(size);
    }
    let terrain =
        mesh::begin_runtime_terrain_mesh_with_profiles(frame, &samples, &profiles.document)
            .map_err(|e| format!("building {} failed {e:?}", frame.map_id))?;
    let terrain = crate::prepare_runtime_terrain(terrain.into_streamed(), frame);
    let count = level.bindings.len();
    let response = response::Response::capture_owned(0, terrain, frame, &mut level.bindings)?;
    if count != level.bindings.len() {
        return Err("terrain introduced an unbound image".into());
    }
    level.save(response)?;
    level.read().map(|(_, size)| size)
}

pub(crate) fn get_or_build<E>(
    frame: &VisualWorldFrame,
    samples: &mesh::TerrainImageSamples,
    profiles: &live_profiles::Document,
    build: impl FnOnce() -> Result<BuiltTerrain, E>,
) -> Result<BuiltTerrain, E> {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
    if !eligible(frame) {
        return build();
    }
    let explicit = std::env::var_os("CRYSTAL_COMPILED_LEVELS").map(PathBuf::from);
    let local = DESKTOP.get().filter(|_| {
        explicit.is_none() && std::env::var_os("CRYSTAL_REQUIRE_COMPILED_LEVELS").is_none()
    });
    let root = explicit.as_ref().or(local).map(PathBuf::as_path)
        .unwrap_or_else(|| Path::new("content-packs/compiled-levels"));
    if local.is_none() && !root.is_dir() {
        return build();
    }
    let span = loading_trace::span(
        "region.compiled_level",
        || serde_json::json!({"map":frame.map_id.as_ref(), "origin":frame.grid_origin.to_array()}),
    );
    let Ok(level) = Level::identify(root, local.is_some(), frame, samples, profiles) else {
        return build();
    };
    if level.file.is_file() {
        match level.read() {
            Ok((terrain, _)) => {
                HITS.fetch_add(1, Ordering::Relaxed);
                if level.local {
                    cache::touch(&level.file);
                }
                drop(loading_trace::span(
                    "region.compiled_hit",
                    || serde_json::json!({"map":frame.map_id.as_ref(),"origin":frame.grid_origin.to_array()}),
                ));
                return Ok(terrain);
            }
            Err(error) => bevy::log::debug!("Rebuilding {} after cache miss {error}", frame.map_id),
        }
    }
    drop(span);
    let built = build()?;
    if level.local {
        level.remember(frame, &built);
    }
    Ok(built)
}
