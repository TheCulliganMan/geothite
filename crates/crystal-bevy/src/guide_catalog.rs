//! Bind the terrain and data exporters to the same installed map catalog.
//! A pack hash alone cannot identify overlays applied when the runtime opens it.

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, MapModule, northstar_friend};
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
    use crystal_assets::superior_ice_cave as superior;
    if (room.id == superior::EXTERIOR && target == "MN_SUPERIOR_ICE_CAVE_1F")
        || matches!(room.id.as_str(), superior::ONE | superior::TWO) {
        let passive = match room.id.as_str() {
            superior::EXTERIOR => (warp.x,warp.y) == superior::LANDING,
            superior::ONE => warp.index == 2 || warp.index == 4,
            superior::TWO => warp.index == 2,
            _ => false,
        };
        if passive { return Ok(GateWarp::ArrivalOnly); }
        let other = data.maps.values().find(|m| m.attributes.map_constant.as_deref() == Some(target)).context("Superior cave destination")?;
        let landing = warp_tile_position_checked(warp_landing(other, warp)?).context("Superior cave landing")?;
        return Ok(GateWarp::Exit {direction:"gate",landing,walk_trigger:None});
    }
    // The ladder and its adjacent landing both point across the same doorway.
    // Use the reverse destination index even while a hatch is covered.
    if matches!(
        room.id.as_str(),
        "MnDepotSorting" | "MnDepotExchange" | "MnDepotVault"
            | "MnDepotYard" | "MnDepotRings" | "MnDepotUplink"
            | "MnIceLineRoom" | "MnIceStudio" | "MnIceTransmitter"
            | "MnBoundaryLanding" | "MnBoundaryReservoir" | "MnBoundaryCrossing"
    ) || matches!(
        (room.id.as_str(), target),
        ("MnStPaulUnionDepot", "MN_DEPOT_SORTING")
            | ("MnBoundaryWatersSurveyShelter", "MN_BOUNDARY_LANDING")
            | ("MnBoundaryIntake", "MN_BOUNDARY_LANDING")
    )
    {
        let other = data.maps.get(&warp.target_map).or_else(|| {
            data.maps.values().find(|m| m.attributes.map_constant.as_deref() == Some(target))
        }).context("ladder destination")?;
        let source = room.attributes.map_constant.as_deref().context("ladder room ID")?;
        for back in &other.events.warps {
            if back.target_map_constant == source && warp_landing(room, back)? == warp {
                return Ok(GateWarp::ArrivalOnly);
            }
        }
        let landing = warp_tile_position_checked(warp_landing(other, warp)?)
            .context("ladder landing")?;
        return Ok(GateWarp::Exit { direction: "gate", landing, walk_trigger: None });
    }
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

fn warp_landing<'a>(room: &'a MapModule, warp: &WarpEvent) -> Result<&'a WarpEvent> {
    let index = usize::try_from(warp.target_warp_id)?
        .checked_sub(1)
        .context("one-based ladder warp index")?;
    room.events.warps.get(index).context("missing ladder landing")
}

pub(super) fn josie_team_prefix(script: &str) -> Option<String> {
    northstar_friend::STOPS
        .iter()
        .skip(2)
        .find(|stop| stop.actor == script)
        .map(|stop| format!("MN_JOSIE_{}_", stop.name.to_ascii_uppercase()))
}

// The invitation and battle may be different scripts. Keep the first visit
// ahead of title defenses, including Halden's separate first-time party.
fn story_battles(room: &str, script: &str) -> &'static [&'static str] {
    match (room, script) {
        ("MnWinonaFieldStation", "MN_NSE_REED") => &["MN_REED_WINONA"],
        ("MnRochesterPokecenter1F", "MN_ARC_RC_REED") => &["MN_REED_ROCHESTER"],
        ("MnStPaulUnionDepot", "MN_ARC_SP_REED") => &["MN_REED_STPAUL"],
        ("MnBoundaryIntake", "MN_ARC_INTAKE_REED") => &["MN_REED_BOUNDARY"],
        ("MnRyansHouse", "MN_RYAN") => &["MN_RYAN_FINAL"],
        ("MnRyansHouse", "MN_SMALL_INTERIOR_RYAN_CABIN_GUEST") => &["MN_ADENA_FINAL"],
        ("MnRochesterGym", "MnRochesterGymLeader") => &["MN_GYM_1", "MN_GYM_1_REMATCH"],
        ("MnMankatoGym", "MnMankatoGymLeader") => &["MN_GYM_2", "MN_GYM_2_REMATCH"],
        ("MnMinneapolisGym", "MnMinneapolisGymLeader") => &["MN_GYM_3", "MN_GYM_3_REMATCH"],
        ("MnStPaulGym", "MnStPaulGymLeader") => {
            &["MN_GYM_4", "MN_GYM_4_WORKSHOP", "MN_GYM_4_REMATCH"]
        }
        ("MnStCloudGym", "MnStCloudGymLeader") => &["MN_GYM_5", "MN_GYM_5_REMATCH"],
        ("MnBrainerdGym", "MnBrainerdGymLeader") => &["MN_GYM_6", "MN_GYM_6_REMATCH"],
        ("MnBemidjiGym", "MnBemidjiGymLeader") => &["MN_GYM_7", "MN_GYM_7_REMATCH"],
        ("MnDuluthGym", "MnDuluthGymLeader") => &["MN_GYM_8", "MN_GYM_8_REMATCH"],
        ("MnLeagueRoom1", "MnLeagueRoom1Challenge") => &["MN_LEAGUE_1", "MN_LEAGUE_1_REMATCH"],
        ("MnLeagueRoom2", "MnLeagueRoom2Challenge") => &["MN_LEAGUE_2", "MN_LEAGUE_2_REMATCH"],
        ("MnLeagueRoom3", "MnLeagueRoom3Challenge") => &["MN_LEAGUE_3", "MN_LEAGUE_3_REMATCH"],
        ("MnLeagueRoom4", "MnLeagueRoom4Challenge") => &["MN_HALDEN_FIRST", "MN_LEAGUE_4"],
        ("MnLeagueChampion", "MnLeagueChampionChallenge") => &["MN_CHAMPION", "MN_CHAMPION_REMATCH"],
        _ => &[],
    }
}

/// Match the actor to installed requests. No battle is inferred from a class.
pub(super) fn trainer_ids<'a>(room: &'a MapModule, script: &str) -> Vec<&'a str> {
    let prefix = josie_team_prefix(script);
    let story = story_battles(&room.id, script);
    let mut ids = room
        .trainer_scripts
        .get(script)
        .into_iter()
        .chain(
            room.scripted_trainer_battles
                .iter()
                .filter(|battle| {
                    let id = battle.request.trainer_id.as_str();
                    battle.source_script == script
                        || prefix.as_ref().is_some_and(|p| id.starts_with(p))
                        || story.contains(&id)
                })
                .map(|battle| &battle.request),
        )
        .map(|request| request.trainer_id.as_str())
        .collect::<Vec<_>>();
    if let Some(first) = story.first() {
        ids.sort_by_key(|id| id != first);
    }
    ids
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
