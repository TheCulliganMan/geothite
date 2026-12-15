use std::env;
use std::error::Error;
use std::fs;
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use crystal_core::save::{self, SaveModpackIdentity};
use crystal_core::state::{GameState, PLAYER_GENDER_FEMALE};

#[test]
fn shared_save_preserves_progress_and_rejects_corruption_and_other_packs()
-> Result<(), Box<dyn Error>> {
    let identity =
        SaveModpackIdentity::from_compiled_pack_bytes("current-pack", b"current Rust pack")?;
    let hash = "01".repeat(32);
    let mut state = GameState::reset_wram_for_new_game();
    state.player_name = "NOVA".into();
    state.player_id = 23_456;
    state.player_gender = PLAYER_GENDER_FEMALE;

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let directory = env::temp_dir().join(format!("geothite-sharing-{}-{nonce}", process::id()));
    fs::create_dir(&directory)?;
    let path = directory.join("shared.crystalsave");
    let stored = save::write_save_game_for_modpack(&path, state, &identity, &hash)
        .and_then(|()| save::read_save_game_for_modpack(&path, &identity, &hash));
    // Clean up both copies even when reading the isolated slot fails.
    let erased = save::erase_save_game(&path)?;
    fs::remove_dir(&directory)?;
    let saved = stored?;
    assert!(erased);
    let bytes = save::encode_save_game_bytes(&saved)?;
    let imported =
        save::read_save_game_bytes_for_modpack(&bytes, "shared.crystalsave", &identity, &hash)?;
    assert_eq!(imported.state(), saved.state());
    let other = SaveModpackIdentity::from_compiled_pack_bytes("other-pack", b"other Rust pack")?;
    assert!(
        save::read_save_game_bytes_for_modpack(&bytes, "shared.crystalsave", &other, &hash)
            .is_err()
    );
    assert!(
        save::read_save_game_bytes_for_modpack(
            &bytes[..bytes.len() / 2],
            "shared.crystalsave",
            &identity,
            &hash
        )
        .is_err()
    );
    let mut corrupt = bytes;
    *corrupt.last_mut().expect("encoded save has a payload") ^= 1;
    assert!(
        save::read_save_game_bytes_for_modpack(&corrupt, "shared.crystalsave", &identity, &hash)
            .is_err()
    );
    Ok(())
}
