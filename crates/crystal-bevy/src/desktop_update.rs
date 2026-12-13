//! Desktop releases are immutable. Only a fully verified release becomes active.
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};

const SITE: &str = "https://geothite.ryanculligan.com/downloads/updates";
const KEY: [u8; 32] = [
    0x93, 0x0D, 0x10, 0xB2, 0x2B, 0xE0, 0x72, 0x79, 0x83, 0x38, 0x60, 0x32, 0x38, 0x29, 0xF4, 0x9F,
    0xF7, 0x9B, 0xD8, 0x10, 0x0B, 0x18, 0xCC, 0x21, 0xF0, 0x91, 0x97, 0x26, 0x3A, 0x71, 0x0F, 0xF7,
];
#[cfg(target_os = "macos")]
const FILES: &[&str] = &[
    "Northstar.app/Contents/MacOS/Northstar",
    "Northstar.app/Contents/Resources/core-modular.crystalpack",
    "Northstar.app/Contents/Info.plist",
    "Northstar.app/Contents/Resources/Geothite.icns",
    "Northstar.app/Contents/_CodeSignature/CodeResources",
];
#[cfg(target_os = "windows")]
const FILES: &[&str] = &["Northstar.exe", "core-modular.crystalpack"];
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const FILES: &[&str] = &["Northstar", "core-modular.crystalpack"];

#[derive(Deserialize)]
struct Release {
    version: u64,
    platform: String,
    files: Vec<String>,
}

fn release(bytes: &[u8]) -> Result<Release> {
    let (signature, body) = bytes.split_at_checked(64).context("short update")?;
    UnparsedPublicKey::new(&ED25519, KEY)
        .verify(body, signature)
        .map_err(|_| anyhow::anyhow!("untrusted update"))?;
    let item: Release = serde_json::from_slice(body)?;
    ensure!(item.platform == std::env::consts::OS && item.files.len() == FILES.len());
    ensure!(
        item.files
            .iter()
            .all(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
    );
    Ok(item)
}

fn digest(file: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut fs::File::open(file)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn fetch(agent: &ureq::Agent, name: &str, limit: u64) -> Result<impl Read> {
    let response = agent.get(&format!("{SITE}/{name}")).call()?;
    ensure!(response.status() == 200);
    Ok(response.into_reader().take(limit))
}

fn stage(root: &Path, current: u64) -> Result<()> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(240))
        .build();
    let mut bytes = Vec::new();
    fetch(&agent, &format!("{}.signed", std::env::consts::OS), 4096)?.read_to_end(&mut bytes)?;
    let next = release(&bytes)?;
    if next.version <= current {
        return Ok(());
    }
    fs::create_dir_all(root)?;
    let scratch = root.join(format!(".stage-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&scratch)?;
    let result = install(&agent, root, &scratch, &next, &bytes);
    let _ = fs::remove_dir_all(&scratch);
    result
}

fn install(
    agent: &ureq::Agent,
    root: &Path,
    scratch: &Path,
    next: &Release,
    bytes: &[u8],
) -> Result<()> {
    for (name, expected) in FILES.iter().zip(&next.files) {
        let path = scratch.join(name);
        fs::create_dir_all(path.parent().context("update path")?)?;
        let mut file = fs::File::create_new(&path)?;
        std::io::copy(&mut fetch(agent, expected, 512 << 20)?, &mut file)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        ensure!(digest(&path)? == *expected, "incomplete download");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(scratch.join(FILES[0]), fs::Permissions::from_mode(0o755))?;
    }
    let status = Command::new(scratch.join(FILES[0]))
        .arg("--check-installation")
        .status()?;
    ensure!(status.success(), "update failed installation check");
    fs::write(scratch.join("release.signed"), bytes)?;
    fs::rename(scratch, root.join(next.version.to_string()))?;
    Ok(())
}

fn candidate(root: &Path, current: u64) -> Option<PathBuf> {
    let mut versions: Vec<_> = fs::read_dir(root)
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u64>().ok())
        .filter(|v| *v > current)
        .collect();
    versions.sort_unstable();
    versions.into_iter().rev().find_map(|v| {
        let path = root.join(v.to_string());
        let info = release(&fs::read(path.join("release.signed")).ok()?).ok()?;
        if info.version != v
            || !FILES
                .iter()
                .zip(info.files)
                .all(|(name, hash)| digest(&path.join(name)).ok() == Some(hash))
        {
            return None;
        }
        Some(path.join(FILES[0]))
    })
}

/// Start the newest trusted client if available. Network failures never block play.
pub(super) fn start() -> bool {
    let Some(version) = option_env!("NORTHSTAR_RELEASE").and_then(|s| s.parse::<u64>().ok()) else {
        return false;
    };
    let Some(root) =
        super::desktop_paths::save_root().map(|p| p.with_file_name("northstar-updates"))
    else {
        return false;
    };
    if let Some(executable) = candidate(&root, version) {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let _ = Command::new(executable).exec();
        }
        #[cfg(windows)]
        if Command::new(executable).spawn().is_ok() {
            return true;
        }
    }
    let _ = std::thread::Builder::new()
        .name("Northstar update".into())
        .spawn(move || {
            if let Err(error) = stage(&root, version) {
                eprintln!("Skipping update: {error:#}");
            }
        });
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_updates_never_run() {
        assert!(release(&[]).is_err());
        assert!(release(&[0; 128]).is_err());
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(root.join("99")).unwrap();
        fs::write(root.join("99/release.signed"), [0; 128]).unwrap();
        assert!(candidate(&root, 1).is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
