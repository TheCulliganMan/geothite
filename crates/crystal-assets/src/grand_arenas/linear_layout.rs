use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use super::Plan;
use crate::runtime_script_authoring::refresh_event_section;
use crate::{GameDataSet, MapModule};

/// Relocate only the coordinate operands of the existing gate and warps.
/// The event indices, targets, script labels, flags, party and branch offsets
/// are unchanged, so older saves retain their league run identity.
pub(super) fn relocate(room: &mut MapModule, plan: &Plan) -> Result<()> {
    let Some(axis) = plan.axis else { return Ok(()) };
    for warp in &mut room.events.warps {
        ensure!(matches!(warp.x, 4 | 5), "old League warp lane {}", room.id);
        warp.x = axis + warp.x - 4;
    }
    if room.id == "MnLeagueHallOfFame" {
        ensure!(
            room.events.bg_events.len() == plan.backgrounds.len(),
            "Hall of Fame read stations"
        );
        for (event, &[x, y]) in room.events.bg_events.iter_mut().zip(&plan.backgrounds) {
            (event.x, event.y) = (x, y);
        }
        if let Some((key, x, y)) = &plan.secondary_actor {
            let actor = room.objects.iter_mut().find(|a| a.script == *key)
                .context("Hall family portrait actor")?;
            (actor.x, actor.y) = (*x, *y);
        }
    } else {
        let axis = axis.to_string();
        let y = if room.id == "MnLeagueChampion" { "0" } else { "2" };
        let mut changed = 0;
        for body in room.scripts.values_mut().filter_map(Value::as_array_mut) {
            for command in body {
                if command["command"] != "changeblock" { continue; }
                let args = command["args"].as_array_mut().context("League block operands")?;
                ensure!(args.len() == 3 && args[0] == "4" && args[1] == y,
                    "{} unexpected League block change", room.id);
                args[0] = json!(axis);
                changed += 1;
            }
        }
        ensure!(changed > 0, "League gate script missing {}", room.id);
        room.script_block_changes = crate::parse_script_block_changes(&room.id, &room.scripts)?;
    }
    refresh_event_section(room);
    Ok(())
}

/// The lobby registration uses a direct scripted warp to Room 1 rather than
/// an event index. Move that one existing command, retaining its command
/// index and all registration/voucher/blackout logic.
pub(super) fn registration_arrival(data: &mut GameDataSet, axis: u16) -> Result<()> {
    let lobby = data.maps.get_mut("MnLeagueLobby").context("League registrar")?;
    let mut changed = 0;
    for body in lobby.scripts.values_mut().filter_map(Value::as_array_mut) {
        for command in body {
            if command["command"] != "warpfacing" || command["args"][0] != "MN_LEAGUE_ROOM_1" {
                continue;
            }
            let args = command["args"].as_array_mut().context("registration warp operands")?;
            ensure!(args.len() == 4 && args[1] == "4" && args[2] == "16",
                "League registration arrival preimage");
            args[1] = json!((axis + 1).to_string());
            changed += 1;
        }
    }
    ensure!(changed == 1, "League registration warp missing or ambiguous");
    let names = data.runtime_map_metadata.values()
        .map(|m| (m.constant.clone(), m.name.clone())).collect();
    lobby.script_map_commands = crate::parse_script_map_commands(&lobby.id, &lobby.scripts, &names)?;
    let attributes = &lobby.attributes;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts, &mut data.npcs, &lobby.id,
        attributes.map_scripts_label.as_deref().context("League lobby scripts")?,
        attributes.map_events_label.as_deref().context("League lobby events")?,
        lobby,
    )?;
    Ok(())
}
