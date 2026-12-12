use std::path::PathBuf;

use anyhow::{Result, ensure};
use crystal_assets::{
    build_northstar_fieldwork_revision, read_loaded_verified_compiled_game_pack,
    read_verified_compiled_game_pack,
};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [raw_parent, hosted_parent, raw, hosted] = args.as_slice() else {
        anyhow::bail!(
            "usage: pack_northstar_fieldwork RAW_JOURNEY_PARENT HOSTED_JOURNEY_PARENT RAW_OUTPUT HOSTED_OUTPUT"
        );
    };
    ensure!(raw != hosted, "separate output paths required");
    for output in [raw, hosted] {
        ensure!(
            !output.try_exists()?
                && std::process::Command::new("git")
                    .args(["check-ignore", "--quiet", "--no-index", "--"])
                    .arg(output)
                    .status()?
                    .success(),
            "choose a fresh ignored pack output"
        );
    }
    let editions = build_northstar_fieldwork_revision(
        &read_loaded_verified_compiled_game_pack(raw_parent)?,
        &read_loaded_verified_compiled_game_pack(hosted_parent)?,
    )?;
    for (pack, output) in editions.into_iter().zip([raw, hosted]) {
        pack.write_preserving_storage(output)?;
        let readback = read_verified_compiled_game_pack(output)?;
        ensure!(readback == pack, "Northstar fieldwork readback differs");
        println!("{} {}", output.display(), readback.identity()?.content_hash);
    }
    Ok(())
}
