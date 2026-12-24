//! Write the two Mille Lacs lake editions to fresh local paths.
use anyhow::{Result, ensure};
use crystal_assets::{build_mille_lacs_basin, read_loaded_verified_compiled_game_pack};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [raw, hosted, out_raw, out_hosted] = args.as_slice() else {
        anyhow::bail!("usage: pack_mille_lacs_basin RAW HOSTED OUT_RAW OUT_HOSTED");
    };
    ensure!(
        out_raw != out_hosted
            && !std::path::Path::new(out_raw).try_exists()?
            && !std::path::Path::new(out_hosted).try_exists()?,
        "choose two fresh output paths"
    );
    let raw = read_loaded_verified_compiled_game_pack(raw)?;
    let hosted = read_loaded_verified_compiled_game_pack(hosted)?;
    let [raw, hosted] = build_mille_lacs_basin(&raw, &hosted)?;
    raw.write_preserving_storage(out_raw)?;
    hosted.write_preserving_storage(out_hosted)?;
    Ok(())
}
