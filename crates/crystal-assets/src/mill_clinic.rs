//! Add an independent recovery destination at the mill without renumbering
//! the original city warps or changing the shared second-floor return script.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

const CITY: &str = "MnMinneapolis";
const FIRST: &str = "MnMinneapolisPokecenter1F";
const MILL: &str = "MnMinneapolisMillPokecenter1F";
const CONSTANT: &str = "MN_MINNEAPOLIS_MILL_POKECENTER_1F";

// Only the stock conversations are interchangeable. A custom script with
// extra actions (a gift, for example) must survive the clinic copy intact.
fn visits(label: &str, flags: &[&str]) -> BTreeMap<String, Value> {
    let mut scripts = BTreeMap::new();
    let mut checks = Vec::new();
    for (index, flag) in flags.iter().enumerate() {
        let visit = format!("{label}Visit{index}");
        checks.push(command("checkevent", &[flag]));
        checks.push(command("iftrue", &[&visit]));
        let text = format!("{visit}Text");
        scripts.insert(visit, json!([command("jumptextfaceplayer", &[&text])]));
    }
    checks.push(command("jumptextfaceplayer", &[&format!("{label}Text")]));
    scripts.insert(label.to_owned(), Value::Array(checks));
    scripts
}

fn mill_visitors(room: &mut MapModule) -> Result<()> {
    if room.blocks != [1, 2, 3, 64, 65, 5, 6, 7, 4, 12, 4, 66, 67, 68, 47, 18, 17, 39, 46, 47] {
        return Ok(());
    }
    let flags = ["EVENT_MN_TAPE_AIRED", "EVENT_MN_ICE_CAPTIVE_RESCUED"];
    let residents = [
        ("MN_MP_CLINIC_PATIENT", "MN_MP_MILLWRIGHT", &flags[..], "SPRITE_POKEFAN_M", (1, 5), "RIGHT"),
        ("MN_MP_CLINIC_VISITOR", "MN_MP_MILL_LOOKOUT", &flags[1..], "SPRITE_LASS", (7, 2), "UP"),
    ];
    let mut people = room
        .map_event_section_commands
        .iter_mut()
        .filter(|row| row.command == "object_event")
        .skip(1);
    let mut changes: BTreeMap<String, Value> =
        serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/mill_clinic.json")))?;
    let mut originals = BTreeMap::new();
    for (old, new, conditions, ..) in residents {
        originals.extend(visits(old, conditions));
        let branches = visits(new, conditions);
        for id in branches.keys() {
            ensure!(changes.contains_key(&format!("{id}Text")), "missing mill page for {id}");
        }
        changes.extend(branches);
    }
    if room.objects.len() != 3
        || originals.iter().any(|(id, program)| room.scripts.get(id) != Some(program))
        || residents.iter().enumerate().any(|(i, &(old, ..))| room.objects[i + 1].script != old)
    {
        return Ok(());
    }
    // Preserve slot numbers and object identifiers for existing saves.
    // The script, sprite and facing travel together in both representations.
    for (person, resident) in room.objects[1..].iter_mut().zip(residents) {
        let (old, new, _, sprite, (x, y), facing) = resident;
        let row = people.next().context("mill visitor event")?;
        ensure!(row.args.len() == 13 && row.args[11] == old, "mill visitor event order");
        person.x = x;
        person.y = y;
        person.sprite = sprite.into();
        person.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{facing}");
        person.script = new.into();
        row.args[0] = x.to_string();
        row.args[1] = y.to_string();
        row.args[2].clone_from(&person.sprite);
        row.args[3].clone_from(&person.spritemovedata);
        row.args[11].clone_from(&person.script);
    }
    // Labels in the split table are global. Never publish a mill line
    // under a downtown label, even for a conditional visit.
    for id in originals.keys() {
        room.scripts.remove(id);
        room.scripts.remove(&format!("{id}Text"));
    }
    room.scripts.extend(changes);
    room.script_runtime_commands = crate::parse_script_runtime_commands(MILL, &room.scripts)?;
    room.script_flag_commands = crate::parse_script_flag_commands(MILL, &room.scripts)?;
    room.script_control_commands = crate::parse_script_control_commands(MILL, &room.scripts)?;
    room.script_text_commands = crate::parse_script_text_commands(MILL, &room.scripts)?;
    room.script_text_bodies = crate::parse_script_text_bodies(MILL, &room.scripts)?;
    Ok(())
}

