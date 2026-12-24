//! The pirate transmitter below Union Depot. Keep the existing depot warps,
//! map IDs and event values stable so an in-progress journey can return.
mod art;
mod crew;
mod scripts;

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::GameDataSet;
use crate::minnesota_talk::street_homes::{resident, warp};
use crate::trainer_rematches::command as op;

const DEPOT: &str = "MnStPaulUnionDepot";
const UNION: &str = "MN_ST_PAUL_UNION_DEPOT";
const TOWN: &str = "MnStPaul";
const LAKE: &str = "MnBrainerd";
const GYM: &str = "MnBrainerdGym";
pub(crate) const LINE: &str = "MnIceLineRoom";
const STUDIO: &str = "MnIceStudio";
const TOWER: &str = "MnIceTransmitter";
const LINE_ID: &str = "MN_ICE_LINE_ROOM";
const STUDIO_ID: &str = "MN_ICE_STUDIO";
const TOWER_ID: &str = "MN_ICE_TRANSMITTER";
const ALERT: &str = "EVENT_MN_RADIO_ICE_ALERT";
const GUARD: &str = "EVENT_MN_RADIO_ICE_GUARD";
const TECH: &str = "EVENT_MN_RADIO_ICE_TECH";
const FIRST: &str = "EVENT_MN_RADIO_ICE_FIRST";
const SECOND: &str = "EVENT_MN_RADIO_ICE_SECOND";
const TUNED: &str = "EVENT_MN_RADIO_ICE_TUNED";
const FEED: &str = "EVENT_MN_RADIO_ICE_FEED";
const BELL: &str = "EVENT_MN_RADIO_ICE_BELL";
pub(crate) const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";

