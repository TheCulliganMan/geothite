//! Desktop releases are immutable. Only a fully verified release becomes active.
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result, ensure};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

static UPDATE: Mutex<Update> = Mutex::new(Update {
    status: Status::Idle,
    next_check: None,
});

struct Update {
    status: Status,
    next_check: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Idle,
    Checking,
    Downloading {
        version: u64,
        file: usize,
        total: usize,
        percent: Option<u8>,
        bytes: u64,
    },
    Verifying(u64),
    Current(SystemTime),
    Ready(u64),
    Failed,
    Rejected,
    RestartFailed,
    NoSpace,
    Unavailable,
}

pub(crate) fn version() -> Option<u64> {
    option_env!("NORTHSTAR_RELEASE")?.parse().ok()
}

pub(crate) fn status() -> Status {
    UPDATE.lock().unwrap_or_else(|e| e.into_inner()).status
}

fn publish(state: Status) {
    UPDATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .set(state, Instant::now());
}

impl Update {
    fn set(&mut self, status: Status, now: Instant) {
        self.status = status;
        self.next_check = match status {
            Status::Current(_) => Some(now + Duration::from_hours(6)),
            Status::Failed | Status::Rejected | Status::RestartFailed => Some(now + Duration::from_mins(5)),
            Status::NoSpace => Some(now + Duration::from_hours(1)),
            _ => None,
        };
    }

    fn begin(&mut self, request: Request, now: Instant) -> bool {
        if !matches!(
            self.status,
            Status::Idle | Status::Current(_) | Status::Failed | Status::Rejected | Status::RestartFailed | Status::NoSpace
        ) || (request == Request::Scheduled && self.next_check.is_some_and(|next| now < next))
        {
            return false;
        }
        self.set(Status::Checking, now);
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Request {
    Scheduled,
    Manual,
}

/// Startup and user-initiated requests share one worker and one verified result.
pub(crate) fn check(request: Request) {
    if !UPDATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .begin(request, Instant::now())
    {
        return;
    }
    let (Some(version), Some(saves)) = (version(), crate::desktop_paths::save_root()) else {
        publish(Status::Unavailable);
        return;
    };
    let root = saves.with_file_name("northstar-updates");
    let worker = std::thread::Builder::new()
        .name("Northstar update".into())
        .spawn(move || match stage(&root, version) {
            Ok(state) => publish(state),
            Err(error) => {
                bevy::log::warn!("Northstar update failed: {error:#}");
                let full = error
                    .downcast_ref::<io::Error>()
                    .is_some_and(|e| e.kind() == io::ErrorKind::StorageFull);
                publish(if full {
                    Status::NoSpace
                } else if error.is::<Rejected>() {
                    Status::Rejected
                } else {
                    Status::Failed
                });
            }
        });
    if worker.is_err() {
        publish(Status::Failed);
    }
}

const SITE: &str = "https://geothite.ryanculligan.com/downloads/updates";
const MANIFEST_LIMIT: u64 = 4096;
const FILE_LIMIT: u64 = 512 << 20;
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

fn release(bytes: &[u8], key: &[u8]) -> Result<Release> {
    ensure!(bytes.len() as u64 <= MANIFEST_LIMIT, "oversized update");
    let (signature, body) = bytes.split_at_checked(64).context("short update")?;
    UnparsedPublicKey::new(&ED25519, key)
        .verify(body, signature)
        .map_err(|_| anyhow::anyhow!("untrusted update"))?;
    let item: Release = serde_json::from_slice(body)?;
    ensure!(item.platform == std::env::consts::OS && item.files.len() == FILES.len());
    ensure!((1_000_000_000..=9_999_999_999).contains(&item.version));
    ensure!(item.files.iter().all(|s| {
        s.len() == 64
            && s.bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    }));
    Ok(item)
}

fn digest(file: &Path) -> Result<String> {
    let metadata = file.symlink_metadata()?;
    ensure!(metadata.is_file() && (1..=FILE_LIMIT).contains(&metadata.len()));
    let mut hash = Sha256::new();
    io::copy(&mut File::open(file)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn fetch(agent: &ureq::Agent, name: &str) -> Result<ureq::Response> {
    let response = agent.get(&format!("{SITE}/{name}")).call()?;
    ensure!(response.status() == 200);
    Ok(response)
}

#[derive(Debug)]
struct Rejected;

impl std::fmt::Display for Rejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("update verification failed")
    }
}

impl std::error::Error for Rejected {}

fn stage(root: &Path, current: u64) -> Result<Status> {
    fs::create_dir_all(root)?;
    // Serialize cache repair and publication across multiple app launches.
    // The OS releases this lock even if Steam stops the process mid-download.
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join(".lock"))?;
    lock.try_lock().context("another update is in progress")?;
    cache::maintain(root, current, &KEY)?;
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(30))
        .timeout(Duration::from_secs(600))
        .build();
    let manifest = fetch(&agent, &format!("{}.signed", std::env::consts::OS))?;
    let mut bytes = Vec::new();
    manifest
        .into_reader()
        .take(MANIFEST_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    let next = release(&bytes, &KEY).context(Rejected)?;
    if next.version <= current {
        return Ok(Status::Current(SystemTime::now()));
    }
    let destination = root.join(next.version.to_string());
    if cache::verified(&destination, next.version, &KEY) {
        return Ok(Status::Ready(next.version));
    }
    let scratch = root.join(format!(".pending-{}", Uuid::new_v4()));
    fs::create_dir(&scratch)?;
    let result = install(&agent, &destination, &scratch, &next, &bytes);
    let _ = fs::remove_dir_all(&scratch);
    result?;
    Ok(Status::Ready(next.version))
}

fn download(
    mut source: impl Read,
    file: &mut File,
    length: Option<u64>,
    mut report: impl FnMut(Option<u8>, u64),
) -> Result<()> {
    ensure!(
        length.is_none_or(|n| (1..=FILE_LIMIT).contains(&n)),
        "invalid download size"
    );
    let mut buffer = vec![0; 128 * 1024];
    let mut written = 0;
    let mut last = length.map(|_| 0);
    report(last, 0);
    let mut reported = 0;
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        written += count as u64;
        ensure!(
            written <= length.unwrap_or(FILE_LIMIT),
            "oversized download"
        );
        file.write_all(&buffer[..count])?;
        let progress = length.map(|n| (100 * written / n) as u8);
        if progress != last || (length.is_none() && written - reported >= 256 * 1024) {
            report(progress, written);
            reported = written;
            last = progress;
        }
    }
    ensure!(
        written > 0 && length.is_none_or(|n| written == n),
        "incomplete download"
    );
    if reported != written {
        report(last, written);
    }
    file.sync_all()?;
    Ok(())
}

