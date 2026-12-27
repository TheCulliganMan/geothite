//! Two lived-in northern districts, applied after the existing Basin story
//! overlay. Do not insert these flags ahead of the radio/Boundary flags: their
//! numeric values are already stored by released journeys.
use anyhow::{Context, Result, ensure};
use crystal_core::world::map::RuntimeMapMetadata;
use serde_json::{Value, json};

use super::street_homes::{blocks, resident, warp};
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::timber_interiors::northern_towns::{DistrictRoom, MED_ROOMS, ROOMS};
use crate::trainer_rematches::command as op;
use crate::{GameDataSet, MapModule};

#[path = "world_city_south.rs"]
mod world_city_south;

const RAPIDS: &str = "MnGrandRapids";
const FALLS: &str = "MnInternationalFalls";

fn text(pages: &[Vec<String>]) -> Result<Value> {
    compile(
        &pages
            .iter()
            .cloned()
            .map(|lines| AuthoredDialoguePage { lines })
            .collect::<Vec<_>>(),
    )
}

fn cell(city: &mut MapModule, x: u16, y: u16, id: u16) {
    city.blocks[usize::from(y) * usize::from(city.attributes.width) + usize::from(x)] = id;
}

// Only the forest of the unused lots is opened. The original levee, mills,
// snow lanes, both outward crossings, and older town posts remain in place.
fn clear_forest(city: &mut MapModule, y: u16, x1: u16, x2: u16, forest: u16, lawn: u16) {
    let width = usize::from(city.attributes.width);
    for x in x1..=x2 {
        let at = usize::from(y) * width + usize::from(x);
        if city.blocks[at] == forest {
            city.blocks[at] = lawn;
        }
    }
}

fn lane(city: &mut MapModule, y: u16, x1: u16, x2: u16, allowed: &[u16], road: u16) {
    let width = usize::from(city.attributes.width);
    for x in x1..=x2 {
        let at = usize::from(y) * width + usize::from(x);
        if allowed.contains(&city.blocks[at]) {
            city.blocks[at] = road;
        }
    }
}

fn rapids(city: &mut MapModule) {
    // Timber district branches from the depot street, with two parallel
    // avenues and three pedestrian connections back to the old waterfront.
    // The dense pine windbreak remains on all sides of the new neighborhood.
    for (y, lo, hi) in [
        (2, 6, 15),
        (3, 5, 16),
        (4, 5, 16),
        (5, 5, 16),
        (6, 4, 20),
        (7, 7, 19),
        (8, 7, 19),
        (9, 6, 19),
    ] {
        clear_forest(city, y, lo, hi, 0x05, 0x02);
    }
    let open = &[0x05, 0x02, 0x04, 0x01];
    lane(city, 6, 4, 20, open, 0x01);
    lane(city, 9, 6, 19, open, 0x01);
    for y in 6..=11 {
        lane(city, y, 9, 9, open, 0x01);
        lane(city, y, 14, 14, open, 0x01);
    }
    for (x, y) in [
        (5, 3),
        (7, 2),
        (10, 2),
        (15, 2),
        (5, 7),
        (7, 8),
        (16, 7),
        (19, 8),
    ] {
        let width = usize::from(city.attributes.width);
        if city.blocks[usize::from(y) * width + usize::from(x)] == 0x02 {
            cell(city, x, y, 0x04);
        }
    }
}

fn expand_falls(city: &mut MapModule) {
    let old_width = usize::from(city.attributes.width);
    // Extend to the east without shifting any existing coordinates. The
    // southern Route 17 seam retains its offset and its two original lanes.
    let width = 24_usize;
    let mut expanded = Vec::with_capacity(width * usize::from(city.attributes.height));
    for row in city.blocks.chunks_exact(old_width) {
        expanded.extend_from_slice(row);
        expanded.resize(expanded.len() + width - old_width, 0x81);
    }
    city.attributes.width = width as u16;
    city.blocks = expanded;
    for (y, lo, hi) in [
        (1, 17, 21),
        (2, 16, 22),
        (3, 16, 22),
        (4, 16, 22),
        (5, 16, 22),
        (6, 16, 22),
        (7, 15, 22),
        (8, 15, 22),
        (9, 16, 22),
        (10, 16, 22),
        (11, 16, 22),
        (12, 18, 21),
    ] {
        clear_forest(city, y, lo, hi, 0x81, 0x80);
    }
    let open = &[0x81, 0x80, 0x01];
    lane(city, 5, 16, 22, open, 0x01);
    lane(city, 7, 15, 22, open, 0x01);
    lane(city, 11, 16, 22, open, 0x01);
    for y in 5..=11 {
        lane(city, y, 16, 16, open, 0x01);
        lane(city, y, 19, 19, open, 0x01);
        lane(city, y, 22, 22, open, 0x01);
    }
    // Planters belong in the square's inner bays, not the walking lanes.
    for (x, y) in [
        (17, 1),
        (20, 2),
        (18, 6),
        (20, 6),
        (18, 8),
        (20, 8),
        (19, 12),
        (21, 12),
    ] {
        cell(city, x, y, 0x04);
    }
}

