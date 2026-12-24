//! The International Falls ranger counts a crossing from Rainy River.
//! Public travel and the original far-camp and reward checks stay independent.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::map::MapScriptSectionCommand;
use serde_json::json;

use crate::GameDataSet;
use crate::trainer_rematches::command;

const WEST: &str = "MnR20C00R00";
const RIVER: &str = "MnRainyRiverIcefields";
const CAMP: &str = "MnBoundaryWaters";
const STARTED: &str = "EVENT_MN_FALLS_VOYAGEURS_STARTED";
const ARRIVAL: &str = "MnFallsVoyageursArrival";
const NEW_MAP: &str = "MAPCALLBACK_NEWMAP";

impl GameDataSet {
    /// Record an eastbound departure on the two Rainy River connection lanes.
    /// Preserve earned arrivals and prizes, including those in earlier saves.
    ///
    /// Returns an error if the native event table is full or a callback
    /// cannot be compiled. Unrelated maps and custom arrival scripts are left alone.
    pub fn materialize_voyageurs_start(&mut self) -> Result<()> {
        let (Some(west), Some(river), Some(camp)) = (
            self.maps.get(WEST),
            self.maps.get(RIVER),
            self.maps.get(CAMP),
        ) else {
            return Ok(());
        };
        let Some(arrival) = camp
            .map_script_section_commands
            .iter()
            .position(|row| row.command == "callback" && row.args.as_slice() == [NEW_MAP, ARRIVAL])
        else {
            return Ok(());
        };
        let connected = west
            .attributes
            .connections
            .iter()
            .any(|c| c.direction == "west" && c.target_map == river.id && c.offset == 0);
        if !connected
            || !camp.scripts.contains_key(ARRIVAL)
            || !camp.scripts.contains_key("MnFallsArrivalEnd")
            || self.saved_event_flag_exists(STARTED)
            || self.saved_story_event_constant_declares_flag(STARTED)
        {
            return Ok(());
        }
        let start = "MnVoyageursStart";
        let lane = "MnVoyageursStartLane";
        let end = "MnVoyageursStartEnd";
        let back = "MnVoyageursReturn";
        let finish = "MnVoyageursFinish";
        let added = [start, lane, end, back, finish];
        if added
            .iter()
            .any(|&label| self.map_scripts.contains_key(label))
        {
            return Ok(());
        }
        let constants = &mut self.story_event_script_constants;
        let next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(name, _)| name.starts_with("EVENT_"))
            .filter_map(|(_, value)| u16::try_from(*value).ok())
            .max()
            .and_then(|value| value.checked_add(1))
            .context("no free Voyageurs event after the installed events")?;
        constants.global.insert(STARTED.to_owned(), i64::from(next));

        // Crossing the cave, taking the southern paths or loading a save
        // within Voyageurs must not reset a departure already in progress.
        let departure = BTreeMap::from([
            (
                start.into(),
                json!([
                    command("readvar", &["VAR_XCOORD"]),
                    command("ifnotequal", &["0", end]),
                    command("readvar", &["VAR_YCOORD"]),
                    command("ifequal", &["44", lane]),
                    command("ifnotequal", &["45", end]),
                    command("sjump", &[lane]),
                ]),
            ),
            (
                lane.into(),
                json!([
                    command("readvar", &["VAR_FACING"]),
                    command("ifnotequal", &["RIGHT", end]),
                    command("checkevent", &["EVENT_MN_BORDER_REPORT"]),
                    command("iffalse", &[end]),
                    command("checkevent", &["EVENT_MN_FALLS_VOYAGEURS_ARRIVAL"]),
                    command("iftrue", &[end]),
                    command("setevent", &[STARTED]),
                    command("endcallback", &[]),
                ]),
            ),
            (end.into(), json!([command("endcallback", &[])])),
        ]);
        let retreat = BTreeMap::from([(
            back.into(),
            json!([
                command("clearevent", &[STARTED]),
                command("endcallback", &[])
            ]),
        )]);
        // Consume the attempt on *any* camp entry. A flight or a different
        // road cannot leave credit pending for a later step across the edge.
        let crossing = BTreeMap::from([(
            finish.into(),
            json!([
                command("checkevent", &[STARTED]),
                command("iffalse", &["MnFallsArrivalEnd"]),
                command("clearevent", &[STARTED]),
                command("sjump", &[ARRIVAL]),
            ]),
        )]);
        for (map, label, programs) in [
            (WEST, start, departure),
            (RIVER, back, retreat),
            (CAMP, finish, crossing),
        ] {
            let room = self.maps.get_mut(map).context("Voyageurs crossing")?;
            let rows = &mut room.map_script_section_commands;
            if map == CAMP {
                rows[arrival].args[1] = label.into();
            } else {
                rows.push(MapScriptSectionCommand {
                    command: "callback".into(),
                    args: vec![NEW_MAP.into(), label.into()],
                    command_index: rows.len(),
                });
            }
            room.script_flag_commands
                .extend(crate::parse_script_flag_commands(map, &programs)?);
            room.script_variable_commands
                .extend(crate::parse_script_variable_commands(map, &programs)?);
            room.scripts.extend(programs);
            // Resolve the finish jumps against the original arrival program.
            // Keep existing commands and their saved indices untouched.
            room.script_control_commands.extend(
                crate::parse_script_control_commands(map, &room.scripts)?
                    .into_iter()
                    .filter(|cmd| added.contains(&cmd.source_script.as_str())),
            );
            let attributes = &room.attributes;
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                map,
                attributes
                    .map_scripts_label
                    .as_deref()
                    .context("crossing scripts")?,
                attributes
                    .map_events_label
                    .as_deref()
                    .context("crossing events")?,
                room,
            )?;
        }
        Ok(())
    }
}
