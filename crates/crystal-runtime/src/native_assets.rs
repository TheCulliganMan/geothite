//! Native clients read the verified pack through their own asset root.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};

use anyhow::{Context, Result};
use crystal_assets::packed_files::{self, PackedFiles};
use crystal_assets::{AssetRoot, CompiledGamePack};
use crystal_core::save::SaveModpackIdentity;

use super::{CrystalRuntime, RuntimeAssetMountCache};

type Files = BTreeMap<String, Vec<u8>>;

struct Mount {
    root: PathBuf,
    files: Weak<Files>,
    cache: Weak<RuntimeAssetMountCache>,
}

static MOUNTS: Mutex<Vec<Mount>> = Mutex::new(Vec::new());

/// A verified pack paired with the file ranges from the same open descriptor.
pub struct StreamingPack(Source);

enum Source {
    External(External),
    Installed(super::installation::Installation),
}

struct External {
    pack: CompiledGamePack,
    identity: SaveModpackIdentity,
    packed: Option<PackedFiles>,
}

impl StreamingPack {
    /// Open a native pack. Returns errors from file I/O and pack verification.
    pub fn open(path: &Path) -> Result<Self> {
        if path.extension().is_some_and(|suffix| suffix == "geo3d") {
            let digest = std::env::var("GEOTHITE_NATIVE_ROOT")
                .context("installed content requires a trusted GEOTHITE_NATIVE_ROOT")?;
            return Ok(Self(Source::Installed(super::installation::Installation::open(path, &digest)?)));
        }
        let (pack, identity, packed) = packed_files::open(path, true)?;
        Ok(Self(Source::External(External { pack, identity, packed })))
    }

    /// Construct a runtime, keeping the original files through all startup
    /// patches and identity checks. Returns runtime initialization errors.
    pub fn into_runtime(self, root: &AssetRoot) -> Result<CrystalRuntime> {
        let external = match self.0 {
            Source::Installed(store) => return store.runtime(),
            Source::External(source) => source,
        };
        let mut index = external.packed;
        let mut runtime = CrystalRuntime::prepare_verified_pack(
            root, external.pack, external.identity, |files| {
                if let Some(packed) = &mut index {
                    // Validate the combined tree before separating unchanged
                    // assets. Release their storage before building catalogs.
                    crystal_assets::validate_compiled_runtime_files(files)?;
                    packed.retain_unchanged(files);
                }
                Ok(())
            },
        )?;
        if let Some(packed) = index {
            Arc::get_mut(&mut runtime.runtime_asset_mount)
                .context("new runtime asset cache was shared during construction")?
                .packed = Some(packed);
        }
        Ok(runtime)
    }
}

impl CrystalRuntime {
    /// Reserve a unique root for the native presentation readers without
    /// extracting files. Keep the runtime alive while using this root.
    /// Returns an error if the temporary directory cannot be created.
    pub fn mount_presentation_assets(&self) -> Result<AssetRoot> {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let mut mounts = MOUNTS.lock().unwrap_or_else(|error| error.into_inner());
        mounts.retain(|mount| mount.files.strong_count() != 0);
        mounts.push(Mount {
            root: root.repository_root.clone(),
            files: Arc::downgrade(&self.runtime_files),
            cache: Arc::downgrade(&self.runtime_asset_mount),
        });
        Ok(root)
    }
}

pub(super) struct MountedFile<'a> {
    cache: &'a RuntimeAssetMountCache,
    files: &'a Files,
    key: &'a str,
}

impl MountedFile<'_> {
    pub(super) fn exists(&self) -> bool {
        self.files.contains_key(self.key)
            || self.cache.installation.as_ref().is_some_and(|store| store.contains(self.key))
            || self.cache.packed.as_ref().is_some_and(|packed| packed.contains(self.key))
    }

    pub(super) fn read(&self) -> io::Result<&[u8]> {
        self.cache
            .read_file(self.files, self.key)?
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

/// A missing key under a mounted root must never fall through to disk.
pub(super) fn lookup<T>(path: &Path, read: impl FnOnce(MountedFile<'_>) -> T) -> Option<T> {
    let mounts = MOUNTS.lock().unwrap_or_else(|error| error.into_inner());
    let (files, cache, relative) = mounts.iter().find_map(|mount| {
        let relative = path.strip_prefix(&mount.root).ok()?;
        Some((mount.files.upgrade()?, mount.cache.upgrade()?, relative))
    })?;
    drop(mounts);
    let key = relative.strip_prefix("apps/web/assets").unwrap_or(relative);
    let key = key.to_string_lossy().replace('\\', "/");
    Some(read(MountedFile { cache: &cache, files: &files, key: &key }))
}
