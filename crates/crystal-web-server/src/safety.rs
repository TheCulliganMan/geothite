//! Authenticated contact controls. Reports never contain chat or free text.
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, ensure};
use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use crystal_web_server::hub::{Hub, Privacy};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::fs;
use tokio::sync::Mutex;
use tracing::warn;

use super::{AppState, dispatch, unix_time_seconds};

const UNAVAILABLE: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
const DAY: u64 = 86_400;
const CONTACT_LIMIT: usize = 128;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
enum Change {
    Read {},
    Visibility { hidden: bool },
    Block { target: String, enabled: bool },
    Mute { target: String, enabled: bool },
    Report { target: String, reason: Reason },
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Reason {
    Spam,
    Harassment,
    Other,
}

#[derive(Deserialize, Serialize)]
struct Report {
    time: u64,
    reporter: String,
    target: String,
    reason: Reason,
}

#[derive(Serialize)]
pub(super) struct View {
    #[serde(flatten)]
    preferences: Privacy,
    reports: bool,
}

pub(super) struct Safety {
    directory: PathBuf,
    settings: HashMap<String, Privacy>,
    reports: Vec<Report>,
    enabled: bool,
}

impl Safety {
    pub(super) async fn open(
        directory: &Path,
        hub: &mut Hub,
        enabled: bool,
    ) -> Result<Arc<Mutex<Self>>> {
        let settings: HashMap<String, Privacy> = read(&directory.join("safety.json")).await?;
        ensure!(settings.len() <= 65_536, "too many privacy records");
        for settings in settings.values() {
            ensure!(
                settings.muted.len() <= CONTACT_LIMIT && settings.blocked.len() <= CONTACT_LIMIT,
                "oversized privacy list"
            );
        }
        hub.replace_privacy(settings.clone());
        let mut safety = Self {
            settings,
            reports: read(&directory.join("reports.json")).await?,
            enabled,
            directory: directory.to_owned(),
        };
        safety.expire().await?;
        let state = Arc::new(Mutex::new(safety));
        let weak = Arc::downgrade(&state);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(3600)).await;
                let Some(state) = weak.upgrade() else { break };
                if state.lock().await.expire().await.is_err() {
                    warn!("could not expire player reports");
                }
            }
        });
        Ok(state)
    }

    async fn expire(&mut self) -> Result<()> {
        let now = unix_time_seconds()?;
        let current = |report: &Report| now.saturating_sub(report.time) < 30 * DAY;
        if self.reports.iter().any(|report| !current(report)) {
            let kept = self
                .reports
                .iter()
                .filter(|report| current(report))
                .collect::<Vec<_>>();
            write(&self.directory, "reports.json", &kept).await?;
            self.reports.retain(current);
        }
        Ok(())
    }

    async fn apply(
        &mut self,
        state: &AppState,
        user: &str,
        change: Change,
    ) -> Result<View, StatusCode> {
        let mut preferences = self.settings.get(user).cloned().unwrap_or_default();
        let reports = self.enabled;
        let view = |preferences| View {
            preferences,
            reports,
        };
        match change {
            Change::Read {} => return Ok(view(preferences)),
            Change::Report { target, reason } => {
                if !self.enabled {
                    return Err(StatusCode::FORBIDDEN);
                }
                validate_target(user, &target)?;
                let now = unix_time_seconds().map_err(|_| UNAVAILABLE)?;
                if self.reports.len() >= 4096
                    || self
                        .reports
                        .iter()
                        .filter(|r| r.reporter == user && now.saturating_sub(r.time) < DAY)
                        .count()
                        >= 5
                {
                    return Err(StatusCode::TOO_MANY_REQUESTS);
                }
                self.reports.push(Report {
                    time: now,
                    reporter: user.into(),
                    target,
                    reason,
                });
                if write(&self.directory, "reports.json", &self.reports)
                    .await
                    .is_err()
                {
                    self.reports.pop();
                    return Err(UNAVAILABLE);
                }
                return Ok(view(preferences));
            }
            Change::Visibility { hidden } => preferences.hidden = hidden,
            Change::Block { target, enabled } => {
                contact(user, &mut preferences.blocked, target, enabled)?;
            }
            Change::Mute { target, enabled } => {
                contact(user, &mut preferences.muted, target, enabled)?;
            }
        }
        if !self.settings.contains_key(user) && self.settings.len() >= 65_536 {
            return Err(UNAVAILABLE);
        }
        let mut next = self.settings.clone();
        next.insert(user.into(), preferences.clone());
        write(&self.directory, "safety.json", &next)
            .await
            .map_err(|_| UNAVAILABLE)?;
        self.settings = next;
        let cancelled = state
            .hub
            .lock()
            .await
            .replace_privacy(self.settings.clone());
        dispatch(state, cancelled).await;
        Ok(view(preferences))
    }
}

fn validate_target(user: &str, target: &str) -> Result<(), StatusCode> {
    let number = target
        .strip_prefix("player-")
        .and_then(|id| id.parse::<u64>().ok());
    if user == target || !number.is_some_and(|id| id != 0 && target == format!("player-{id}")) {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(())
}

fn contact(
    user: &str,
    contacts: &mut std::collections::HashSet<String>,
    target: String,
    enabled: bool,
) -> Result<(), StatusCode> {
    validate_target(user, &target)?;
    if enabled {
        contacts.insert(target);
        if contacts.len() > CONTACT_LIMIT {
            return Err(StatusCode::CONFLICT);
        }
    } else {
        contacts.remove(&target);
    }
    Ok(())
}

async fn read<T: Default + DeserializeOwned>(path: &Path) -> Result<T> {
    match fs::read(path).await {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(error.into()),
    }
}

async fn write(directory: &Path, name: &str, value: &impl Serialize) -> Result<()> {
    let path = directory.join(format!(".{name}.pending"));
    let bytes = serde_json::to_vec(value)?;
    ensure!(
        bytes.len() <= 32 * 1024 * 1024,
        "private table exceeds backup limit"
    );
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(&path).await?;
    use tokio::io::AsyncWriteExt as _;
    file.write_all(&bytes).await?;
    file.sync_all().await?;
    drop(file);
    fs::rename(path, directory.join(name)).await?;
    Ok(())
}

pub(super) async fn change(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<View>, StatusCode> {
    if headers
        .get("x-geothite-session")
        .and_then(|v| v.to_str().ok())
        != Some("1")
        || headers.get("content-type").and_then(|v| v.to_str().ok()) != Some("application/json")
    {
        return Err(StatusCode::FORBIDDEN);
    }
    let change = serde_json::from_slice(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    let safety = state.safety.clone().ok_or(UNAVAILABLE)?;
    let store = state.sessions.as_ref().ok_or(UNAVAILABLE)?;
    let lease = store.authenticate(&headers).await?;
    // Finish an accepted change even when the browser disconnects mid-write.
    tokio::spawn(async move {
        let mut guard = tokio::select! {
            _ = lease.revoked() => return Err(StatusCode::UNAUTHORIZED),
            guard = safety.lock() => guard,
        };
        guard.apply(&state, lease.user_id(), change).await.map(Json)
    })
    .await
    .map_err(|_| UNAVAILABLE)?
}
