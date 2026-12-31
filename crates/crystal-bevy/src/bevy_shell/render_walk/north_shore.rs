//! Disposable 3D walk from Duluth's north road through Route 11 to Grand Marais.
use super::*;

use crate::core::world::movement::{self, StepOptions, StepOutcome};
use std::collections::{HashSet, VecDeque};

/// Follow the six road exits with ordinary directional inputs. Replan from
/// actual positions because walking trainers can change which lane is open.
pub(crate) fn next(shell: &RuntimeGameShell) -> Result<Option<KeyCode>> {
    use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    let world = shell.session().overworld();
    let (x, y, exit) = match shell.current_map_name() {
        "MnDuluth" => (64, 0, Some(ArrowUp)),
        "MnR11C00R03" => (37, 0, Some(ArrowUp)),
        "MnR11C00R02" => (43, 0, Some(ArrowUp)),
        "MnR11C00R01" => (35, 0, Some(ArrowUp)),
        "MnR11C00R00" => (63, 12, Some(ArrowRight)),
        "MnR11C01R00" => (7, 11, Some(ArrowRight)),
        "MnGrandMarais" => (4, 9, None),
        map => anyhow::bail!("unexpected North Shore map {map}"),
    };
    let target = TilePosition::new(x, y);
    let start = world.player.tile;
    if start == target {
        return Ok(exit);
    }
    let occupied = world.occupied_tiles_checked()?;
    let mut pending = VecDeque::from([(start, None)]);
    let mut seen = HashSet::from([start]);
    let events = &shell.runtime().data().maps[shell.current_map_name()].events;
    while let Some((tile, first)) = pending.pop_front() {
        for (direction, key) in [
            (Direction::Up, ArrowUp),
            (Direction::Right, ArrowRight),
            (Direction::Left, ArrowLeft),
            (Direction::Down, ArrowDown),
        ] {
            let mut player = world.player;
            player.tile = tile;
            let outcome = movement::attempt_step_with_occupied_tiles(
                &mut player,
                direction,
                &world.map,
                &world.tileset,
                StepOptions {
                    force_step_after_turn: true,
                    ..Default::default()
                },
                &occupied,
            );
            if !matches!(outcome, StepOutcome::Moved { .. }) || !seen.insert(player.tile) {
                continue;
            }
            if events
                .warps
                .iter()
                .any(|warp| (warp.x as i16, warp.y as i16) == (player.tile.x, player.tile.y))
            {
                continue;
            }
            let input = first.or(Some(key));
            if player.tile == target {
                return Ok(input);
            }
            pending.push_back((player.tile, input));
        }
    }
    anyhow::bail!(
        "no open road from {start:?} to {target:?} in {}",
        shell.current_map_name()
    )
}

pub(crate) fn seed(shell: &mut RuntimeGameShell, runtime: &CrystalRuntime) -> Result<()> {
    let state = shell.session_mut().state_mut();
    state
        .flags
        .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)?;
    for (name, map) in &runtime.data().maps {
        if name.starts_with("MnR11C") || matches!(name.as_str(), "MnDuluth" | "MnGrandMarais") {
            for trainer in map.trainer_scripts.values() {
                state.flags.set_event_flag(&trainer.event_flag, true)?;
            }
        }
    }
    Ok(())
}
