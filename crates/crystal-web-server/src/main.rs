mod healthcheck;
mod public_site;
mod safety;
mod session;
mod traffic;

use std::collections::HashMap;
use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Query, Request, State};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use crystal_web_server::clock::server_clock;
use crystal_web_server::hub::{
    ClientMessage, Delivery, Hub, MAX_RELAY_BYTES, ModpackIdentity, PROTOCOL_VERSION, ServerMessage,
};
use futures_util::{SinkExt, StreamExt};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tokio::sync::{Mutex, Notify, OwnedSemaphorePermit, Semaphore, mpsc, watch};
use tokio::time::{Instant, timeout};
use tower_http::services::{ServeDir, ServeFile};
use tracing::{info, warn};
use uuid::Uuid;

const DEFAULT_PORT: u16 = 8080;
const OUTBOUND_CAPACITY: usize = 64;
const WRITE_TIMEOUT: Duration = Duration::from_secs(2);
// Slow first-frame shader compilation must not evict an authenticated phone.
const HELLO_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(not(test))]
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);
#[cfg(test)]
const HEARTBEAT_INTERVAL: Duration = Duration::from_millis(50);
#[cfg(not(test))]
const IDLE_TIMEOUT: Duration = Duration::from_secs(45);
#[cfg(test)]
const IDLE_TIMEOUT: Duration = Duration::from_millis(200);

#[derive(Debug, Clone)]
struct Config {
    site: Option<Arc<public_site::PublicSite>>,
    root: PathBuf,
    pack_dir: PathBuf,
    data_dir: PathBuf,
    runtime_pack_path: Option<PathBuf>,
    host: IpAddr,
    port: u16,
    auth_token: Option<String>,
    auth_secret: Option<String>,
    allowed_modpacks: HashMap<String, String>,
    max_clients: usize,
}

impl Config {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut root =
            PathBuf::from(env::var("CRYSTAL_WEB_ROOT").unwrap_or_else(|_| "web-dist".into()));
        let mut pack_dir =
            PathBuf::from(env::var("CRYSTAL_PACK_DIR").unwrap_or_else(|_| "packs".into()));
        let data_dir =
            PathBuf::from(env::var("CRYSTAL_DATA_DIR").unwrap_or_else(|_| "data".into()));
        let mut host = env::var("CRYSTAL_HOST")
            .ok()
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
        let mut port = env::var("CRYSTAL_PORT")
            .ok()
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(DEFAULT_PORT);
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--dir" => root = PathBuf::from(args.next().context("--dir requires a path")?),
                "--pack-dir" => {
                    pack_dir = PathBuf::from(args.next().context("--pack-dir requires a path")?)
                }
                "--host" => host = args.next().context("--host requires an IP")?.parse()?,
                "--port" => port = args.next().context("--port requires a number")?.parse()?,
                "-h" | "--help" => {
                    println!(
                        "crystal-web-server [--dir web-dist] [--pack-dir packs] [--host 127.0.0.1] [--port 8080]\ncrystal-web-server (--healthcheck | --northstar-healthcheck) [127.0.0.1:8080]"
                    );
                    std::process::exit(0);
                }
                other => bail!("unknown argument '{other}'"),
            }
        }
        let auth_token = env::var("CRYSTAL_SERVER_TOKEN")
            .ok()
            .filter(|value| !value.is_empty());
        let mut auth_secret = env::var("CRYSTAL_AUTH_SECRET")
            .ok()
            .filter(|value| !value.is_empty());
        if let Some(path) = env::var_os("CRYSTAL_AUTH_SECRET_FILE") {
            ensure!(auth_secret.is_none(), "use only one signing secret source");
            auth_secret = Some(std::fs::read_to_string(path)?.trim_end().to_owned());
        }
        let site = env::var_os("CRYSTAL_PUBLIC_ORIGIN")
            .map(|origin| {
                let origin = origin
                    .into_string()
                    .map_err(|_| anyhow::anyhow!("invalid origin"))?;
                public_site::PublicSite::open(origin).map(Arc::new)
            })
            .transpose()?;
        if auth_token.is_some() && auth_secret.is_some() {
            bail!("set only one of CRYSTAL_SERVER_TOKEN or CRYSTAL_AUTH_SECRET");
        }
        if auth_secret.as_ref().is_some_and(|secret| secret.len() < 32) {
            bail!("CRYSTAL_AUTH_SECRET must contain at least 32 bytes");
        }
        validate_public_auth(host, auth_secret.as_deref(), site.is_some())?;
        let allowed_modpacks = parse_modpacks(&env::var("CRYSTAL_MODPACKS").unwrap_or_default())?;
        let max_clients = env::var("CRYSTAL_MAX_CLIENTS")
            .ok()
            .map(|value| value.parse())
            .transpose()
            .context("CRYSTAL_MAX_CLIENTS must be a positive integer")?
            .unwrap_or(256);
        if max_clients == 0 || max_clients > u32::MAX as usize {
            bail!("CRYSTAL_MAX_CLIENTS must be between 1 and 4294967295");
        }
        Ok(Self {
            site,
            root,
            pack_dir,
            data_dir,
            runtime_pack_path: None,
            host,
            port,
            auth_token,
            auth_secret,
            allowed_modpacks,
            max_clients,
        })
    }
}

#[derive(Clone)]
struct AppState {
    safety: Option<Arc<Mutex<safety::Safety>>>,
    sessions: Option<session::Store>,
    hub: Arc<Mutex<Hub>>,
    senders: Arc<Mutex<HashMap<Uuid, ClientSender>>>,
    config: Arc<Config>,
    ratings_dirty: mpsc::Sender<()>,
    connection_slots: Arc<Semaphore>,
    shutdown: watch::Sender<bool>,
}

#[derive(Clone)]
struct ClientSender {
    tx: mpsc::Sender<OutboundMessage>,
    disconnect: Arc<Notify>,
}

enum OutboundMessage {
    Protocol(ServerMessage),
    Binary(Vec<u8>),
}

