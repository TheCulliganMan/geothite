//! Preserve the installed room's identity and current movement addresses. New
//! architecture opens only complete exterior wall blocks into a furnished wing.
//! Existing actors, doors, ladders, signs and walkable tiles never move.
use std::{collections::BTreeSet, sync::LazyLock};

use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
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
    pub(crate) old_height: u16,
    pub(crate) width: u16,
    pub(crate) height: u16,
    pub(crate) old: Vec<u16>,
    pub(crate) blocks: Vec<u16>,
    pub(crate) draw: Vec<Option<String>>,
    pub(crate) notes: Vec<Note>,
    visitor: Option<Visitor>,
}
#[derive(Deserialize)]
pub(crate) struct Note {
    pub(crate) at: [u16; 2],
    pub(crate) lines: Vec<Vec<String>>,
}

#[derive(Deserialize)]
struct Visitor {
    at: [u16; 2],
    sprite: String,
    lines: Vec<Vec<String>>,
}

pub(crate) static PLANS: LazyLock<Vec<Plan>> = LazyLock::new(|| {
    let mut plans: Vec<Plan> = serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1227-interior-quality/plans.json"
    ))
    .expect("authored room architecture");
    plans.push(serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1228-grandstand-stadium/plan.json"
    )).expect("authored Fair grandstand"));
    plans.extend(serde_json::from_str::<Vec<Plan>>(include_str!("../../../planning/minnesota/revisions/1228-fair-barn-dairy/plans.json")).expect("authored Fair exhibits"));
    plans
});

pub(crate) fn plan(map: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|p| p.id == map)
}

