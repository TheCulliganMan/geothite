use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};
use crystal_assets::{CompiledGamePack, LoadedCompiledGamePack};

pub(super) fn pair(
    parent_name: &str,
    build: impl FnOnce(
        &LoadedCompiledGamePack,
        &LoadedCompiledGamePack,
    ) -> Result<[CompiledGamePack; 2]>,
) -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [raw_parent, hosted_parent, raw, hosted] = args.as_slice() else {
        anyhow::bail!(
            "usage: {} RAW_{parent_name}_PARENT HOSTED_{parent_name}_PARENT RAW_OUTPUT HOSTED_OUTPUT",
            env!("CARGO_BIN_NAME")
        );
    };
    ensure!(raw != hosted, "separate output paths required");
    for output in [raw, hosted] {
        ensure!(
            !output.try_exists()?
                && Command::new("git")
                    .args(["check-ignore", "--quiet", "--no-index", "--"])
                    .arg(output)
                    .status()?
                    .success(),
            "choose a fresh ignored pack output for {}",
            output.display()
        );
    }
    let editions = build(
        &crystal_assets::read_loaded_verified_compiled_game_pack(raw_parent)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(hosted_parent)?,
    )?;
    for (pack, output) in editions.into_iter().zip([raw, hosted]) {
        ensure!(!output.try_exists()?, "file exists at {}", output.display());
        pack.write_preserving_storage(output)?;
        let readback = crystal_assets::read_verified_compiled_game_pack(output)?;
        ensure!(
            readback == pack,
            "readback differs for {}",
            output.display()
        );
        println!("{} {}", output.display(), readback.identity()?.content_hash);
    }
    Ok(())
}