#[derive(Debug, Deserialize)]
struct SocketQuery {
    token: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    session_mode: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    migration_deadline: Option<u64>,
    ok: bool,
    protocol_version: u16,
    clients: usize,
    queued: usize,
    sessions: usize,
    auth_required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_clients: Option<usize>,
    modpacks: Vec<ModpackIdentity>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RatingFile {
    version: u16,
    ratings: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AuthClaims {
    user_id: String,
    expires_at: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let scope = match args.first().map(String::as_str) {
        Some("--healthcheck") => Some(healthcheck::Scope::Clock),
        Some("--northstar-healthcheck") => Some(healthcheck::Scope::Northstar),
        _ => None,
    };
    if let Some(scope) = scope {
        let address = args.get(1).map(String::as_str).unwrap_or("127.0.0.1:8080");
        return healthcheck::run(address, scope).await;
    }
    if args.first().is_some_and(|arg| arg == "--issue-token") {
        let user_id = args.get(1).context("--issue-token requires a user id")?;
        let ttl_seconds = args
            .get(2)
            .map(|value| value.parse())
            .transpose()
            .context("token TTL must be seconds")?
            .unwrap_or(30 * 24 * 60 * 60_u64);
        let secret = env::var("CRYSTAL_AUTH_SECRET")
            .context("CRYSTAL_AUTH_SECRET is required to issue user tokens")?;
        println!("{}", issue_user_token(&secret, user_id, ttl_seconds)?);
        return Ok(());
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "crystal_web_server=info,tower_http=info".into()),
        )
        .init();
    let mut config = Config::parse(args)?;
    let source_pack = match env::var_os("CRYSTAL_SOURCE_PACK") {
        Some(path) => PathBuf::from(path),
        None if config.site.is_none() => config
            .root
            .join(crystal_web_server::catchable::BROWSER_PACK_FILENAME),
        None => bail!("missing private CRYSTAL_SOURCE_PACK"),
    };
    if config.site.is_some() {
        std::fs::create_dir_all(&config.data_dir)?;
        let root = config.root.canonicalize()?;
        ensure!(
            !source_pack.canonicalize()?.starts_with(&root)
                && !config.data_dir.canonicalize()?.starts_with(&root),
            "private input and data must be outside public root"
        );
    }
    let data_dir = config.data_dir.clone();
    let site = config.site.clone();
    let online = site.as_ref().is_none_or(|site| site.online);
    let sessions = site
        .as_ref()
        .filter(|site| site.online)
        .map(|site| session::Store::open(&data_dir, site.migration_deadline))
        .transpose()?;
    let (catchable_path, identity) = tokio::task::spawn_blocking(move || -> Result<_> {
        if let Some(site) = &site {
            public_site::verify_pack(&source_pack, &site.raw)?;
        }
        let (hosted, identity) = crystal_web_server::catchable::prepare(&source_pack, &data_dir)?;
        if let Some(site) = &site {
            public_site::verify_pack(&hosted, &site.hosted)?;
            ensure!(
                identity.content_hash == site.content,
                "unexpected multiplayer pack identity"
            );
        }
        Ok((hosted, identity))
    })
    .await
    .context("catchable pack builder panicked")??;
    config.runtime_pack_path = Some(catchable_path.clone());
    config.allowed_modpacks.insert(
        identity.runtime_modpack_id.clone(),
        identity.content_hash.clone(),
    );
    info!(modpack=%identity.runtime_modpack_id, hash=%identity.content_hash, "All 251 catchable multiplayer pack with server clock ready");
    let config = Arc::new(config);
    let mut hub = Hub::default();
    if online {
        hub.replace_ratings(load_ratings(&config.data_dir).await?)
            .map_err(anyhow::Error::msg)?;
        hub.replace_directory(load_directory(&config.data_dir).await?)
            .map_err(anyhow::Error::msg)?;
        hub.replace_standings(load_standings(&config.data_dir).await?)
            .map_err(anyhow::Error::msg)?;
    }
    let safety = match &config.site {
        Some(site) if online => {
            Some(safety::Safety::open(&config.data_dir, &mut hub, site.reports).await?)
        }
        _ => None,
    };
    let hub = Arc::new(Mutex::new(hub));
    let (ratings_dirty, ratings_rx) = mpsc::channel(1);
    let persistence_task = tokio::spawn(rating_persistence_task(
        Arc::clone(&hub),
        config.data_dir.clone(),
        ratings_rx,
    ));
    let state = AppState {
        safety,
        sessions,
        hub,
        senders: Arc::new(Mutex::new(HashMap::new())),
        config: Arc::clone(&config),
        ratings_dirty,
        connection_slots: Arc::new(Semaphore::new(config.max_clients)),
        shutdown: watch::channel(false).0,
    };
    let static_files = ServeDir::new(&config.root)
        .precompressed_gzip()
        .append_index_html_on_directories(true);
    let app = Router::new()
        .route_service("/tui", ServeFile::new(config.root.join("tui/index.html")))
        .route_service("/tui/", ServeFile::new(config.root.join("tui/index.html")))
        .route_service(
            "/realtime-clock.browser.crystalpack",
            ServeFile::new(catchable_path).precompressed_gzip(),
        )
        .route("/healthz", get(health))
        .route("/v1/clock", get(server_clock))
        .route("/v1/status", get(status))
        .route("/v1/session", post(browser_session))
        .route("/v1/ws", get(websocket));
    let app = if config.site.is_none() {
        app.route_service("/flygon", ServeFile::new(config.root.join("flygon.html")))
            .route_service("/flygon/", ServeFile::new(config.root.join("flygon.html")))
            .nest_service("/packs", ServeDir::new(&config.pack_dir))
    } else {
        app.route("/v1/safety", post(safety::change))
    };
    let app = app
        .fallback_service(static_files)
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&config),
            cache_policy_headers,
        ))
        .with_state(state.clone());
    let address = SocketAddr::new(config.host, config.port);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .with_context(|| format!("bind http://{address}"))?;
    info!(%address, web_root=%config.root.display(), pack_dir=%config.pack_dir.display(), "Rust multiplayer server ready");
    let shutdown = state.shutdown.clone();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown_signal().await;
        shutdown.send_replace(true);
    })
    .await?;
    // Upgraded WebSockets outlive Axum's HTTP connection drain. Wait for their
    // cleanup (including pending rating notifications) before stopping persistence.
    let _drained = timeout(
        Duration::from_secs(10),
        state
            .connection_slots
            .acquire_many(config.max_clients as u32),
    )
    .await
    .context("WebSocket shutdown timed out")??;
    drop(_drained);
    drop(state);
    timeout(Duration::from_secs(2), persistence_task)
        .await
        .context("rating persistence shutdown timed out")?
        .context("rating persistence task failed")?;
    Ok(())
}

async fn health() -> &'static str {
    "ok\n"
}

async fn cache_policy_headers(
    State(config): State<Arc<Config>>,
    request: Request,
    next: Next,
) -> Response {
    let asset_path = request.uri().path().trim_start_matches('/').to_owned();
    let policy = cache_policy(request.uri().path());
    let page_request = !request.uri().path().starts_with("/v1/");
    let head = request.method() == axum::http::Method::HEAD;
    // Never pass a raw request URI, cookie or body to access tracing.
    let denied = config
        .site
        .as_ref()
        .and_then(|site| site.check(&request).err());
    let mut response = match denied {
        Some(status) => status.into_response(),
        None => next.run(request).await,
    };
    if page_request && response.status() == StatusCode::NOT_FOUND {
        response = not_found_page(head);
    }
    if response.status() == StatusCode::OK && page_request {
        let decoded_size = if response.headers().contains_key("content-encoding") {
            if asset_path
                .split('/')
                .all(|part| !matches!(part, "." | ".."))
            {
                let path = if asset_path == "realtime-clock.browser.crystalpack" {
                    config
                        .runtime_pack_path
                        .clone()
                        .unwrap_or_else(|| config.root.join(&asset_path))
                } else {
                    config.root.join(&asset_path)
                };
                tokio::fs::metadata(path)
                    .await
                    .ok()
                    .filter(|meta| meta.is_file())
                    .map(|meta| meta.len())
            } else {
                None
            }
        } else {
            response
                .headers()
                .get("content-length")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
        };
        if let Some(size) = decoded_size {
            response.headers_mut().insert(
                "x-asset-bytes",
                HeaderValue::from_str(&size.to_string()).unwrap(),
            );
        }
    }
    if response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED {
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static(policy));
    } else {
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
        .headers_mut()
        .insert("origin-agent-cluster", HeaderValue::from_static("?1"));
    response.headers_mut().insert(
        "permissions-policy",
        HeaderValue::from_static(
            "tools=(self), camera=(), microphone=(), geolocation=(), payment=(), usb=()",
        ),
    );
    for (name, value) in [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "SAMEORIGIN"),
        ("referrer-policy", "no-referrer"),
        (
            "content-security-policy",
            "frame-ancestors 'self'; object-src 'none'; base-uri 'self'; form-action 'self'",
        ),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    if let Some(site) = &config.site {
        site.headers(&format!("/{asset_path}"), response.headers_mut());
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            response
                .headers_mut()
                .insert("retry-after", HeaderValue::from_static("60"));
        }
    }
    response
}

fn not_found_page(head: bool) -> Response {
    let mut response = (
        StatusCode::NOT_FOUND,
        [(CACHE_CONTROL, "no-store")],
        Html("<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>404</title><body><h1>404</h1><p>Page not found.</p></body></html>"),
    ).into_response();
    if head {
        *response.body_mut() = axum::body::Body::empty();
    }
    response
}

fn cache_policy(path: &str) -> &'static str {
    if path == "/healthz" || path.starts_with("/v1/") {
        "no-store"
    } else if is_content_addressed_asset(path) {
        "public, max-age=31536000, immutable"
    } else {
        "public, max-age=0, must-revalidate"
    }
}

