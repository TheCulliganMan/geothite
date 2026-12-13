//! Offline Mac download. Serve only the packaged player and its local clock.

use std::env;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use axum::Router;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, HOST};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use crystal_web_server::clock;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

// A stable origin keeps browser saves available across launches and updates.
const ADDRESS: &str = "127.0.0.1:43683";

fn player_directory() -> Result<PathBuf> {
    let executable = env::current_exe()?;
    let contents = executable
        .ancestors()
        .nth(2)
        .context("Missing app bundle")?;
    let player = contents.join("Resources/player");
    for name in [
        "index.html",
        "crystal-bevy.js",
        "crystal-bevy_bg.wasm",
        "crystal-audio_bg.wasm",
        "realtime-clock.browser.crystalpack",
        "open-models.json",
        "open-people.json",
    ] {
        ensure!(player.join(name).is_file(), "Missing player file {name}");
    }
    Ok(player)
}

async fn local_only(request: Request, next: Next) -> Result<Response, StatusCode> {
    if request
        .headers()
        .get(HOST)
        .is_none_or(|host| host != ADDRESS)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

fn open_player() -> Result<()> {
    loop {
        let url = format!("http://{ADDRESS}/?multiplayer=off");
        ensure!(
            Command::new("/usr/bin/open").arg(url).status()?.success(),
            "Could not open the browser"
        );
        // Give the user an explicit way to stop the server or reopen the tab.
        let choice = Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg(r#"button returned of (display dialog "North Star is running in your browser. Save in the game before quitting." with title "North Star" buttons {"Reopen Game", "Quit"} cancel button "Quit")"#)
            .output()?;
        if !choice.status.success() || choice.stdout != b"Reopen Game\n" {
            return Ok(());
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let player = player_directory()?;
    let option = env::args().nth(1);
    if option.as_deref() == Some("--check-installation") {
        return Ok(());
    }
    let listener = TcpListener::bind(ADDRESS).await?;
    let app = Router::new()
        .route("/v1/clock", get(clock::server_clock))
        .fallback_service(ServeDir::new(player))
        .layer(middleware::from_fn(local_only));
    let server = axum::serve(listener, app);
    if option.as_deref() == Some("--serve") {
        server.await?;
        return Ok(());
    }
    tokio::select! {
        result = server => result?,
        result = tokio::task::spawn_blocking(open_player) => result??,
    }
    Ok(())
}
