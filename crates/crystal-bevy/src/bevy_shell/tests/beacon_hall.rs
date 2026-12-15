//! Open only the recorder's conversation, with a completed League run as input.

use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

use super::super::mark_runtime_snapshot_dirty;
use super::brainerd_guide::capture;
use super::duluth_story::press;
use super::interior_life::fixture;

const HALL: &str = "MnLeagueHallOfFame";

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET, optional CRYSTAL_GRANDSTAND_CAPTURE"]
fn beacon_hall_reads_four_named_helpers_before_recording() -> Result<()> {
    let path = PathBuf::from(env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let output = env::var_os("CRYSTAL_GRANDSTAND_CAPTURE").map(PathBuf::from);
    let story: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    // The longest address fills an entire 18-glyph line. None of the names
    // come from today's lead, and each must be read from its own saved buffer.
    let helpers = [
        ("Cell", "FIREFLY"),
        ("Bank", "SLIPPERINA"),
        ("Ladder", "CROOKVEIL"),
        ("Rope", "DRIFT"),
    ];
    let mut controller = fixture(&root, &runtime, HALL, (5, 6));
    let state = controller.shell.shell.session_mut().state_mut();
    let lead = runtime
        .data()
        .create_pokemon("BIRCHIT", 50, Default::default())?;
    assert!(state.storage.party.add_pokemon(lead));
    state.sync_party_from_storage();
    state
        .flags
        .set_event_flag("EVENT_MN_LEAGUE_RUN_ACTIVE", true)?;
    state
        .script_runtime
        .memory
        .insert("wMnLeagueRun".into(), "5".into());
    for (action, name) in helpers {
        let key = format!("MN_PARTNER_{}", action.to_uppercase());
        state.flags.set_event_flag(&format!("EVENT_{key}"), true)?;
        state
            .script_runtime
            .named_buffers
            .insert(format!("VAR_{key}"), name.into());
    }
    mark_runtime_snapshot_dirty(&mut controller.shell);
    press(&mut controller, GameButton::Up);
    press(&mut controller, GameButton::A);
    for (note, (action, name)) in helpers.into_iter().enumerate() {
        let label = format!("MnHonor{action}Text");
        let pages: Vec<Vec<String>> =
            serde_json::from_value(story["beacon_dialogue"][HALL][&label].clone())?;
        for (page, lines) in pages.iter().enumerate() {
            let text = controller.snapshot()?.ui.text.context("recorder's note")?;
            let expected = lines.join("\n").replace("{name}", name);
            assert_eq!(text.label, label);
            assert_eq!(
                text.asm_text.as_deref(),
                Some(expected.as_str()),
                "{label} page {page}"
            );
            if page == 0 {
                assert!(expected.contains(name), "missing helper on {label}");
            }
            let file = format!(
                "hall-{}-{}-{}.png",
                note + 1,
                action.to_lowercase(),
                page + 1
            );
            controller = capture(controller, output.as_deref(), &file);
            press(&mut controller, GameButton::A);
        }
    }
    let next = controller.snapshot()?.ui.text.context("Hall welcome")?;
    assert_eq!(next.label, "MnElyRecordText");
    assert!(
        controller
            .shell
            .shell
            .session()
            .state()
            .hall_of_fame
            .entries
            .is_empty()
    );
    Ok(())
}
