//! Public-only HTTP boundary. Development listeners never use this file list.
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::io::Read as _;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use axum::extract::{ConnectInfo, Request};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    files: HashSet<String>,
    documents: HashMap<String, Inline>,
    raw: String,
    hosted: String,
    content: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Inline {
    scripts: Vec<String>,
    styles: Vec<String>,
    #[serde(default)]
    analytics: bool,
}

#[derive(Debug)]
pub(super) struct PublicSite {
    pub(super) raw: String,
    pub(super) hosted: String,
    pub(super) content: String,
    origin: String,
    host: String,
    trusted_proxy: Option<IpAddr>,
    files: HashSet<String>,
    policies: HashMap<String, HeaderValue>,
    attempts: Mutex<HashMap<IpAddr, Attempts>>,
    pub(super) migration_deadline: Option<u64>,
    pub(super) online: bool,
    pub(super) chat: bool,
    pub(super) invites: bool,
    pub(super) reports: bool,
}

#[derive(Debug)]
struct Attempts {
    started: Instant,
    sessions: u16,
    upgrades: u16,
    safety: u16,
}

impl PublicSite {
    pub(super) fn open(origin: String) -> Result<Self> {
        let uri: Uri = origin.parse().context("invalid CRYSTAL_PUBLIC_ORIGIN")?;
        let host = uri.authority().context("missing public hostname")?.as_str();
        let secure = uri.scheme_str() == Some("https");
        let local = uri.scheme_str() == Some("http") && uri.host() == Some("127.0.0.1");
        ensure!(
            (secure || local)
                && !host.contains('@')
                && origin == format!("{}://{host}", if secure { "https" } else { "http" }),
            "CRYSTAL_PUBLIC_ORIGIN must be an exact HTTPS origin without a trailing slash"
        );
        let path = env::var("CRYSTAL_WEB_POLICY").context("missing CRYSTAL_WEB_POLICY")?;
        let manifest: Manifest = serde_json::from_slice(&fs::read(path)?)?;
        for required in [
            "/index.html",
            "/player.html",
            "/northstar/sounds/index.html",
        ] {
            ensure!(
                manifest.documents.contains_key(required),
                "missing policy for {required}"
            );
        }
        let mut policies = HashMap::new();
        for (path, inline) in manifest.documents {
            ensure!(
                manifest.files.contains(&path),
                "unpublished document {path}"
            );
            policies.insert(path.clone(), content_policy(&path, &inline, &origin)?);
        }
        // A worker has its own execution context and needs its own WASM policy.
        for path in &manifest.files {
            ensure!(
                !path.ends_with(".html") || policies.contains_key(path),
                "missing CSP for {path}"
            );
            if is_wasm_worker(path) {
                policies.insert(
                    path.clone(),
                    content_policy(path, &Inline::default(), &origin)?,
                );
            }
        }
        Ok(Self {
            raw: manifest.raw,
            hosted: manifest.hosted,
            content: manifest.content,
            host: host.to_owned(),
            origin,
            trusted_proxy: optional_env("CRYSTAL_TRUSTED_PROXY")?,
            migration_deadline: optional_env("CRYSTAL_SESSION_MIGRATION_DEADLINE")?,
            online: optional_env("CRYSTAL_ONLINE")?.unwrap_or(true),
            chat: optional_env("CRYSTAL_CHAT")?.unwrap_or(true),
            invites: optional_env("CRYSTAL_INVITES")?.unwrap_or(true),
            reports: optional_env("CRYSTAL_REPORTS")?.unwrap_or(false),
            files: manifest.files,
            policies,
            attempts: Mutex::default(),
        })
    }

