//! Bind the terrain and data exporters to the same installed map catalog.
//! A pack hash alone cannot identify overlays applied when the runtime opens it.

use anyhow::{Context, Result, ensure};
use crystal_assets::{MapModule, northstar_friend};
use crystal_runtime::CrystalRuntime;
use serde_json::Value;
use sha2::{Digest, Sha256};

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