impl GameDataSet {
    pub(super) fn materialize_mill_clinic(&mut self) -> Result<()> {
        let (Some(city), Some(template)) = (self.maps.get(CITY), self.maps.get(FIRST)) else {
            return Ok(());
        };
        // Restrict the addition to the installed mill row and service room.
        // A custom entrance, warp list or clinic takes precedence.
        let address = 21 * 40 + 25;
        if self.maps.contains_key(MILL)
            || self.runtime_map_metadata.contains_key(CONSTANT)
            || city.attributes.tileset_name != "mn_minneapolis_city"
            || city.attributes.width != 40
            || city.blocks.get(address) != Some(&0x98)
            || city.events.warps.len() != 80
            || city.events.warps[0].target_map != "MN_MINNEAPOLIS_POKECENTER_1F"
            || city.events.warps[1].target_map != "MN_MINNEAPOLIS"
            || city.events.warps.iter().any(|w| w.x == 50 && matches!(w.y, 43 | 44))
            || template.events.warps.len() != 4
            || !template.events.warps[..3].iter().all(|w| w.target_map == "MN_MINNEAPOLIS")
            || template.attributes.tileset_name != "mn_clinic_minneapolispokecenter1f"
        {
            return Ok(());
        }
        let Some(door) = self.tilesets.get(&city.attributes.tileset_name)
            .and_then(|tiles| tiles.collision.get("d6"))
        else {
            return Ok(());
        };
        if door.as_slice() != ["WALL", "WALL", "DOOR", "WALL"] {
            return Ok(());
        }
        let Some(split) = city.map_event_section_commands.iter()
            .position(|c| c.command == "def_coord_events")
        else {
            return Ok(());
        };
        let first = template.attributes.map_constant.as_deref().context("clinic constant")?;
        let mut meta = self.runtime_map_metadata.get(first).context("clinic map ID")?.clone();
        meta.map_id = self.runtime_map_metadata.values()
            .filter(|item| item.group_id == meta.group_id)
            .map(|item| item.map_id)
            .max()
            .and_then(|last| last.checked_add(1))
            .context("Minneapolis map group full")?;
        meta.constant = CONSTANT.into();
        meta.name = MILL.into();
        let mut clinic = template.clone();
        clinic.id = MILL.into();
        mill_visitors(&mut clinic)?;
        clinic.attributes.map_constant = Some(CONSTANT.into());
        let events_label = format!("{MILL}_MapEvents");
        let scripts_label = format!("{MILL}_MapScripts");
        clinic.attributes.map_events_label = Some(events_label.clone());
        clinic.attributes.map_scripts_label = Some(scripts_label.clone());
        for exit in &mut clinic.events.warps[..3] {
            exit.target_warp_id = 82;
        }
        for row in clinic.map_event_section_commands.iter_mut()
            .filter(|r| r.command == "warp_event")
            .take(3)
        {
            let Some(target) = row.args.get_mut(3) else {
                return Ok(());
            };
            *target = "82".into();
        }
        let mut warps = city.events.warps[..2].to_vec();
        let mut rows = city.map_event_section_commands.iter()
            .filter(|row| row.command == "warp_event")
            .take(2)
            .cloned()
            .collect::<Vec<_>>();
        if rows.len() != 2 {
            return Ok(());
        }
        warps[0].target_map = CONSTANT.into();
        warps[0].target_map_constant = CONSTANT.into();
        warps[0].target_warp_id = 3;
        warps[1].target_warp_id = 82;
        for (i, (warp, row)) in warps.iter_mut().zip(&mut rows).enumerate() {
            warp.index = 81 + i as u16;
            warp.x = 50;
            warp.y = 43 + i as u16;
            row.args = vec![
                warp.x.to_string(),
                warp.y.to_string(),
                warp.target_map.clone(),
                warp.target_warp_id.to_string(),
            ];
        }
        let mut bytes = city.blocks.iter().copied().map(u8::try_from).collect::<Result<Vec<_>, _>>()?;
        bytes[address] = 0xd6;
        if let Some(label) = &city.attributes.blocks_label {
            self.map_blocks.insert(label.clone(), crate::encode_base64_bytes(&bytes));
        }
        if let Some(size) = self.map_dimensions.get(first).cloned() {
            self.map_dimensions.insert(CONSTANT.into(), size);
        }
        if let Some(landmark) = self.pokegear_landmarks.map_to_landmark.get(FIRST).cloned() {
            self.pokegear_landmarks.map_to_landmark.insert(MILL.into(), landmark);
        }
        let city = self.maps.get_mut(CITY).context("mill district")?;
        city.blocks[address] = 0xd6;
        city.events.warps.extend(warps);
        city.map_event_section_commands.splice(split..split, rows);
        for (i, row) in city.map_event_section_commands.iter_mut().enumerate() {
            row.command_index = i;
        }
        // Warp resolution reads the split event payload at the destination,
        // even when the overworld already has a cached module for that map.
        // Publish the new sidewalk address as well as the clinic entrance.
        let label = city.attributes.map_events_label.as_ref().context("city events")?;
        let rows = city.map_event_section_commands.iter().map(|row| {
            serde_json::json!({"command": row.command, "args": row.args})
        }).collect();
        self.map_scripts.insert(label.clone(), serde_json::Value::Array(rows));
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            MILL,
            &scripts_label,
            &events_label,
            &clinic,
        )?;
        self.runtime_map_metadata.insert(CONSTANT.into(), meta);
        self.map_attributes.insert(MILL.into(), clinic.attributes.clone());
        self.maps.insert(MILL.into(), clinic);
        Ok(())
    }
}
