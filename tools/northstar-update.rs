//! Small update entry point for existing clients with a 512 MiB file limit.
//! The signed feed authenticates this binary, which pins the complete installer
//! and every game file. A previously verified install works without networking.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::fs::{self, DirBuilder};
#[cfg(unix)]
use std::fs::File;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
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
#[cfg(windows)]
const EXECUTABLE: &str = "Northstar.exe";

#[cfg(windows)]
fn system_command(name: &str) -> io::Result<Command> {
    let system = env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("missing Windows system directory"))?;
    let mut command = Command::new(system.join("System32").join(name));
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    Ok(command)
}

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
    #[cfg(unix)]
    let result = hash.stdin(File::open(path)?).output()?;
    #[cfg(windows)]
    let result = system_command("certutil.exe")?
        .arg("-hashfile")
        .arg(path)
        .arg("SHA256")
        .output()?;
    // Both Unix tools print the digest first. CertUtil prints it on its
    // own line between localized diagnostics.
    #[cfg(unix)]
    let matches = result.stdout.split(|&byte| byte == b' ').next() == Some(expected.as_bytes());
    #[cfg(windows)]
    let matches = String::from_utf8_lossy(&result.stdout)
        .lines()
        .any(|line| line.replace(' ', "").eq_ignore_ascii_case(expected));
    if !result.status.success() || !matches {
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

#[cfg(windows)]
fn unpack(package: &Path, scratch: &Path) -> io::Result<PathBuf> {
    let directory = scratch.join("Northstar");
    // NSIS requires /D= to be last and unquoted, even with spaces. The
    // extraction path deliberately skips HKCU, Start and uninstaller changes.
    let mut destination = std::ffi::OsString::from("/D=");
    destination.push(&directory);
    run(Command::new(package)
        .env("NORTHSTAR_EXTRACT_ONLY", VERSION)
        .arg("/S")
        .raw_arg(destination))?;
    Ok(directory)
}

fn install(scratch: &Path, app: &Path) -> io::Result<()> {
    let package = scratch.join(PACKAGE);
    if let Some(local) = env::var_os("NORTHSTAR_OFFLINE_INSTALLER") {
        fs::copy(local, &package)?;
    } else {
        let url = format!("https://geothite.ryanculligan.com/downloads/{PACKAGE}?v={VERSION}");
        #[cfg(unix)]
        let mut curl = Command::new("/usr/bin/curl");
        #[cfg(windows)]
        let mut curl = system_command("curl.exe")?;
        run(curl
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
    #[cfg(unix)]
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
    #[cfg(windows)]
    let root = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("missing local application data directory"))?
        .join("Geothite")
        .join("windows-releases")
        .join(HASH);
    #[cfg(target_os = "macos")]
    let app = root.join("Northstar.app");
    #[cfg(any(target_os = "linux", windows))]
    let app = root.join("northstar");
    if app.try_exists()? {
        verify(&app)?;
    } else {
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        builder.mode(0o700);
        builder.recursive(true).create(&root)?;
        let scratch = root.join(format!(".pending-{}", process::id()));
        builder.recursive(false).create(&scratch)?;
        let result = install(&scratch, &app);
        let _ = fs::remove_dir_all(scratch);
        result?;
    }
    Ok(app.join(EXECUTABLE))
}

fn main() -> io::Result<()> {
    let mut command = Command::new(prepare()?);
    command.env_remove("NORTHSTAR_OFFLINE_INSTALLER").args(env::args_os().skip(1));
    #[cfg(unix)]
    return Err(command.exec());
    #[cfg(windows)]
    process::exit(command.status()?.code().unwrap_or(1));
}
