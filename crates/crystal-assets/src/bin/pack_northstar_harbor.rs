//! Publish the Harbor music and cries for both Wilds editions without overwriting existing packs.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

// Publishing uses the notes, while the Explorer also uses the captions.
#[allow(dead_code)]
#[path = "../../examples/prairie_score/catalog.rs"]
mod catalog;

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let first_light = args.next_if(|arg| arg == "--first-light").is_some();
    let ice_out = !first_light && args.next_if(|arg| arg == "--ice-out").is_some();
    let paths: Vec<_> = args.map(PathBuf::from).collect();
    let (raw_parent, hosted_parent, donor, raw, hosted) = match paths.as_slice() {
        [standard, browser, raw, hosted] if first_light => (standard, browser, None, raw, hosted),
        [standard, browser, score, raw, hosted] if !first_light => {
            (standard, browser, Some(score), raw, hosted)
        }
        _ => anyhow::bail!(
            "usage: pack_northstar_harbor --first-light RAW_FRIEND HOSTED_FRIEND RAW_OUTPUT HOSTED_OUTPUT or [--ice-out] RAW_WILDS HOSTED_WILDS SCORE RAW_OUTPUT HOSTED_OUTPUT"
        ),
    };
    ensure!(raw != hosted, "choose separate raw and hosted outputs");
    for path in [raw, hosted] {
        ensure!(
            !path.try_exists()?
                && path.extension().is_some_and(|ext| ext == "crystalpack")
                && Command::new("git")
                    .args(["check-ignore", "--quiet", "--"])
                    .arg(path)
                    .status()?
                    .success(),
            "choose a fresh ignored pack path for {}",
            path.display()
        );
    }
    let standard = crystal_assets::read_loaded_verified_compiled_game_pack(raw_parent)?;
    let browser = crystal_assets::read_loaded_verified_compiled_game_pack(hosted_parent)?;
    let editions = if let Some(score) = donor {
        let build = if ice_out {
            crystal_assets::build_northstar_ice_out_revision
        } else {
            crystal_assets::build_northstar_harbor_revision
        };
        build(
            &standard,
            &browser,
            &crystal_assets::read_loaded_verified_compiled_game_pack(score)?,
        )?
    } else {
        let album: Vec<_> = catalog::tracks()
            .map(|track| track.cue)
            .chain(catalog::other_themes())
            .collect();
        crystal_assets::build_northstar_first_light_revision(&standard, &browser, &album)?
    };
    for (pack, path) in editions.into_iter().zip([raw, hosted]) {
        ensure!(!path.try_exists()?, "file exists at {}", path.display());
        pack.write_preserving_storage(path)?;
        let verified = crystal_assets::read_verified_compiled_game_pack(path)?;
        ensure!(verified == pack, "readback differs for {}", path.display());
        println!("{} {}", path.display(), verified.identity()?.content_hash);
    }
    Ok(())
}
