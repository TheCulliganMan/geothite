//! Banded agates on the North Shore hide ordinary wild Agatot. A background
//! read keeps each pebble walkable and only starts a battle on inspection.

use anyhow::Result;
use crystal_core::map::BackgroundEvent;
use crystal_core::northstar::agatot::STONES;

use crate::runtime_script_authoring::{command, put, refresh_event_section};
use crate::{GameDataSet, MapModule};

const SPECIES: &str = "AGATOT";

fn available(room: &MapModule, x: u16, y: u16) -> bool {
    // Black Beach opens during the Arrowhead pass. Earlier shore layouts
    // and independently edited plots must keep their own interaction.
    let block = if room.id == "MnR11C00R00" { 0x02 } else { 0x01 };
    let index = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    room.attributes.tileset_name == "mn_north_shore"
        && (room.attributes.width, room.attributes.height) == (32, 24)
        && room.blocks.get(index) == Some(&block)
        && !room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        && !room.events.coord_events.iter().any(|e| (e.x, e.y) == (x, y))
        && !room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        && !room.objects.iter().any(|o| (o.x, o.y) == (x, y))
}

impl GameDataSet {
    /// Install one native wild encounter per unclaimed Route 11 stone.
    /// Run after the beach and other regional events so their IDs stay fixed.
    ///
    /// # Errors
    /// Returns an error if the updated event section or scripts cannot be compiled.
    pub fn materialize_route11_agatot(&mut self) -> Result<()> {
        if !self.pokemon.contains_key(SPECIES) {
            return Ok(());
        }
        let constants = &self.story_event_script_constants;
        let mut last = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(name, _)| name.starts_with("EVENT_"))
            .filter_map(|(_, value)| u16::try_from(*value).ok())
            .max()
            .unwrap_or(0);
        for &(name, x, y) in STONES {
            let Some(room) = self.maps.get(name).filter(|m| available(m, x, y)) else {
                continue;
            };
            let (Some(scripts), Some(events)) = (
                room.attributes.map_scripts_label.as_deref(),
                room.attributes.map_events_label.as_deref(),
            ) else {
                continue;
            };
            let address = format!("{}_{x}_{y}", name.trim_start_matches("Mn"));
            let label = format!("MN_AGATOT_{address}");
            let done = format!("{label}_END");
            let flag = format!("EVENT_{label}");
            if self.saved_event_flag_exists(&flag)
                || [&label, &done].iter().any(|key| {
                    self.map_scripts.contains_key(*key) || room.scripts.contains_key(*key)
                })
            {
                continue;
            }
            // Match the local Agatot slot where present, otherwise a common
            // resident of that stretch of trail. The route starts at level 38.
            let level = self
                .wild_encounters
                .get(name)
                .and_then(|table| table.grass.as_ref())
                .and_then(|grass| {
                    grass.day.iter().find(|slot| slot.species == SPECIES).or_else(|| grass.day.first())
                })
                .map_or(38, |slot| slot.level);
            let mut revised = room.clone();
            let mut rows = vec![
                command("loadwildmon", &[SPECIES, &level.to_string()]),
                command("startbattle", &[]),
                command("reloadmapafterbattle", &[]),
            ];
            // Native completion sets the accumulator to zero on victory or
            // capture, two on escape. A loss takes the whiteout path instead.
            // Never borrow a flag if a custom pack used the full ID space.
            if let Some(id) = last.checked_add(1) {
                last = id;
                self.story_event_script_constants.global.insert(flag.clone(), i64::from(id));
                rows.insert(0, command("iftrue", &[&done]));
                rows.insert(0, command("checkevent", &[&flag]));
                rows.push(command("ifequal", &["2", &done]));
                rows.push(command("setevent", &[&flag]));
                put(&mut revised, &done, vec![command("end", &[])])?;
            }
            rows.push(command("end", &[]));
            put(&mut revised, &label, rows)?;
            revised.events.bg_events.push(BackgroundEvent {
                x,
                y,
                event_type: "BGEVENT_READ".into(),
                script: label,
            });
            refresh_event_section(&mut revised);
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                name,
                scripts,
                events,
                &revised,
            )?;
            self.maps.remove(name);
            let mut compiled = self.assemble_map_module_from_compiled_payloads(name)?;
            compiled.blocks = revised.blocks;
            compiled.attributes = revised.attributes;
            self.maps.insert(name.into(), compiled);
        }
        Ok(())
    }
}
