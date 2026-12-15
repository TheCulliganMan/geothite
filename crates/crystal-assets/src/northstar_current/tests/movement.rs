//! Exercise only the published movement and object commands of each scene.
//! Battle outcomes and dialogue are deliberately outside these fixtures.

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::systems::script_objects::{
    parse_script_direction, script_movement_step_runtime_stride,
};
use crystal_core::world::collision::Terrain;
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::{OverworldSession, object_tile_position_checked};

use super::{RESTORED, current, enter, terrain, visible};
use crate::GameDataSet;

const STATION: &str = "MnWinonaFieldStation";
const MINE: &str = "MnIronDrillCore";
const INTAKE: &str = "MnBoundaryIntake";
const STATION_REED: &str = "MN_NSE_REED";
const REED: &str = "MN_ARC_INTAKE_REED";
const FINN: &str = "MN_ARC_INTAKE_FINN";
const IVY: &str = "MN_ARC_INTAKE_IVY";
const KETTLURK: &str = "MN_ARC_KETTLURK";

fn check_step(session: &OverworldSession, id: &str, tile: TilePosition) -> Result<()> {
    let surface = terrain(session, tile)?;
    if id == KETTLURK && tile.y == 13 && tile.x >= 20 {
        assert_eq!(surface, Terrain::Water, "outflow at {tile:?}");
    } else {
        assert_eq!(surface, Terrain::Land, "{id} at {tile:?}");
    }
    if id != "PLAYER" {
        assert_ne!(tile, session.player.tile, "{id} crosses the player");
    }
    for (index, object) in session.objects.iter().enumerate() {
        if object.object_identifier.as_deref() != Some(id) && session.is_object_visible(object) {
            assert_ne!(
                tile,
                session.object_runtime_tile_checked(index, object)?,
                "{id} crosses {:?}",
                object.object_identifier
            );
        }
    }
    Ok(())
}

