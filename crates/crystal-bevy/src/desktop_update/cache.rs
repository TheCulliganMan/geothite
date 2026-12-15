//! The installed shortcut always stays in place. Only signed, complete versions
//! under the per-user update directory are candidates for a normal launch.
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};
use uuid::Uuid;

use super::{FILES, MANIFEST_LIMIT, Release, digest, release};

fn manifest(path: &Path, version: u64, key: &[u8]) -> Result<Release> {
    let signed = path.join("release.signed");
    ensure!(path.symlink_metadata()?.is_dir() && signed.symlink_metadata()?.is_file());
    let mut bytes = Vec::new();
    File::open(signed)?
        .take(MANIFEST_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    let info = release(&bytes, key)?;
    ensure!(info.version == version);
    Ok(info)
}

pub(super) fn verified(path: &Path, version: u64, key: &[u8]) -> bool {
    let Ok(info) = manifest(path, version, key) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if !path
            .join(FILES[0])
            .metadata()
            .is_ok_and(|m| m.permissions().mode() & 0o100 != 0)
        {
            return false;
        }
    }
    FILES
        .iter()
        .zip(info.files)
        .all(|(name, hash)| digest(&path.join(name)).ok() == Some(hash))
}

fn versions(root: &Path) -> io::Result<Vec<u64>> {
    let mut versions: Vec<_> = fs::read_dir(root)?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let version = name.to_str()?.parse::<u64>().ok()?;
            (version.to_string() == name.to_str()?).then_some(version)
        })
        .collect();
    versions.sort_unstable_by(|a, b| b.cmp(a));
    Ok(versions)
}

pub(super) fn candidates<'a>(
    root: &'a Path,
    current: u64,
    key: &'a [u8],
) -> impl Iterator<Item = PathBuf> + 'a {
    versions(root)
        .unwrap_or_default()
        .into_iter()
        .take_while(move |v| *v > current)
        .filter_map(move |v| {
            let path = root.join(v.to_string());
            verified(&path, v, key).then(|| path.join(FILES[0]))
        })
}

// Never follow links, recurse into unknown subdirectories, or remove other data.
// A non-empty directory is retained if it contains anything outside our layout.
fn discard(path: &Path) -> io::Result<()> {
    if !path.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("unexpected update directory"));
    }
    for name in FILES.iter().copied().chain(["release.signed"]) {
        let file = path.join(name);
        let parents = file.ancestors().skip(1).take_while(|p| *p != path);
        if parents
            .clone()
            .all(|p| p.symlink_metadata().is_ok_and(|m| m.is_dir()))
        {
            if let Err(error) = fs::remove_file(&file)
                && error.kind() != io::ErrorKind::NotFound
            {
                return Err(error);
            }
            for parent in parents {
                let _ = fs::remove_dir(parent);
            }
        }
    }
    fs::remove_dir(path)
}

/// The worker holds the cross-process lock. Keep one previous signed version
/// for offline fallback, and never clean a release newer than the running one.
pub(super) fn maintain(root: &Path, current: u64, key: &[u8]) -> io::Result<()> {
    for entry in fs::read_dir(root)?.flatten() {
        let name = entry.file_name();
        if let Some(id) = name.to_str().and_then(|s| s.strip_prefix(".pending-"))
            && Uuid::try_parse(id).is_ok()
        {
            let _ = discard(&entry.path());
        }
    }
    let mut retained = false;
    for version in versions(root)? {
        if version >= current {
            continue;
        }
        let path = root.join(version.to_string());
        if !retained && verified(&path, version, key) {
            retained = true;
        } else if manifest(&path, version, key).is_ok() {
            let _ = discard(&path);
        }
    }
    Ok(())
}

/// Repair a corrupt cache entry only once its replacement passed installation.
pub(super) fn activate(scratch: &Path, destination: &Path) -> io::Result<()> {
    if destination.try_exists()? {
        discard(destination)?;
    }
    fs::rename(scratch, destination)
}
