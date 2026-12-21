//! Isolated PC directory images with the live renderer and compiled PC text.
use std::path::PathBuf;

use anyhow::Result;

use super::super::{
    MenuCursor, VisiblePcHubAction, northstar_pc, visible_pc_hub_action_label,
    visible_pc_source_text_pages,
};
use super::{interior_life, winona};

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK, optional CRYSTAL_PC_CAPTURE"]
fn northstar_pc_accounts() -> Result<()> {
    let (root, runtime) = winona::load();
    let mut shell = interior_life::fixture(&root, &runtime, "MnRochesterPokecenter1F", (3, 3)).shell;
    let mut snapshot = shell.shell.snapshot()?;
    snapshot.progression.active_engine_flags.insert("ENGINE_POKEDEX".into());
    shell.pc_hub_session_open = true;
    for (player, selected, personal) in [("CHRIS", 0, "CHRIS's PC"), ("Ryan", 2, "YOUR PC")] {
        snapshot.trainer.player_name = player.into();
        shell.pc_hub_cursor = Some(MenuCursor {
            surface_id: "pc:hub".into(),
            option_index: selected,
        });
        let label = |action| visible_pc_hub_action_label(&snapshot, action);
        assert_eq!(label(VisiblePcHubAction::BillsPc), "RYAN's PC");
        assert_eq!(label(VisiblePcHubAction::PlayerPc), personal);
        assert_eq!(label(VisiblePcHubAction::OakPc), "PROF. TAMARACK");
        let panel = northstar_pc::directory(&snapshot, &shell)?;
        if let Some(dir) = std::env::var_os("CRYSTAL_PC_CAPTURE") {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir)?;
            image::save_buffer(
                dir.join(format!("pc-{player}.png")),
                &panel.pixels,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
    }
    for (label, expected) in [
        ("_PokecenterBillsPCText", "RYAN's PC"),
        ("_PokecenterOaksPCText", "TAMARACK"),
        ("_OakPCText4", "TAMARACK"),
    ] {
        let pages = visible_pc_source_text_pages(&shell, &snapshot, label)?;
        println!("{label} {pages:?}");
        assert!(pages.iter().any(|page| page.contains(expected)));
    }
    snapshot.overworld.map_name = "GoldenrodCity".into();
    let label = |action| visible_pc_hub_action_label(&snapshot, action);
    assert_eq!(label(VisiblePcHubAction::BillsPc), "BILL's PC");
    assert_eq!(label(VisiblePcHubAction::PlayerPc), "Ryan's PC");
    assert_eq!(label(VisiblePcHubAction::OakPc), "PROF.OAK's PC");
    Ok(())
}
