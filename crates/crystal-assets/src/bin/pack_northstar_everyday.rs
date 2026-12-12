//! Apply the everyday interiors to a private copy of a Northstar edition.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let paths: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [source, output] = paths.as_slice() else {
        anyhow::bail!("usage: pack_northstar_everyday PARENT.crystalpack FRESH.crystalpack");
    };
    ensure!(
        output.extension().is_some_and(|ext| ext == "crystalpack")
            && !output.try_exists()?
            && Command::new("git")
                .args(["check-ignore", "--quiet", "--no-index", "--"])
                .arg(output)
                .status()?
                .success(),
        "choose a new, ignored .crystalpack path"
    );
    let parent = crystal_assets::read_loaded_verified_compiled_game_pack(source)?;
    let pack = crystal_assets::build_northstar_everyday(&parent)?;
    ensure!(!output.try_exists()?, "output already exists");
    pack.write_preserving_storage(output)?;
    let written = crystal_assets::read_verified_compiled_game_pack(output)?;
    ensure!(written == pack, "everyday interiors readback differs");
    println!("{} {}", output.display(), written.identity()?.content_hash);
    Ok(())
}