fn install(
    agent: &ureq::Agent,
    destination: &Path,
    scratch: &Path,
    next: &Release,
    bytes: &[u8],
) -> Result<()> {
    let installed_pack = crate::desktop_paths::resources(&std::env::current_exe()?)
        .map(|resources| resources.join("core-modular.crystalpack"));
    for (index, (name, expected)) in FILES.iter().zip(&next.files).enumerate() {
        let path = scratch.join(name);
        fs::create_dir_all(path.parent().context("update path")?)?;
        // A code-only release shouldn't redownload the entire game on mobile Wi-Fi.
        if index == 1
            && let Some(pack) = &installed_pack
            && digest(pack).is_ok_and(|hash| hash == *expected)
        {
            let mut file = File::create_new(&path)?;
            io::copy(&mut File::open(pack)?, &mut file)?;
            file.sync_all()?;
        } else {
            let response = fetch(agent, expected)?;
            let length = response
                .header("Content-Length")
                .map(str::parse)
                .transpose()?;
            download(
                response.into_reader(),
                &mut File::create_new(&path)?,
                length,
                |percent, bytes| {
                    publish(Status::Downloading {
                        version: next.version,
                        file: index + 1,
                        total: FILES.len(),
                        percent,
                        bytes,
                    });
                },
            )?;
        }
        publish(Status::Verifying(next.version));
        ensure!(digest(&path)? == *expected, Rejected);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(scratch.join(FILES[0]), fs::Permissions::from_mode(0o755))?;
    }
    publish(Status::Verifying(next.version));
    let status = Command::new(scratch.join(FILES[0]))
        .arg("--check-installation")
        .status()?;
    ensure!(status.success(), Rejected);
    let mut manifest = File::create_new(scratch.join("release.signed"))?;
    manifest.write_all(bytes)?;
    manifest.sync_all()?;
    drop(manifest);
    cache::activate(scratch, destination).context("activate verified update")
}

mod cache;

// Another instance may have published a newer release since the player
// saw the button. Only launch the version they accepted.
fn restart_command(root: &Path, target: u64, key: &[u8]) -> Result<Command> {
    let path = root.join(target.to_string());
    ensure!(cache::verified(&path, target, key), Rejected);
    let mut command = Command::new(path.join(FILES[0]));
    command.env("NORTHSTAR_RESTART_VERSION", target.to_string());
    Ok(command)
}

pub(crate) fn restart(target: u64) -> bool {
    if status() != Status::Ready(target) || !version().is_some_and(|v| target > v) {
        return false;
    }
    let result = (|| -> Result<()> {
        let root = crate::desktop_paths::save_root().context("missing update folder")?
            .with_file_name("northstar-updates");
        let lock = File::options().write(true).open(root.join(".lock"))?;
        lock.try_lock()?;
        let mut command = restart_command(&root, target, &KEY)?;
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            Err(command.exec().into())
        }
        #[cfg(not(unix))]
        {
            command.spawn()?;
            Ok(())
        }
    })();
    if let Err(error) = result {
        bevy::log::warn!("Northstar restart failed: {error:#}");
        publish(if error.is::<Rejected>() { Status::Rejected } else { Status::RestartFailed });
        return false;
    }
    true
}

/// Start the newest trusted client if available. Network failures never block play.
pub fn start() -> bool {
    let Some(version) = version() else {
        return false;
    };
    let Some(root) =
        super::desktop_paths::save_root().map(|p| p.with_file_name("northstar-updates"))
    else {
        return false;
    };
    if std::env::var("NORTHSTAR_RESTART_VERSION").ok().and_then(|v| v.parse().ok()) == Some(version) {
        return false;
    }
    for executable in cache::candidates(&root, version, &KEY) {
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
    false
}

#[cfg(test)]
mod tests;
