//! Publish the two compatible editions without replacing existing packs.
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};
use crystal_assets::{
    build_northstar_friend_revision, read_loaded_verified_compiled_game_pack,
    read_verified_compiled_game_pack,
};

fn main() -> Result<()> {
    let paths: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [standard, hosted, output, hosted_output] = paths.as_slice() else {
        anyhow::bail!("usage: pack_northstar_friend ICE_OUT HOSTED_ICE_OUT OUTPUT HOSTED_OUTPUT");
    };
    ensure!(output != hosted_output, "separate outputs required");
    for path in [output, hosted_output] {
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
    let pair = build_northstar_friend_revision(
        &read_loaded_verified_compiled_game_pack(standard)?,
        &read_loaded_verified_compiled_game_pack(hosted)?,
    )?;
    for (pack, path) in pair.into_iter().zip([output, hosted_output]) {
        ensure!(!path.try_exists()?, "file exists at {}", path.display());
        pack.write_preserving_storage(path)?;
        let verified = read_verified_compiled_game_pack(path)?;
        ensure!(verified == pack, "readback differs for {}", path.display());
        println!("{} {}", path.display(), verified.identity()?.content_hash);
    }
    Ok(())
}
