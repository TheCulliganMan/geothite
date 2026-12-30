//! Bounded HTTP checks for the local server and the staged Northstar site.

use std::time::Duration;

use anyhow::{Context, Result, ensure};
use axum::http::Method;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time;

pub(super) enum Scope {
    Clock,
    Northstar,
}

pub(super) async fn run(address: &str, scope: Scope) -> Result<()> {
    time::timeout(Duration::from_secs(5), async {
        let body = request(address, Method::GET, "/v1/clock").await?;
        let clock: serde_json::Value = serde_json::from_str(&body).context("invalid /v1/clock")?;
        ensure!(
            clock["timeZone"] == "UTC" && clock["unixMillis"].is_u64(),
            "missing UTC time at /v1/clock"
        );
        if matches!(scope, Scope::Northstar) {
            northstar(address).await?;
        }
        Ok(())
    })
    .await
    .context("server healthcheck timed out")?
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Renderers {
    webgl: Bundle,
    voxel: Bundle,
    webgpu: Bundle,
}

#[derive(Deserialize)]
struct Bundle {
    module: String,
    binary: String,
    digest: String,
    models: Option<String>,
    people: Option<String>,
}

fn is_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// Never use an unchecked manifest value as a request path.
fn asset_hash<'a>(path: &'a str, prefix: &str, suffix: &str) -> Result<&'a str> {
    path.strip_prefix(prefix)
        .and_then(|name| name.strip_suffix(suffix))
        .filter(|hash| is_digest(hash))
        .with_context(|| format!("missing versioned {prefix} asset"))
}

async fn northstar(address: &str) -> Result<()> {
    let home = request(address, Method::GET, "/").await?;
    ensure!(
        home.contains("data-northstar-release")
            && home.contains("/northstar/home.js")
            && home.contains("id=\"play\""),
        "missing Northstar shell at /"
    );
    let player = request(address, Method::GET, "/player.html").await?;
    ensure!(
        player.contains("data-northstar-release") && player.contains("id=\"game-client\""),
        "missing Northstar game client at /player.html"
    );

    let manifest = request(address, Method::GET, "/renderer-bundles.json").await?;
    let Renderers { webgl, voxel, webgpu } =
        serde_json::from_str(&manifest).context("invalid /renderer-bundles.json")?;
    for (name, bundle) in [
        ("crystal-bevy", &webgl),
        ("crystal-bevy-voxel", &voxel),
        ("crystal-bevy-webgpu", &webgpu),
    ] {
        let hash = asset_hash(&bundle.module, &format!("./{name}-"), ".js")?;
        ensure!(
            bundle.binary == format!("./{name}-{hash}.wasm") && is_digest(&bundle.digest),
            "{name} module and WASM do not match"
        );
        for extension in ["js", "wasm"] {
            request(address, Method::HEAD, &format!("/{name}-{hash}.{extension}")).await?;
        }
    }
    for (name, scene, gpu) in [
        ("open-models", voxel.models, webgpu.models),
        ("open-people", voxel.people, webgpu.people),
    ] {
        ensure!(scene == gpu, "mixed WebGL and WebGPU {name} artwork");
        let path = scene.context("missing 3D artwork")?;
        let hash = asset_hash(&path, &format!("./{name}-"), ".json")?;
        request(address, Method::HEAD, &format!("/{name}-{hash}.json")).await?;
    }
    for path in [
        "/northstar/home.js",
        "/realtime-clock.browser.crystalpack",
        "/downloads/SHA256SUMS.txt",
        "/pokedex/",
        "/northstar/sounds/index.html",
    ] {
        request(address, Method::HEAD, path).await?;
    }
    Ok(())
}

