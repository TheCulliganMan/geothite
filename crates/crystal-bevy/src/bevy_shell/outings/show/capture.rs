//! Opt-in native screenshots of a fresh Fair fixture only. Use ordinary
//! interaction, movement and menu inputs. Never write a save or seed results.
use super::{BevyRuntimeShell, FIELD, Phase, Show};
use crate::bevy_shell::{Direction, execute_current_overworld_interaction_script};
use anyhow::{Context, Result, ensure};
use crystal_core::input::GameButton;
use crystal_core::state::OverworldMemory;

pub(in crate::bevy_shell) fn frame(shell: &mut BevyRuntimeShell, request: &str) -> Result<()> {
    ensure!(
        matches!(
            request,
            "entry"
                | "lineup"
                | "care"
                | "walk"
                | "moves"
                | "signature"
                | "rival"
                | "cards"
                | "award"
                | "rosette"
                | "finals"
                | "cabinet"
                | "gallery"
        ),
        "unknown Fair screenshot phase {request}"
    );
    ensure!(
        shell.shell.current_map_name() == FIELD,
        "show screenshots require the Fair"
    );
    {
        let (state, world) = shell.shell.session_mut().state_and_overworld_mut();
        world.set_player_facing(Direction::Up);
        state.overworld = OverworldMemory::from_snapshot(&world.snapshot());
    }
    execute_current_overworld_interaction_script(shell)?;
    let mut route = String::new();
    for _ in 0..2400 {
        let game = shell
            .show
            .as_ref()
            .context("face the ring judge from the tile immediately south")?;
        if let Some(key) = next(game, request) {
            route.push(match key {
                GameButton::Up => 'U',
                GameButton::Left => 'L',
                GameButton::Down => 'D',
                GameButton::Right => 'R',
                GameButton::Select => 'F',
                _ => 'A',
            });
            super::press(shell, key)?;
        } else {
            let state = shell.shell.session().state();
            println!(
                "Fair screenshot {request} from {} at {:?} via {}. Inputs {route}. Cards {:?}. Display {:?}. In-memory ledger {:?}",
                game.origin.map_name,
                game.origin.player_tile,
                game.origin.script,
                game.entrants.each_ref().map(|e| (&e.species, e.marks)),
                game.view(state, false).0.labels,
                state.northstar.show
            );
            return Ok(());
        }
    }
    anyhow::bail!("unreached State Fair screenshot {request} after {route}")
}

fn next(g: &Show, request: &str) -> Option<GameButton> {
    use GameButton::{A, Down, Left, Right, Select, Up};
    use Phase::*;
    let pick = |i| if g.cursor == i { A } else { Down };
    Some(match g.phase {
        Desk if request == "entry" => return None,
        Lineup if request == "lineup" => return None,
        Care if request == "care" && g.care.len() == 1 => return None,
        Care => pick(g.wanted().into_iter().find(|i| !g.care.contains(i))?),
        Walk => {
            let w = &g.course;
            if request == "walk" && w.index == 4 {
                return None;
            }
            let (x, y) = w.trainer;
            let (a, b) = w.target();
            if w.mood != 0 {
                A
            } else if (x, y) == (a, b) {
                if w.index == 5 || (g.rank >= 2 && matches!(w.index, 2 | 7)) {
                    Select
                } else {
                    A
                }
            } else if x != a && !(y == 0 && (x + (a - x).signum()).abs() == 2) {
                if x < a { Right } else { Left }
            } else if y < b {
                Down
            } else {
                Up
            }
        }
        Choose if request == "moves" && g.round == 1 && g.cursor == g.entrants[0].moves.len() => {
            return None;
        }
        Choose if matches!(request, "rosette" | "finals" | "cabinet" | "gallery") && g.rank > 0 => {
            // Choose only from the same published point and focus previews.
            let player = &g.entrants[0];
            let best = (0..player.count())
                .filter_map(|i| {
                    let p = player.preview(i, g.turn(g.beat));
                    p.locked.is_none().then_some((
                        p.points,
                        if g.round < 4 { p.focus } else { 0 },
                        i,
                    ))
                })
                .max()?;
            pick(best.2)
        }
        Choose => pick(g.entrants[0].moves.len() + [2, 0, 1, 4, 5][g.round]),
        Act if request == "rival" && g.current() != 0 => return None,
        Act if request == "signature" && g.current() == 0 && g.round == 3 => return None,
        Standings if request == "cards" && g.round == 4 => return None,
        Standings if request == "finals" && g.round == 4 && g.rank == 4 && g.podium()[0] == 0 => {
            return None;
        }
        Award
            if request == "award"
                || (request == "rosette" && g.rank == 4 && g.podium()[0] == 0) =>
        {
            return None;
        }
        Desk if request == "cabinet" && g.rank == 4 && g.round == 4 && g.podium()[0] == 0 => {
            pick(2)
        }
        Cabinet if request == "cabinet" => return None,
        Desk if request == "gallery" && g.rank == 4 && g.round == 4 && g.podium()[0] == 0 => {
            pick(3)
        }
        Gallery if request == "gallery" => return None,
        Award => return Some(A),
        _ => A,
    })
}
