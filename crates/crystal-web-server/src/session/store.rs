//! One private file per player. A replacement commits the cookie verifier,
//! recovery verifier and legacy retirement together. An empty record is a
//! tombstone. Never delete it automatically or an old invite could work again.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, watch};
use tokio::{task, time};
use tracing::error;

use super::{ACTIVITY_INTERVAL, IDLE};
use crate::unix_time_seconds;

const MAX_PLAYERS: usize = 65_536;
const MAX_ROW: usize = 1024;
const UNAVAILABLE: StatusCode = StatusCode::SERVICE_UNAVAILABLE;

#[derive(Clone, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    pub(super) session: Option<Session>,
    pub(super) recovery: Option<String>,
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Session {
    pub(super) key: String,
    pub(super) absolute_until: u64,
    pub(super) idle_until: u64,
    pub(super) retry_until: u64,
}

impl Session {
    pub(super) fn expires_at(&self) -> u64 {
        self.absolute_until.min(self.idle_until)
    }

    pub(super) fn touch(&mut self, now: u64) {
        self.idle_until = self.absolute_until.min(now.saturating_add(IDLE));
    }
}

struct Binding {
    player: u64,
    expires: watch::Sender<u64>,
}

pub(super) struct Registry {
    directory: PathBuf,
    _lock: File,
    records: HashMap<u64, Record>,
    active: HashMap<String, Binding>,
    paused: bool,
    failed: bool,
}

#[derive(Clone)]
pub(crate) struct Store {
    inner: Arc<Mutex<Registry>>,
    pub(super) migration_deadline: Option<u64>,
}

impl Store {
    /// Acquire the exclusive volume lock and load all records before admitting
    /// players. Invalid, oversized or unreadable state prevents startup.
    pub(crate) fn open(data: &Path, migration_deadline: Option<u64>) -> Result<Self> {
        let registry = Registry::open(data).context("open private browser sessions")?;
        let inner = Arc::new(Mutex::new(registry));
        let weak = Arc::downgrade(&inner);
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                loop {
                    time::sleep(Duration::from_secs(5)).await;
                    let Some(inner) = weak.upgrade() else { break };
                    let mut registry = inner.lock_owned().await;
                    if registry.failed {
                        break;
                    }
                    let _ = task::spawn_blocking(move || {
                        if registry.apply_revocations().is_err() {
                            registry.fail_closed();
                        }
                    })
                    .await;
                }
            });
        }
        Ok(Self {
            inner,
            migration_deadline,
        })
    }

    /// Bind an origin-checked upgrade to the current cookie, never to a URL.
    pub(crate) async fn authenticate(&self, headers: &HeaderMap) -> Result<Lease, StatusCode> {
        let key = super::read_cookie(headers)?.ok_or(StatusCode::UNAUTHORIZED)?;
        let registry = self.inner.lock().await;
        registry.available()?;
        let now = unix_time_seconds().map_err(|_| UNAVAILABLE)?;
        let player = registry.player(&key, now).ok_or(StatusCode::UNAUTHORIZED)?;
        Ok(Lease {
            user_id: format!("player-{player}"),
            expires: registry.active[&key].expires.subscribe(),
            key,
            store: self.clone(),
            next_touch: AtomicU64::new(now + ACTIVITY_INTERVAL.as_secs()),
        })
    }

    // Keep the guard on the blocking thread through fsync and publication.
    // A disconnected HTTP caller cannot cancel only half of an exchange.
    pub(super) async fn transaction<T: Send + 'static>(
        &self,
        apply: impl FnOnce(&mut Registry) -> Result<T, StatusCode> + Send + 'static,
    ) -> Result<T, StatusCode> {
        let mut registry = Arc::clone(&self.inner).lock_owned().await;
        registry.available()?;
        task::spawn_blocking(move || apply(&mut registry))
            .await
            .map_err(|_| UNAVAILABLE)?
    }
}

/// The registry owns the sole sender for this exact session. Removing it
/// wakes every pending upgrade and connected socket, including quiet ones.
pub(crate) struct Lease {
    user_id: String,
    key: String,
    expires: watch::Receiver<u64>,
    next_touch: AtomicU64,
    store: Store,
}

impl Lease {
    pub(crate) fn user_id(&self) -> &str {
        &self.user_id
    }

    pub(crate) async fn revoked(&self) {
        let mut expires = self.expires.clone();
        loop {
            let Ok(now) = unix_time_seconds() else { return };
            let left = (*expires.borrow_and_update()).saturating_sub(now);
            if left == 0 {
                return;
            }
            tokio::select! {
                _ = time::sleep(Duration::from_secs(left.min(60))) => {}
                result = expires.changed() => if result.is_err() { return; }
            }
        }
    }

    /// Call for accepted player actions only. Heartbeats never refresh idle time.
    pub(crate) fn activity(&self) {
        let Ok(now) = unix_time_seconds() else { return };
        let next = self.next_touch.load(Ordering::Relaxed);
        if now < next
            || self
                .next_touch
                .compare_exchange(
                    next,
                    now + ACTIVITY_INTERVAL.as_secs(),
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                )
                .is_err()
        {
            return;
        }
        let store = self.store.clone();
        let key = self.key.clone();
        task::spawn(async move {
            let _ = store
                .transaction(move |registry| {
                    let now = unix_time_seconds().map_err(|_| UNAVAILABLE)?;
                    let Some(player) = registry.player(&key, now) else {
                        return Ok(());
                    };
                    let mut record = registry.record(player)?;
                    if let Some(session) = &mut record.session {
                        session.touch(now);
                        registry.commit(player, record)?;
                    }
                    Ok(())
                })
                .await;
        });
    }
}

