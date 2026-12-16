use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use axum::body;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::Response;
use serde_json::{Value, json};
use tokio::time;
use uuid::Uuid;

use super::{COOKIE_NAME, Store};

const KEY: &str = "test-only-key-for-browser-session-unit-tests";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("geothite-session-{}", Uuid::new_v4())))
    }

    fn open(&self) -> Store {
        Store::open(&self.0, Some(4_000_000_000)).expect("open isolated session directory")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x-geothite-session", HeaderValue::from_static("1"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers
}

async fn send(store: &Store, headers: &HeaderMap, body: Value) -> Response {
    let response = store.post(headers, body.to_string().as_bytes(), KEY).await;
    assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
    response
}

async fn payload(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = body::to_bytes(response.into_body(), 4096)
        .await
        .expect("small JSON response");
    serde_json::from_slice(&bytes).expect("valid response")
}

fn with_cookie(response: &Response) -> HeaderMap {
    let cookie = response.headers()[SET_COOKIE]
        .to_str()
        .expect("ASCII cookie");
    assert!(cookie.starts_with(&format!("{COOKIE_NAME}=")));
    for property in ["Path=/", "Secure", "HttpOnly", "SameSite=Strict"] {
        assert!(cookie.split("; ").any(|part| part == property));
    }
    assert!(!cookie.contains("Domain="));
    let mut request = headers();
    let (pair, _) = cookie.split_once(';').expect("cookie attributes");
    request.insert(COOKIE, HeaderValue::from_str(pair).expect("request cookie"));
    request
}

#[tokio::test]
async fn requires_json_and_intent_and_rejects_ambiguous_cookies() {
    let scratch = Scratch::new();
    let store = scratch.open();
    let create = json!({"action":"create"});
    let mut request = headers();
    request.remove("x-geothite-session");
    assert_eq!(
        send(&store, &request, create.clone()).await.status(),
        StatusCode::FORBIDDEN
    );
    let mut request = headers();
    request.remove(CONTENT_TYPE);
    assert_eq!(
        send(&store, &request, create.clone()).await.status(),
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
    let response = send(&store, &headers(), create.clone()).await;
    let mut request = with_cookie(&response);
    assert_eq!(
        send(&store, &request, create).await.status(),
        StatusCode::CONFLICT
    );
    let duplicate = request[COOKIE].clone();
    request.append(COOKIE, duplicate);
    assert!(store.authenticate(&request).await.is_err());
}

#[tokio::test]
async fn migration_retry_survives_restart_but_confirmation_retires_legacy_proof() {
    let scratch = Scratch::new();
    let store = scratch.open();
    let id = "18446744073709551615";
    let user = format!("player-{id}");
    let token = crate::issue_user_token(KEY, &user, 3600).expect("test token");
    let mut request = json!({
        "action":"migrate", "playerId":id, "token":token, "attempt":Uuid::new_v4()
    });
    let first = send(&store, &headers(), request.clone()).await;
    let cookie = with_cookie(&first);
    let reply = payload(first).await;
    assert_eq!(reply["playerId"], id);
    assert!(reply.get("token").is_none());
    let serialized = fs::read_to_string(scratch.0.join(format!("sessions/{id}.json")))
        .expect("persisted session");
    let (_, handle) = cookie[COOKIE]
        .to_str()
        .expect("ASCII")
        .split_once('=')
        .expect("pair");
    assert!(!serialized.contains(handle));
    assert!(!serialized.contains(&token));
    drop(store);
    let store = scratch.open();
    let retry = send(&store, &headers(), request.clone()).await;
    assert_eq!(with_cookie(&retry)[COOKIE], cookie[COOKIE]);
    let lease = store.authenticate(&cookie).await.expect("lease");
    assert_eq!(lease.user_id(), user);
    let confirmed = send(&store, &cookie, json!({"action":"resume"})).await;
    assert_eq!(payload(confirmed).await["playerId"], id);
    assert_eq!(
        send(&store, &headers(), request.clone()).await.status(),
        StatusCode::UNAUTHORIZED
    );
    request["attempt"] = json!(Uuid::new_v4());
    assert_eq!(
        send(&store, &headers(), request.clone()).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let logout = send(&store, &cookie, json!({"action":"logout"})).await;
    assert_eq!(logout.status(), StatusCode::NO_CONTENT);
    assert!(
        logout.headers()[SET_COOKIE]
            .to_str()
            .expect("ASCII")
            .contains("Max-Age=0")
    );
    time::timeout(Duration::from_secs(1), lease.revoked())
        .await
        .expect("logout wakes socket");
    assert!(store.authenticate(&cookie).await.is_err());
    assert_eq!(
        send(&store, &headers(), request).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn recovery_replaces_cookie_and_code_and_closes_sockets() {
    let scratch = Scratch::new();
    let store = scratch.open();
    let first = send(&store, &headers(), json!({"action":"create"})).await;
    let cookie = with_cookie(&first);
    let lease = store.authenticate(&cookie).await.expect("lease");
    let issued = payload(send(&store, &cookie, json!({"action":"recoveryCode"})).await).await;
    let recover = json!({
        "action":"recover", "playerId":issued["playerId"],
        "recoveryCode":issued["recoveryCode"], "attempt":Uuid::new_v4()
    });
    let replacement = send(&store, &headers(), recover.clone()).await;
    let new_cookie = with_cookie(&replacement);
    let reply = payload(replacement).await;
    assert_ne!(reply["recoveryCode"], issued["recoveryCode"]);
    time::timeout(Duration::from_secs(1), lease.revoked())
        .await
        .expect("previous lease revoked");
    assert!(store.authenticate(&cookie).await.is_err());
    assert_eq!(
        store
            .authenticate(&new_cookie)
            .await
            .expect("lease")
            .user_id(),
        lease.user_id()
    );
    let resumed = send(&store, &new_cookie, json!({"action":"resume"})).await;
    assert_eq!(payload(resumed).await["playerId"], issued["playerId"]);
    assert_eq!(
        send(&store, &headers(), recover).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn disabled_exchange_and_operator_revocation_fail_closed() {
    let scratch = Scratch::new();
    let store = Store::open(&scratch.0, None).expect("open with migration disabled");
    let migrate = json!({
        "action":"migrate", "playerId":"1", "token":"expired", "attempt":Uuid::new_v4()
    });
    assert_eq!(
        send(&store, &headers(), migrate).await.status(),
        StatusCode::GONE
    );
    let first = send(&store, &headers(), json!({"action":"create"})).await;
    let cookie = with_cookie(&first);
    drop(store);
    let control = scratch.0.join("sessions/revoke");
    fs::write(&control, "all\n").expect("write operator instruction");
    let paused = scratch.open();
    assert!(paused.authenticate(&cookie).await.is_err());
    let refused = send(&paused, &headers(), json!({"action":"create"})).await;
    assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
    drop(paused);
    fs::remove_file(control).expect("resume admission");
    assert!(scratch.open().authenticate(&cookie).await.is_err());
}
