//! Isolated compiled-script fixtures for the phone call and the rescue rope.

use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use crystal_assets::{AssetRoot, RuntimePendingScriptRequestKind};
use crystal_core::world::map::TilePosition;
use crystal_runtime::{
    CrystalRuntime, RuntimeCompiledScriptBoundary as Boundary, RuntimeCompiledScriptCursor,
    RuntimeGameShell,
};

const CLINIC: &str = "MnRochesterPokecenter1F";
const IVY: &str = "MN_ROCHESTER_RECIPIENT";
const INTAKE: &str = "MnBoundaryIntake";
const NAME: &str = "EVENT_MN_CALLED_IVER";
const SIGNAL: &str = "EVENT_MN_WHISTLED_TO_IVER";
const DELIVERED: &str = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL";

fn shell() -> Result<RuntimeGameShell> {
    let path = PathBuf::from(env::var_os("CRYSTAL_LIFELINE_PACK").context("Lifeline pack")?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    let spawn = runtime.title_new_game_spawn_identifier()?;
    let mut shell = RuntimeGameShell::new_game(root, runtime, spawn)?;
    shell.set_runtime_journal_enabled(false);
    Ok(shell)
}

fn place(
    shell: &mut RuntimeGameShell,
    map: &str,
    tile: TilePosition,
    flags: &[&str],
) -> Result<()> {
    let runtime = shell.runtime();
    let (mut state, world) = runtime.data().start_overworld_session_at_runtime_tile(
        map,
        tile,
        &runtime.audio().music_ids(),
    )?;
    for flag in flags {
        state.flags.set_event_flag(flag, true)?;
    }
    let (current, overworld) = shell.session_mut().state_and_overworld_mut();
    *current = state;
    *overworld = world;
    Ok(())
}

fn scene(
    shell: &mut RuntimeGameShell,
    map: &str,
    script: &str,
    options: &[(usize, &str)],
) -> Result<Vec<String>> {
    let cursor = RuntimeCompiledScriptCursor {
        origin_map_name: map.into(),
        source_script: script.into(),
        command_index: 0,
    };
    let mut run = shell.run_compiled_script_until_boundary(
        cursor,
        64,
        Default::default(),
        Default::default(),
    )?;
    let mut choices = options.iter();
    let mut labels = Vec::new();
    for _ in 0..64 {
        run = match run.boundary {
            Some(Boundary::TextLabel(label)) => {
                labels.push(label);
                shell.take_pending_script_request(RuntimePendingScriptRequestKind::TextLabel)?;
                let Some(next) = run.next_cursor else {
                    break;
                };
                shell.run_compiled_script_until_boundary(
                    next,
                    64,
                    Default::default(),
                    Default::default(),
                )?
            }
            Some(Boundary::TextWait(_)) => {
                // The repeat conversation ends in jumptext. It exposes the
                // label and the final acknowledgement in the same step.
                if let Some(label) = &shell.session().state().script_runtime.pending_text_label {
                    labels.push(label.clone());
                }
                if run.next_cursor.is_none() {
                    shell.advance_pending_text_wait()?;
                    break;
                }
                shell
                    .advance_text_wait_and_run_compiled_script(
                        run.next_cursor,
                        64,
                        Default::default(),
                        Default::default(),
                    )?
                    .run
            }
            Some(Boundary::ActiveMenu(menu)) => {
                let step = run.steps.last().context("menu command")?;
                assert_eq!(step.command, "verticalmenu");
                let &(index, text) = choices.next().context("unexpected menu")?;
                if map == CLINIC {
                    assert!(!shell.session().state().flags.is_event_flag_set(DELIVERED)?);
                }
                shell
                    .select_vertical_menu_option_and_run_compiled_script(
                        menu,
                        &step.source_script,
                        step.command_index,
                        index,
                        text,
                        run.next_cursor,
                        64,
                        Default::default(),
                        Default::default(),
                    )?
                    .run
            }
            None if run.ended => {
                shell.take_script_end_state()?;
                break;
            }
            other => bail!("unexpected {script} boundary {other:?}"),
        };
    }
    assert!(choices.next().is_none(), "unused choices at {script}");
    assert!(!shell.session().state().script_runtime.text_window_open);
    Ok(labels)
}

#[test]
#[ignore = "requires CRYSTAL_LIFELINE_PACK"]
fn delivery_records_only_the_answered_call_and_never_repeats_it() -> Result<()> {
    let mut shell = shell()?;
    let flags = ["EVENT_MN_STARTER_RECEIVED", "EVENT_MN_R01_PARCEL_RECEIVED"];
    let speaker = (0, "ASK HIS NAME");
    let whistle = (1, "WHISTLE");
    for (options, response, expected) in [
        (
            &[speaker, (0, "CALL TWELVE"), (1, "CALL IVER")][..],
            "MnLifeTwelveText",
            Some(NAME),
        ),
        (
            &[whistle, (0, "WHISTLE ONCE"), (1, "WHISTLE TWICE")][..],
            "MnLifeWaitText",
            Some(SIGNAL),
        ),
        (&[whistle, (2, "ASK IVY")][..], "MnLifeAssistText", None),
        (&[(2, "LET IVY TALK")][..], "MnLifeAssistText", None),
    ] {
        place(&mut shell, CLINIC, TilePosition::new(2, 4), &flags)?;
        let labels = scene(&mut shell, CLINIC, IVY, options)?;
        assert_eq!(labels[0], "MnRCDeliveryText");
        assert!(labels.iter().any(|label| label == response));
        assert_eq!(labels.last().context("end of call")?, "MnLifeCutText");
        let flags = &shell.session().state().flags;
        assert!(flags.is_event_flag_set(DELIVERED)?);
        for event in [NAME, SIGNAL] {
            assert_eq!(flags.is_event_flag_set(event)?, expected == Some(event));
        }
        assert_eq!(
            scene(&mut shell, CLINIC, IVY, &[])?,
            ["MnRCDeliveryAfterText"]
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_LIFELINE_PACK"]
fn rope_uses_the_call_allows_retries_and_accepts_ivys_help() -> Result<()> {
    let mut shell = shell()?;
    let tile = TilePosition::new(18, 18);
    let pull = (0, "PULL THE ROPE");
    let wait = (1, "WAIT");
    place(&mut shell, INTAKE, tile, &[NAME])?;
    let name = scene(
        &mut shell,
        INTAKE,
        "MnLifeRope",
        &[pull, (1, "LIFT THE STEP")],
    )?;
    assert_eq!(name[1], "MnLifeCallText");
    assert_eq!(name[3], "MnLifeTugText");
    assert_eq!(name.last().context("lift step")?, "MnLifeHaulText");

    place(&mut shell, INTAKE, tile, &[SIGNAL])?;
    let signal = scene(&mut shell, INTAKE, "MnLifeRope", &[pull, wait, wait, pull])?;
    assert_eq!(signal[1], "MnLifeHoldText");
    assert_eq!(signal[3], "MnLifeEarlyText");
    assert_eq!(signal[7], "MnLifeAgainText");
    assert_eq!(signal.last().context("pull rope")?, "MnLifeHaulText");

    place(&mut shell, INTAKE, tile, &[])?;
    let help = scene(&mut shell, INTAKE, "MnLifeRope", &[(2, "ASK IVY")])?;
    assert_eq!(help[1], "MnLifeOldText");
    assert_eq!(help.last().context("Ivy's rescue")?, "MnLifeHelpText");
    Ok(())
}
