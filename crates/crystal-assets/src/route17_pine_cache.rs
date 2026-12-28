//! Reward a genuine quiet northwest loop on the southern Border Pines.
//! Native woodland art and escape/traversal lanes stay intact.
//! The historic entry board now gives an optional natural clue.
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use serde_json::json;

const MAP: &str = "MnR17C00R02";
pub const CACHE: &str = "MN_R17_NORTHWEST_PINE_CACHE";
pub const RECEIPT: &str = "EVENT_MN_R17_NORTHWEST_PINE_CACHE";
pub const TARGET: (u16, u16) = (4, 1);
pub const APPROACH: (u16, u16) = (4, 2);
const ITEM: &str = "TM_ENDURE";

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
        .context("existing Border Pines native text")?;
    let done = body.pop().context("empty Border Pines text")?;
    ensure!(
        done["command"] == "done",
        "Border Pines native text terminal {label}"
    );
    for &(first, second) in pages {
        for (name, line) in [("para", first), ("line", second)] {
            ensure!(
                line.is_ascii() && line.len() <= 18,
                "Border Pines native text width"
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
    pub fn materialize_route17_pine_cache(&mut self) -> Result<()> {
        let prior = self
            .maps
            .get(MAP)
            .context("Border Pines south map")?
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
                "partial Border Pines cache receipt"
            );
            return Ok(());
        }
        ensure!(
            prior.attributes.tileset_name == "mn_winter_border_pines_south"
                && (prior.attributes.width, prior.attributes.height) == (32, 8),
            "Border Pines original geometry"
        );
        ensure!(
            self.items.contains_key(ITEM)
                && !self.map_scripts.contains_key(CACHE)
                && !prior.scripts.contains_key(CACHE)
                && !prior
                    .script_field_pickups
                    .iter()
                    .any(|p| p.item_id.as_deref() == Some(ITEM)),
            "Border Pines requires one new modest native reward, not a duplicate"
        );
        ensure!(
            collision(self, &prior, TARGET) == Some("WALL")
                && collision(self, &prior, APPROACH) == Some("FLOOR")
                && clear(&prior, TARGET)
                && clear(&prior, APPROACH),
            "Border Pines native pine edge changed"
        );
        ensure!(
            self.items[ITEM].tmhm_move.as_deref() == Some("ENDURE")
                && self.items[ITEM].tmhm_index == Some(20)
                && prior.objects.iter().any(|o| o.script == "MN_R17_T01")
                && prior
                    .events
                    .bg_events
                    .iter()
                    .any(|e| e.script == "MN_R17_SIGN_01" && (e.x, e.y) == (35, 11)),
            "Border Pines native Endure disc, original trainer and entrance sign"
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
            .context("Border Pines event flag")?;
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
            "MN_R17_SIGN_01Text",
            &[
                ("A winter hiker", "left TM ENDURE."),
                ("Try the far west", "grove. Search its"),
                ("northwest pines.", "Past tall grass."),
            ],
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
                .context("Border Pines map script label")?,
            room.attributes
                .map_events_label
                .as_deref()
                .context("Border Pines map event label")?,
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
            "Border Pines discovery must preserve original route, gates and trainer pressure"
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
            "Border Pines native one-time pickup must preserve previous caches"
        );
        self.maps.insert(MAP.into(), revised);
        Ok(())
    }
}
