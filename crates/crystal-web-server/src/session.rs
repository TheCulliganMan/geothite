//! Same-origin, cookie-only browser sessions for the public player.
//! The router checks the exact Origin, request size and rate before dispatch.

mod store;
#[cfg(test)]
mod tests;

use std::time::Duration;

use axum::Json;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub(super) use store::{Lease, Store};
use store::{Record, Registry, Session};

const COOKIE_NAME: &str = "__Host-geothite";
const DAY: u64 = 86_400;
const IDLE: u64 = 30 * DAY;
const LIFETIME: u64 = 180 * DAY;
const RETRY_WINDOW: u64 = 600;
const ACTIVITY_INTERVAL: Duration = Duration::from_secs(15 * 60);

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Request {
    Resume {},
    Create {},
    Migrate {
        player_id: String,
        token: String,
        attempt: String,
    },
    RecoveryCode {},
    Recover {
        player_id: String,
        recovery_code: String,
        attempt: String,
    },
    Logout {},
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Reply {
    player_id: String,
    expires_at: u64,
    migration_deadline: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recovery_code: Option<String>,
}

impl Store {
    /// Process an origin-checked JSON request. Never echo submitted values on errors.
    pub(super) async fn post(&self, headers: &HeaderMap, body: &[u8], secret: &str) -> Response {
        let mut response = match self.process(headers, body, secret).await {
            Ok(response) => response,
            Err(status) => status.into_response(),
        };
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        response
    }

    async fn process(
        &self,
        headers: &HeaderMap,
        body: &[u8],
        secret: &str,
    ) -> Result<Response, StatusCode> {
        if !single_header(headers, "x-geothite-session", "1") {
            return Err(StatusCode::FORBIDDEN);
        }
        if !single_header(headers, CONTENT_TYPE.as_str(), "application/json") {
            return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
        }
        if body.len() > 4096 {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let request: Request = serde_json::from_slice(body).map_err(|_| StatusCode::BAD_REQUEST)?;
        let cookie = read_cookie(headers)?;
        let secret = secret.to_owned();
        let deadline = self.migration_deadline;
        self.transaction(move |registry| {
            let now = super::unix_time_seconds().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
            let current = cookie.as_ref().and_then(|key| registry.player(key, now));
            let mut new_cookie = None;
            let mut code = None;
            let (player, record) = match request {
                Request::Logout {} => {
                    if let Some(player) = current {
                        let mut record = registry.record(player)?;
                        record.session = None;
                        registry.commit(player, record)?;
                    }
                    return Ok((
                        [(SET_COOKIE, cookie_header("", 0)?)],
                        StatusCode::NO_CONTENT,
                    )
                        .into_response());
                }
                Request::Create {} => {
                    if current.is_some() {
                        return Err(StatusCode::CONFLICT);
                    }
                    let player = (Uuid::new_v4().as_u128() as u64) | 1;
                    if registry.contains(player) {
                        return Err(StatusCode::SERVICE_UNAVAILABLE);
                    }
                    let handle = random_handle();
                    let record = Record::new(&handle, now, 0);
                    new_cookie = Some(handle);
                    (player, record)
                }
                Request::Resume {} | Request::RecoveryCode {} => {
                    let player = current.ok_or(StatusCode::UNAUTHORIZED)?;
                    let mut record = registry.record(player)?;
                    let session = record.session.as_mut().ok_or(StatusCode::UNAUTHORIZED)?;
                    // A successful cookie round trip retires the interrupted-response retry.
                    session.retry_until = 0;
                    session.touch(now);
                    if matches!(request, Request::RecoveryCode {}) {
                        let value = random_handle();
                        record.recovery = Some(digest(&value));
                        code = Some(value);
                    }
                    (player, record)
                }
                Request::Migrate {
                    player_id,
                    token,
                    attempt,
                } => {
                    if !deadline.is_some_and(|end| now < end) {
                        return Err(StatusCode::GONE);
                    }
                    let player = player_number(&player_id)?;
                    let user = super::verify_user_token(&secret, &token)
                        .map_err(|_| StatusCode::UNAUTHORIZED)?;
                    if user != format!("player-{player}") {
                        return Err(StatusCode::UNAUTHORIZED);
                    }
                    let handle = derive(&secret, b"migration", player, &token, &attempt)?;
                    let record = if registry.contains(player) {
                        registry.retry(player, &handle, now)?
                    } else {
                        Record::new(&handle, now, now + RETRY_WINDOW)
                    };
                    new_cookie = Some(handle);
                    (player, record)
                }
                Request::Recover {
                    player_id,
                    recovery_code,
                    attempt,
                } => {
                    let player = player_number(&player_id)?;
                    if !is_handle(&recovery_code) {
                        return Err(StatusCode::UNAUTHORIZED);
                    }
                    let handle = derive(&secret, b"recovery", player, &recovery_code, &attempt)?;
                    let next = derive(&secret, b"new-code", player, &recovery_code, &attempt)?;
                    let prior = registry.record(player)?;
                    let record = if prior.recovery.as_deref().is_some_and(|expected| {
                        super::constant_time_equal(
                            expected.as_bytes(),
                            digest(&recovery_code).as_bytes(),
                        )
                    }) {
                        let mut record = Record::new(&handle, now, now + RETRY_WINDOW);
                        record.recovery = Some(digest(&next));
                        record
                    } else {
                        registry.retry(player, &handle, now)?
                    };
                    new_cookie = Some(handle);
                    code = Some(next);
                    (player, record)
                }
            };
            if current.is_some_and(|id| id != player) {
                return Err(StatusCode::CONFLICT);
            }
            let session = record.session.as_ref().ok_or(StatusCode::UNAUTHORIZED)?;
            let mut response = Json(Reply {
                player_id: player.to_string(),
                expires_at: session.expires_at(),
                migration_deadline: deadline,
                recovery_code: code,
            })
            .into_response();
            if let Some(value) = new_cookie {
                response.headers_mut().insert(
                    SET_COOKIE,
                    cookie_header(&value, session.absolute_until.saturating_sub(now))?,
                );
            }
            registry.commit(player, record)?;
            Ok(response)
        })
        .await
    }
}

impl Record {
    fn new(handle: &str, now: u64, retry_until: u64) -> Self {
        Self {
            session: Some(Session {
                key: digest(handle),
                absolute_until: now + LIFETIME,
                idle_until: now + IDLE,
                retry_until,
            }),
            recovery: None,
        }
    }
}

impl Registry {
    fn retry(&self, player: u64, handle: &str, now: u64) -> Result<Record, StatusCode> {
        let record = self.record(player)?;
        let session = record.session.as_ref().ok_or(StatusCode::UNAUTHORIZED)?;
        if session.retry_until <= now
            || session.expires_at() <= now
            || session.key != digest(handle)
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(record)
    }
}

fn single_header(headers: &HeaderMap, name: &str, expected: &str) -> bool {
    let all = headers.get_all(name);
    let mut values = all.iter();
    values
        .next()
        .is_some_and(|value| value.as_bytes() == expected.as_bytes())
        && values.next().is_none()
}

fn cookie_header(value: &str, seconds: u64) -> Result<HeaderValue, StatusCode> {
    let mut header = HeaderValue::from_str(&format!(
        "{COOKIE_NAME}={value}; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age={seconds}"
    ))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    header.set_sensitive(true);
    Ok(header)
}

fn read_cookie(headers: &HeaderMap) -> Result<Option<String>, StatusCode> {
    let mut key = None;
    for header in headers.get_all(COOKIE) {
        let line = header.to_str().map_err(|_| StatusCode::BAD_REQUEST)?;
        for part in line.split(';') {
            let Some((name, value)) = part.trim().split_once('=') else {
                continue;
            };
            if name != COOKIE_NAME {
                continue;
            }
            if key.is_some() || !is_handle(value) {
                return Err(StatusCode::BAD_REQUEST);
            }
            key = Some(digest(value));
        }
    }
    Ok(key)
}

fn player_number(input: &str) -> Result<u64, StatusCode> {
    input
        .parse::<u64>()
        .ok()
        .filter(|id| *id != 0 && id.to_string() == input)
        .ok_or(StatusCode::BAD_REQUEST)
}

fn is_handle(value: &str) -> bool {
    value.len() == 43
        && URL_SAFE_NO_PAD
            .decode(value)
            .is_ok_and(|bytes| bytes.len() == 32)
}

fn digest(value: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(value.as_bytes()))
}

fn random_handle() -> String {
    let mut bytes = [0_u8; 32];
    bytes[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    bytes[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

// Reproduce the same opaque answer on a lost response, even after restart.
// Each attempt requires both the high-entropy client nonce and the original
// proof. Only digests and a short retry deadline ever reach disk.
fn derive(
    secret: &str,
    purpose: &[u8],
    player: u64,
    proof: &str,
    attempt: &str,
) -> Result<String, StatusCode> {
    let nonce = Uuid::parse_str(attempt).map_err(|_| StatusCode::BAD_REQUEST)?;
    if nonce.get_version_num() != 4 || nonce.to_string() != attempt {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    mac.update(b"geothite/session/v1/");
    mac.update(purpose);
    mac.update(&player.to_be_bytes());
    mac.update(nonce.as_bytes());
    mac.update(proof.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}