impl Registry {
    fn open(data: &Path) -> Result<Self> {
        let directory = data.join("sessions");
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.recursive(true).create(&directory)?;
        ensure!(
            directory.symlink_metadata()?.is_dir(),
            "invalid sessions directory"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;
        }
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join(".lock"))?;
        lock.try_lock()
            .context("another server owns browser sessions")?;
        let mut registry = Self {
            directory,
            _lock: lock,
            records: HashMap::new(),
            active: HashMap::new(),
            paused: false,
            failed: false,
        };
        for entry in fs::read_dir(&registry.directory)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_str().context("invalid session file name")?;
            if matches!(name, ".lock" | ".pending" | "revoke" | "revoke.new") {
                continue;
            }
            ensure!(
                entry.file_type()?.is_file(),
                "invalid entry in session storage"
            );
            ensure!(
                registry.records.len() < MAX_PLAYERS,
                "session capacity exceeded"
            );
            let id = name.strip_suffix(".json").context("unknown session file")?;
            let player = super::player_number(id)
                .ok()
                .context("invalid session player")?;
            let bytes = read_bounded(&entry.path(), MAX_ROW)?;
            let row: Record = serde_json::from_slice(&bytes)
                .ok()
                .context("invalid session data")?;
            if let Some(session) = &row.session {
                ensure!(
                    super::is_handle(&session.key)
                        && !registry.active.contains_key(&session.key)
                        && session.idle_until <= session.absolute_until
                        && session.retry_until <= session.absolute_until,
                    "invalid session binding"
                );
            }
            ensure!(
                row.recovery.as_deref().is_none_or(super::is_handle),
                "invalid recovery data"
            );
            registry.publish(player, row);
        }
        registry.apply_revocations()?;
        Ok(registry)
    }

    fn available(&self) -> Result<(), StatusCode> {
        if self.failed || self.paused {
            Err(UNAVAILABLE)
        } else {
            Ok(())
        }
    }

    fn fail_closed(&mut self) {
        self.failed = true;
        self.active.clear();
        error!("browser session storage unavailable; online access disabled until restart");
    }

    pub(super) fn player(&self, key: &str, now: u64) -> Option<u64> {
        let binding = self.active.get(key)?;
        (*binding.expires.borrow() > now).then_some(binding.player)
    }

    pub(super) fn record(&self, player: u64) -> Result<Record, StatusCode> {
        self.records
            .get(&player)
            .cloned()
            .ok_or(StatusCode::UNAUTHORIZED)
    }

    pub(super) fn contains(&self, player: u64) -> bool {
        self.records.contains_key(&player)
    }

    fn publish(&mut self, player: u64, record: Record) {
        let next = record.session.as_ref().map(|session| session.key.as_str());
        if let Some(old) = self
            .records
            .get(&player)
            .and_then(|row| row.session.as_ref())
        {
            if Some(old.key.as_str()) != next {
                self.active.remove(&old.key);
            }
        }
        if let Some(session) = &record.session {
            let expires = session.expires_at();
            let binding = self
                .active
                .entry(session.key.clone())
                .or_insert_with(|| Binding {
                    player,
                    expires: watch::channel(expires).0,
                });
            binding.expires.send_replace(expires);
        }
        self.records.insert(player, record);
    }

    pub(super) fn commit(&mut self, player: u64, row: Record) -> Result<(), StatusCode> {
        if self.records.get(&player) == Some(&row) {
            return Ok(());
        }
        if !self.contains(player) && self.records.len() >= MAX_PLAYERS {
            return Err(UNAVAILABLE);
        }
        if row
            .session
            .as_ref()
            .and_then(|session| self.active.get(&session.key))
            .is_some_and(|binding| binding.player != player)
        {
            return Err(UNAVAILABLE);
        }
        if self.write(player, &row).is_err() {
            self.fail_closed();
            return Err(UNAVAILABLE);
        }
        self.publish(player, row);
        Ok(())
    }

    fn write(&self, player: u64, row: &Record) -> Result<()> {
        let pending = self.directory.join(".pending");
        match fs::remove_file(&pending) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let mut options = File::options();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&pending)?;
        file.write_all(&serde_json::to_vec(row)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(pending, self.directory.join(format!("{player}.json")))?;
        #[cfg(unix)]
        File::open(&self.directory)?.sync_all()?;
        Ok(())
    }

    // Operator writes revoke.new privately, then renames to revoke atomically.
    // The directive "all" also pauses admission for as long as it is present.
    fn apply_revocations(&mut self) -> Result<()> {
        let bytes = match read_bounded(&self.directory.join("revoke"), MAX_PLAYERS * 22) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.paused = false;
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        let text = std::str::from_utf8(&bytes)?;
        let mut players = Vec::new();
        let mut pause = false;
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            if line == "all" {
                pause = true;
            } else {
                players.push(
                    super::player_number(line)
                        .ok()
                        .context("invalid revocation")?,
                );
            }
        }
        if pause && !self.paused {
            self.active.clear();
            players.extend(self.records.keys().copied());
        }
        self.paused = pause;
        for player in players {
            self.commit(player, Record::default())
                .map_err(|_| anyhow::anyhow!("cannot revoke session"))?;
        }
        Ok(())
    }
}

fn read_bounded(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "session data too large",
        ));
    }
    Ok(bytes)
}