// The local Axum clock and static file responses have known lengths. Never
// download the game, recordings or binaries as part of the periodic check.
async fn request(address: &str, method: Method, path: &str) -> Result<String> {
    let mut stream = TcpStream::connect(address)
        .await
        .with_context(|| format!("connect to {address} for {path}"))?;
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).await?;
    let limit = if method == Method::HEAD {
        8192
    } else {
        128 * 1024
    };
    let mut response = String::new();
    let size = stream.take(limit).read_to_string(&mut response).await?;
    ensure!(
        size < limit as usize,
        "oversized health response for {path}"
    );
    let (headers, body) = response
        .split_once("\r\n\r\n")
        .with_context(|| format!("invalid HTTP response for {path}"))?;
    ensure!(
        headers.starts_with("HTTP/1.1 200 "),
        "non-200 response for {path}"
    );
    let length = headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<u64>().ok())
        .with_context(|| format!("missing content length for {path}"))?;
    ensure!(length > 0, "empty response for {path}");
    if method == Method::GET {
        ensure!(
            body.len() as u64 == length,
            "incomplete response for {path}"
        );
    }
    Ok(body.to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use anyhow::Result;
    use axum::Router;
    use axum::routing::get;
    use crystal_web_server::clock::server_clock;
    use tokio::net::TcpListener;
    use tower_http::services::{ServeDir, ServeFile};
    use uuid::Uuid;

    use super::{Scope, run};

    struct Site(PathBuf);

    impl Drop for Site {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn northstar_requires_both_documents_and_every_served_asset() -> Result<()> {
        let root = std::env::temp_dir().join(format!("northstar-health-{}", Uuid::new_v4()));
        fs::create_dir(&root)?;
        let site = Site(root);
        let hash = "a".repeat(64);
        let module = format!("crystal-bevy-{hash}.js");
        let binary = format!("crystal-bevy-{hash}.wasm");
        let voxel = format!("crystal-bevy-voxel-{hash}.js");
        let voxel_wasm = format!("crystal-bevy-voxel-{hash}.wasm");
        let gpu = format!("crystal-bevy-webgpu-{hash}.js");
        let gpu_wasm = format!("crystal-bevy-webgpu-{hash}.wasm");
        let models = format!("open-models-{hash}.json");
        let people = format!("open-people-{hash}.json");
        let scene = |js: &str, wasm: &str| {
            serde_json::json!({
                "module": format!("./{js}"), "binary": format!("./{wasm}"), "digest": hash,
                "models": format!("./{models}"), "people": format!("./{people}")
            })
        };
        let manifest = serde_json::json!({
            "webgl": { "module": format!("./{module}"), "binary": format!("./{binary}"), "digest": hash },
            "voxel": scene(&voxel, &voxel_wasm),
            "webgpu": scene(&gpu, &gpu_wasm)
        })
        .to_string();
        let files: [(&str, &str); 16] = [
            (
                "index.html",
                r#"<html data-northstar-release><script src="/northstar/home.js"></script><a id="play">"#,
            ),
            (
                "player.html",
                r#"<html data-northstar-release><script id="game-client">"#,
            ),
            ("renderer-bundles.json", &manifest),
            (&module, "module"),
            (&binary, "binary"),
            (&voxel, "module"),
            (&voxel_wasm, "binary"),
            (&gpu, "module"),
            (&gpu_wasm, "binary"),
            (&models, "models"),
            (&people, "people"),
            ("northstar/home.js", "home"),
            ("hosted", "pack"),
            ("downloads/SHA256SUMS.txt", "checksums"),
            ("pokedex/index.html", "guide"),
            ("northstar/sounds/index.html", "explorer"),
        ];
        for (name, content) in files {
            let path = site.0.join(name);
            fs::create_dir_all(path.parent().expect("fixture has a parent"))?;
            fs::write(path, content)?;
        }
        let app = Router::new()
            .route("/v1/clock", get(server_clock))
            .route_service(
                "/realtime-clock.browser.crystalpack",
                ServeFile::new(site.0.join("hosted")).precompressed_gzip(),
            )
            .fallback_service(ServeDir::new(&site.0).precompressed_gzip());
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?.to_string();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        run(&address, Scope::Northstar).await?;

        for (name, content) in files {
            let path = site.0.join(name);
            if name.ends_with(".html") && content.contains("data-northstar-release") {
                fs::write(&path, content.replace("data-northstar-release", ""))?;
            } else {
                fs::remove_file(&path)?;
            }
            assert!(
                run(&address, Scope::Northstar).await.is_err(),
                "accepted broken {name}"
            );
            fs::write(path, content)?;
        }
        fs::write(
            site.0.join("renderer-bundles.json"),
            manifest.replace(&binary, "other.wasm"),
        )?;
        fs::write(site.0.join("other.wasm"), "other binary")?;
        assert!(
            run(&address, Scope::Northstar)
                .await
                .expect_err("a mixed renderer pair must fail")
                .to_string()
                .contains("do not match")
        );
        fs::write(
            site.0.join("renderer-bundles.json"),
            manifest.replacen('{', r#"{"other":{},"#, 1),
        )?;
        assert!(run(&address, Scope::Northstar).await.is_err());
        run(&address, Scope::Clock).await?;
        server.abort();
        Ok(())
    }
}