// A clockwise patrol's native movement is a positive rectangle from the
// event's northwest anchor, not a centered random-walk radius. Reserve the
// entire inclusive rectangle (even its unused interior) to avoid disrupting
// any route or corner. Match core's object_patrol::clockwise_step coordinates.
fn patrol_reserves(anchor: (u16, u16), extent: (u16, u16), at: (u16, u16)) -> bool {
    let (x, y) = anchor;
    let (w, h) = extent;
    let (tx, ty) = at;
    tx >= x && ty >= y && tx - x <= w && ty - y <= h
}

fn occupied(city: &MapModule, x: u16, y: u16) -> bool {
    city.objects.iter().any(|a| {
        if matches!(
            a.spritemovedata.as_str(),
            "SPRITEMOVEDATA_PATROL_CLOCKWISE" | "SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW"
        ) {
            patrol_reserves((a.x, a.y), (a.move_range_x, a.move_range_y), (x, y))
        } else {
            a.x.abs_diff(x) < a.move_range_x.max(1) && a.y.abs_diff(y) < a.move_range_y.max(1)
        }
    })
        || city.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
        || city.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y))
        || city
            .events
            .coord_events
            .iter()
            .any(|a| (a.x, a.y) == (x, y))
        || city
            .script_block_changes
            .iter()
            .any(|a| (a.x & !1, a.y & !1) == (x & !1, y & !1))
}

fn building(city: &mut MapModule, room: &DistrictRoom) -> Result<()> {
    let [x, y] = room.door;
    let left = x.checked_sub(room.offset).context("door offset")?;
    let top = (y + 1).checked_sub(room.depth).context("roof depth")?;
    ensure!(
        left % 2 == 0
            && top % 2 == 0
            && x % 2 == 1
            && y % 2 == 1
            && room.frontage % 2 == 0
            && room.depth % 2 == 0
            && left + room.frontage <= city.attributes.width * 2
            && y + 1 < city.attributes.height * 2,
        "invalid facade {}",
        room.name
    );
    ensure!(
        (left..left + room.frontage).all(|col| (top..=y).all(|row| !occupied(city, col, row)))
            && !occupied(city, x, y + 1),
        "occupied lot {}",
        room.name
    );
    for row in top / 2..=y / 2 {
        for col in left / 2..(left + room.frontage) / 2 {
            cell(city, col, row, if row == top / 2 { 0x08 } else { 0x11 });
        }
    }
    cell(city, x / 2, y / 2, 0x1a);
    // Warm stone front step and the two door approach lanes.
    cell(city, x / 2, (y + 1) / 2, 0x06);
    Ok(())
}

