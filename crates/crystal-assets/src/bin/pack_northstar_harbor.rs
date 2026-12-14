//! Publish paired Northstar music and art revisions without overwriting existing packs.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

// Publishing uses the notes, while the Explorer also uses the captions.
#[allow(dead_code)]
#[path = "../../examples/prairie_score/catalog.rs"]
mod catalog;

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let edition = args.next_if(|arg| {
        matches!(
            arg.to_str(),
            Some(
                "--ice-out"
                    | "--first-light"
                    | "--nightfall"
                    | "--overture"
                    | "--daybreak"
                    | "--prism"
            )
        )
    });
    let edition = edition.as_ref().and_then(|arg| arg.to_str());
    let paths: Vec<_> = args.map(PathBuf::from).collect();
    let (raw_parent, hosted_parent, donor, raw, hosted) = match (edition, paths.as_slice()) {
        (
            Some("--first-light" | "--nightfall" | "--overture" | "--daybreak" | "--prism"),
            [standard, browser, raw, hosted],
        ) => (standard, browser, None, raw, hosted),
        (None | Some("--ice-out"), [standard, browser, score, raw, hosted]) => {
            (standard, browser, Some(score), raw, hosted)
        }
        _ => anyhow::bail!(
            "usage: pack_northstar_harbor --prism RAW_DAYBREAK HOSTED_DAYBREAK RAW_OUTPUT HOSTED_OUTPUT \
             or --daybreak RAW_CADENCE HOSTED_CADENCE RAW_OUTPUT HOSTED_OUTPUT \
             or --overture RAW_HALLS HOSTED_HALLS RAW_OUTPUT HOSTED_OUTPUT \
             or --nightfall RAW_VOICES HOSTED_VOICES RAW_OUTPUT HOSTED_OUTPUT \
             or --first-light RAW_FRIEND HOSTED_FRIEND RAW_OUTPUT HOSTED_OUTPUT \
             or [--ice-out] RAW_WILDS HOSTED_WILDS SCORE RAW_OUTPUT HOSTED_OUTPUT"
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
        let build = if edition == Some("--ice-out") {
            crystal_assets::build_northstar_ice_out_revision
        } else {
            crystal_assets::build_northstar_harbor_revision
        };
        build(
            &standard,
            &browser,
            &crystal_assets::read_loaded_verified_compiled_game_pack(score)?,
        )?
    } else if edition == Some("--prism") {
        crystal_assets::build_northstar_prism_revision(&standard, &browser)?
    } else if edition == Some("--daybreak") {
        crystal_assets::build_northstar_daybreak_revision(&standard, &browser)?
    } else if edition == Some("--nightfall") {
        crystal_assets::build_northstar_nightfall_revision(&standard, &browser)?
    } else {
        let album: Vec<_> = catalog::tracks()
            .map(|track| track.cue)
            .chain(catalog::other_themes())
            .collect();
        let build = if edition == Some("--overture") {
            crystal_assets::build_northstar_overture_revision
        } else {
            crystal_assets::build_northstar_first_light_revision
        };
        build(&standard, &browser, &album)?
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