fn is_content_addressed_asset(path: &str) -> bool {
    let Some(name) = path.rsplit('/').next() else {
        return false;
    };
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    let model = extension == "json"
        && (stem.starts_with("open-people-") || stem.starts_with("open-models-"));
    if !matches!(extension, "js" | "wasm" | "css") && !model {
        return false;
    }
    let Some(hash) = stem.rsplit('-').next() else {
        return false;
    };
    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[derive(Serialize)]
struct BrowserSession {
    token: String,
}

async fn browser_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if state.config.site.is_none() {
        return create_session(State(state)).await.into_response();
    }
    let Some(store) = &state.sessions else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Some(secret) = state.config.auth_secret.as_deref() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let response = store.post(&headers, &body, secret).await;
    info!(
        status = response.status().as_u16(),
        "browser session request"
    );
    response
}

async fn create_session(State(state): State<AppState>) -> Result<impl IntoResponse, StatusCode> {
    let secret = state
        .config
        .auth_secret
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    // The server chooses the identity; callers cannot claim another player's save.
    let player_id = (Uuid::new_v4().as_u128() as u64) | 1;
    let token = issue_user_token(secret, &format!("player-{player_id}"), 24 * 60 * 60)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((
        [(CACHE_CONTROL, "no-store")],
        Json(BrowserSession { token }),
    ))
}

async fn status(State(state): State<AppState>) -> Json<StatusBody> {
    let hub = state.hub.lock().await;
    let mut modpacks = state
        .config
        .allowed_modpacks
        .iter()
        .map(|(id, content_hash)| ModpackIdentity {
            id: id.clone(),
            content_hash: content_hash.clone(),
        })
        .collect::<Vec<_>>();
    modpacks.sort_by(|a, b| a.id.cmp(&b.id));
    Json(StatusBody {
        session_mode: state.config.site.as_ref().map(|_| "cookie"),
        migration_deadline: state
            .config
            .site
            .as_ref()
            .and_then(|site| site.migration_deadline),
        ok: true,
        protocol_version: PROTOCOL_VERSION,
        clients: hub.client_count(),
        queued: hub.queued_count(),
        sessions: hub.session_count(),
        auth_required: state.config.auth_token.is_some() || state.config.auth_secret.is_some(),
        max_clients: state
            .config
            .site
            .is_none()
            .then_some(state.config.max_clients),
        modpacks,
    })
}

async fn websocket(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<SocketQuery>,
    headers: HeaderMap,
) -> Response {
    let (principal, lease) = if let Some(store) = &state.sessions {
        match store.authenticate(&headers).await {
            Ok(lease) => (Some(lease.user_id().to_owned()), Some(lease)),
            Err(status) => return status.into_response(),
        }
    } else if state.config.site.is_some() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    } else {
        match authenticate(&state.config, query.token.as_deref(), &headers) {
            Ok(principal) => (principal, None),
            Err(()) => return StatusCode::UNAUTHORIZED.into_response(),
        }
    };
    let permit = match Arc::clone(&state.connection_slots).try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                "server is at player capacity\n",
            )
                .into_response();
        }
    };
    ws.max_message_size(MAX_RELAY_BYTES + 4096)
        .max_frame_size(MAX_RELAY_BYTES + 4096)
        .on_upgrade(move |socket| handle_socket(socket, state, principal, lease, permit))
}

async fn revoked(lease: Option<&session::Lease>) {
    match lease {
        Some(lease) => lease.revoked().await,
        None => std::future::pending().await,
    }
}

async fn handle_socket(
    socket: WebSocket,
    state: AppState,
    principal: Option<String>,
    lease: Option<session::Lease>,
    _permit: OwnedSemaphorePermit,
) {
    let connection_id = Uuid::new_v4();
    let mut shutdown = state.shutdown.subscribe();
    if *shutdown.borrow() {
        return;
    }
    let disconnect = Arc::new(Notify::new());
    let (mut writer, mut reader) = socket.split();
    let (tx, mut rx) = mpsc::channel(OUTBOUND_CAPACITY);
    let first_result = tokio::select! {
        _ = shutdown.changed() => return,
        _ = revoked(lease.as_ref()) => return,
        first = timeout(HELLO_TIMEOUT, reader.next()) => first,
    };
    let first = match first_result {
        Ok(Some(Ok(Message::Text(text)))) => text,
        _ => {
            let _ = timeout(WRITE_TIMEOUT, writer.send(Message::Close(None))).await;
            return;
        }
    };
    let hello = match serde_json::from_str::<ClientMessage>(&first) {
        Ok(ClientMessage::Hello {
            protocol_version,
            identity,
        }) if protocol_version == PROTOCOL_VERSION => identity,
        _ => {
            let _ = timeout(
                WRITE_TIMEOUT,
                writer.send(json_message(&ServerMessage::Error {
                    code: "invalid_hello".into(),
                    message: "first message must be a compatible hello".into(),
                })),
            )
            .await;
            return;
        }
    };
    if principal
        .as_ref()
        .is_some_and(|user_id| user_id != &hello.user_id)
    {
        let _ = timeout(
            WRITE_TIMEOUT,
            writer.send(json_message(&ServerMessage::Error {
                code: "identity_mismatch".into(),
                message: "authenticated token does not belong to hello user id".into(),
            })),
        )
        .await;
        return;
    }
    if !modpack_allowed(&state.config, &hello.world.modpack)
        || (lease.is_some() && hello.world.world_id != "main")
    {
        let _ = timeout(
            WRITE_TIMEOUT,
            writer.send(json_message(&ServerMessage::Error {
                code: "unsupported_modpack".into(),
                message: "server does not host this exact modpack hash".into(),
            })),
        )
        .await;
        return;
    }
    state.senders.lock().await.insert(
        connection_id,
        ClientSender {
            tx,
            disconnect: Arc::clone(&disconnect),
        },
    );
    let connected = state.hub.lock().await.connect(connection_id, hello);
    let deliveries = match connected {
        Ok(value) => value,
        Err(message) => {
            state.senders.lock().await.remove(&connection_id);
            let _ = timeout(
                WRITE_TIMEOUT,
                writer.send(json_message(&ServerMessage::Error {
                    code: "invalid_identity".into(),
                    message,
                })),
            )
            .await;
            return;
        }
    };
    let _ = state.ratings_dirty.try_send(());
    dispatch(&state, deliveries).await;
    let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_received = Instant::now();
    let mut traffic = traffic::Traffic::new();
    loop {
        let result = tokio::select! {
            _ = revoked(lease.as_ref()) => break,
            _ = shutdown.changed() => break,
            _ = disconnect.notified() => break,
            _ = tokio::time::sleep_until(last_received + IDLE_TIMEOUT) => break,
            _ = heartbeat.tick() => {
                let expired = state.hub.lock().await.expire_interactions();
                dispatch(&state, expired).await;
                if !matches!(timeout(WRITE_TIMEOUT, writer.send(Message::Ping(Vec::new().into()))).await, Ok(Ok(()))) { break; }
                continue;
            }
            message = rx.recv() => {
                let Some(message) = message else { break; };
                let message = match message {
                    OutboundMessage::Protocol(message) => json_message(&message),
                    OutboundMessage::Binary(bytes) => Message::Binary(bytes.into()),
                };
                if !matches!(timeout(WRITE_TIMEOUT, writer.send(message)).await, Ok(Ok(()))) { break; }
                continue;
            }
            result = reader.next() => {
                let Some(result) = result else { break; };
                result
            }
        };
        last_received = Instant::now();
        let message = match result {
            Ok(value) => value,
            Err(_) => {
                warn!(%connection_id, "websocket read failed");
                break;
            }
        };
        let bytes = match &message {
            Message::Text(text) => text.len(),
            Message::Binary(data) | Message::Ping(data) | Message::Pong(data) => data.len(),
            Message::Close(_) => 0,
        };
        if state.config.site.is_some() && !traffic.frame(bytes) {
            warn!(%connection_id, "socket traffic limit exceeded");
            break;
        }
        match message {
            Message::Text(text) => match serde_json::from_str::<ClientMessage>(&text) {
                Ok(message) => {
                    if let Some(site) = &state.config.site
                        && let Err(reason) = traffic.action(&message, site)
                    {
                        dispatch(&state, vec![protocol_error(connection_id, reason)]).await;
                        continue;
                    }
                    let player_action = !matches!(&message, ClientMessage::Ping { .. });
                    let profile_changed = matches!(
                        &message,
                        ClientMessage::SetProfile { .. }
                            | ClientMessage::GameStats { .. }
                            | ClientMessage::TradeCompleted { .. }
                    );
                    let may_change_ratings = matches!(&message, ClientMessage::Result { .. });
                    let deliveries = state.hub.lock().await.handle(connection_id, message);
                    let accepted = !deliveries.iter().any(|delivery| {
                        delivery.connection_id == connection_id
                            && matches!(delivery.message, ServerMessage::Error { .. })
                    });
                    if accepted
                        && player_action
                        && let Some(lease) = &lease
                    {
                        lease.activity();
                    }
                    let settled = deliveries.iter().any(|delivery| {
                        matches!(delivery.message, ServerMessage::ResultSettled { .. })
                    });
                    dispatch(&state, deliveries).await;
                    if accepted && (profile_changed || may_change_ratings && settled) {
                        let _ = state.ratings_dirty.try_send(());
                    }
                }
                Err(_) => {
                    dispatch(
                        &state,
                        vec![Delivery {
                            connection_id,
                            message: ServerMessage::Error {
                                code: "invalid_json".into(),
                                message: "Invalid message format.".into(),
                            },
                        }],
                    )
                    .await
                }
            },
            Message::Binary(envelope) => {
                let deliveries = relay_binary(&state, connection_id, envelope.to_vec()).await;
                if deliveries.is_empty()
                    && let Some(lease) = &lease
                {
                    lease.activity();
                }
                dispatch(&state, deliveries).await;
            }
            Message::Close(_) => break,
            Message::Ping(payload) => {
                if !matches!(
                    timeout(WRITE_TIMEOUT, writer.send(Message::Pong(payload))).await,
                    Ok(Ok(()))
                ) {
                    break;
                }
            }
            _ => {}
        }
    }
    let deliveries = state.hub.lock().await.disconnect(connection_id);
    state.senders.lock().await.remove(&connection_id);
    dispatch(&state, deliveries).await;
    let _ = timeout(WRITE_TIMEOUT, writer.send(Message::Close(None))).await;
}

