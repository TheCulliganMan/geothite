//! Small outdoor rooms reached through gaps in the woods. The public maps
//! own the investigation. Only the side rooms own the wild encounters.

mod clearings;
mod trails;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::GameDataSet;
use crate::runtime_script_authoring::command as op;

const TALE: &str = "MnTallTaleTrail";
const FEN: &str = "MnLayeredFen";
const WOODS: &str = "MnMississippiLowerWoodsC01R00";
const SKIPPER: &str = "MnMississippiLowerWoodsC01R01";

struct Hollow {
    id: &'static str,
    constant: &'static str,
    map: &'static clearings::Clearing,
    parent: &'static str,
    entrance: [u16; 2],
    screen: u16,
    return_to: [u16; 2],
    actor: &'static str,
    position: [u16; 2],
    callbacks: [&'static str; 2],
    ready: &'static str,
}

const CLAY: Hollow = Hollow {
    id: "MnBlueClayHollow",
    constant: "MN_BLUE_CLAY_HOLLOW",
    map: &clearings::SPRING,
    parent: TALE,
    entrance: [22, 4],
    screen: 0xe4,
    return_to: [23, 7],
    actor: "MN_TALE_BABEHEMOTH",
    position: [14, 10],
    callbacks: ["MnTaleObjectsBABEHEMOTH", "MnTaleNewVisitBABEHEMOTH"],
    ready: "EVENT_MN_TALL_TALE_OX_REVEALED",
};
const CEDAR: Hollow = Hollow {
    id: "MnCedarHollow",
    constant: "MN_CEDAR_HOLLOW",
    map: &clearings::CAMP,
    parent: TALE,
    entrance: [26, 2],
    screen: 0xf8,
    return_to: [26, 5],
    actor: "MN_TALE_BUNJANT",
    position: [10, 8],
    callbacks: ["MnTaleObjectsBUNJANT", "MnTaleNewVisitBUNJANT"],
    ready: "EVENT_MN_TALL_TALE_CAMP_KEEPER_REVEALED",
};
const ROOT: Hollow = Hollow {
    id: "MnRootHollow",
    constant: "MN_ROOT_HOLLOW",
    map: &clearings::FEN,
    parent: FEN,
    entrance: [34, 2],
    screen: 0xea,
    return_to: [34, 5],
    actor: "MN_FEN_FLARKINDLE",
    position: [11, 8],
    callbacks: ["MnFenObjects", "MnFenNewVisit"],
    ready: "EVENT_MN_FEN_FOLDED_PATH_REVEALED",
};

const WILLOW: Hollow = Hollow {
    id: "MnWillowInlet",
    constant: "MN_WILLOW_INLET",
    map: &clearings::INLET,
    parent: WOODS,
    entrance: [26, 20],
    screen: 0xf7,
    return_to: [26, 21],
    actor: "MN_PEPIN_PEPIVERN",
    position: [12, 11],
    callbacks: ["MnPepinObjects", "MnPepinNewVisit"],
    ready: "EVENT_MN_PEPIN_SAFE_INLET_IDENTIFIED",
};

impl GameDataSet {
    /// Move optional outdoor encounters into walk-in clearings. The event
    /// and capture flags still belong to the corresponding discovery.
    ///
    /// # Errors
    /// Reports missing native scripts, metadata or invalid map definitions.
    pub fn materialize_woodland_hollows(&mut self) -> Result<()> {
        // Older packs and replacement maps may use different trail plots.
        // Never install a walk-over event on a through route.
        let sites = [&CLAY, &CEDAR, &ROOT, &WILLOW];
        for hollow in sites {
            let Some(parent) = self.maps.get(hollow.parent) else {
                return Ok(());
            };
            let [x, y] = hollow.entrance;
            let width = parent.attributes.width;
            let expected_width = if hollow.parent == WOODS { 32 } else { 20 };
            let block = usize::from(y / 2) * usize::from(width) + usize::from(x / 2);
            if self.maps.contains_key(hollow.id)
                || parent.attributes.tileset_name != "johto"
                || width != expected_width
                || !parent.objects.iter().any(|a| a.script == hollow.actor)
                || parent.blocks.get(block) != Some(&hollow.screen)
                || parent
                    .events
                    .coord_events
                    .iter()
                    .any(|e| e.y / 2 == y / 2 && e.x / 2 == x / 2)
            {
                return Ok(());
            }
        }
        if !self.maps.contains_key(SKIPPER) {
            return Ok(());
        }
        for hollow in sites {
            hollow.install(self)?;
        }
        trails::openings(self)?;
        // Resolve from the live split catalogs once all of the maps exist.
        // This also drops stale object callbacks and wild battle entries
        // from the trails while preserving the fen survey and its cast.
        for name in [
            TALE, FEN, WOODS, SKIPPER, CLAY.id, CEDAR.id, ROOT.id, WILLOW.id,
        ] {
            self.maps.remove(name);
            let map = self.assemble_map_module_from_compiled_payloads(name)?;
            self.maps.insert(name.to_owned(), map);
        }
        Ok(())
    }
}

impl Hollow {
    fn install(&self, data: &mut GameDataSet) -> Result<()> {
        let mut attrs = data.maps[self.parent].attributes.clone();
        let id = self.id;
        let parent = attrs
            .map_constant
            .clone()
            .context("hollow parent constant")?;
        let blocks = format!("{id}_Blocks");
        let scripts = format!("{id}_MapScripts");
        let events = format!("{id}_MapEvents");
        attrs.map_constant = Some(self.constant.into());
        attrs.width = self.map[0].len() as u16;
        attrs.height = self.map.len() as u16;
        attrs.border_block = 0x05;
        attrs.connections.clear();
        attrs.connection_flags = None;
        attrs.fishing_group = None;
        attrs.blocks_label = Some(blocks.clone());
        attrs.map_scripts_label = Some(scripts.clone());
        attrs.map_events_label = Some(events.clone());

        let mut meta = data
            .runtime_map_metadata
            .get(self.parent)
            .or_else(|| data.runtime_map_metadata.get(&parent))
            .context("hollow parent metadata")?
            .clone();
        meta.map_id = data
            .runtime_map_metadata
            .values()
            .filter(|m| m.group_id == meta.group_id)
            .map(|m| m.map_id)
            .max()
            .and_then(|v| v.checked_add(1))
            .context("woodland group full")?;
        meta.name = id.into();
        meta.constant = self.constant.into();
        meta.width = attrs.width;
        meta.height = attrs.height;
        data.runtime_map_metadata.insert(self.constant.into(), meta);
        data.map_dimensions.insert(
            self.constant.into(),
            json!({"width": attrs.width, "height": attrs.height}),
        );
        data.map_attributes.insert(id.into(), attrs);
        data.map_blocks.insert(
            blocks,
            crate::encode_base64_bytes(&clearings::blocks(self.map)),
        );
        if let Some(mark) = data
            .pokegear_landmarks
            .map_to_landmark
            .get(self.parent)
            .cloned()
        {
            data.pokegear_landmarks
                .map_to_landmark
                .insert(id.into(), mark);
        }

        let object = self.move_actor(data)?;
        let leave = format!("{id}Leave");
        let [x, y] = self.return_to;
        data.map_scripts.insert(
            leave.clone(),
            json!([
                op("warp", &[&parent, &x.to_string(), &y.to_string()]),
                op("end", &[]),
            ]),
        );
        data.map_scripts.insert(
            scripts,
            json!([
                op("def_scene_scripts", &[]),
                op("def_callbacks", &[]),
                op("callback", &["MAPCALLBACK_OBJECTS", self.callbacks[0]]),
                op("callback", &["MAPCALLBACK_NEWMAP", self.callbacks[1]]),
            ]),
        );
        data.map_scripts.insert(
            events,
            json!([
                op("db", &["0", "0"]),
                op("def_warp_events", &[]),
                op("def_coord_events", &[]),
                op("coord_event", &["12", "19", "-1", &leave]),
                op("coord_event", &["13", "19", "-1", &leave]),
                op("def_bg_events", &[]),
                op("def_object_events", &[]),
                object,
            ]),
        );
        Ok(())
    }

    // Retain the authored sprite, object identity, facing and battle body.
    fn move_actor(&self, data: &mut GameDataSet) -> Result<Value> {
        let people = data
            .npcs
            .get_mut(self.parent)
            .and_then(Value::as_array_mut)
            .context("hollow parent cast")?;
        let index = people
            .iter()
            .position(|a| a["script"] == self.actor)
            .with_context(|| format!("missing woodland actor {}", self.actor))?;
        let mut actor = people.remove(index);
        let [x, y] = self.position;
        actor["x"] = x.into();
        actor["y"] = y.into();
        data.npcs.insert(self.id.into(), json!([actor]));

        let label = data.maps[self.parent]
            .attributes
            .map_events_label
            .as_deref()
            .context("woodland events")?;
        let events = data
            .map_scripts
            .get_mut(label)
            .and_then(Value::as_array_mut)
            .context("woodland event section")?;
        let index = events
            .iter()
            .position(|row| row["command"] == "object_event" && row["args"][11] == self.actor)
            .context("woodland object event")?;
        let mut row = events.remove(index);
        ensure!(row["args"].as_array().is_some_and(|args| args.len() >= 12));
        row["args"][0] = x.to_string().into();
        row["args"][1] = y.to_string().into();
        Ok(row)
    }
}