fn room_dialogue(data: &mut GameDataSet, plan: &DistrictRoom, i: usize, label: &str) -> Result<()> {
    let person = &plan.residents[i];
    let words = format!("{label}Text");
    data.map_scripts.insert(words.clone(), text(&person.pages)?);
    let code = if i == 0 {
        if let Some(shop) = &plan.shop {
            vec![
                op("faceplayer", &[]),
                op("opentext", &[]),
                op("writetext", &[&words]),
                op("waitbutton", &[]),
                op("pokemart", &["MARTTYPE_STANDARD", &shop.id]),
                op("closetext", &[]),
                op("end", &[]),
            ]
        } else if let Some(quest) = &plan.quest {
            let hint = format!("{label}Hint");
            let again = format!("{label}Again");
            let again_text = format!("{again}Text");
            let reward = format!("{label}RewardText");
            let close = format!("{label}Close");
            data.map_scripts
                .insert(hint.clone(), json!([op("jumptext", &[&words])]));
            data.map_scripts
                .insert(again.clone(), json!([op("jumptext", &[&again_text])]));
            data.map_scripts.insert(again_text, text(&quest.again)?);
            let mut opening = quest.complete.clone();
            if quest.flags.is_empty() {
                opening.splice(0..0, person.pages.iter().cloned());
            }
            data.map_scripts.insert(reward.clone(), text(&opening)?);
            data.map_scripts
                .insert(close.clone(), json!([op("closetext", &[]), op("end", &[])]));
            let mut steps = vec![
                op("faceplayer", &[]),
                op("checkevent", &[&quest.claimed]),
                op("iftrue", &[&again]),
            ];
            for flag in &quest.flags {
                steps.extend([op("checkevent", &[flag]), op("iffalse", &[&hint])]);
            }
            steps.extend([
                op("opentext", &[]),
                op("writetext", &[&reward]),
                op("waitbutton", &[]),
                op("verbosegiveitem", &[&quest.item, &quest.count.to_string()]),
                op("iffalse", &[&close]),
                op("setevent", &[&quest.claimed]),
                op("sjump", &[&close]),
            ]);
            steps
        } else {
            vec![op("jumptextfaceplayer", &[&words])]
        }
    } else {
        vec![op("jumptextfaceplayer", &[&words])]
    };
    data.map_scripts
        .insert(label.to_owned(), Value::Array(code));
    Ok(())
}

pub(crate) fn install_room(
    data: &mut GameDataSet,
    city: &MapModule,
    plan: &DistrictRoom,
    sidewalk: u16,
) -> Result<()> {
    let town = city
        .attributes
        .map_constant
        .as_deref()
        .context("northern town constant")?;
    let name = &plan.name;
    let constant = &plan.constant;
    let script_label = format!("{name}_MapScripts");
    let event_label = format!("{name}_MapEvents");
    let block_label = format!("{name}_Blocks");
    let mut attrs = data.maps["MnInternationalFallsPokecenter1F"]
        .attributes
        .clone();
    attrs
        .map_group_constant
        .clone_from(&city.attributes.map_group_constant);
    attrs.location.clone_from(&city.attributes.location);
    attrs.music.clone_from(&city.attributes.music);
    attrs.tileset_name = "house".into();
    attrs.border_block = 0x0a;
    attrs.width = plan.width();
    attrs.height = plan.height();
    attrs.connections.clear();
    attrs.connection_flags = None;
    attrs.fishing_group = None;
    attrs.map_constant = Some(constant.clone());
    attrs.blocks_label = Some(block_label.clone());
    attrs.map_events_label = Some(event_label.clone());
    attrs.map_scripts_label = Some(script_label.clone());
    let meta = data
        .runtime_map_metadata
        .get(town)
        .context("northern town group")?
        .clone();
    let map_id = data
        .runtime_map_metadata
        .values()
        .filter(|m| m.group_id == meta.group_id)
        .map(|m| m.map_id)
        .max()
        .and_then(|id| id.checked_add(1))
        .context("northern room IDs")?;
    data.runtime_map_metadata.insert(
        constant.clone(),
        RuntimeMapMetadata {
            name: name.clone(),
            constant: constant.clone(),
            map_id,
            width: attrs.width,
            height: attrs.height,
            environment: "INDOOR".into(),
            phone_service: attrs.phone_service,
            ..meta
        },
    );
    data.map_dimensions.insert(
        constant.clone(),
        json!({"width": attrs.width, "height": attrs.height}),
    );
    data.map_blocks
        .insert(block_label, blocks(&plan.blocks()?)?);
    data.map_attributes.insert(name.clone(), attrs);
    data.map_scripts.insert(
        script_label,
        json!([op("def_scene_scripts", &[]), op("def_callbacks", &[])]),
    );
    let x = plan.entry();
    let y = plan.height() * 2 - 1;
    let mut events = vec![
        op("db", &["0", "0"]),
        op("def_warp_events", &[]),
        warp(x, y, town, sidewalk),
        warp(x + 1, y, town, sidewalk),
        warp(x, y - 1, constant, 3),
        op("def_coord_events", &[]),
        op("def_bg_events", &[]),
    ];
    for (i, sign) in plan.signs.iter().enumerate() {
        let label = format!("{name}Read{i}");
        let words = format!("{label}Text");
        let [x, y] = sign.at;
        data.map_scripts.insert(words.clone(), text(&sign.pages)?);
        let code = if let Some(flag) = plan.quest.as_ref().and_then(|q| q.flags.get(i)) {
            vec![
                op("opentext", &[]),
                op("writetext", &[&words]),
                op("waitbutton", &[]),
                op("setevent", &[flag]),
                op("closetext", &[]),
                op("end", &[]),
            ]
        } else {
            vec![op("jumptext", &[&words])]
        };
        data.map_scripts.insert(label.clone(), Value::Array(code));
        events.push(op(
            "bg_event",
            &[&x.to_string(), &y.to_string(), "BGEVENT_READ", &label],
        ));
    }
    events.push(op("def_object_events", &[]));
    let mut people = Vec::new();
    for (i, person) in plan.residents.iter().enumerate() {
        let label = format!("{name}Talk{i}");
        let (actor, row) = resident(
            &label,
            &person.sprite,
            (person.at[0], person.at[1]),
            &person.facing,
        );
        room_dialogue(data, plan, i, &label)?;
        events.push(row);
        people.push(actor);
    }
    data.npcs.insert(name.clone(), json!(people));
    data.map_scripts.insert(event_label, Value::Array(events));
    if let Some(landmark) = data
        .pokegear_landmarks
        .map_to_landmark
        .get(&city.id)
        .cloned()
    {
        data.pokegear_landmarks
            .map_to_landmark
            .insert(name.clone(), landmark);
    }
    let room = data.assemble_map_module_from_compiled_payloads(name)?;
    data.maps.insert(name.clone(), room);
    Ok(())
}