    pub(super) fn check(&self, request: &Request) -> Result<(), StatusCode> {
        let headers = request.headers();
        let path = request.uri().path();
        let peer = request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .ok_or(StatusCode::FORBIDDEN)?
            .0
            .ip();
        let host = single(headers, "host").ok_or(StatusCode::BAD_REQUEST)?;
        let probe = peer.is_loopback() && host == "localhost";
        if !probe && host != self.host {
            return Err(StatusCode::MISDIRECTED_REQUEST);
        }
        let protected = matches!(path, "/v1/ws" | "/v1/session" | "/v1/safety");
        if protected {
            if !self.online {
                return Err(StatusCode::SERVICE_UNAVAILABLE);
            }
            if request.uri().query().is_some()
                || single(headers, "origin") != Some(self.origin.as_str())
                || headers.contains_key("authorization")
                || probe
            {
                return Err(StatusCode::FORBIDDEN);
            }
            let required = if path == "/v1/ws" {
                Method::GET
            } else {
                Method::POST
            };
            if request.method() != required {
                return Err(StatusCode::METHOD_NOT_ALLOWED);
            }
            let source = if Some(peer) == self.trusted_proxy {
                single(headers, "x-real-ip")
                    .and_then(|value| value.parse().ok())
                    .ok_or(StatusCode::BAD_REQUEST)?
            } else {
                peer
            };
            return self.admit(source, path);
        }
        let allowed = matches!(
            path,
            "/v1/clock" | "/v1/status" | "/realtime-clock.browser.crystalpack"
        ) || (path == "/healthz" && probe)
            || self.files.contains(&document_path(path));
        if !allowed {
            return Err(StatusCode::NOT_FOUND);
        }
        if request.method() != Method::GET && request.method() != Method::HEAD {
            return Err(StatusCode::METHOD_NOT_ALLOWED);
        }
        Ok(())
    }

