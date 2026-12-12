//! Compile the two local editions without replacing either parent or a prior build.
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [source, hosted_source, output, hosted_output] = args.as_slice() else {
        anyhow::bail!(
            "usage: pack_northstar_battles RAW_KEEPSAKES HOSTED_KEEPSAKES RAW_OUTPUT HOSTED_OUTPUT"
        );
    };
    ensure!(output != hosted_output, "choose distinct output paths");
    for path in [output, hosted_output] {
        ensure!(
            !path.try_exists()?
                && path.extension().is_some_and(|ext| ext == "crystalpack")
                && Command::new("git")
                    .args(["check-ignore", "--quiet", "--no-index", "--"])
                    .arg(path)
                    .status()?
                    .success(),
            "choose a fresh ignored pack path for {}",
            path.display()
        );
    }
    let packs = crystal_assets::build_northstar_battles_revision(
        &crystal_assets::read_loaded_verified_compiled_game_pack(source)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(hosted_source)?,
    )?;
    for (pack, path) in packs.into_iter().zip([output, hosted_output]) {
        ensure!(!path.try_exists()?, "output already exists");
        pack.write_preserving_storage(path)?;
        let verified = crystal_assets::read_verified_compiled_game_pack(path)?;
        ensure!(verified == pack, "archive differs on readback");
        println!("{} {}", path.display(), verified.identity()?.content_hash);
    }
    Ok(())
}