impl GameDataSet {
    /// Add the public northern districts to the shipped Basin towns. This is
    /// intentionally after all earlier save-bound story flags and map edits.
    pub fn materialize_northern_towns(&mut self) -> Result<()> {
        if self.maps.contains_key(&ROOMS[0].name) {
            return Ok(());
        }
        let (Some(gr), Some(falls)) = (self.maps.get(RAPIDS), self.maps.get(FALLS)) else {
            return Ok(());
        };
        if (
            gr.attributes.width,
            gr.attributes.height,
            gr.attributes.tileset_name.as_str(),
            gr.events.warps.len(),
        ) != (24, 24, "mn_winter_grand_rapids", 6)
            || (
                falls.attributes.width,
                falls.attributes.height,
                falls.attributes.tileset_name.as_str(),
                falls.events.warps.len(),
            ) != (16, 14, "mn_international_falls", 4)
        {
            return Ok(());
        }
        // Allocate strictly after the already-installed Ice/Boundary values.
        // New room and object indices likewise append; no prior ID is reused.
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(key, _)| key.starts_with("EVENT_"))
            .filter_map(|(_, val)| u16::try_from(*val).ok())
            .max()
            .context("regional event floor")?;
        for plan in ROOMS.iter() {
            ensure!(
                !self.maps.contains_key(&plan.name)
                    && !self.runtime_map_metadata.contains_key(&plan.constant),
                "occupied northern room {}",
                plan.name
            );
            if let Some(quest) = &plan.quest {
                ensure!(
                    self.items.contains_key(&quest.item),
                    "missing {}",
                    quest.item
                );
                for flag in quest.flags.iter().chain(std::iter::once(&quest.claimed)) {
                    next = next.checked_add(1).context("northern event capacity")?;
                    ensure!(
                        constants
                            .global
                            .insert(flag.clone(), i64::from(next))
                            .is_none(),
                        "occupied {flag}"
                    );
                }
            }
            if let Some(shop) = &plan.shop {
                ensure!(
                    shop.stock.iter().all(|id| self.items.contains_key(id)),
                    "invalid {} stock",
                    shop.id
                );
                ensure!(
                    self.marts
                        .0
                        .insert(shop.id.clone(), shop.stock.clone())
                        .is_none(),
                    "occupied {}",
                    shop.id
                );
            }
        }
        for town in [RAPIDS, FALLS] {
            let mut city = self.maps[town].clone();
            if town == RAPIDS {
                rapids(&mut city);
            } else {
                expand_falls(&mut city);
            }
            let constant = city
                .attributes
                .map_constant
                .clone()
                .context("town constant")?;
            let mut rows: Vec<_> = city
                .map_event_section_commands
                .iter()
                .map(|r| json!({"command":r.command,"args":r.args}))
                .collect();
            let index = rows
                .iter()
                .position(|r| r["command"] == "def_coord_events")
                .context("town warp section")?;
            let mut doors = Vec::new();
            let start = city.events.warps.len() as u16;
            for (i, plan) in ROOMS.iter().filter(|p| p.town == town).enumerate() {
                building(&mut city, plan)?;
                let [x, y] = plan.door;
                let sidewalk = start + i as u16 * 2 + 2;
                doors.push(warp(x, y, &plan.constant, 3));
                doors.push(warp(x, y + 1, &constant, sidewalk));
                install_room(self, &city, plan, sidewalk)?;
            }
            rows.splice(index..index, doors);
            let (id, sprite, at, pages) = if town == RAPIDS {
                (
                    "MN_NEIGHBOR_NORTH_RAPIDS_GUIDE",
                    "SPRITE_TEACHER",
                    (12, 13),
                    vec![
                        vec!["Visit our museum".into(), "and mill workshop.".into()],
                        vec!["The river walk is".into(), "south of the Mart.".into()],
                    ],
                )
            } else {
                (
                    "MN_NEIGHBOR_NORTH_FALLS_GUIDE",
                    "SPRITE_POKEFAN_M",
                    (33, 13),
                    vec![
                        vec!["Weather station".into(), "is up this road.".into()],
                        vec!["Tackle and a warm".into(), "cafe are east.".into()],
                    ],
                )
            };
            ensure!(!occupied(&city, at.0, at.1), "occupied district guide");
            let (actor, row) = resident(id, sprite, at, "DOWN");
            city.objects.push(actor);
            rows.push(row);
            let label = format!("{id}Text");
            city.scripts
                .insert(id.into(), json!([op("jumptextfaceplayer", &[&label])]));
            city.scripts.insert(label, text(&pages)?);
            let meta = self
                .runtime_map_metadata
                .get_mut(&constant)
                .context("town metadata")?;
            meta.width = city.attributes.width;
            meta.height = city.attributes.height;
            self.map_dimensions.insert(
                constant,
                json!({"width": city.attributes.width,"height": city.attributes.height}),
            );
            self.map_attributes
                .insert(town.into(), city.attributes.clone());
            self.publish_street(city, rows)?;
        }
        Ok(())
    }
}

