//! Exact Mothlight Wilds to Harbor save copies, run for each external pack pair.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_core::world::map::TilePosition;
use crystal_runtime::{CrystalRuntime, RuntimeGameShell};

fn load(variable: &str) -> Result<(AssetRoot, CrystalRuntime)> {
    let path = PathBuf::from(env::var_os(variable).with_context(|| format!("missing {variable}"))?);
    let assets = AssetRoot::new(path.parent().context("pack directory")?);
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded)?;
    Ok((assets, runtime))
}

struct TemporarySlots(PathBuf);

impl Drop for TemporarySlots {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "requires matching CRYSTAL_HARBOR_PARENT and CRYSTAL_HARBOR_TARGET archives"]
fn harbor_copies_the_exact_wilds_checkpoint_once() -> Result<()> {
    let (_, parent) = load("CRYSTAL_HARBOR_PARENT")?;
    let (assets, target) = load("CRYSTAL_HARBOR_TARGET")?;
    let suffix = "+realtime-clock+player-customization";
    let id = parent.modpack().id();
    let raw = id.strip_suffix(suffix).unwrap_or(id);
    assert!(raw.ends_with("+northstar-mothlight-v1"));
    let edition = if raw == id { "" } else { suffix };
    assert_eq!(
        target.modpack().id(),
        format!("{raw}+northstar-harbor-v1{edition}")
    );
    assert_ne!(parent.modpack().hash(), target.modpack().hash());
    assert_ne!(
        parent.pack_identity().content_hash,
        target.pack_identity().content_hash
    );
    assert_eq!(target.title_music_id()?, "MUSIC_MN_HEADWATERS");
    assert_eq!(
        target.data().map_music("MnGrandMarais")?,
        Some("MUSIC_MN_ARTIST_POINT")
    );

    let inherited = crystal_runtime::compatible_save_sources(&parent)?;
    let approved = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(approved.len(), inherited.len() + 2);
    let source = &approved[0];
    assert_eq!(source.modpack_id, id);
    assert_eq!(source.modpack_hash, parent.modpack().hash());
    assert_eq!(source.content_hash, parent.pack_identity().content_hash);
    for (actual, expected) in approved[2..].iter().zip(&inherited) {
        assert_eq!(actual.modpack_id, expected.modpack_id);
        assert_eq!(actual.modpack_hash, expected.modpack_hash);
        assert_eq!(actual.content_hash, expected.content_hash);
    }

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("harbor-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join("wilds.crystalsave");
    let destination = slots.0.join("harbor.crystalsave");
    let (mut fixture, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnR01C00R00",
        TilePosition::new(0, 24),
        &parent.audio().music_ids(),
    )?;
    fixture.money = 605;
    // An audio update must keep an outstanding sound wait and its original cue.
    fixture.script_runtime.waiting_for_sound_effect = true;
    assert_eq!(
        fixture.script_runtime.current_music.as_deref(),
        Some("MUSIC_ROUTE_29")
    );
    parent.save_game(&previous, fixture)?;
    let before = fs::read(&previous)?;
    let expected = parent.load_save(&previous)?;
    assert!(expected.script_runtime.waiting_for_sound_effect);
    assert!(target.load_save(&previous).is_err());
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |candidate| {
            if candidate.modpack_hash == source.modpack_hash {
                previous.clone()
            } else {
                slots.0.join("absent.crystalsave")
            }
        }
    )?);
    let mut migrated = target.load_save(&destination)?;
    assert!(migrated == expected, "migration changed the saved state");
    assert!(parent.load_save(&destination).is_err());

    migrated.money += 1;
    target.save_game(&destination, migrated)?;
    let updated = fs::read(&destination)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| { panic!("an existing Harbor save must take precedence") }
    )?);
    assert_eq!(target.load_save(&destination)?.money, expected.money + 1);
    // Continue resolves the new map theme without rewriting the old save or taking input.
    let resumed = RuntimeGameShell::resume_from_save(assets, target, &destination)?;
    assert_eq!(resumed.current_music_id(), Some("MUSIC_MN_KITE_STRING"));
    assert_eq!(fs::read(&destination)?, updated);
    assert_eq!(fs::read(&previous)?, before);
    Ok(())
}