async fn load_standings(
    data_dir: &PathBuf,
) -> Result<HashMap<String, crystal_net::hosted::LeaderboardStats>> {
    match tokio::fs::read(data_dir.join("leaderboards.json")).await {
        Ok(bytes) => serde_json::from_slice(&bytes).context("decode leaderboard totals"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(error) => Err(error).context("read leaderboard totals"),
    }
}

async fn load_directory(data_dir: &PathBuf) -> Result<HashMap<String, String>> {
    match tokio::fs::read(data_dir.join("users.json")).await {
        Ok(bytes) => serde_json::from_slice(&bytes).context("decode social directory"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(error) => Err(error).context("read social directory"),
    }
}

async fn load_ratings(data_dir: &PathBuf) -> Result<HashMap<String, i32>> {
    let path = data_dir.join("ratings.json");
    let bytes = match tokio::fs::read(&path).await {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(error).with_context(|| format!("read {}", path.display())),
    };
    let file: RatingFile =
        serde_json::from_slice(&bytes).with_context(|| format!("decode {}", path.display()))?;
    if file.version != 1 {
        bail!(
            "{} has unsupported ratings version {}",
            path.display(),
            file.version
        );
    }
    Ok(file.ratings)
}

async fn rating_persistence_task(
    hub: Arc<Mutex<Hub>>,
    data_dir: PathBuf,
    mut dirty: mpsc::Receiver<()>,
) {
    while dirty.recv().await.is_some() {
        tokio::time::sleep(Duration::from_millis(100)).await;
        while dirty.try_recv().is_ok() {}
        if let Err(error) = persist_ratings(&hub, &data_dir).await {
            warn!(%error, "persisting multiplayer ratings failed");
        }
    }
}

async fn persist_ratings(hub: &Arc<Mutex<Hub>>, data_dir: &PathBuf) -> Result<()> {
    let (ratings, directory, standings) = {
        let snapshot = hub.lock().await;
        (
            snapshot.ratings_snapshot(),
            snapshot.directory_snapshot(),
            snapshot.standings_snapshot(),
        )
    };
    let file = RatingFile {
        version: 1,
        ratings,
    };
    tokio::fs::create_dir_all(data_dir)
        .await
        .with_context(|| format!("create {}", data_dir.display()))?;
    let path = data_dir.join("ratings.json");
    let temporary = data_dir.join(format!("ratings.{}.tmp", Uuid::new_v4()));
    tokio::fs::write(&temporary, serde_json::to_vec_pretty(&file)?)
        .await
        .with_context(|| format!("write {}", temporary.display()))?;
    tokio::fs::rename(&temporary, &path)
        .await
        .with_context(|| format!("replace {}", path.display()))?;
    let temporary = data_dir.join(format!("users.{}.tmp", Uuid::new_v4()));
    tokio::fs::write(&temporary, serde_json::to_vec_pretty(&directory)?).await?;
    tokio::fs::rename(&temporary, data_dir.join("users.json")).await?;
    let temporary = data_dir.join(format!("leaderboards.{}.tmp", Uuid::new_v4()));
    tokio::fs::write(&temporary, serde_json::to_vec_pretty(&standings)?).await?;
    tokio::fs::rename(&temporary, data_dir.join("leaderboards.json")).await?;
    Ok(())
}

async fn disconnect_sender(state: &AppState, connection_id: Uuid) {
    if let Some(sender) = state.senders.lock().await.remove(&connection_id) {
        sender.disconnect.notify_one();
    }
}

async fn dispatch(state: &AppState, deliveries: Vec<Delivery>) {
    for delivery in deliveries {
        let sender = state
            .senders
            .lock()
            .await
            .get(&delivery.connection_id)
            .cloned();
        if let Some(sender) = sender {
            let lossy = protocol_message_is_lossy(&delivery.message);
            match sender
                .tx
                .try_send(OutboundMessage::Protocol(delivery.message))
            {
                Ok(()) => {}
                Err(mpsc::error::TrySendError::Full(_)) if lossy => {}
                Err(_) => {
                    // Never continue a session after losing a control message.
                    // The connection loop removes the player and cancels its match.
                    warn!(connection_id=%delivery.connection_id, "disconnecting client after failed delivery");
                    disconnect_sender(state, delivery.connection_id).await;
                }
            }
        }
    }
}

fn protocol_message_is_lossy(message: &ServerMessage) -> bool {
    matches!(
        message,
        ServerMessage::Presence { .. } | ServerMessage::Pong { .. }
    )
}

async fn relay_binary(state: &AppState, connection_id: Uuid, envelope: Vec<u8>) -> Vec<Delivery> {
    const SESSION_ID_BYTES: usize = 16;
    if envelope.len() <= SESSION_ID_BYTES || envelope.len() > SESSION_ID_BYTES + MAX_RELAY_BYTES {
        return vec![protocol_error(
            connection_id,
            "binary relay frame has an invalid size",
        )];
    }
    let session_id = match Uuid::from_slice(&envelope[..SESSION_ID_BYTES]) {
        Ok(value) => value,
        Err(_) => {
            return vec![protocol_error(
                connection_id,
                "binary relay session id is invalid",
            )];
        }
    };
    let target = match state
        .hub
        .lock()
        .await
        .binary_relay_target(connection_id, session_id)
    {
        Ok(value) => value,
        Err(message) => return vec![protocol_error(connection_id, message)],
    };
    let sender = state.senders.lock().await.get(&target).cloned();
    if let Some(sender) = sender {
        if sender
            .tx
            .try_send(OutboundMessage::Binary(envelope))
            .is_err()
        {
            disconnect_sender(state, target).await;
            return vec![protocol_error(
                connection_id,
                "matched peer is not accepting relay frames",
            )];
        }
    } else {
        return vec![protocol_error(connection_id, "matched peer is offline")];
    }
    Vec::new()
}

fn protocol_error(connection_id: Uuid, message: impl Into<String>) -> Delivery {
    Delivery {
        connection_id,
        message: ServerMessage::Error {
            code: "invalid_request".into(),
            message: message.into(),
        },
    }
}

fn json_message(message: &ServerMessage) -> Message {
    Message::Text(
        serde_json::to_string(message)
            .expect("server messages serialize")
            .into(),
    )
}

fn authenticate(
    config: &Config,
    query_token: Option<&str>,
    headers: &HeaderMap,
) -> Result<Option<String>, ()> {
    let bearer = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let token = query_token.or(bearer);
    if let Some(secret) = &config.auth_secret {
        return verify_user_token(secret, token.ok_or(())?).map(Some);
    }
    let Some(expected) = &config.auth_token else {
        return Ok(None);
    };
    token
        .filter(|actual| constant_time_equal(actual.as_bytes(), expected.as_bytes()))
        .map(|_| None)
        .ok_or(())
}

fn validate_public_auth(host: IpAddr, secret: Option<&str>, public_site: bool) -> Result<()> {
    ensure!(
        public_site || host.is_loopback(),
        "non-loopback listeners require CRYSTAL_PUBLIC_ORIGIN"
    );
    ensure!(
        !public_site || secret.is_some(),
        "public listeners require CRYSTAL_AUTH_SECRET or CRYSTAL_AUTH_SECRET_FILE"
    );
    Ok(())
}

fn issue_user_token(secret: &str, user_id: &str, ttl_seconds: u64) -> Result<String> {
    if secret.len() < 32 {
        bail!("CRYSTAL_AUTH_SECRET must contain at least 32 bytes");
    }
    if ttl_seconds == 0 {
        bail!("token TTL must be greater than zero");
    }
    crystal_web_server::hub::validate_public_token("user id", user_id)
        .map_err(anyhow::Error::msg)?;
    let now = unix_time_seconds()?;
    let claims = AuthClaims {
        user_id: user_id.into(),
        expires_at: now
            .checked_add(ttl_seconds)
            .context("token expiry overflow")?,
    };
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims)?);
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).context("initialize token signer")?;
    mac.update(payload.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{payload}.{signature}"))
}