// Two new purpose-built facilities on pre-existing vacant parcels. Append
// after the northern town rewards so all earlier saved event IDs survive.
impl GameDataSet {
    pub fn materialize_medical_device_district(&mut self) -> Result<()> {
        let town = "MnMinneapolis";
        let Some(mut city) = self.maps.get(town).cloned() else {
            return Ok(());
        };
        if city.attributes.tileset_name != "mn_minneapolis_city"
            || (city.attributes.width, city.attributes.height) != (40, 32)
            || self.maps.contains_key(&MED_ROOMS[0].name)
        {
            return Ok(());
        }
        let constant = city
            .attributes
            .map_constant
            .clone()
            .context("city constant")?;
        let tiles = &self.tilesets[&city.attributes.tileset_name].collision;
        for (key, expected) in [
            ("08", ["WALL"; 4]),
            ("11", ["WALL"; 4]),
            ("1a", ["WALL", "WALL", "WALL", "DOOR"]),
            ("01", ["FLOOR"; 4]),
        ] {
            ensure!(
                tiles.get(key).is_some_and(|c| c.as_slice() == expected),
                "medical block {key}"
            );
        }
        // Both parcels previously contained only solid decorative lawn/pines.
        // No existing route changes; the short new north forecourt joins the
        // river walk through its existing eastern passage.
        // Device Works occupies the west-bank lawn above the Field Club; the
        // former southern parcel put its return on Cycle08's street.
        for (x0, y0, w, h) in [(20, 46, 8, 6), (2, 48, 8, 4)] {
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    let b = city.blocks[usize::from(y / 2) * 40 + usize::from(x / 2)];
                    let k = format!("{b:02x}");
                    ensure!(
                        tiles.get(&k).is_some_and(|c| c.as_slice() == ["WALL"; 4])
                            && !occupied(&city, x, y),
                        "medical parcel changed ({x},{y})"
                    );
                }
            }
        }
        // Open this isolated piece as a new two-wide paved forecourt.
        for x in 10..14 {
            cell(&mut city, x, 25, 0x01);
        }
        // Validate both complete facade and approach extents together before
        // allocating IDs or changing any warp. Both approach blocks must be
        // ordinary, unoccupied paving: a cyclist should not share a new
        // building's return pad.
        let mut extents = std::collections::BTreeSet::new();
        for plan in MED_ROOMS.iter() {
            let [x, y] = plan.door;
            let left = x.checked_sub(plan.offset).context("medical door offset")?;
            let top = (y + 1).checked_sub(plan.depth).context("medical roof depth")?;
            for yy in top..=y {
                for xx in left..left + plan.frontage {
                    let b = city.blocks[usize::from(yy / 2) * 40 + usize::from(xx / 2)];
                    ensure!(
                        tiles.get(&format!("{b:02x}")).is_some_and(|c| c.as_slice() == ["WALL"; 4])
                            && !occupied(&city, xx, yy) && extents.insert((xx, yy)),
                        "{} facade occupied ({xx},{yy})", plan.name
                    );
                }
            }
            for yy in y + 1..=y + 2 {
                for xx in (x & !1)..=(x | 1) {
                    let b = city.blocks[usize::from(yy / 2) * 40 + usize::from(xx / 2)];
                    ensure!(
                        b == 0x01 && !occupied(&city, xx, yy) && extents.insert((xx, yy)),
                        "{} return paving occupied ({xx},{yy})", plan.name
                    );
                }
            }
        }
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(key, _)| key.starts_with("EVENT_"))
            .filter_map(|(_, val)| u16::try_from(*val).ok())
            .max()
            .context("medical event floor")?;
        for plan in MED_ROOMS.iter() {
            ensure!(
                !self.maps.contains_key(&plan.name)
                    && !self.runtime_map_metadata.contains_key(&plan.constant),
                "medical map exists"
            );
            let quest = plan.quest.as_ref().context("medical sample quest")?;
            ensure!(
                self.items.contains_key(&quest.item),
                "missing {}",
                quest.item
            );
            for flag in quest.flags.iter().chain(std::iter::once(&quest.claimed)) {
                next = next.checked_add(1).context("medical event capacity")?;
                ensure!(
                    constants
                        .global
                        .insert(flag.clone(), i64::from(next))
                        .is_none(),
                    "occupied medical flag {flag}"
                );
            }
        }
        let mut rows: Vec<_> = city
            .map_event_section_commands
            .iter()
            .map(|r| json!({"command":r.command,"args":r.args}))
            .collect();
        let index = rows
            .iter()
            .position(|r| r["command"] == "def_coord_events")
            .context("Minneapolis warp section")?;
        let start = city.events.warps.len() as u16;
        let mut doors = Vec::new();
        for (i, plan) in MED_ROOMS.iter().enumerate() {
            building(&mut city, plan)?;
            let [x, y] = plan.door;
            cell(&mut city, x / 2, (y + 1) / 2, 0x01);
            let sidewalk = start + i as u16 * 2 + 2;
            doors.push(warp(x, y, &plan.constant, 3));
            doors.push(warp(x, y + 1, &constant, sidewalk));
            install_room(self, &city, plan, sidewalk)?;
        }
        rows.splice(index..index, doors);
        self.publish_street(city, rows)?;
        Ok(())
    }
}

#[cfg(test)]
mod parcel_tests {
    use super::patrol_reserves;

    #[test]
    fn market_cyclist_keeps_its_actual_positive_rectangle() {
        // Existing Market Square loop (east of the river), not an imaginary
        // radius extending across the river into the Pulse Lab parcel.
        let anchor = (38, 44);
        let extent = (15, 3);
        assert!(!patrol_reserves(anchor, extent, (24, 46)));
        assert!(!patrol_reserves(anchor, extent, (27, 49)));
        assert!(patrol_reserves(anchor, extent, (38, 44)));
        assert!(patrol_reserves(anchor, extent, (53, 47)));
        assert!(patrol_reserves(anchor, extent, (45, 46)));
        assert!(!patrol_reserves(anchor, extent, (54, 47)));
    }
}
