//! Save imports exercised on isolated hosted archives without starting a game.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_core::save::{self, SaveModpackIdentity};
use crystal_core::world::map::TilePosition;
use crystal_runtime::CrystalRuntime;

const PREVIOUS: &str = "previous.crystalsave";
const CURRENT: &str = "current.crystalsave";

fn hosted_runtime(variable: &str) -> Result<CrystalRuntime> {
    let path = PathBuf::from(env::var_os(variable).with_context(|| format!("missing {variable}"))?);
    let assets = AssetRoot::new(path.parent().context("pack directory")?);
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded)?;
    anyhow::ensure!(
        runtime
            .modpack()
            .id()
            .ends_with("+realtime-clock+player-customization"),
        "{variable} must be the hosted archive"
    );
    Ok(runtime)
}

struct TemporarySlots(PathBuf);

impl Drop for TemporarySlots {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "requires hosted CRYSTAL_BEACON_TARGET and CRYSTAL_POLISH_TARGET archives"]
fn browser_import_matches_automatic_migration_and_rejects_unsafe_checkpoints() -> Result<()> {
    let parent = hosted_runtime("CRYSTAL_BEACON_TARGET")?;
    let target = hosted_runtime("CRYSTAL_POLISH_TARGET")?;
    assert!(
        parent
            .modpack()
            .id()
            .ends_with("+northstar-beacon-v7+realtime-clock+player-customization")
    );
    assert!(
        target.modpack().id().ends_with(
            "+northstar-beacon-v7+northstar-polish-v1+realtime-clock+player-customization"
        )
    );
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(parent.modpack().id(), sources[0].modpack_id);
    assert_eq!(parent.modpack().hash(), sources[0].modpack_hash);
    assert_eq!(parent.pack_identity().content_hash, sources[0].content_hash);

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("browser-saves-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join(PREVIOUS);
    let current = slots.0.join(CURRENT);
    let invalid = slots.0.join("invalid.crystalsave");
    let (mut checkpoint, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnWinonaHome1F",
        TilePosition::new(6, 5),
        &parent.audio().music_ids(),
    )?;
    checkpoint.script_runtime = Default::default();
    checkpoint.player_name = "ARI".into();
    checkpoint.money = 617;
    checkpoint
        .flags
        .set_event_flag("EVENT_MN_FAIR_BARN_STAMP", true)?;
    parent.save_game(&previous, checkpoint)?;
    let original = fs::read(&previous)?;
    let imported = crystal_runtime::read_runtime_save_import(&target, &original)?;
    assert!(!current.exists(), "inspection must not write a save");
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &current,
        |source| {
            assert_eq!(source.modpack_id, parent.modpack().id());
            previous.clone()
        }
    )?);
    let expected = fs::read(&current)?;
    assert_eq!(imported, target.load_save(&current)?);
    assert_eq!(
        imported,
        crystal_runtime::read_runtime_save_import(&target, &expected)?
    );
    assert_eq!(imported.money, 617);

    let other = &sources[1];
    let mixed = SaveModpackIdentity::new(parent.modpack().id(), &other.modpack_hash)?;
    let unknown = SaveModpackIdentity::new("unknown-edition", parent.modpack().hash())?;
    for (identity, hash) in [
        (&unknown, &sources[0].content_hash),
        (&mixed, &sources[0].content_hash),
        (parent.modpack(), &other.content_hash),
        (target.modpack(), &sources[0].content_hash),
    ] {
        save::write_save_game_for_modpack(&invalid, parent.load_save(&previous)?, identity, hash)?;
        assert!(crystal_runtime::read_runtime_save_import(&target, &fs::read(&invalid)?).is_err());
    }
    let mut active = parent.load_save(&previous)?;
    active.script_runtime.text_window_open = true;
    parent.save_game(&invalid, active)?;
    assert!(crystal_runtime::read_runtime_save_import(&target, &fs::read(&invalid)?).is_err());
    assert!(
        crystal_runtime::read_runtime_save_import(&target, &original[..original.len() - 1])
            .is_err()
    );
    for (path, bytes) in [(&previous, &original), (&current, &expected)] {
        assert_eq!(&fs::read(path)?, bytes);
        assert_eq!(&fs::read(save::save_backup_path(path))?, bytes);
    }

    // Optional input for the local-only browser smoke. Never overwrite fixtures.
    if let Some(directory) = env::var_os("NORTHSTAR_BROWSER_SAVE_FIXTURES") {
        let directory = PathBuf::from(directory);
        fs::create_dir(&directory)?;
        fs::write(directory.join(PREVIOUS), original)?;
        fs::write(directory.join(CURRENT), expected)?;
    }
    Ok(())
}