impl GameDataSet {
    /// This data is a runtime revision against the current verified pack. Never
    /// touch unrecognized geometry, shared collision definitions or save IDs.
    pub fn materialize_quality_interiors(&mut self) -> Result<()> {
        for p in PLANS.iter() {
            let Some(mut room) = self.maps.get(&p.id).cloned() else {
                continue;
            };
            if room.attributes.tileset_name != p.bank
                || room.attributes.width != p.old_width
                || room.attributes.height != p.old_height
                || room.blocks != p.old
            {
                continue;
            }
            let (ow, oh, nw, h) = (
                usize::from(p.old_width),
                usize::from(p.old_height),
                usize::from(p.width),
                usize::from(p.height),
            );
            ensure!(
                nw >= ow
                    && h >= oh
                    && (nw > ow || h > oh)
                    && p.old.len() == ow * oh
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
            for y in 0..oh * 2 {
                for x in 0..ow * 2 {
                    let a = collision(x, y, &p.old, ow)?;
                    let b = collision(x, y, &p.blocks, nw)?;
                    if a != b {
                        ensure!(
                            (x / 2 == ow - 1 || y / 2 == oh - 1) && a == "WALL" && b == "FLOOR",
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
                    (x >= ow * 2 || y >= oh * 2)
                        && x < nw * 2
                        && y + 1 < h * 2
                        && used.insert((x, y))
                        && collision(x, y, &p.blocks, nw)? == "WALL"
                        && collision(x, y + 1, &p.blocks, nw)? == "FLOOR",
                    "display has no southern approach {} {x},{y}",
                    p.id
                );
                let label = format!("{}InteriorDisplay{n}", p.id);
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
                    ).with_context(|| format!("native interior {}/display{n}", p.id))?,
                );
                notes.push(command(
                    "bg_event",
                    &[&x.to_string(), &y.to_string(), "BGEVENT_READ", &label],
                ));
            }
            event_rows.splice(at..at, notes);
            let old_warps = room.events.warps.clone();
            let old_objects = room.objects.clone();
            if let Some(v) = &p.visitor {
                let [x, y] = v.at.map(usize::from);
                ensure!(
                    (x >= ow * 2 || y >= oh * 2)
                        && x < nw * 2
                        && y < h * 2
                        && collision(x, y, &p.blocks, nw)? == "FLOOR"
                        && !p
                            .notes
                            .iter()
                            .any(|n| usize::from(n.at[0]) == x && usize::from(n.at[1]) + 1 == y),
                    "visitor blocks an interior display {}",
                    p.id
                );
                let label = format!("{}InteriorVisitor", p.id);
                let text = format!("{label}Text");
                ensure!(
                    !room.scripts.contains_key(&label) && !room.scripts.contains_key(&text),
                    "interior visitor script exists"
                );
                room.scripts.insert(
                    label.clone(),
                    json!([command("jumptextfaceplayer", &[&text])]),
                );
                room.scripts.insert(
                    text,
                    compile(
                        &v.lines
                            .iter()
                            .cloned()
                            .map(|lines| AuthoredDialoguePage { lines })
                            .collect::<Vec<_>>(),
                    ).with_context(|| format!("native interior {}/visitor", p.id))?,
                );
                let standing = "SPRITEMOVEDATA_STANDING_DOWN";
                room.objects.push(ObjectEvent {
                    sprite: v.sprite.clone(),
                    sprite_has_facings: true,
                    x: v.at[0],
                    y: v.at[1],
                    spritemovedata: standing.into(),
                    move_range_x: 0,
                    move_range_y: 0,
                    hram_x: -1,
                    hram_y: -1,
                    pal: 0,
                    object_type: "OBJECTTYPE_SCRIPT".into(),
                    radius: 0,
                    script: label.clone(),
                    label: None,
                    event_flag: "-1".into(),
                    object_identifier: Some(label.clone()),
                    sightline_direction_override: None,
                });
                event_rows.push(command(
                    "object_event",
                    &[
                        &x.to_string(),
                        &y.to_string(),
                        &v.sprite,
                        standing,
                        "0",
                        "0",
                        "-1",
                        "-1",
                        "0",
                        "OBJECTTYPE_SCRIPT",
                        "0",
                        &label,
                        "-1",
                    ],
                ));
            }
            room.blocks = p.blocks.clone();
            room.attributes.width = p.width;
            room.attributes.height = p.height;
            let constant = room
                .attributes
                .map_constant
                .clone()
                .context("interior map constant")?;
            let meta = self
                .runtime_map_metadata
                .get_mut(&constant)
                .context("interior metadata")?;
            meta.width = p.width;
            meta.height = p.height;
            self.map_dimensions
                .insert(constant, json!({"width":p.width,"height":p.height}));
            self.map_attributes
                .insert(p.id.clone(), room.attributes.clone());
            self.publish_street(room, event_rows)?;
            let result = &self.maps[&p.id];
            ensure!(
                result.events.warps == old_warps
                    && result.objects.starts_with(&old_objects)
                    && result.objects.len() == old_objects.len() + usize::from(p.visitor.is_some()),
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
    fn all_quality_interior_signs_and_visitors_compile_native_pages() -> Result<()> {
        for p in PLANS.iter() {
            for (n, note) in p.notes.iter().enumerate() {
                compile(&note.lines.iter().cloned().map(|lines| AuthoredDialoguePage { lines }).collect::<Vec<_>>())
                    .with_context(|| format!("native interior {}/display{n}", p.id))?;
            }
            if let Some(visitor) = &p.visitor {
                compile(&visitor.lines.iter().cloned().map(|lines| AuthoredDialoguePage { lines }).collect::<Vec<_>>())
                    .with_context(|| format!("native interior {}/visitor", p.id))?;
            }
        }
        Ok(())
    }
    #[test]
    fn fair_grandstand_retains_old_addresses_and_has_real_seating_banks() {
        let p = plan("MnFairGrandstand").expect("Fair stadium plan");
        assert_eq!((p.old_width, p.old_height, p.width, p.height), (6, 7, 18, 14));
        for y in 0..7 {
            assert_eq!(&p.blocks[y * 18..y * 18 + 6], &p.old[y * 6..y * 6 + 6]);
        }
        let seats = p.draw.iter().flatten().filter(|art| art.starts_with("fairSeat")).count();
        assert_eq!(seats, 96);
        for y in [5, 7, 9, 11] {
            assert_eq!(&p.blocks[y * 18 + 11..y * 18 + 13], &[4, 4]);
        }
        assert!(p.visitor.is_some());
        assert_eq!(p.notes.len(), 2);
    }
    #[test]
    fn distinct_quality_plans_keep_all_addresses_and_have_full_native_art() {
        let mut ids = BTreeSet::new();
        for p in PLANS.iter() {
            assert!(ids.insert(&p.id));
            assert_eq!(p.old.len(), usize::from(p.old_width * p.old_height));
            assert_eq!(p.blocks.len(), usize::from(p.width * p.height));
            assert_eq!(p.draw.len(), p.blocks.len() * 4);
            assert!(p.notes.len() >= 1, "{} lacks exhibits", p.id);
            assert!(p.width > p.old_width || p.height > p.old_height);
        }
        assert!(ids.len() >= 10);
    }
}