fn motion(
    data: &GameDataSet,
    state: &mut GameState,
    session: &mut OverworldSession,
    scene: &str,
) -> Result<()> {
    let map = session.map.name.clone();
    let room = &data.maps[&map];
    for (index, op) in room.scripts[scene]
        .as_array()
        .context("scene")?
        .iter()
        .enumerate()
    {
        match op["command"].as_str().context("operation")? {
            "appear" | "disappear" | "writeobjectxy" => {
                let actor = op["args"][0].as_str().context("visitor")?;
                if op["command"] == "disappear" && matches!(actor, STATION_REED | REED) {
                    let exit = if map == STATION {
                        TilePosition::new(4, 10)
                    } else {
                        TilePosition::new(5, 18)
                    };
                    assert_eq!(session.object_runtime_tile_by_id(actor)?, exit);
                    assert!(
                        room.events
                            .warps
                            .iter()
                            .any(|warp| i16::try_from(warp.x) == Ok(exit.x)
                                && i16::try_from(warp.y) == Ok(exit.y)),
                        "Reed needs an exit at {exit:?}"
                    );
                }
                data.apply_script_object_mutation_in_session(state, session, &map, scene, index)?;
            }
            "moveobject" => anyhow::bail!("unexpected teleport in {scene}"),
            "changeblock" => {
                data.apply_script_block_change_in_session(state, session, &map, scene, index)?;
            }
            "setevent" => {
                data.apply_script_flag_mutation_in_session(state, session, &map, scene, index)?;
            }
            "startbattle" => {
                assert_eq!(
                    session.object_runtime_tile_by_id(STATION_REED)?,
                    TilePosition::new(4, 3)
                );
            }
            "applymovement" => {
                let path =
                    data.apply_script_movement_in_session(state, session, &map, scene, index)?;
                assert!(
                    path.steps_applied > 0,
                    "unloaded actor for {}",
                    path.movement
                );
                let mut at = path.previous_tile;
                for step in &path.executed_steps {
                    let Some(stride) = script_movement_step_runtime_stride(&step.command) else {
                        continue;
                    };
                    let direction =
                        parse_script_direction(step.direction.as_deref().context("direction")?)?;
                    for _ in 0..stride {
                        at = at.moved(direction);
                    }
                    check_step(session, &path.object_id, at)?;
                }
                assert_eq!(at, path.tile, "{}", path.movement);
                if path.movement == "MnVerdigrimRetreat" {
                    assert_eq!(path.previous_tile, TilePosition::new(23, 11));
                    assert_eq!(path.tile, TilePosition::new(25, 6));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn reed_uses_the_field_station_door_and_finn_climbs_to_the_crew() -> Result<()> {
    let pack = current()?;
    let data = pack.data();
    let (mut state, mut lab) = enter(data, STATION, [4, 2], &[])?;
    assert_eq!(
        lab.object_runtime_tile_by_id(STATION_REED)?,
        TilePosition::new(4, 9)
    );
    motion(data, &mut state, &mut lab, "MnNSEReedEncounter")?;
    assert!(!visible(&lab, STATION_REED)?);
    assert!(!visible(&lab, "MN_NSE_EGG_CASE")?);
    assert_eq!(
        lab.object_runtime_tile_by_id("MN_W_TAMARACK")?,
        TilePosition::new(5, 2)
    );
    // The motor approach brings the player to the square above Finn.
    let (mut state, mut mine) = enter(
        data,
        MINE,
        [17, 8],
        &[
            "EVENT_MN_DRILL_FEED_ISOLATED",
            "EVENT_MN_REED_MINE_DEFEATED",
            "EVENT_MN_DRILL_TEST_WITNESSED",
        ],
    )?;
    assert_eq!(
        mine.object_runtime_tile_by_id("MN_NDRILL_FINN")?,
        TilePosition::new(17, 11)
    );
    motion(data, &mut state, &mut mine, "MnNDrillStop")?;
    assert!(visible(&mine, "MN_NDRILL_FINN")?);
    assert_eq!(
        mine.object_runtime_tile_by_id("MN_NDRILL_FINN")?,
        TilePosition::new(17, 9)
    );
    Ok(())
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn crew_crosses_after_the_gate_opens_and_finn_departs_only_on_reentry() -> Result<()> {
    let pack = current()?;
    let data = pack.data();
    let (mut state, mut intake) = enter(
        data,
        INTAKE,
        [13, 12],
        &[
            "EVENT_MN_ARC_LINK_SENT",
            "EVENT_MN_REED_BOUNDARY_DEFEATED",
            "EVENT_MN_VERDIGRIM_FOREMAN_FLED",
            "EVENT_MN_VERDIGRIM_EXPOSED",
            "EVENT_MN_VERDIGRIM_PINNED",
            "EVENT_MN_VERDIGRIM_GREEN_WATER",
            "EVENT_MN_VERDIGRIM_COUNTER_CURRENT",
            "EVENT_MN_VERDIGRIM_DRILL_STOPPED",
            "EVENT_MN_VERDIGRIM_OUTLET_CLOSED",
        ],
    )?;
    assert_eq!(
        intake.object_runtime_tile_by_id("MN_VERDIGRIM_INTAKE")?,
        TilePosition::new(23, 11)
    );
    motion(data, &mut state, &mut intake, "MnVerdigrimBypass")?;
    assert!(state.flags.is_event_flag_set(RESTORED)?);
    assert_eq!(intake.player.tile, TilePosition::new(13, 15));
    // Moving off camera drops the live tile. Check the event's home tile
    // as well so a new allocation cannot put the crew back at the controls.
    for (id, x, y) in [("MN_VERDIGRIM_INTAKE", 25, 6), (IVY, 9, 15), (FINN, 11, 15)] {
        let actor = intake
            .objects
            .iter()
            .find(|object| object.object_identifier.as_deref() == Some(id))
            .context("intake actor")?;
        let landing = TilePosition::new(x, y);
        assert_eq!(intake.object_runtime_tile_by_id(id)?, landing, "{id}");
        assert_eq!(object_tile_position_checked(actor), Some(landing), "{id}");
    }
    for setup in ["MAPSETUP_SUBMENU", "MAPSETUP_CONTINUE", "MAPSETUP_WARP"] {
        assert!(visible(&intake, FINN)?);
        assert_eq!(
            intake.object_runtime_tile_by_id(FINN)?,
            TilePosition::new(11, 15)
        );
        data.apply_map_setup_callbacks(&mut state, &mut intake, INTAKE, setup)?;
        assert!(visible(&intake, IVY)?);
        assert_eq!(
            intake.object_runtime_tile_by_id(IVY)?,
            TilePosition::new(9, 15)
        );
        assert!(!visible(&intake, REED)?);
        assert!(!visible(&intake, KETTLURK)?);
    }
    assert!(!visible(&intake, FINN)?);
    Ok(())
}
