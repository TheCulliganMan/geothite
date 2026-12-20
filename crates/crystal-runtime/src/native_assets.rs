//! Native 2D clients read the verified pack through their own asset root.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};

use anyhow::Result;
use crystal_assets::AssetRoot;

use super::CrystalRuntime;

type Files = BTreeMap<String, Vec<u8>>;

struct Mount {
    root: PathBuf,
    files: Weak<Files>,
}

static MOUNTS: Mutex<Vec<Mount>> = Mutex::new(Vec::new());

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
        });
        Ok(root)
    }
}

/// A missing key under a mounted root must never fall through to disk.
pub(super) fn lookup<T>(path: &Path, read: impl FnOnce(Option<&[u8]>) -> T) -> Option<T> {
    let mounts = MOUNTS.lock().unwrap_or_else(|error| error.into_inner());
    let (files, relative) = mounts.iter().find_map(|mount| {
        let relative = path.strip_prefix(&mount.root).ok()?;
        Some((mount.files.upgrade()?, relative))
    })?;
    drop(mounts);
    let key = relative.strip_prefix("apps/web/assets").unwrap_or(relative);
    let key = key.to_string_lossy().replace('\\', "/");
    Some(read(files.get(&key).map(Vec::as_slice)))
}
