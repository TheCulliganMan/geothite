//! Bind the terrain and data exporters to the same installed map catalog.
//! A pack hash alone cannot identify overlays applied when the runtime opens it.

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, MapModule};
use crystal_core::map::WarpEvent;
use crystal_core::state::GameState;
use crystal_core::world::collision::{directional_warp_facing, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{WarpTrigger, warp_tile_position_checked};
use crystal_runtime::CrystalRuntime;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub(super) enum GateWarp {
    Other,
    ArrivalOnly,
    Exit {
        direction: &'static str,
        landing: TilePosition,
        walk_trigger: Option<usize>,
    },
}

// A numbered warp may be a floor anchor, a directional gate carpet, or
// a trail whose walk-over script owns the transition.
pub(super) fn guide_warp(
    data: &GameDataSet,
    room: &MapModule,
    warp: &WarpEvent,
) -> Result<GateWarp> {
    let target = warp.target_map_constant.as_str();
    let trail = match (room.id.as_str(), target) {
        ("MnMaraisCedarApproach", "MN_DEVILS_KETTLE") => {
            Some(("MnKettleTrailEntry", "MnDevilsKettle", "north"))
        }
        ("MnDevilsKettle", "MN_MARAIS_CEDAR_APPROACH") => {
            Some(("MnKettleTrailExit", "MnMaraisCedarApproach", "west"))
        }
        ("MnDevilsKettle", "MN_DEVILS_KETTLE")
        | ("MnMaraisCedarApproach", "MN_MARAIS_CEDAR_APPROACH") => {
            return Ok(GateWarp::ArrivalOnly);
        }
        ("MnGrandMaraisShoreGate", "MN_MARAIS_CEDAR_APPROACH")
        | ("MnMaraisCedarApproach", "MN_GRAND_MARAIS_SHORE_GATE")
        | ("MnLakeItasca" | "MnR14C00R00", "MN_ITASCA_GATEHOUSE")
        | ("MnItascaGatehouse" | "MnLakeItasca" | "MnR14C00R00", "MN_LAKE_ITASCA" | "MnR14C00R00") => None,
        _ => return Ok(GateWarp::Other),
    };
    if let Some((script, map, direction)) = trail {
        let trigger = room.events.coord_events.iter().position(|event| {
            event.x == warp.x && event.y == warp.y && event.script_name == script
                && event.scene_id == "-1"
        });
        let Some(index) = trigger else {
            return Ok(GateWarp::ArrivalOnly);
        };
        let command = room.script_map_commands.iter().find(|cmd| {
            cmd.source_script == script && cmd.command == "warp"
                && cmd.target_map.as_deref().is_some_and(|name| name == map || name == target)
        }).with_context(|| format!("missing trail warp in {script}"))?;
        let landing = TilePosition::new(
            i16::try_from(command.x.context("trail landing x")?)?,
            i16::try_from(command.y.context("trail landing y")?)?,
        );
        return Ok(GateWarp::Exit { direction, landing, walk_trigger: Some(index) });
    }
    let tile = warp_tile_position_checked(warp).context("gate warp tile")?;
    let map = data.overworld_map(&room.id)?;
    let tiles = data.tileset_collision(&room.attributes.tileset_name)?;
    let permission = sample_collision(&map, &tiles, tile).context("gate carpet")?.permission;
    let direction = match directional_warp_facing(permission) {
        Some(Direction::Left) => "west",
        Some(Direction::Right) => "east",
        _ => return Ok(GateWarp::ArrivalOnly),
    };
    let transition = data.resolve_warp_transition(&WarpTrigger {
        map_name: room.id.clone(),
        tile,
        permission,
        warp: warp.clone(),
    })?;
    let arrival = data.player_warp_arrival(&GameState::default(), &transition)?;
    Ok(GateWarp::Exit { direction, landing: arrival.tile, walk_trigger: None })
}

pub(super) fn fingerprint(runtime: &CrystalRuntime, manifest: &Value) -> Result<String> {
    let data = runtime.data();
    let mut hash = Sha256::new();
    hash.update(serde_json::to_vec(&data.global_scripts)?);
    // The map's trade command contains only an ID. Runtime overlays can
    // change the offer without changing that command or the external pack.
    hash.update(serde_json::to_vec(&data.npc_trades)?);
    for view in manifest["maps"].as_array().context("Guide views")? {
        for section in view["sections"].as_array().context("Guide sections")? {
            let name = section["map"].as_str().context("section map")?;
            let room = data.maps.get(name).with_context(|| format!("missing map {name}"))?;
            let active = data.overworld_map(name)?;
            ensure!(
                section["width"] == u32::from(active.width) * 2
                    && section["height"] == u32::from(active.height) * 2
                    && active.width == room.attributes.width
                    && active.height == room.attributes.height
                    && active.metatile_ids == room.blocks
                    && room.blocks.len() == usize::from(active.width) * usize::from(active.height),
                "Guide geometry disagrees with active map {name}"
            );
            let bank = &room.attributes.tileset_name;
            let tiles = data.tilesets.get(bank).with_context(|| format!("{name}: {bank}"))?;
            // MapModule includes local scripts, events, actors, warps and connections.
            // Hash only the effective records, never the original split map payloads.
            hash.update(serde_json::to_vec(&(&view["id"], section, room, &tiles.collision))?);
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}