fn verify_user_token(secret: &str, token: &str) -> Result<String, ()> {
    let (payload, signature) = token.split_once('.').ok_or(())?;
    if payload.is_empty() || signature.is_empty() || signature.contains('.') {
        return Err(());
    }
    let signature = URL_SAFE_NO_PAD.decode(signature).map_err(|_| ())?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| ())?;
    mac.update(payload.as_bytes());
    mac.verify_slice(&signature).map_err(|_| ())?;
    let claims: AuthClaims =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).map_err(|_| ())?)
            .map_err(|_| ())?;
    crystal_web_server::hub::validate_public_token("user id", &claims.user_id).map_err(|_| ())?;
    if claims.expires_at <= unix_time_seconds().map_err(|_| ())? {
        return Err(());
    }
    Ok(claims.user_id)
}

fn unix_time_seconds() -> Result<u64> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .context("system clock is before Unix epoch")?
        .as_secs())
}

fn constant_time_equal(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
        == 0
}

fn modpack_allowed(config: &Config, modpack: &ModpackIdentity) -> bool {
    config.allowed_modpacks.is_empty()
        || config
            .allowed_modpacks
            .get(&modpack.id)
            .is_some_and(|hash| hash == &modpack.content_hash)
}

fn parse_modpacks(value: &str) -> Result<HashMap<String, String>> {
    let mut output = HashMap::new();
    for entry in value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        let (id, hash) = entry
            .split_once('=')
            .context("CRYSTAL_MODPACKS entries must be id=content_hash")?;
        if id.is_empty() || hash.is_empty() {
            bail!("CRYSTAL_MODPACKS contains an empty id or hash")
        }
        if output.insert(id.into(), hash.into()).is_some() {
            bail!("duplicate modpack id '{id}'")
        }
    }
    Ok(output)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("install Ctrl-C handler")
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_net::hosted::{MatchMode, MatchOutcome};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn community_files_survive_restart() {
        let data_dir = std::env::temp_dir().join(format!("geothite-community-{}", Uuid::new_v4()));
        let hub = Arc::new(Mutex::new(Hub::default()));
        let mut standings = HashMap::new();
        standings.insert(
            "gold".into(),
            crystal_net::hosted::LeaderboardStats {
                pvp_battles: 4,
                pvp_wins: 3,
                pve_battles: 12,
                pve_wins: 10,
                trades: 2,
                party_level: 123,
            },
        );
        hub.lock()
            .await
            .replace_directory(HashMap::from([("gold".into(), "Gold".into())]))
            .unwrap();
        hub.lock()
            .await
            .replace_standings(standings.clone())
            .unwrap();
        persist_ratings(&hub, &data_dir).await.unwrap();
        let mut restarted = Hub::default();
        restarted
            .replace_directory(load_directory(&data_dir).await.unwrap())
            .unwrap();
        restarted
            .replace_standings(load_standings(&data_dir).await.unwrap())
            .unwrap();
        assert_eq!(restarted.directory_snapshot()["gold"], "Gold");
        assert_eq!(restarted.standings_snapshot(), standings);
        assert!(load_ratings(&data_dir).await.unwrap().is_empty());
        tokio::fs::remove_dir_all(data_dir).await.unwrap();
    }

    #[tokio::test]
    async fn healthcheck_rejects_a_server_missing_the_required_clock_endpoint() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = [0; 1024];
            let length = stream.read(&mut request).await.unwrap();
            let response = if request[..length].starts_with(b"GET /healthz ") {
                b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".as_slice()
            } else {
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .as_slice()
            };
            stream.write_all(response).await.unwrap();
        });
        let result = healthcheck::run(&address.to_string(), healthcheck::Scope::Clock).await;
        server.await.unwrap();
        assert!(
            result.is_err(),
            "a server without the clock cannot start the browser game"
        );
    }

    #[tokio::test]
    async fn healthcheck_accepts_the_live_clock_endpoint() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(
                listener,
                Router::new().route("/v1/clock", get(server_clock)),
            )
            .await
            .unwrap();
        });
        let result = healthcheck::run(&address.to_string(), healthcheck::Scope::Clock).await;
        server.abort();
        result.unwrap();
    }

    #[tokio::test]
    async fn clock_endpoint_reports_uncached_server_utc_time() {
        let before = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        let response = server_clock().await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
        let bytes = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        let sample: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let after = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        assert_eq!(sample["timeZone"], "UTC");
        assert!((before..=after).contains(&sample["unixMillis"].as_u64().unwrap()));
    }

    fn test_state() -> AppState {
        let (ratings_dirty, _) = mpsc::channel(1);
        AppState {
            safety: None,
            sessions: None,
            hub: Arc::new(Mutex::new(Hub::default())),
            senders: Arc::new(Mutex::new(HashMap::new())),
            config: Arc::new(Config {
                site: None,
                root: PathBuf::new(),
                pack_dir: PathBuf::new(),
                data_dir: PathBuf::new(),
                runtime_pack_path: None,
                host: IpAddr::V4(Ipv4Addr::LOCALHOST),
                port: 0,
                auth_token: None,
                auth_secret: None,
                allowed_modpacks: HashMap::new(),
                max_clients: 2,
            }),
            ratings_dirty,
            connection_slots: Arc::new(Semaphore::new(2)),
            shutdown: watch::channel(false).0,
        }
    }

    #[tokio::test]
    async fn compressed_runtime_pack_reports_served_pack_size() {
        let root = std::env::temp_dir().join(format!("geothite-pack-header-{}", Uuid::new_v4()));
        tokio::fs::create_dir_all(&root).await.unwrap();
        tokio::fs::write(root.join("realtime-clock.browser.crystalpack"), b"base")
            .await
            .unwrap();
        let runtime_pack = root.join("runtime.crystalpack");
        tokio::fs::write(&runtime_pack, b"expanded runtime pack")
            .await
            .unwrap();
        let mut config = (*test_state().config).clone();
        config.root = root.clone();
        config.runtime_pack_path = Some(runtime_pack);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new()
            .route(
                "/realtime-clock.browser.crystalpack",
                get(|| async { ([("content-encoding", "gzip")], "compressed") }),
            )
            .layer(middleware::from_fn_with_state(
                Arc::new(config),
                cache_policy_headers,
            ));
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
        stream.write_all(b"GET /realtime-clock.browser.crystalpack HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").await.unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        assert!(
            response
                .to_ascii_lowercase()
                .contains("x-asset-bytes: 21\r\n"),
            "{response}"
        );
        server.abort();
        tokio::fs::remove_dir_all(root).await.unwrap();
    }

    #[tokio::test]
    async fn security_headers_cover_success_and_missing_routes() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new().route("/v1/clock", get(server_clock)).layer(
            middleware::from_fn_with_state(test_state().config, cache_policy_headers),
        );
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        for path in ["/v1/clock", "/missing"] {
            let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
            stream
                .write_all(
                    format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await
                .unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).await.unwrap();
            let headers = response
                .split("\r\n\r\n")
                .next()
                .unwrap()
                .to_ascii_lowercase();
            for expected in [
                "x-content-type-options: nosniff",
                "x-frame-options: sameorigin",
                "referrer-policy: no-referrer",
                "frame-ancestors 'self'",
                "camera=()",
                "microphone=()",
            ] {
                assert!(headers.contains(expected), "Missing {expected} on {path}");
            }
        }
        server.abort();
    }

    #[tokio::test]
    async fn browser_can_create_an_online_identity_without_an_invite() {
        let mut state = test_state();
        let secret = "0123456789abcdef0123456789abcdef";
        Arc::make_mut(&mut state.config).auth_secret = Some(secret.into());
        let mut identities = Vec::new();
        for _ in 0..2 {
            let response = create_session(State(state.clone()))
                .await
                .unwrap()
                .into_response();
            assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
            let body = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
            let identity = verify_user_token(secret, body["token"].as_str().unwrap()).unwrap();
            assert!(
                identity
                    .strip_prefix("player-")
                    .unwrap()
                    .parse::<u64>()
                    .unwrap()
                    > 0
            );
            identities.push(identity);
        }
        assert_ne!(identities[0], identities[1]);
    }

    #[tokio::test]
    async fn stalled_critical_delivery_removes_connection_sender() {
        let state = test_state();
        let id = Uuid::new_v4();
        let (tx, _rx) = mpsc::channel(1);
        tx.try_send(OutboundMessage::Binary(vec![1])).unwrap();
        state.senders.lock().await.insert(
            id,
            ClientSender {
                tx,
                disconnect: Arc::new(Notify::new()),
            },
        );
        dispatch(
            &state,
            vec![Delivery {
                connection_id: id,
                message: ServerMessage::ResultPending {
                    session_id: Uuid::new_v4(),
                },
            }],
        )
        .await;
        assert!(!state.senders.lock().await.contains_key(&id));
    }

    type TestSocket = tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >;

    async fn send_test_message(socket: &mut TestSocket, message: ClientMessage) {
        socket
            .send(tokio_tungstenite::tungstenite::Message::Text(
                serde_json::to_string(&message).unwrap().into(),
            ))
            .await
            .unwrap();
    }

    async fn receive_test_message(socket: &mut TestSocket, kind: &str) -> ServerMessage {
        timeout(Duration::from_secs(2), async {
            loop {
                let frame = socket.next().await.expect("socket stays open").unwrap();
                if let tokio_tungstenite::tungstenite::Message::Text(text) = frame {
                    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
                    if value["type"] == kind {
                        return serde_json::from_str(&text).unwrap();
                    }
                    assert_ne!(
                        value["type"], "error",
                        "unexpected server rejection: {text}"
                    );
                }
            }
        })
        .await
        .expect("server responds promptly")
    }

    #[tokio::test]
    async fn hosted_lobby_hands_off_a_match_before_an_already_queued_binary_hello() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (hello_tx, mut hello_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = tokio::sync::oneshot::channel();
        let (sent_tx, sent_rx) = tokio::sync::oneshot::channel();
        let session_id = Uuid::new_v4();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
            assert!(socket.next().await.unwrap().unwrap().is_text());
            hello_tx.send(()).unwrap();
            release_rx.await.unwrap();
            let matched = ServerMessage::MatchFound {
                session_id,
                mode: MatchMode::Trade,
                opponent_display_name: "PEER".into(),
                opponent_user_id: "player-2".into(),
                is_host: false,
            };
            socket
                .feed(tokio_tungstenite::tungstenite::Message::Text(
                    serde_json::to_string(&matched).unwrap().into(),
                ))
                .await
                .unwrap();
            socket
                .feed(tokio_tungstenite::tungstenite::Message::Binary(
                    vec![1, 2, 3].into(),
                ))
                .await
                .unwrap();
            socket.flush().await.unwrap();
            sent_tx.send(()).unwrap();
            std::future::pending::<()>().await;
        });
        let mut connection = crystal_net::hosted::HostedConnection::connect(
            format!("ws://{address}"),
            None,
            crystal_net::hosted::ClientIdentity {
                user_id: "player-1".into(),
                display_name: "LOCAL".into(),
                world: crystal_net::hosted::WorldIdentity {
                    world_id: "test".into(),
                    modpack: ModpackIdentity {
                        id: "core".into(),
                        content_hash: "hash".into(),
                    },
                },
            },
        )
        .unwrap();
        timeout(Duration::from_secs(2), async {
            while hello_rx.try_recv().is_err() {
                assert!(connection.poll().unwrap().is_empty());
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        release_tx.send(()).unwrap();
        sent_rx.await.unwrap();
        // Both frames must be queued before the lobby consumes either of them.
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(matches!(
            connection.poll().unwrap().as_slice(),
            [ServerMessage::MatchFound { .. }]
        ));
        // Calling the lobby again is deliberately wrong: this proves the binary
        // event remains unread for HostedLinkTransport, rather than being lost.
        assert!(matches!(
            connection.poll(),
            Err(crystal_net::hosted::HostedConnectionError::Decode(_))
        ));
        server.abort();
    }

    #[tokio::test]
    async fn real_socket_accepts_hello_after_slow_renderer_startup() {
        let state = test_state();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new()
            .route("/v1/ws", get(websocket))
            .with_state(state);
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws"))
            .await
            .unwrap();
        // Real elapsed time exceeds the old ten-second Hello deadline.
        tokio::time::sleep(Duration::from_secs(11)).await;
        send_test_message(
            &mut socket,
            ClientMessage::Hello {
                protocol_version: PROTOCOL_VERSION,
                identity: crystal_net::hosted::ClientIdentity {
                    user_id: "slow-player".into(),
                    display_name: "Slow Trainer".into(),
                    world: crystal_net::hosted::WorldIdentity {
                        world_id: "world".into(),
                        modpack: ModpackIdentity {
                            id: "core".into(),
                            content_hash: "hash".into(),
                        },
                    },
                },
            },
        )
        .await;
        receive_test_message(&mut socket, "welcome").await;
        socket.close(None).await.unwrap();
        server.abort();
    }

    #[tokio::test]
    async fn real_socket_delivers_bursts_without_rate_limits() {
        let state = test_state();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new()
            .route("/v1/ws", get(websocket))
            .with_state(state);
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws"))
            .await
            .unwrap();
        send_test_message(
            &mut socket,
            ClientMessage::Hello {
                protocol_version: PROTOCOL_VERSION,
                identity: crystal_net::hosted::ClientIdentity {
                    user_id: "burst-player".into(),
                    display_name: "Burst Trainer".into(),
                    world: crystal_net::hosted::WorldIdentity {
                        world_id: "world".into(),
                        modpack: ModpackIdentity {
                            id: "core".into(),
                            content_hash: "hash".into(),
                        },
                    },
                },
            },
        )
        .await;
        receive_test_message(&mut socket, "welcome").await;
        let started = Instant::now();
        for batch in 0..10 {
            for offset in 0..32 {
                socket
                    .feed(tokio_tungstenite::tungstenite::Message::Text(
                        serde_json::to_string(&ClientMessage::Ping {
                            nonce: batch * 32 + offset,
                        })
                        .unwrap()
                        .into(),
                    ))
                    .await
                    .unwrap();
            }
            socket.flush().await.unwrap();
            for offset in 0..32 {
                assert!(matches!(receive_test_message(&mut socket, "pong").await,
                    ServerMessage::Pong { nonce } if nonce == batch * 32 + offset));
            }
        }
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "burst must exceed the former per-second cap"
        );
        socket.close(None).await.unwrap();
        server.abort();
    }

    async fn connect_test_trainers(
        maps: [&str; 2],
    ) -> Result<(TestSocket, TestSocket, tokio::task::JoinHandle<()>)> {
        use crystal_net::hosted::{ClientIdentity, WorldIdentity};

        let mut state = test_state();
        let secret = "0123456789abcdef0123456789abcdef";
        Arc::make_mut(&mut state.config).auth_secret = Some(secret.into());
        let app = Router::new()
            .route("/v1/ws", get(websocket))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let server = tokio::spawn(async move {
            axum::serve(listener, app)
                .await
                .expect("serve test sockets")
        });
        let mut sockets = Vec::new();
        for (player, map) in (1..=2).zip(maps) {
            let user_id = format!("player-{player}");
            let token = issue_user_token(secret, &user_id, 60)?;
            let (mut socket, _) =
                tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws?token={token}"))
                    .await?;
            send_test_message(
                &mut socket,
                ClientMessage::Hello {
                    protocol_version: PROTOCOL_VERSION,
                    identity: ClientIdentity {
                        user_id,
                        display_name: format!("Trainer {player}"),
                        world: WorldIdentity {
                            world_id: "world".into(),
                            modpack: ModpackIdentity {
                                id: "core".into(),
                                content_hash: "hash".into(),
                            },
                        },
                    },
                },
            )
            .await;
            receive_test_message(&mut socket, "welcome").await;
            send_test_message(
                &mut socket,
                ClientMessage::Presence {
                    map: map.into(),
                    tile_x: player,
                    tile_y: 0,
                    direction: "right".into(),
                },
            )
            .await;
            sockets.push(socket);
        }
        let b = sockets.pop().expect("second trainer connected");
        let a = sockets.pop().expect("first trainer connected");
        Ok((a, b, server))
    }

    async fn accept_test_invitation(
        a: &mut TestSocket,
        b: &mut TestSocket,
        mode: MatchMode,
    ) -> Uuid {
        let ServerMessage::InteractionRequest {
            request_id,
            kind,
            from_user_id,
            ..
        } = receive_test_message(b, "interaction_request").await
        else {
            unreachable!()
        };
        assert_eq!(kind, mode);
        assert_eq!(from_user_id, "player-1");
        send_test_message(
            b,
            ClientMessage::InteractionResponse {
                request_id,
                target_user_id: from_user_id,
                accepted: true,
            },
        )
        .await;
        let ServerMessage::MatchFound {
            session_id,
            mode: matched,
            ..
        } = receive_test_message(a, "match_found").await
        else {
            unreachable!()
        };
        assert_eq!(matched, mode);
        assert!(matches!(
            receive_test_message(b, "match_found").await,
            ServerMessage::MatchFound { session_id: peer, mode: peer_mode, .. }
                if peer == session_id && peer_mode == mode
        ));
        session_id
    }

    #[tokio::test]
    async fn real_sockets_link_club_battle_across_maps() -> Result<()> {
        let (mut a, mut b, server) = connect_test_trainers(["town", "forest"]).await?;
        let kind = MatchMode::Battle;
        send_test_message(&mut b, ClientMessage::LinkOffer { kind: Some(kind) }).await;
        assert!(matches!(
            receive_test_message(&mut b, "link_board").await,
            ServerMessage::LinkBoard {
                own: Some(MatchMode::Battle),
                total: 0,
                ..
            }
        ));
        send_test_message(&mut a, ClientMessage::LinkList { offset: 0 }).await;
        let ServerMessage::LinkBoard { offers, total, .. } =
            receive_test_message(&mut a, "link_board").await
        else {
            unreachable!()
        };
        assert_eq!(total, 1);
        assert_eq!(offers.len(), 1);
        let offer = offers.into_iter().next().expect("one advertised trainer");
        assert_eq!(offer.user_id, "player-2");
        assert_eq!(offer.display_name, "Trainer 2");
        assert_eq!(offer.kind, kind);
        send_test_message(
            &mut a,
            ClientMessage::LinkRequest {
                target_user_id: offer.user_id,
                kind: offer.kind,
            },
        )
        .await;
        let session_id = accept_test_invitation(&mut a, &mut b, kind).await;
        for (socket, outcome) in [
            (&mut a, MatchOutcome::Local),
            (&mut b, MatchOutcome::Remote),
        ] {
            send_test_message(
                socket,
                ClientMessage::Result {
                    session_id,
                    outcome,
                },
            )
            .await;
        }
        for socket in [&mut a, &mut b] {
            assert_eq!(
                receive_test_message(socket, "result_settled").await,
                ServerMessage::ResultSettled {
                    session_id,
                    winner_user_id: Some("player-1".into()),
                    ranked: false,
                }
            );
            send_test_message(socket, ClientMessage::LinkList { offset: 0 }).await;
            assert_eq!(
                receive_test_message(socket, "link_board").await,
                ServerMessage::LinkBoard {
                    offset: 0,
                    total: 0,
                    own: None,
                    offers: Vec::new(),
                }
            );
        }
        a.close(None).await?;
        b.close(None).await?;
        server.abort();
        Ok(())
    }

    #[tokio::test]
    async fn two_real_sockets_invite_trade_battle_and_chat_during_sessions() -> Result<()> {
        let (mut a, mut b, server) = connect_test_trainers(["town", "town"]).await?;
        receive_test_message(&mut a, "presence").await;
        receive_test_message(&mut b, "presence").await;
        for mode in [MatchMode::Trade, MatchMode::Battle, MatchMode::TimeCapsule] {
            send_test_message(
                &mut a,
                ClientMessage::InteractionRequest {
                    target_user_id: "player-2".into(),
                    kind: mode,
                },
            )
            .await;
            let session_id = accept_test_invitation(&mut a, &mut b, mode).await;
            send_test_message(
                &mut a,
                ClientMessage::Chat {
                    channel: "whisper".into(),
                    target_user_id: Some("player-2".into()),
                    text: "Ready!".into(),
                },
            )
            .await;
            for socket in [&mut a, &mut b] {
                assert!(
                    matches!(receive_test_message(socket, "chat").await, ServerMessage::Chat { text, .. } if text == "Ready!")
                );
            }
            // A disputed result used to make cancellation ineffective and keep
            // both players locked in the session. Exercise the real wire path.
            send_test_message(
                &mut a,
                ClientMessage::Result {
                    session_id,
                    outcome: MatchOutcome::Local,
                },
            )
            .await;
            receive_test_message(&mut a, "result_pending").await;
            send_test_message(
                &mut b,
                ClientMessage::Result {
                    session_id,
                    outcome: MatchOutcome::Local,
                },
            )
            .await;
            assert!(matches!(receive_test_message(&mut b, "error").await,
                ServerMessage::Error { code, .. } if code == "invalid_request"));
            send_test_message(
                &mut a,
                ClientMessage::Result {
                    session_id,
                    outcome: MatchOutcome::Cancelled,
                },
            )
            .await;
            receive_test_message(&mut a, "result_settled").await;
            receive_test_message(&mut b, "result_settled").await;
        }
        a.close(None).await?;
        b.close(None).await?;
        server.abort();
        Ok(())
    }

    #[tokio::test]
    async fn unresponsive_socket_releases_player_and_capacity() {
        let state = test_state();
        let app = Router::new()
            .route("/v1/ws", get(websocket))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws"))
            .await
            .unwrap();
        let hello = ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
            identity: crystal_net::hosted::ClientIdentity {
                user_id: "player-1".into(),
                display_name: "CHRIS".into(),
                world: crystal_net::hosted::WorldIdentity {
                    world_id: "main".into(),
                    modpack: ModpackIdentity {
                        id: "core".into(),
                        content_hash: "hash".into(),
                    },
                },
            },
        };
        socket
            .send(tokio_tungstenite::tungstenite::Message::Text(
                serde_json::to_string(&hello).unwrap().into(),
            ))
            .await
            .unwrap();
        socket.next().await.unwrap().unwrap();
        assert_eq!(state.hub.lock().await.client_count(), 1);
        // Do not poll or pong: simulate a network connection that stopped responding.
        tokio::time::sleep(Duration::from_millis(500)).await;
        let count = state.hub.lock().await.client_count();
        let capacity = state.connection_slots.available_permits();
        drop(socket);
        server.abort();
        assert_eq!(count, 0);
        assert_eq!(capacity, 2);
    }

    #[tokio::test]
    async fn authenticated_socket_heartbeats_and_shutdown_release_identity() {
        use tokio_tungstenite::tungstenite::Message as WireMessage;
        let mut state = test_state();
        let secret = "0123456789abcdef0123456789abcdef";
        Arc::make_mut(&mut state.config).auth_secret = Some(secret.into());
        let app = Router::new()
            .route("/v1/ws", get(websocket))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        assert!(
            tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws"))
                .await
                .is_err()
        );
        let token = issue_user_token(secret, "player-1", 60).unwrap();
        let (mut socket, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws?token={token}"))
                .await
                .unwrap();
        let mut hello = ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
            identity: crystal_net::hosted::ClientIdentity {
                user_id: "player-2".into(),
                display_name: "CHRIS".into(),
                world: crystal_net::hosted::WorldIdentity {
                    world_id: "main".into(),
                    modpack: ModpackIdentity {
                        id: "core".into(),
                        content_hash: "hash".into(),
                    },
                },
            },
        };
        socket
            .send(WireMessage::Text(
                serde_json::to_string(&hello).unwrap().into(),
            ))
            .await
            .unwrap();
        let rejected = socket.next().await.unwrap().unwrap();
        assert!(rejected.to_text().unwrap().contains("identity_mismatch"));
        drop(socket);
        let (mut socket, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/v1/ws?token={token}"))
                .await
                .unwrap();
        if let ClientMessage::Hello { identity, .. } = &mut hello {
            identity.user_id = "player-1".into();
        }
        socket
            .send(WireMessage::Text(
                serde_json::to_string(&hello).unwrap().into(),
            ))
            .await
            .unwrap();
        let deadline = tokio::time::sleep(IDLE_TIMEOUT * 2);
        tokio::pin!(deadline);
        let mut welcomed = false;
        let mut pings = 0;
        loop {
            tokio::select! {
                _ = &mut deadline => break,
                message = socket.next() => match message.unwrap().unwrap() {
                    WireMessage::Ping(payload) => { pings += 1; socket.send(WireMessage::Pong(payload)).await.unwrap(); }
                    WireMessage::Text(text) => { assert!(text.contains("welcome")); welcomed = true; }
                    other => panic!("unexpected heartbeat response: {other:?}"),
                }
            }
        }
        assert!(welcomed && pings > 1);
        assert_eq!(state.hub.lock().await.client_count(), 1);
        state.shutdown.send_replace(true);
        timeout(Duration::from_secs(1), async {
            while state.connection_slots.available_permits() != 2 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert_eq!(state.hub.lock().await.client_count(), 0);
        assert!(state.senders.lock().await.is_empty());
        drop(socket);
        server.abort();
    }

    #[test]
    fn public_listener_requires_identity_authentication() {
        let public = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
        assert!(validate_public_auth(public, None, false).is_err());
        assert!(
            validate_public_auth(public, Some("0123456789abcdef0123456789abcdef"), true).is_ok()
        );
        assert!(validate_public_auth(IpAddr::V4(Ipv4Addr::LOCALHOST), None, false).is_ok());
        assert!(validate_public_auth(public, None, true).is_err());
    }

    #[test]
    fn player_departure_must_not_be_dropped() {
        assert!(!protocol_message_is_lossy(&ServerMessage::PresenceLeft {
            user_id: "player-1".into()
        }));
    }

    #[test]
    fn parses_exact_modpack_allowlist() {
        let packs = parse_modpacks("core=abc,gen3=def").unwrap();
        assert_eq!(packs.get("gen3").map(String::as_str), Some("def"));
        assert!(parse_modpacks("broken").is_err());
    }

    #[test]
    fn token_comparison_requires_exact_bytes() {
        assert!(constant_time_equal(b"secret", b"secret"));
        assert!(!constant_time_equal(b"secret", b"Secret"));
        assert!(!constant_time_equal(b"secret", b"secret2"));
    }

    #[test]
    fn cache_policy_keeps_protocol_uncached_and_static_assets_revalidated() {
        assert_eq!(cache_policy("/v1/status"), "no-store");
        let hash = "a".repeat(64);
        for path in [
            format!("/crystal-bevy-voxel-{hash}.wasm"),
            format!("/open-people-{hash}.json"),
            format!("/open-models-{hash}.json"),
            format!("/view-navigation-{hash}.css"),
        ] {
            assert_eq!(cache_policy(&path), "public, max-age=31536000, immutable");
        }
        assert_eq!(cache_policy("/open-people.json"), "public, max-age=0, must-revalidate");
        assert_eq!(
            cache_policy("/crystal-bevy_bg.wasm"),
            "public, max-age=0, must-revalidate"
        );
        assert_eq!(
            cache_policy(
                "/crystal-bevy-de79d5db09f589e190e6ac88048be8324c7c79c3b25851b735c02e9e4dc23409.wasm"
            ),
            "public, max-age=31536000, immutable"
        );
        assert_eq!(
            cache_policy(
                "/flygon/crystal_flygon-de79d5db09f589e190e6ac88048be8324c7c79c3b25851b735c02e9e4dc23409.js"
            ),
            "public, max-age=31536000, immutable"
        );
    }

    #[test]
    fn signed_user_tokens_bind_identity_and_reject_tampering() {
        let secret = "0123456789abcdef0123456789abcdef";
        let token = issue_user_token(secret, "player-42", 60).unwrap();
        assert_eq!(verify_user_token(secret, &token), Ok("player-42".into()));
        let mut tampered = token.into_bytes();
        let index = tampered.len() - 1;
        tampered[index] = if tampered[index] == b'A' { b'B' } else { b'A' };
        assert!(verify_user_token(secret, std::str::from_utf8(&tampered).unwrap()).is_err());
        assert!(issue_user_token("short", "player-42", 60).is_err());
        assert!(issue_user_token(secret, "bad user", 60).is_err());
    }
}
