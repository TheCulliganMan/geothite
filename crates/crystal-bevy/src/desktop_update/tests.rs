use super::*;
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::path::PathBuf;

const BASE: u64 = 2_000_000_000;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!("northstar-update-{}", Uuid::new_v4()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn manual_and_automatic_requests_share_one_download() {
    let now = Instant::now();
    let mut update = Update {
        status: Status::Idle,
        next_check: None,
    };
    assert!(update.begin(Request::Scheduled, now));
    for status in [
        Status::Checking,
        Status::Downloading {
            version: BASE,
            file: 1,
            total: 2,
            percent: None,
            bytes: 0,
        },
        Status::Verifying(BASE),
        Status::Ready(BASE),
        Status::Unavailable,
    ] {
        update.set(status, now);
        assert!(!update.begin(Request::Manual, now));
        assert!(!update.begin(Request::Scheduled, now));
    }
}

#[test]
fn offline_start_and_long_sessions_recheck_without_blocking_manual_requests() {
    let now = Instant::now();
    let mut update = Update {
        status: Status::Idle,
        next_check: None,
    };
    for (status, delay) in [
        (Status::Failed, Duration::from_mins(5)),
        (Status::NoSpace, Duration::from_hours(1)),
        (Status::Current(SystemTime::now()), Duration::from_hours(6)),
    ] {
        update.set(status, now);
        assert!(!update.begin(Request::Scheduled, now + delay - Duration::from_secs(1)));
        assert!(update.begin(Request::Scheduled, now + delay));
        update.set(status, now);
        assert!(update.begin(Request::Manual, now));
    }
}

#[test]
fn downloads_bound_bytes_and_report_progress() -> Result<()> {
    let root = Fixture::new()?;
    let path = root.0.join("partial");
    let data = vec![42; 256 * 1024];
    let mut progress = Vec::new();
    download(
        &data[..],
        &mut File::create(&path)?,
        Some(data.len() as u64),
        |p, _| progress.push(p),
    )?;
    assert_eq!(progress, [Some(0), Some(50), Some(100)]);
    assert_eq!(fs::read(&path)?, data);
    for length in [0, 2, 8, FILE_LIMIT + 1] {
        assert!(download(&b"abc"[..], &mut File::create(&path)?, Some(length), |_, _| {}).is_err());
    }
    download(&data[..], &mut File::create(&path)?, None, |p, bytes| {
        assert_eq!(p, None);
        assert!(bytes == 0 || bytes == data.len() as u64);
    })?;
    Ok(())
}

fn sign(key: &Ed25519KeyPair, version: u64, platform: &str, files: &[String]) -> Vec<u8> {
    let body =
        serde_json::json!({ "version":version, "platform":platform, "files":files }).to_string();
    [key.sign(body.as_bytes()).as_ref(), body.as_bytes()].concat()
}

fn write_release(path: &Path, version: u64, key: &Ed25519KeyPair) -> Result<()> {
    let mut hashes = Vec::new();
    for name in FILES {
        let file = path.join(name);
        fs::create_dir_all(file.parent().expect("fixture directory"))?;
        fs::write(&file, name)?;
        hashes.push(digest(&file)?);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path.join(FILES[0]), fs::Permissions::from_mode(0o755))?;
    }
    fs::write(
        path.join("release.signed"),
        sign(key, version, std::env::consts::OS, &hashes),
    )?;
    Ok(())
}

#[test]
fn invalid_updates_never_run() {
    let key = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).expect("fixture key");
    let public = key.public_key().as_ref();
    let mut files = vec!["0".repeat(64); FILES.len()];
    let signed = sign(&key, BASE, std::env::consts::OS, &files);
    assert!(release(&signed, public).is_ok());
    assert!(release(&signed, &KEY).is_err());
    assert!(release(&signed[1..], public).is_err());
    assert!(release(&[], public).is_err());
    assert!(release(&sign(&key, BASE, "other", &files), public).is_err());
    assert!(release(&sign(&key, BASE, std::env::consts::OS, &files[1..]), public).is_err());
    files[0] = "../".into();
    assert!(release(&sign(&key, BASE, std::env::consts::OS, &files), public).is_err());
}

#[test]
fn offline_fallback_repair_and_cleanup_preserve_user_data() -> Result<()> {
    let fixture = Fixture::new()?;
    let key = Ed25519KeyPair::from_seed_unchecked(&[8; 32]).expect("fixture key");
    let public = key.public_key().as_ref();
    let root = fixture.0.join("northstar-updates");
    let saves = fixture.0.join("saves");
    fs::create_dir(&saves)?;
    fs::write(saves.join("fixture.crystalsave"), b"progress")?;
    let paths = [1, 2, 3].map(|i| root.join((BASE + i).to_string()));
    for (index, path) in paths.iter().enumerate() {
        write_release(path, BASE + 1 + index as u64, &key)?;
    }
    let command = restart_command(&root, BASE + 2, public)?;
    assert_eq!(command.get_program(), paths[1].join(FILES[0]).as_os_str());
    assert!(restart_command(&root, BASE + 2, &KEY).is_err());
    let newest = || cache::candidates(&root, BASE, public).next();
    assert_eq!(newest(), Some(paths[2].join(FILES[0])));
    assert!(cache::candidates(&root, BASE + 3, public).next().is_none());
    fs::write(paths[2].join(FILES[1]), b"damaged")?;
    assert!(restart_command(&root, BASE + 3, public).is_err());
    assert_eq!(newest(), Some(paths[1].join(FILES[0])));
    let scratch = root.join(format!(".pending-{}", Uuid::new_v4()));
    write_release(&scratch, BASE + 3, &key)?;
    cache::activate(&scratch, &paths[2])?;
    assert_eq!(newest(), Some(paths[2].join(FILES[0])));
    fs::create_dir(&scratch)?;
    fs::write(scratch.join("release.signed"), b"incomplete")?;
    fs::write(paths[0].join("unrelated"), b"keep")?;
    cache::maintain(&root, BASE + 3, public)?;
    assert!(!scratch.exists());
    assert!(!paths[0].join(FILES[0]).exists());
    assert_eq!(fs::read(paths[0].join("unrelated"))?, b"keep");
    assert_eq!(fs::read(saves.join("fixture.crystalsave"))?, b"progress");
    assert_eq!(cache::candidates(&root, BASE, public).count(), 2);
    Ok(())
}
