//! Focused checks of the actual compiled conversations. Each case starts
//! at one object with fresh state and never touches a player's save.

use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result, bail, ensure};
use crystal_assets::{
    AssetRoot, RuntimePendingScriptRequestKind, RuntimeScriptRuntimeFlag, RuntimeScriptRuntimeQueue,
};
use crystal_core::world::map::TilePosition;
use crystal_runtime::{
    CrystalRuntime, RuntimeCompiledScriptBoundary as Boundary, RuntimeCompiledScriptCursor,
    RuntimeGameShell,
};

fn shell() -> Result<RuntimeGameShell> {
    shell_for("CRYSTAL_CURRENT_TARGET")
}

fn shell_for(variable: &str) -> Result<RuntimeGameShell> {
    let path = PathBuf::from(env::var_os(variable).with_context(|| format!("missing {variable}"))?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    let spawn = runtime.title_new_game_spawn_identifier()?;
    let mut shell = RuntimeGameShell::new_game(root, runtime, spawn)?;
    shell.set_runtime_journal_enabled(false);
    Ok(shell)
}

fn place(shell: &mut RuntimeGameShell, map: &str, flags: &[&str]) -> Result<()> {
    let tile = match map {
        "MnBemidji" => TilePosition::new(21, 20),
        "MnMankato" => TilePosition::new(13, 15),
        "MnMankatoPrairieLab" => TilePosition::new(5, 6),
        "MnBrainerd" => TilePosition::new(44, 22),
        "MnGrandMarais" => TilePosition::new(21, 15),
        "MnEly" => TilePosition::new(23, 18),
        "MnLeechLake" => TilePosition::new(28, 18),
        "MnGrandRapids" => TilePosition::new(18, 23),
        "MnMilleLacs" => TilePosition::new(21, 23),
        "MnLakeItasca" => TilePosition::new(19, 22),
        "MnRochesterPokecenter1F" => TilePosition::new(2, 4),
        "MnBoundaryWatersSurveyShelter" => TilePosition::new(12, 4),
        "MnBoundaryIntake" => TilePosition::new(13, 15),
        "MnMinneapolisDispatcherHouse" => TilePosition::new(6, 5),
        "MnStPaulUnionDepot" => TilePosition::new(19, 16),
        "MnStCloud" => TilePosition::new(24, 6),
        "MnStCloudStation" => TilePosition::new(3, 14),
        "MnIceRelayFloor" => TilePosition::new(20, 3),
        "MnMinneapolisDispatchOffice" => TilePosition::new(11, 6),
        "MnIronDrillCore" => TilePosition::new(18, 5),
        "MnLeagueHallOfFame" => TilePosition::new(5, 6),
        "MnFairBarn" => TilePosition::new(5, 4),
        "MnFairDairy" => TilePosition::new(3, 3),
        "MnStateFairgrounds" => TilePosition::new(9, 26),
        _ => bail!("no interaction tile for {map}"),
    };
    place_at(shell, map, tile, flags)
}

fn place_at(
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

#[derive(Clone, Copy)]
enum Answer {
    Menu(usize, &'static str),
    Back,
    YesNo(bool),
    RingToss(bool),
}

fn set(shell: &mut RuntimeGameShell, flag: &str) -> Result<()> {
    shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag(flag, true)?;
    Ok(())
}

fn earned(shell: &RuntimeGameShell, flag: &str) -> Result<bool> {
    Ok(shell.session().state().flags.is_event_flag_set(flag)?)
}

fn scene(
    shell: &mut RuntimeGameShell,
    map: &str,
    label: &str,
    choices: &[Answer],
) -> Result<Vec<String>> {
    let actor = shell.runtime().data().maps[map]
        .objects
        .iter()
        .find(|object| object.script == label)
        .and_then(|object| object.object_identifier.clone());
    shell
        .session_mut()
        .state_and_overworld_mut()
        .1
        .last_talked_object_identifier = actor;
    let mut cursor = RuntimeCompiledScriptCursor {
        origin_map_name: map.into(),
        source_script: label.into(),
        command_index: 0,
    };
    let mut answers = choices.iter().copied();
    let mut labels = Vec::new();
    for _ in 0..96 {
        let run = shell.run_compiled_script_until_boundary(
            cursor,
            96,
            Default::default(),
            Default::default(),
        )?;
        match run.boundary {
            Some(Boundary::TextLabel(text)) => {
                labels.push(text);
                shell.take_pending_script_request(RuntimePendingScriptRequestKind::TextLabel)?;
            }
            Some(Boundary::TextWait(_)) => {
                if let Some(text) = &shell.session().state().script_runtime.pending_text_label {
                    labels.push(text.clone());
                }
                shell.advance_pending_text_wait()?;
            }
            Some(Boundary::ScriptMovement) => {
                // The script step already applied its movement to the overworld.
                // Only a graphical controller schedules the visual replay.
            }
            Some(Boundary::WaitForSoundEffect) => {
                shell
                    .consume_script_runtime_flag(RuntimeScriptRuntimeFlag::WaitingForSoundEffect)?;
            }
            Some(Boundary::PendingMapRefresh(_)) => {
                shell.take_pending_script_request(RuntimePendingScriptRequestKind::MapRefresh)?;
            }
            Some(Boundary::Emote(_)) => {
                shell.drain_script_runtime_queue(RuntimeScriptRuntimeQueue::PendingEmote)?;
            }
            Some(Boundary::Delay(_)) => {
                shell.drain_script_runtime_queue(RuntimeScriptRuntimeQueue::PendingDelay)?;
            }
            Some(Boundary::YesNo(_)) => {
                let Some(Answer::YesNo(answer)) = answers.next() else {
                    bail!("unexpected yes/no at {label} after {labels:?}");
                };
                shell.resolve_pending_yes_no(answer)?;
            }
            Some(Boundary::FairRingToss) => {
                let Some(Answer::RingToss(won)) = answers.next() else {
                    bail!("unexpected ring toss at {label} after {labels:?}");
                };
                let step = run.steps.last().context("ring toss")?;
                assert_eq!(step.command, "special");
                let resume = run.next_cursor.as_ref().context("resume ring toss")?;
                assert_eq!(resume.source_script, step.source_script);
                assert_eq!(resume.command_index, step.command_index + 1);
                let script = &shell.session().state().script_runtime;
                assert_eq!(script.script_value.as_deref(), Some("0"));
                assert!(!script.text_window_open && script.active_menu.is_none());
                shell.set_script_runtime_accumulator(if won { "1" } else { "0" })?;
            }
            Some(Boundary::ActiveMenu(menu)) => {
                let step = run.steps.last().context("vertical menu")?;
                assert_eq!(step.command, "verticalmenu");
                if map == "MnBemidji" {
                    assert!(!earned(shell, "EVENT_MN_SURVEY_PROVEN")?);
                    assert!(!earned(shell, "EVENT_MN_HEADWATERS_REPORT")?);
                }
                match answers.next() {
                    Some(Answer::Menu(index, text)) => {
                        shell.select_vertical_menu_option(
                            menu,
                            &step.source_script,
                            step.command_index,
                            index,
                            text,
                        )?;
                    }
                    Some(Answer::Back) => {
                        // This is how the visible shell cancels a vertical menu.
                        shell.set_script_runtime_accumulator("0")?;
                        shell.close_active_menu()?;
                    }
                    _ => bail!("unexpected menu at {label} after {labels:?}"),
                }
            }
            None if run.ended => {
                shell.take_script_end_state()?;
            }
            other => bail!("unexpected {label} boundary {other:?}"),
        }
        let Some(next) = run.next_cursor else {
            ensure!(answers.next().is_none(), "unused answer at {label}");
            let script = &shell.session().state().script_runtime;
            ensure!(
                !script.text_window_open && script.active_menu.is_none(),
                "unfinished {label}"
            );
            return Ok(labels);
        };
        cursor = next;
    }
    bail!("{label} never reached its end")
}

#[path = "current/beacon.rs"]
mod beacon;
#[path = "current/calls.rs"]
mod calls;
#[path = "current/champion.rs"]
mod champion;
#[path = "current/gifts.rs"]
mod gifts;
#[path = "current/investigation.rs"]
mod investigation;
#[path = "current/polish.rs"]
mod polish;
