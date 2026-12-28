//! A quiet east-side pond already exists on Pine Country Road. Give its
//! wildflower-and-pine bank one fitting discovery without altering the
//! native path, grass habitat, bridges, Cut vista, ledges or trainers.
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use serde_json::json;

const MAP: &str = "MnR06C00R01";
pub const CACHE: &str = "MN_R06_POOL_LURE";
pub const RECEIPT: &str = "EVENT_MN_R06_POOL_LURE";
pub const TARGET: (u16, u16) = (54, 37);
pub const APPROACH: (u16, u16) = (53, 37);
const ITEM: &str = "LURE_BALL";

fn collision<'a>(data: &'a GameDataSet, room: &MapModule, (x, y): (u16, u16)) -> Option<&'a str> {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return None;
    }
    let b = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))?;
    data.tilesets
        .get(&room.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(2 * (y % 2) + x % 2))
        .map(String::as_str)
}
fn clear(room: &MapModule, (x, y): (u16, u16)) -> bool {
    !room.objects.iter().any(|a| {
        if a.spritemovedata.contains("PATROL_CLOCKWISE") {
            x >= a.x && y >= a.y && x - a.x <= a.move_range_x && y - a.y <= a.move_range_y
        } else {
            x.abs_diff(a.x) < a.move_range_x.max(1) && y.abs_diff(a.y) < a.move_range_y.max(1)
        }
    }) && !room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        && !room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
        && !room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        && !room
            .script_block_changes
            .iter()
            .any(|e| (e.x / 2, e.y / 2) == (x / 2, y / 2))
}
fn append(room: &mut MapModule, label: &str, pages: &[(&str, &str)]) -> Result<()> {
    let body = room
        .scripts
        .get_mut(label)
        .and_then(|v| v.as_array_mut())
        .context("existing Pine Country native text")?;
    let done = body.pop().context("empty Pine Country text")?;
    ensure!(
        done["command"] == "done",
        "Pine Country native text terminal {label}"
    );
    for &(first, second) in pages {
        for (name, line) in [("para", first), ("line", second)] {
            ensure!(
                line.is_ascii() && line.len() <= 18,
                "Pine Country native text width"
            );
            body.push(c(name, &[&format!("\"{line}\"")]));
        }
    }
    body.push(done);
    Ok(())
}

impl GameDataSet {
    /// Appends exactly one native Itemfinder/hiddenitem receipt after older
    /// regional discoveries and sidequests. No prior flag numbers change.
    pub fn materialize_route6_pool_lure(&mut self) -> Result<()> {
        let prior = self
            .maps
            .get(MAP)
            .context("Needle outlet south map")?
            .clone();
        if self
            .story_event_script_constants
            .global
            .contains_key(RECEIPT)
        {
            ensure!(
                prior
                    .script_field_pickups
                    .iter()
                    .any(|p| p.source_script == CACHE
                        && p.item_id.as_deref() == Some(ITEM)
                        && p.event_flag.as_deref() == Some(RECEIPT)
                        && p.quantity == 1),
                "partial Pine Pool cache receipt"
            );
            return Ok(());
        }
        ensure!(
            prior.attributes.tileset_name == "mn_headwaters"
                && (prior.attributes.width, prior.attributes.height) == (32, 20),
            "Needle outlet original geometry"
        );
        ensure!(
            self.items.contains_key(ITEM)
                && !self.map_scripts.contains_key(CACHE)
                && !prior.scripts.contains_key(CACHE)
                && !prior
                    .script_field_pickups
                    .iter()
                    .any(|p| p.item_id.as_deref() == Some(ITEM)),
            "Pine Pool requires one new modest native reward, not a duplicate"
        );
        ensure!(
            collision(self, &prior, TARGET) == Some("WALL")
                && collision(self, &prior, APPROACH) == Some("FLOOR")
                && clear(&prior, TARGET)
                && clear(&prior, APPROACH),
            "Pine Pool wildflower approach/native pine edge changed"
        );
        ensure!(
            prior
                .objects
                .iter()
                .any(|o| o.script == "MN_R06_CAMP_WARDEN" && (o.x, o.y) == (13, 23))
                && prior
                    .events
                    .bg_events
                    .iter()
                    .any(|e| e.script == "MN_R06_BRIDGE_SIGN" && (e.x, e.y) == (40, 20)),
            "Pine Pool original warden and bridge sign"
        );
        let next = self
            .story_event_script_constants
            .global
            .iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("native event receipts")?
            .checked_add(1)
            .context("Pine Pool event flag")?;
        u16::try_from(next)?;
        self.story_event_script_constants
            .global
            .insert(RECEIPT.into(), next);
        let mut room = prior.clone();
        room.scripts
            .insert(CACHE.into(), json!([c("hiddenitem", &[ITEM, RECEIPT])]));
        room.events.bg_events.push(BackgroundEvent {
            x: TARGET.0,
            y: TARGET.1,
            event_type: "BGEVENT_ITEM".into(),
            script: CACHE.into(),
        });
        append(
            &mut room,
            "MN_R06_CAMP_WARDENText",
            &[
                ("A fisher lost a", "LURE BALL by the"),
                ("little pool east", "of the bridge."),
                ("Check the blooms", "by the pines."),
            ],
        )?;
        append(
            &mut room,
            "MN_R06_BRIDGE_SIGNText",
            &[("PINE POOL", "Southeast trail.")],
        )?;
        refresh_event_section(&mut room);
        self.map_scripts.extend(room.scripts.clone());
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            MAP,
            room.attributes
                .map_scripts_label
                .as_deref()
                .context("Pine Pool map script label")?,
            room.attributes
                .map_events_label
                .as_deref()
                .context("Pine Pool map event label")?,
            &room,
        )?;
        self.maps.remove(MAP);
        let mut revised = self.assemble_map_module_from_compiled_payloads(MAP)?;
        revised.attributes = room.attributes;
        revised.blocks = room.blocks;
        ensure!(
            revised.attributes == prior.attributes
                && revised.blocks == prior.blocks
                && revised.objects == prior.objects
                && revised.events.warps == prior.events.warps
                && revised.events.coord_events == prior.events.coord_events
                && revised
                    .events
                    .bg_events
                    .starts_with(&prior.events.bg_events)
                && revised.events.bg_events.len() == prior.events.bg_events.len() + 1
                && revised.trainer_scripts == prior.trainer_scripts,
            "Pine Pool discovery must preserve original route, gates and trainer pressure"
        );
        ensure!(
            prior
                .script_field_pickups
                .iter()
                .all(|p| revised.script_field_pickups.contains(p))
                && revised
                    .script_field_pickups
                    .iter()
                    .filter(|p| p.source_script == CACHE
                        && p.command == "hiddenitem"
                        && p.item_id.as_deref() == Some(ITEM)
                        && p.event_flag.as_deref() == Some(RECEIPT)
                        && p.quantity == 1)
                    .count()
                    == 1,
            "Pine Pool native one-time pickup must preserve previous caches"
        );
        self.maps.insert(MAP.into(), revised);
        Ok(())
    }
}
