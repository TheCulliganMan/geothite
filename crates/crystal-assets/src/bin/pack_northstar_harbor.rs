//! Publish the Harbor music and cries for both Wilds editions without overwriting existing packs.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let paths: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [raw_parent, hosted_parent, score, raw, hosted] = paths.as_slice() else {
        anyhow::bail!(
            "usage: pack_northstar_harbor RAW_WILDS HOSTED_WILDS HARBOR_V11 RAW_OUTPUT HOSTED_OUTPUT"
        );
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
    let editions = crystal_assets::build_northstar_harbor_revision(
        &crystal_assets::read_loaded_verified_compiled_game_pack(raw_parent)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(hosted_parent)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(score)?,
    )?;
    for (pack, path) in editions.into_iter().zip([raw, hosted]) {
        ensure!(!path.try_exists()?, "file exists at {}", path.display());
        pack.write_preserving_storage(path)?;
        let verified = crystal_assets::read_verified_compiled_game_pack(path)?;
        ensure!(verified == pack, "readback differs for {}", path.display());
        println!("{} {}", path.display(), verified.identity()?.content_hash);
    }
    Ok(())
}
