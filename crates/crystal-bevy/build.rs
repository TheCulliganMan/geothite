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
        trainer_portraits::compile(&root, &out)?;
        party_walkers::compile(&root, &out)?;
        compile_story_text(&root, &out)?;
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
        println!("cargo:rustc-link-arg-bin=capture-map=/STACK:67108864");
        println!("cargo:rustc-link-arg-examples=/STACK:67108864");
    }
    Ok(())
}

// The journal chooses a card from live flags. Its four rows also have to
// work in constant trip definitions, before a save or pack has been loaded.
fn compile_journal(story: &serde_json::Value, out: &std::path::Path) -> anyhow::Result<()> {
    use std::fmt::Write;

    let mut source = String::new();
    for (section, width) in [("trips", 24), ("trail", 25)] {
        let cards = story["field_journal"][section]
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("missing journal section {section}"))?;
        for (name, rows) in cards {
            anyhow::ensure!(
                name.starts_with(|c: char| c.is_ascii_uppercase())
                    && name.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'),
                "invalid journal card name {name}"
            );
            let lines: [String; 4] = serde_json::from_value(rows.clone())?;
            for line in &lines {
                anyhow::ensure!(
                    (1..=width).contains(&line.len()) && line.bytes().all(|b| matches!(b, b' '..=b'~')),
                    "invalid journal line on {name}: {line}"
                );
            }
            writeln!(source, "pub(super) const {name}: [&str; 4] = {lines:?};")?;
        }
    }
    std::fs::write(out.join("field_journal.rs"), source)?;
    Ok(())
}

fn compile_story_text(root: &std::path::Path, out: &std::path::Path) -> anyhow::Result<()> {
    let path = root.join("planning/minnesota/story.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let story: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    compile_journal(&story, out)?;
    let calls = serde_json::to_string(&story["field_calls"])?;
    keepsakes_call_book::parse(&calls)
        .map_err(|error| anyhow::anyhow!("Northstar field calls: {error}"))?;
    std::fs::write(out.join("field_calls.json"), calls)?;
    std::fs::write(
        out.join("field_radio.json"),
        serde_json::to_vec(&story["field_radio"])?,
    )?;
    let album: [[String; 4]; 6] = serde_json::from_value(story["field_album"].clone())?;
    let memories: [[String; 3]; 22] = serde_json::from_value(story["field_memories"].clone())?;
    let prints = album.iter().flatten().map(|line| (line, 25));
    let captions = memories
        .iter()
        .flat_map(|[title, top, bottom]| [(title, 19), (top, 24), (bottom, 24)]);
    for (line, width) in prints.chain(captions) {
        anyhow::ensure!(
            (1..=width).contains(&line.len()) && line.bytes().all(|b| matches!(b, b' '..=b'~')),
            "invalid photo caption: {line}"
        );
    }
    std::fs::write(out.join("field_album.rs"), format!("{album:?}"))?;
    std::fs::write(out.join("field_memories.rs"), format!("{memories:?}"))?;

    // Existing packs still ask for a name between the last two portraits.
    // Keep their middle scenes, including the cry and its acknowledgement.
    let welcome = &story["intro_revision"]["welcome"];
    let hall = &story["hall_rating"];
    for (file, source, labels) in [
        ("greeting.txt", welcome, &["OakText1"][..]),
        ("departure.txt", welcome, &["OakText6", "OakText7"][..]),
        ("hall-complete.txt", hall, &["complete"][..]),
        ("hall-one-left.txt", hall, &["one_left"][..]),
        ("hall-in-progress.txt", hall, &["in_progress"][..]),
    ] {
        let mut pages = Vec::new();
        for &label in labels {
            let entries: Vec<Vec<String>> = serde_json::from_value(source[label].clone())?;
            anyhow::ensure!(!entries.is_empty(), "empty story text {label}");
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
                        "invalid story line in {label}: {line}"
                    );
                }
                pages.push(lines.join("\n"));
            }
        }
        std::fs::write(out.join(file), pages.join("\n\n"))?;
    }
    Ok(())
}
