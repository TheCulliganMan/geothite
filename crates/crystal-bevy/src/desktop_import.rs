//! One-time handoff from the browser-based Mac launcher.
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_core::save;
use crystal_runtime::{CrystalRuntime, prepare_runtime_save_slot};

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
    let metadata = source.symlink_metadata()?;
    ensure!(metadata.is_file() && metadata.len() <= 16 << 20);
    let scratch = directory.join(format!(".import-{}", std::process::id()));
    fs::create_dir(&scratch)?;
    let staged = scratch.join("native.crystalsave");
    let result = (|| -> Result<()> {
        // The old launcher saved the hosted Curtain edition. Use the same
        // release policy and gym reentry checks as ordinary native upgrades.
        let imported = prepare_runtime_save_slot(runtime, &staged, |parent| {
            if parent.modpack_hash == crystal_assets::northstar_friend::CURTAIN[1].0 {
                source.clone()
            } else {
                staged.clone()
            }
        })?;
        ensure!(
            imported,
            "Expected a valid Curtain browser backup in Northstar-Import.crystalsave"
        );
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
