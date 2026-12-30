//! Small update entry point for existing clients with a 512 MiB file limit.
//! The signed feed authenticates this binary, which pins the complete installer
//! and every game file. A previously verified install works without networking.

use std::env;
use std::fs::{self, DirBuilder, File};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

const PACKAGE: &str = env!("NORTHSTAR_INSTALLER");
const HASH: &str = env!("NORTHSTAR_INSTALLER_HASH");
const SIZE: &str = env!("NORTHSTAR_INSTALLER_SIZE");
const VERSION: &str = env!("NORTHSTAR_RELEASE");
const FILES: &str = env!("NORTHSTAR_FILE_HASHES");

#[cfg(target_os = "macos")]
const EXECUTABLE: &str = "Contents/MacOS/Northstar";
#[cfg(target_os = "linux")]
const EXECUTABLE: &str = "Northstar";

fn run(command: &mut Command) -> io::Result<()> {
    if !command.stdout(Stdio::null()).status()?.success() {
        return Err(io::Error::other(format!("failed to run {:?}", command.get_program())));
    }
    Ok(())
}

fn check_hash(path: &Path, expected: &str) -> io::Result<()> {
    if !path.symlink_metadata()?.is_file() {
        return Err(io::Error::other("expected a regular update file"));
    }
    #[cfg(target_os = "macos")]
    let mut hash = Command::new("/usr/bin/shasum");
    #[cfg(target_os = "macos")]
    hash.args(["-a", "256"]);
    #[cfg(target_os = "linux")]
    let mut hash = Command::new("/usr/bin/sha256sum");
    let result = hash.stdin(File::open(path)?).output()?;
    let digest = result.stdout.split(|&byte| byte == b' ').next();
    if !result.status.success() || digest != Some(expected.as_bytes()) {
        return Err(io::Error::other(format!("checksum mismatch for {}", path.display())));
    }
    Ok(())
}

fn verify(app: &Path) -> io::Result<()> {
    if !app.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("expected a local application directory"));
    }
    for entry in FILES.lines() {
        let (hash, file) = entry.split_once("  ").ok_or_else(|| io::Error::other("invalid pin"))?;
        check_hash(&app.join(file), hash)?;
    }
    #[cfg(target_os = "macos")]
    run(Command::new("/usr/bin/codesign").args(["--verify", "--strict"]).arg(app))?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn unpack(package: &Path, scratch: &Path) -> io::Result<PathBuf> {
    let expanded = scratch.join("expanded");
    run(Command::new("/usr/sbin/pkgutil").arg("--expand-full").arg(package).arg(&expanded))?;
    let mut dirs = vec![expanded];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if entry.file_name() == "Northstar.app" {
                    return Ok(entry.path());
                }
                dirs.push(entry.path());
            }
        }
    }
    Err(io::Error::other("missing Northstar.app in installer"))
}

#[cfg(target_os = "linux")]
fn unpack(package: &Path, scratch: &Path) -> io::Result<PathBuf> {
    // The self-extractor verifies its own payload and release before installing.
    // Direct both the app and the desktop entry to this private directory.
    let data = scratch.join("data");
    run(Command::new("/bin/sh")
        .arg(package)
        .env("HOME", scratch)
        .env("XDG_DATA_HOME", &data))?;
    Ok(data.join("northstar"))
}

fn install(scratch: &Path, app: &Path) -> io::Result<()> {
    let package = scratch.join(PACKAGE);
    if let Some(local) = env::var_os("NORTHSTAR_OFFLINE_INSTALLER") {
        fs::copy(local, &package)?;
    } else {
        let url = format!("https://geothite.ryanculligan.com/downloads/{PACKAGE}?v={VERSION}");
        run(Command::new("/usr/bin/curl")
            .args(["-q", "--fail", "--silent", "--show-error", "--max-time", "1800"])
            .args(["--max-filesize", SIZE, "--output"])
            .arg(&package)
            .arg(url))?;
    }
    if package.metadata()?.len().to_string() != SIZE {
        return Err(io::Error::other("incorrect Northstar installer size"));
    }
    check_hash(&package, HASH)?;
    let candidate = unpack(&package, scratch)?;
    verify(&candidate)?;
    match fs::rename(candidate, app) {
        Ok(()) => Ok(()),
        // A simultaneous launch may already have installed these exact bytes.
        Err(_) if app.try_exists()? => verify(app),
        Err(error) => Err(error),
    }
}

fn prepare() -> io::Result<PathBuf> {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("missing absolute home directory"))?;
    #[cfg(target_os = "macos")]
    let root = home.join("Library/Application Support/Geothite/mac-releases").join(HASH);
    #[cfg(target_os = "linux")]
    let root = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"))
        .join("geothite/linux-releases")
        .join(HASH);
    #[cfg(target_os = "macos")]
    let app = root.join("Northstar.app");
    #[cfg(target_os = "linux")]
    let app = root.join("northstar");
    if app.try_exists()? {
        verify(&app)?;
    } else {
        DirBuilder::new().recursive(true).mode(0o700).create(&root)?;
        let scratch = root.join(format!(".pending-{}", process::id()));
        DirBuilder::new().mode(0o700).create(&scratch)?;
        let result = install(&scratch, &app);
        let _ = fs::remove_dir_all(scratch);
        result?;
    }
    Ok(app.join(EXECUTABLE))
}

fn main() -> io::Result<()> {
    Err(Command::new(prepare()?)
        .env_remove("NORTHSTAR_OFFLINE_INSTALLER")
        .args(env::args_os().skip(1))
        .exec())
}
