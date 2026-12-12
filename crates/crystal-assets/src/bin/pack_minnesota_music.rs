//! Publish and audition Minnesota map themes independently of the cry revision.
use std::path::PathBuf;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let paths = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let [base, output, wav_directory] = paths.as_slice() else {
        anyhow::bail!("usage: pack_minnesota_music BASE_PACK NEW_PACK EXTERNAL_WAV_DIRECTORY");
    };
    ensure!(!output.try_exists()?, "choose a fresh pack output");
    let base = crystal_assets::read_verified_compiled_game_pack(base)?;
    let pack = crystal_assets::build_minnesota_music(&base)?;
    pack.write_preserving_storage(output)?;
    let published = crystal_assets::read_verified_compiled_game_pack(output)?;
    ensure!(pack == published, "music pack differs on readback");
    crystal_assets::export_minnesota_music(&published, wav_directory)?;
    println!("Published map themes to {}", output.display());
    Ok(())
}
