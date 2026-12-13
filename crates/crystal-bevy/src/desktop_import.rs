//! One-time handoff from the browser-based Mac launcher.
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_core::save::{self, SaveModpackIdentity};
use crystal_runtime::CrystalRuntime;

pub(super) fn import(runtime: &CrystalRuntime, destination: &Path) -> Result<bool> {
    let directory = destination.parent().context("missing save directory")?;
    let source = directory.join("Northstar-Import.crystalsave");
    let receipt = directory.join("Northstar-Imported.backup");
    if !source.try_exists()?
        || receipt.try_exists()?
        || destination.try_exists()?
        || save::save_backup_path(destination).try_exists()?
    {
        return Ok(false);
    }
    ensure!(
        runtime.modpack().hash()
            == "87003f433de086ce71522ebdb508448fa4bd885e13d19ee169c93f4cf2a93239"
    );
    let hosted = SaveModpackIdentity::new(
        format!(
            "{}+realtime-clock+player-customization",
            runtime.modpack().id()
        ),
        "c6a9bb67bc7f02e323fc434ab553bb4defc7e93887d6005f1a05b903af321608",
    )?;
    let metadata = source.symlink_metadata()?;
    ensure!(metadata.is_file() && metadata.len() <= 16 << 20);
    let saved = save::read_save_game_bytes_for_modpack(
        &fs::read(&source)?,
        "Northstar-Import.crystalsave",
        &hosted,
        "d33af33605d50b51331b12ead5c9f42eb6a722f5246692648f3ac7cdb141913d",
    )?;
    runtime.validate_save_state_for_runtime_pack(saved.state())?;
    let scratch = directory.join(format!(".import-{}", std::process::id()));
    fs::create_dir(&scratch)?;
    let staged = scratch.join("native.crystalsave");
    let result = (|| -> Result<()> {
        save::write_save_game_for_modpack(
            &staged,
            saved.into_state(),
            runtime.modpack(),
            &runtime.pack_identity().content_hash,
        )?;
        // Publish only complete data. A concurrent save always wins.
        ensure!(!save::save_backup_path(destination).try_exists()?);
        fs::hard_link(&staged, destination)?;
        fs::hard_link(&source, &receipt)?;
        Ok(())
    })();
    let _ = fs::remove_file(save::save_backup_path(&staged));
    let _ = fs::remove_file(staged);
    let _ = fs::remove_dir(scratch);
    result?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_assets::AssetRoot;
    use std::path::PathBuf;

    #[test]
    #[ignore = "requires an isolated hosted creator save and its paired native pack"]
    fn imports_browser_slot_once() -> Result<()> {
        let dir = PathBuf::from(std::env::var_os("NORTHSTAR_IMPORT_FIXTURE").context("fixture")?);
        let pack = dir.join("core-modular.crystalpack");
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack)?;
        let runtime =
            CrystalRuntime::from_loaded_compiled_pack(&AssetRoot::new(dir.clone()), loaded)?;
        let destination = dir.join("slot.crystalsave");
        let source = dir.join("Northstar-Import.crystalsave");
        let original = fs::read(&source)?;
        let backup = save::save_backup_path(&destination);
        fs::File::create_new(&backup)?;
        assert!(!import(&runtime, &destination)?);
        fs::remove_file(backup)?;
        assert!(import(&runtime, &destination)?);
        let saved = save::read_save_game_for_modpack(
            &destination,
            runtime.modpack(),
            &runtime.pack_identity().content_hash,
        )?;
        runtime.validate_save_state_for_runtime_pack(saved.state())?;
        assert_eq!(fs::read(source)?, original);
        assert!(!import(&runtime, &destination)?);
        Ok(())
    }
}
