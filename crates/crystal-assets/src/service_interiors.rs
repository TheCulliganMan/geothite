//! Preserve the installed room's identity and current movement addresses. New
//! architecture opens only complete exterior wall blocks into a furnished wing.
//! Existing actors, doors, ladders, signs and walkable tiles never move.
use std::{collections::BTreeSet, sync::LazyLock};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::runtime_script_authoring::command;
use crate::{
    GameDataSet,
    authored_dialogue::{AuthoredDialoguePage, compile},
};

#[derive(Deserialize)]
pub(crate) struct Plan {
    pub(crate) id: String,
    pub(crate) bank: String,
    pub(crate) old_width: u16,
    pub(crate) width: u16,
    pub(crate) height: u16,
    pub(crate) old: Vec<u16>,
    pub(crate) blocks: Vec<u16>,
    pub(crate) draw: Vec<Option<String>>,
    pub(crate) notes: Vec<Note>,
}
#[derive(Deserialize)]
pub(crate) struct Note {
    pub(crate) at: [u16; 2],
    pub(crate) lines: Vec<Vec<String>>,
}

pub(crate) static PLANS: LazyLock<Vec<Plan>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1227-service-interiors/plans.json"
    ))
    .expect("authored room architecture")
});

pub(crate) fn plan(map: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|p| p.id == map)
}

impl GameDataSet {
    /// This data is a runtime revision against the current verified pack. Never
    /// touch unrecognized geometry, shared collision definitions or save IDs.
    pub fn materialize_service_interiors(&mut self) -> Result<()> {
        for p in PLANS.iter() {
            let Some(mut room) = self.maps.get(&p.id).cloned() else {
                continue;
            };
            if room.attributes.tileset_name != p.bank
                || room.attributes.width != p.old_width
                || room.attributes.height != p.height
                || room.blocks != p.old
            {
                continue;
            }
            if p.width == p.old_width {
                continue;
            }
            let (ow, nw, h) = (
                usize::from(p.old_width),
                usize::from(p.width),
                usize::from(p.height),
            );
            ensure!(
                nw > ow
                    && p.old.len() == ow * h
                    && p.blocks.len() == nw * h
                    && p.draw.len() == nw * h * 4
                    && room.script_block_changes.is_empty()
                    && room.attributes.connections.is_empty(),
                "interior geometry {}",
                p.id
            );
            let tiles = &self.tilesets[&p.bank].collision;
            let collision = |x: usize, y: usize, blocks: &[u16], width: usize| -> Result<&str> {
                let block = blocks[y / 2 * width + x / 2];
                let quadrants = tiles
                    .get(&format!("{block:02x}"))
                    .context("interior block is absent")?;
                Ok(quadrants[y % 2 * 2 + x % 2].as_str())
            };
            for y in 0..h * 2 {
                for x in 0..ow * 2 {
                    let a = collision(x, y, &p.old, ow)?;
                    let b = collision(x, y, &p.blocks, nw)?;
                    if a != b {
                        ensure!(
                            x / 2 == ow - 1 && matches!(a, "WALL" | "MART_SHELF") && b == "FLOOR",
                            "old address changed {}: {x},{y}",
                            p.id
                        );
                    }
                }
            }
            let mut event_rows: Vec<_> = room
                .map_event_section_commands
                .iter()
                .map(|r| json!({"command":r.command,"args":r.args}))
                .collect();
            let at = event_rows
                .iter()
                .position(|r| r["command"] == "def_object_events")
                .context("interior object section")?;
            let mut notes = Vec::<Value>::new();
            let mut used = BTreeSet::new();
            // Readable displays have physical solid fixtures and a reachable
            // floor face. They are all in the new wing, beyond old addresses.
            for (n, note) in p.notes.iter().enumerate() {
                let [x, y] = note.at.map(usize::from);
                ensure!(
                    x >= ow * 2
                        && x < nw * 2
                        && y + 1 < h * 2
                        && used.insert((x, y))
                        && collision(x, y, &p.blocks, nw)? == "WALL"
                        && collision(x, y + 1, &p.blocks, nw)? == "FLOOR",
                    "display has no southern approach {} {x},{y}",
                    p.id
                );
                let label = format!("{}ServiceDisplay{n}", p.id);
                let text = format!("{label}Text");
                ensure!(
                    !room.scripts.contains_key(&label) && !room.scripts.contains_key(&text),
                    "interior display script exists"
                );
                room.scripts
                    .insert(label.clone(), json!([command("jumptext", &[&text])]));
                room.scripts.insert(
                    text,
                    compile(
                        &note
                            .lines
                            .iter()
                            .cloned()
                            .map(|lines| AuthoredDialoguePage { lines })
                            .collect::<Vec<_>>(),
                    )?,
                );
                notes.push(command(
                    "bg_event",
                    &[&x.to_string(), &y.to_string(), "BGEVENT_READ", &label],
                ));
            }
            event_rows.splice(at..at, notes);
            let old_warps = room.events.warps.clone();
            let old_objects = room.objects.clone();
            room.blocks = p.blocks.clone();
            room.attributes.width = p.width;
            let constant = room
                .attributes
                .map_constant
                .clone()
                .context("interior map constant")?;
            self.runtime_map_metadata
                .get_mut(&constant)
                .context("interior metadata")?
                .width = p.width;
            self.map_dimensions
                .insert(constant, json!({"width":p.width,"height":p.height}));
            self.map_attributes
                .insert(p.id.clone(), room.attributes.clone());
            self.publish_street(room, event_rows)?;
            let result = &self.maps[&p.id];
            ensure!(
                result.events.warps == old_warps && result.objects == old_objects,
                "interior moved existing event {}",
                p.id
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_service_plans_keep_all_addresses_and_have_full_native_art() {
        let mut ids = BTreeSet::new();
        let art = crate::timber_interiors::drawings().expect("native artwork collection");
        let mut expanded = 0;
        for p in PLANS.iter() {
            assert!(ids.insert(&p.id));
            assert_eq!(p.old.len(), usize::from(p.old_width * p.height));
            assert_eq!(p.blocks.len(), usize::from(p.width * p.height));
            assert_eq!(p.draw.len(), p.blocks.len() * 4);
            assert!(p.notes.len() <= 1);
            assert!(p.width >= p.old_width);
            if p.width == p.old_width {
                assert_eq!(p.old, p.blocks, "{} changed fixed station geometry", p.id);
            } else {
                expanded += 1;
            }
            for f in p.draw.iter().flatten() {
                let mut terms = f.rsplitn(3, '|');
                let palette = terms.next().expect("finish palette");
                let tile = terms.next().expect("finish tile");
                assert!(
                    art.tiles.contains_key(tile),
                    "{} missing art {}",
                    p.id,
                    tile
                );
                assert!(
                    art.palettes.contains_key(palette),
                    "{} missing palette {}",
                    p.id,
                    palette
                );
            }
            for note in &p.notes {
                compile(
                    &note
                        .lines
                        .iter()
                        .cloned()
                        .map(|lines| AuthoredDialoguePage { lines })
                        .collect::<Vec<_>>(),
                )
                .expect("service display fits native dialogue");
            }
        }
        assert_eq!(ids.len(), 51);
        assert_eq!(expanded, 41);
    }
}
