//! A single interaction at the southern hedge. No movement or save fixture.

use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::world::map::Direction;
use crystal_runtime::CrystalRuntime;

use super::super::{PartyFieldMove, mark_runtime_snapshot_dirty};
use super::duluth_story::press;
use super::interior_life::fixture_at_tile;

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn polish_cut_prompt_uses_the_manual_and_preserves_the_party() -> Result<()> {
    let path = PathBuf::from(env::var_os("CRYSTAL_POLISH_TARGET").context("Polish pack")?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    let gym = "MnBemidjiGym";
    let mut controller = fixture_at_tile(&root, &runtime, gym, (3, 13));
    let (state, world) = controller
        .shell
        .shell
        .session_mut()
        .state_and_overworld_mut();
    let data = runtime.data();
    let partner = data.create_pokemon("POUCHID", 40, Default::default())?;
    assert!(partner.moves.iter().all(|m| m.name != "CUT"));
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    let manual = data.item("HM_CUT")?;
    assert!(state.bag.add_item(manual, 1).map_err(anyhow::Error::msg)?);
    state.badges.johto[1] = true;
    state.flags.set_engine_flag("ENGINE_HIVEBADGE", true)?;
    world.set_player_facing(Direction::Up);
    assert_eq!(world.map.metatile_at(1, 6), Some(6));
    let before = state.storage.party.clone();
    mark_runtime_snapshot_dirty(&mut controller.shell);
    controller.wait_frames(128)?;
    press(&mut controller, GameButton::A);
    assert_eq!(
        controller.shell.pending_contextual_field_move,
        Some(PartyFieldMove::Cut)
    );
    press(&mut controller, GameButton::A);
    // Closing the use message commits the block change and starts the effect.
    if controller
        .shell
        .shell
        .session()
        .state()
        .script_runtime
        .pending_block_field_move
        .is_some()
    {
        press(&mut controller, GameButton::A);
    }
    let session = controller.shell.shell.session();
    assert_eq!(session.overworld().map.metatile_at(1, 6), Some(8));
    assert_eq!(session.state().storage.party, before);
    assert_eq!(session.state().bag.quantity(manual), 1);
    Ok(())
}
