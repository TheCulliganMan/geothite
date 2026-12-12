//! Produce two verified Cast archives without overwriting older editions.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [standard, hosted, output, hosted_output] = args.as_slice() else {
        anyhow::bail!(
            "usage: pack_northstar_cast STANDARD_GYMS HOSTED_GYMS STANDARD_OUTPUT HOSTED_OUTPUT"
        );
    };
    ensure!(output != hosted_output, "choose separate output paths");
    for path in [output, hosted_output] {
        ensure!(
            !path.try_exists()?
                && path.extension().is_some_and(|ext| ext == "crystalpack")
                && Command::new("git")
                    .args(["check-ignore", "--quiet", "--no-index", "--"])
                    .arg(path)
                    .status()?
                    .success(),
            "choose a fresh ignored pack output for {}",
            path.display()
        );
    }
    let packs = crystal_assets::build_northstar_cast(
        &crystal_assets::read_loaded_verified_compiled_game_pack(standard)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(hosted)?,
    )?;
    for (pack, path) in packs.into_iter().zip([output, hosted_output]) {
        ensure!(!path.try_exists()?, "file exists at {}", path.display());
        pack.write_preserving_storage(path)?;
        let readback = crystal_assets::read_verified_compiled_game_pack(path)?;
        ensure!(readback == pack, "readback differs for {}", path.display());
        println!("{} {}", path.display(), readback.identity()?.content_hash);
    }
    Ok(())
}
