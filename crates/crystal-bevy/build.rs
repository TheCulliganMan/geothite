//! Prepare graphical assets and reserve stack space for graphical startup.

use std::path::PathBuf;

#[path = "src/bevy_shell/keepsakes_call_book.rs"]
#[allow(dead_code, reason = "Only the game reads individual fields after deserialization")]
mod keepsakes_call_book;

#[path = "build/party_walkers.rs"]
mod party_walkers;

#[path = "build/trainer_portraits.rs"]
mod trainer_portraits;

fn main() -> anyhow::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_STANDALONE").is_some() {
        println!("cargo:rerun-if-env-changed=NORTHSTAR_RELEASE");
        if let Some(value) = std::env::var_os("NORTHSTAR_RELEASE") {
            let version = value.to_string_lossy();
            anyhow::ensure!(
                version.len() == 10
                    && !version.starts_with('0')
                    && version.bytes().all(|digit| digit.is_ascii_digit()),
                "NORTHSTAR_RELEASE must be a ten-digit release number"
            );
            println!("cargo:rustc-env=NORTHSTAR_RELEASE_LABEL=Northstar release: {version}");
        } else {
            println!("cargo:rustc-env=NORTHSTAR_RELEASE_LABEL=Local build");
        }
    }
    if std::env::var_os("CARGO_FEATURE_BEVY_SHELL").is_some() {
        println!("cargo:rerun-if-changed=build/party_walkers.rs");
        println!("cargo:rerun-if-changed=build/trainer_portraits.rs");
        let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
        let out = PathBuf::from(std::env::var("OUT_DIR")?);
        let calls = root.join("planning/minnesota/revisions/keepsakes-v01/calls.json");
        println!("cargo:rerun-if-changed={}", calls.display());
        keepsakes_call_book::parse(&std::fs::read_to_string(&calls)?)
            .map_err(|error| anyhow::anyhow!("{}: {error}", calls.display()))?;
        trainer_portraits::compile(&root, &out)?;
        party_walkers::compile(&root, &out)?;
        compile_creator_welcome(&root, &out)?;
    }
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        // The default 1 MiB WebAssembly stack is smaller than nested startup,
        // snapshot and script calls on the complete regional game. Reserve a
        // bounded 16 MiB before the heap so those calls cannot overwrite it.
        println!("cargo:rustc-link-arg-bin=crystal-bevy=-zstack-size=16777216");
        if std::env::var_os("CARGO_FEATURE_VOXEL_VIEW").is_none()
            && std::env::var_os("CARGO_FEATURE_FULLSCREEN_SCALING").is_some()
        {
            // The hosted pack and decoded catalogs grow the 2D player past
            // 500 MiB on startup. Give dlmalloc its first 384 MiB together
            // to avoid thousands of synchronous 64 KiB memory.grow calls.
            // The heap can still grow normally for larger scenes.
            let heap_bytes = 384 * 1024 * 1024;
            println!("cargo:rustc-link-arg-bin=crystal-bevy=--initial-heap={heap_bytes}");
        }
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var_os("CARGO_FEATURE_DESKTOP_APP").is_some()
    {
        // Link the icon only into the game so Cargo can build the validators
        // and the desktop client together with one set of Bevy dependencies.
        println!("cargo:rerun-if-env-changed=GEOTHITE_DESKTOP_RESOURCE");
        if let Some(resource) = std::env::var_os("GEOTHITE_DESKTOP_RESOURCE") {
            let resource = PathBuf::from(resource);
            anyhow::ensure!(
                resource.is_absolute() && resource.is_file(),
                "invalid Windows icon resource {}",
                resource.display()
            );
            println!("cargo:rerun-if-changed={}", resource.display());
            println!("cargo:rustc-link-arg-bin=crystal-bevy={}", resource.display());
        }
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("PROFILE").as_deref() == Ok("debug")
    {
        // Initializing the crowded State Fair in an unoptimized renderer can
        // exhaust the 1 MiB main stack. RUST_MIN_STACK covers spawned threads
        // only. MSVC reserves address space here and commits pages on demand.
        println!("cargo:rustc-link-arg-bin=crystal-bevy=/STACK:67108864");
        println!("cargo:rustc-link-arg-examples=/STACK:67108864");
    }
    Ok(())
}

// Existing packs still ask for a name between the last two portraits. Ship
// only the revised greeting and send-off with the editor, keeping the pack's
// own middle scenes, including the cry and its acknowledgement boundary.
fn compile_creator_welcome(root: &std::path::Path, out: &std::path::Path) -> anyhow::Result<()> {
    let path = root.join("planning/minnesota/story.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let story: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let welcome = &story["intro_revision"]["welcome"];
    for (file, labels) in [
        ("greeting.txt", &["OakText1"][..]),
        ("departure.txt", &["OakText6", "OakText7"][..]),
    ] {
        let mut pages = Vec::new();
        for &label in labels {
            let entries: Vec<Vec<String>> = serde_json::from_value(welcome[label].clone())?;
            anyhow::ensure!(!entries.is_empty(), "empty welcome text {label}");
            for lines in entries {
                anyhow::ensure!((1..=2).contains(&lines.len()), "invalid page in {label}");
                for line in &lines {
                    let expanded = line
                        .replace("<PLAYER>", "1234567")
                        .replace("#MON", "POKEMON");
                    anyhow::ensure!(
                        (1..=18).contains(&expanded.len())
                            && expanded.is_ascii()
                            && !expanded
                                .chars()
                                .any(|c| c.is_control() || matches!(c, '"' | '<' | '>')),
                        "invalid welcome line in {label}: {line}"
                    );
                }
                pages.push(lines.join("\n"));
            }
        }
        std::fs::write(out.join(file), pages.join("\n\n"))?;
    }
    Ok(())
}
