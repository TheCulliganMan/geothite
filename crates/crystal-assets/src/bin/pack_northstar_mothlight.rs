//! Publish the two Mothlight archives without overwriting existing packs.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let paths: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [raw_parent, hosted_parent, raw, hosted] = paths.as_slice() else {
        anyhow::bail!(
            "usage: pack_northstar_mothlight RAW_KEEPSAKES HOSTED_KEEPSAKES RAW_OUTPUT HOSTED_OUTPUT"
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
    let editions = crystal_assets::build_northstar_mothlight_revision(
        &crystal_assets::read_loaded_verified_compiled_game_pack(raw_parent)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(hosted_parent)?,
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