impl GameDataSet {
    /// Install the St. Paul chapter on the Basin edition. The original maps
    /// are updated through their split tables before rebuilding their indexes.
    ///
    /// Returns an error on occupied IDs, malformed scripts or missing artwork.
    pub fn materialize_ice_broadcast(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        if self.maps.contains_key(LINE) {
            return Ok(());
        }
        let depot = self.maps.get(DEPOT).context("Union Depot")?;
        ensure!(
            depot.attributes.tileset_name == "train_station" && depot.events.warps.len() == 5,
            "unexpected Union Depot layout"
        );
        let constants = &mut self.story_event_script_constants;
        let last = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .filter_map(|(_, v)| u16::try_from(*v).ok())
            .max()
            .context("regional events")?;
        for (index, key) in [ALERT, GUARD, TECH, FIRST, SECOND, TUNED, FEED, BELL, CLEAR]
            .into_iter()
            .enumerate()
        {
            let id = last
                .checked_add(u16::try_from(index + 1)?)
                .context("radio event capacity")?;
            ensure!(
                constants.global.insert(key.into(), i64::from(id)).is_none(),
                "occupied {key}"
            );
        }
        // Preserve the current talk, trade and service overlays, including
        // the optional pier photo and rail passengers, before adding events.
        for id in [LAKE, GYM, TOWN, DEPOT] {
            let room = self.maps.get(id).with_context(|| id)?;
            let attrs = &room.attributes;
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                id,
                attrs
                    .map_scripts_label
                    .as_deref()
                    .context("radio scripts")?,
                attrs.map_events_label.as_deref().context("radio events")?,
                room,
            )?;
        }
        art::install(self, files)?;
        art::depot(self, files)?;
        crew::install(self, files)?;
        self.radio_approach()?;
        self.radio_room(
            LINE,
            LINE_ID,
            ("MN_RADIO_DAX", "SPRITE_MN_ICE_DAX", (9, 12)),
            vec![
                warp(9, 15, UNION, 7),
                warp(9, 14, UNION, 7),
                warp(3, 3, STUDIO_ID, 2),
                warp(3, 4, STUDIO_ID, 2),
                warp(15, 3, TOWER_ID, 2),
                warp(15, 4, TOWER_ID, 2),
            ],
            &[(15, 9, "MnRadioPanel")],
            &[
                ("MAPCALLBACK_OBJECTS", "MnRadioGuardPost"),
                ("MAPCALLBACK_TILES", "MnRadioLineDoors"),
            ],
        )?;
        self.radio_room(
            STUDIO,
            STUDIO_ID,
            ("MN_RADIO_TOVA", "SPRITE_MN_ICE_TOVA", (5, 8)),
            vec![warp(3, 11, LINE_ID, 4), warp(3, 10, LINE_ID, 4)],
            &[
                (5, 5, "MnRadioLeft"),
                (9, 5, "MnRadioMiddle"),
                (13, 5, "MnRadioRight"),
                (15, 3, "MnRadioMaster"),
            ],
            &[("MAPCALLBACK_TILES", "MnRadioDials")],
        )?;
        self.radio_room(
            TOWER,
            TOWER_ID,
            ("MN_RADIO_BELL", "SPRITE_MN_ICE_BELL", (9, 7)),
            vec![warp(9, 13, LINE_ID, 6), warp(9, 12, LINE_ID, 6)],
            &[(9, 5, "MnRadioMic")],
            &[
                ("MAPCALLBACK_TILES", "MnRadioTowerLights"),
                ("MAPCALLBACK_OBJECTS", "MnRadioBossPost"),
            ],
        )?;
        self.map_scripts
            .extend(serde_json::from_slice::<BTreeMap<String, Value>>(
                include_bytes!(concat!(env!("OUT_DIR"), "/ice_broadcast.json")),
            )?);
        scripts::install(&mut self.map_scripts)?;
        for id in [LAKE, GYM, TOWN, DEPOT, LINE, STUDIO, TOWER] {
            self.maps.remove(id);
            let room = self
                .assemble_map_module_from_compiled_payloads(id)
                .with_context(|| format!("build broadcast chapter in {id}"))?;
            self.maps.insert(id.into(), room);
        }
        Ok(())
    }

    fn radio_approach(&mut self) -> Result<()> {
        let depot = self
            .map_scripts
            .get_mut("MnStPaulUnionDepot_MapEvents")
            .and_then(Value::as_array_mut)
            .context("station entrances")?;
        let index = depot
            .iter()
            .position(|op| op["command"] == "def_coord_events")
            .context("warp section")?;
        depot.splice(
            index..index,
            [warp(4, 11, LINE_ID, 2), warp(4, 12, LINE_ID, 2)],
        );
        for (room, kind, script) in [
            (DEPOT, "MAPCALLBACK_TILES", "MnRadioHatch"),
            (DEPOT, "MAPCALLBACK_OBJECTS", "MnRadioStaff"),
            (LAKE, "MAPCALLBACK_OBJECTS", "MnRadioPhotographer"),
        ] {
            self.map_scripts
                .get_mut(&format!("{room}_MapScripts"))
                .and_then(Value::as_array_mut)
                .context("radio callback")?
                .push(op("callback", &[kind, script]));
        }
        let (actor, object) = resident(
            "MN_RADIO_JOSIE",
            "SPRITE_MN_TRAIL_PHOTOGRAPHER",
            (10, 37),
            "RIGHT",
        );
        self.npcs
            .get_mut(LAKE)
            .and_then(Value::as_array_mut)
            .context("lake cast")?
            .push(serde_json::to_value(actor)?);
        self.map_scripts
            .get_mut("MnBrainerd_MapEvents")
            .and_then(Value::as_array_mut)
            .context("lake actors")?
            .push(object);
        Ok(())
    }

    fn radio_room(
        &mut self,
        name: &str,
        constant: &str,
        person: (&str, &str, (u16, u16)),
        warps: Vec<Value>,
        panels: &[(u16, u16, &str)],
        callbacks: &[(&str, &str)],
    ) -> Result<()> {
        let (sheet, width, blocks, border) = art::floor(name);
        ensure!(
            width > 0 && blocks.len().is_multiple_of(usize::from(width)),
            "radio floor {name}"
        );
        let height = u16::try_from(blocks.len() / usize::from(width))?;
        let mut attrs = self.maps["MnIceOperations"].attributes.clone();
        let depot = &self.maps[DEPOT].attributes;
        attrs
            .map_group_constant
            .clone_from(&depot.map_group_constant);
        attrs.location.clone_from(&depot.location);
        attrs.map_constant = Some(constant.into());
        attrs.width = width;
        attrs.height = height;
        attrs.border_block = border;
        attrs.tileset_name = sheet;
        let bank = format!("{name}_Blocks");
        let triggers = format!("{name}_MapEvents");
        let programs = format!("{name}_MapScripts");
        attrs.blocks_label = Some(bank.clone());
        attrs.map_events_label = Some(triggers.clone());
        attrs.map_scripts_label = Some(programs.clone());
        let mut meta = self
            .runtime_map_metadata
            .get(UNION)
            .context("station metadata")?
            .clone();
        meta.map_id = self
            .runtime_map_metadata
            .values()
            .filter(|m| m.group_id == meta.group_id)
            .map(|m| m.map_id)
            .max()
            .and_then(|n| n.checked_add(1))
            .context("St. Paul map capacity")?;
        meta.name = name.into();
        meta.constant = constant.into();
        meta.width = width;
        meta.height = height;
        meta.environment = attrs.environment.clone().context("radio environment")?;
        meta.phone_service = attrs.phone_service;
        self.runtime_map_metadata.insert(constant.into(), meta);
        self.map_attributes.insert(name.into(), attrs);
        self.map_dimensions
            .insert(constant.into(), json!({"width":width,"height":height}));
        self.map_blocks
            .insert(bank, crate::encode_base64_bytes(&blocks));
        if let Some(mark) = self.pokegear_landmarks.map_to_landmark.get(DEPOT).cloned() {
            self.pokegear_landmarks
                .map_to_landmark
                .insert(name.into(), mark);
        }
        let (actor, object) = resident(person.0, person.1, person.2, "DOWN");
        let mut events = vec![op("db", &["0", "0"]), op("def_warp_events", &[])];
        events.extend(warps);
        events.extend([op("def_coord_events", &[]), op("def_bg_events", &[])]);
        for &(x, y, script) in panels {
            events.push(op(
                "bg_event",
                &[&x.to_string(), &y.to_string(), "BGEVENT_READ", script],
            ));
        }
        events.extend([op("def_object_events", &[]), object]);
        let mut init = vec![op("def_scene_scripts", &[]), op("def_callbacks", &[])];
        init.extend(
            callbacks
                .iter()
                .map(|&(kind, id)| op("callback", &[kind, id])),
        );
        self.map_scripts.insert(triggers, Value::Array(events));
        self.map_scripts.insert(programs, Value::Array(init));
        self.npcs.insert(name.into(), json!([actor]));
        Ok(())
    }
}