    fn admit(&self, source: IpAddr, path: &str) -> Result<(), StatusCode> {
        let mut attempts = self
            .attempts
            .lock()
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let now = Instant::now();
        let fresh = || Attempts {
            started: now,
            sessions: 0,
            upgrades: 0,
            safety: 0,
        };
        let current =
            |record: &Attempts| now.duration_since(record.started) < Duration::from_secs(60);
        if attempts.len() >= 4096 && !attempts.contains_key(&source) {
            attempts.retain(|_, record| current(record));
            if attempts.len() >= 4096 {
                return Err(StatusCode::TOO_MANY_REQUESTS);
            }
        }
        let record = attempts.entry(source).or_insert_with(fresh);
        if !current(record) {
            *record = fresh();
        }
        let (counter, max) = match path {
            "/v1/session" => (&mut record.sessions, 30),
            "/v1/safety" => (&mut record.safety, 60),
            _ => (&mut record.upgrades, 60),
        };
        if *counter >= max {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        *counter += 1;
        Ok(())
    }

    pub(super) fn headers(&self, path: &str, headers: &mut HeaderMap) {
        let path = document_path(path);
        let policy = self.policies.get(&path).cloned().unwrap_or_else(|| {
            HeaderValue::from_static("default-src 'none'; base-uri 'none'; object-src 'none'; frame-ancestors 'none'; form-action 'none'")
        });
        headers.insert("content-security-policy", policy);
        if self.origin.starts_with("https://") {
            headers.insert(
                "strict-transport-security",
                HeaderValue::from_static("max-age=300"),
            );
        }
        if !embedded(&path) {
            headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
        }
        headers.insert(
            "cross-origin-opener-policy",
            HeaderValue::from_static("same-origin"),
        );
        headers.insert(
            "cross-origin-resource-policy",
            HeaderValue::from_static("same-origin"),
        );
        if !path.starts_with("/v1/") {
            headers.append("vary", HeaderValue::from_static("Accept-Encoding"));
        }
        if path.starts_with("/downloads/") && !path.ends_with(".txt") {
            headers.insert(
                "content-disposition",
                HeaderValue::from_static("attachment"),
            );
        }
    }
}

fn optional_env<T: std::str::FromStr>(name: &str) -> Result<Option<T>> {
    match env::var(name) {
        Ok(value) if value.is_empty() => Ok(None),
        Ok(value) => value
            .parse()
            .ok()
            .with_context(|| format!("invalid {name}"))
            .map(Some),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn single<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let all = headers.get_all(name);
    let mut values = all.iter();
    let value = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(value)
}

pub(super) fn verify_pack(path: &Path, expected: &str) -> Result<()> {
    let mut file = fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    ensure!(
        format!("{:x}", hash.finalize()) == expected,
        "release pack digest mismatch"
    );
    Ok(())
}

fn document_path(path: &str) -> String {
    if path == "/tui" {
        "/tui/index.html".into()
    } else if path.ends_with('/') {
        format!("{path}index.html")
    } else {
        path.to_owned()
    }
}

fn embedded(path: &str) -> bool {
    matches!(path, "/player.html" | "/northstar/sounds/index.html" | "/explorer/index.html")
}

fn hash_sources(hashes: &[String]) -> Result<String> {
    let mut sources = String::new();
    for hash in hashes {
        ensure!(STANDARD.decode(hash)?.len() == 32, "invalid CSP digest");
        sources.push_str(&format!(" 'sha256-{hash}'"));
    }
    Ok(sources)
}

fn is_wasm_worker(path: &str) -> bool {
    let Some((worker, hash)) = path.strip_suffix(".js").and_then(|stem| stem.rsplit_once('-')) else {
        return false;
    };
    matches!(worker, "/audio-worker" | "/terrain-worker" | "/actor-worker")
        && hash.len() == 64
        && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn content_policy(path: &str, inline: &Inline, origin: &str) -> Result<HeaderValue> {
    let player = path == "/player.html";
    let worker = is_wasm_worker(path);
    let ancestors = if embedded(path) { "'self'" } else { "'none'" };
    let frames = if embedded(path) || worker {
        "'none'"
    } else {
        "'self'"
    };
    let wasm = if player || worker {
        " 'wasm-unsafe-eval'"
    } else {
        ""
    };
    // WebKit also applies worker-src to module-worker imports; permit
    // the same-origin module graph only in the player and its WASM workers.
    let workers = if player || worker { "'self'" } else { "'none'" };
    let socket = if player {
        format!(" {}", origin.replacen("http", "ws", 1))
    } else {
        String::new()
    };
    let mut scripts = hash_sources(&inline.scripts)?;
    let mut connections = socket;
    if inline.analytics
        && origin == "https://geothite.ryanculligan.com"
        && (path == "/index.html" || path.starts_with("/pokedex/"))
    {
        scripts.push_str(" https://static.cloudflareinsights.com/beacon.min.js");
        connections.push_str(" https://cloudflareinsights.com/cdn-cgi/rum");
    }
    let styles = hash_sources(&inline.styles)?;
    let policy = format!(
        "default-src 'none'; base-uri 'none'; object-src 'none'; form-action 'none'; \
         frame-ancestors {ancestors}; frame-src {frames}; worker-src {workers}; \
         script-src 'self'{scripts}{wasm}; script-src-attr 'none'; \
         style-src 'self'{styles}; style-src-attr 'unsafe-inline'; \
         img-src 'self' data: blob:; font-src 'self' data:; media-src 'self' blob: data:; \
         connect-src 'self'{connections}"
    );
    Ok(HeaderValue::from_str(&policy)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    fn example() -> PublicSite {
        PublicSite {
            raw: String::new(),
            hosted: String::new(),
            content: String::new(),
            origin: "https://example.org".into(),
            host: "example.org".into(),
            trusted_proxy: None,
            files: ["/index.html".into(), "/player.html".into()].into(),
            policies: HashMap::new(),
            attempts: Mutex::default(),
            migration_deadline: None,
            online: true,
            chat: true,
            invites: true,
            reports: false,
        }
    }

    #[test]
    fn public_admission_enforces_one_origin_and_bounded_routes() -> Result<()> {
        let mut site = example();
        let peer: SocketAddr = "192.0.2.1:6453".parse()?;
        let mut request = Request::builder()
            .uri("/v1/session")
            .method("POST")
            .header("host", "example.org")
            .extension(ConnectInfo(peer))
            .body(Body::empty())?;
        assert_eq!(site.check(&request), Err(StatusCode::FORBIDDEN));
        for value in [
            "null",
            "https://other.example.org",
            "https://example.org:8443",
        ] {
            request
                .headers_mut()
                .insert("origin", HeaderValue::from_static(value));
            assert_eq!(site.check(&request), Err(StatusCode::FORBIDDEN));
        }
        request
            .headers_mut()
            .insert("origin", HeaderValue::from_static("https://example.org"));
        for _ in 0..30 {
            assert!(site.check(&request).is_ok());
        }
        request
            .headers_mut()
            .insert("x-real-ip", HeaderValue::from_static("192.0.2.2"));
        assert_eq!(site.check(&request), Err(StatusCode::TOO_MANY_REQUESTS));
        *request.method_mut() = Method::GET;
        *request.uri_mut() = "/v1/ws?token=obsolete".parse()?;
        assert_eq!(site.check(&request), Err(StatusCode::FORBIDDEN));
        *request.uri_mut() = "/v1/ws".parse()?;
        assert!(site.check(&request).is_ok());
        site.online = false;
        assert_eq!(site.check(&request), Err(StatusCode::SERVICE_UNAVAILABLE));
        for path in [
            "/",
            "/player.html",
            "/realtime-clock.browser.crystalpack",
            "/v1/clock",
        ] {
            *request.uri_mut() = path.parse()?;
            assert!(site.check(&request).is_ok());
        }
        for path in [
            "/packs",
            "/core-modular.browser.crystalpack",
            "/healthz",
            "/player.html.gz",
        ] {
            *request.uri_mut() = path.parse()?;
            assert_eq!(site.check(&request), Err(StatusCode::NOT_FOUND));
        }
        Ok(())
    }

    #[test]
    fn only_the_player_gets_both_wasm_and_socket_access() -> Result<()> {
        let origin = "https://example.org";
        for (path, player, worker) in [
            ("/index.html", false, false),
            ("/player.html", true, false),
            ("/northstar/sounds/index.html", false, false),
            ("/explorer/index.html", false, false),
            ("/audio-worker-59424b96d25b48d56ed5b67b62de083d3a0922a828d4cf34b6e68cd48f4ce394.js", false, true),
            ("/terrain-worker-59424b96d25b48d56ed5b67b62de083d3a0922a828d4cf34b6e68cd48f4ce394.js", false, true),
            ("/actor-worker-59424b96d25b48d56ed5b67b62de083d3a0922a828d4cf34b6e68cd48f4ce394.js", false, true),
            ("/actor-worker-bridge-59424b96d25b48d56ed5b67b62de083d3a0922a828d4cf34b6e68cd48f4ce394.js", false, false),
            ("/audio-worker-client.js", false, false),
            ("/audio-worker-01.js", false, false),
            ("/asset-progress.js", false, false),
        ] {
            assert_eq!(is_wasm_worker(path), worker);
            let policy = content_policy(path, &Inline::default(), origin)?;
            let text = policy.to_str()?;
            assert_eq!(text.contains("wss://example.org"), player);
            assert_eq!(text.contains("'wasm-unsafe-eval'"), player || worker);
            assert_eq!(text.contains("worker-src 'self';"), player || worker);
            assert_eq!(text.contains("worker-src 'none';"), !(player || worker));
            assert!(!text.contains("worker-src 'self' blob:"));
            assert!(!text.contains("worker-src *"));
            assert!(!text.contains("'unsafe-eval'"));
            assert_eq!(text.contains("frame-ancestors 'self'"), embedded(path));
        }
        Ok(())
    }
}
