//! Duluth's hillside, working harbor and Point on installed Shores packs.
//! New doors and talkers append to the town's records. Never rebuild the
//! original actors, their voluntary battles, the inlet or the harbor story.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::timber_interiors::duluth;
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

#[path = "duluth_neighborhoods/addresses.rs"]
mod addresses;
#[path = "duluth_neighborhoods/landmarks.rs"]
mod landmarks;
use addresses::{HOMES, Home, OUTSIDE, PARKS, Resident, Tile, VISITORS, WALKS};

const TOWN: &str = "MnDuluth";
const CITY: &str = "MN_DULUTH";
const MART: &str = "MN_DULUTH_MART";
const BLOCKS: &str = "624e061dfbc448af7592cb9ba8fbb837399ae4ba5805bca069086b01d6fdf511";

fn warp((x, y): Tile, target: &str, index: u16) -> Value {
    command(
        "warp_event",
        &[&x.to_string(), &y.to_string(), target, &index.to_string()],
    )
}

fn streets(blocks: &mut [u8]) {
    let at = |x: u16, y: u16| usize::from(y / 2) * 64 + usize::from(x / 2);
    // Connect the back lane above Union Hall, orchard spur off the eastern
    // stairs, Music House walk to the Mart, and the Lakewalk garden.
    for (x1, x2, y) in [
        (16, 28, 24),
        (28, 28, 22),
        (28, 28, 20),
        (118, 120, 10),
        (118, 118, 12),
        (96, 98, 24),
        (98, 98, 26),
        (74, 76, 32),
        (76, 76, 34),
        (76, 76, 36),
        (76, 76, 38),
        (110, 112, 36),
        (108, 112, 38),
        (86, 86, 78),
        (18, 18, 56),
        (18, 24, 58),
        (44, 44, 52),
    ] {
        blocks[at(x1, y)..=at(x2, y)].fill(0x01);
    }
    for (x, y) in [
        (122, 10),
        (30, 24),
        (20, 26),
        (26, 26),
        (46, 52),
        (114, 62),
        (114, 36),
        (74, 34),
        (96, 26),
    ] {
        blocks[at(x, y)] = 0x04;
    }
    for &((x, y), ..) in OUTSIDE {
        blocks[at(x, y)] = 0x02;
    }
    for home in HOMES {
        let (x, y) = home.door;
        blocks[at(x, y)] = 0x1a;
    }
}

pub(super) fn is_neighbor(id: &str) -> bool {
    id.starts_with("MN_DL_")
        && OUTSIDE
            .iter()
            .chain(PARKS)
            .chain(WALKS.iter().map(|(person, _)| person))
            .chain(VISITORS.iter().map(|(_, person)| person))
            .chain(HOMES.iter().flat_map(|home| home.people))
            .any(|person| person.3 == id)
}

fn talker(((x, y), sprite, facing, id): Resident, events: &mut Vec<Value>) -> ObjectEvent {
    let sprite = format!("SPRITE_{sprite}");
    let (pose, (move_range_x, move_range_y)) = match WALKS.iter().find(|(walker, _)| walker.3 == id)
    {
        Some((_, range)) => ("SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW".into(), *range),
        None => (format!("SPRITEMOVEDATA_STANDING_{facing}"), (0, 0)),
    };
    let (actor, event) = super::street_homes::resident_event(
        id,
        &sprite,
        (x, y),
        pose,
        (move_range_x, move_range_y),
    );
    events.push(event);
    actor
}

fn lines(id: &str, action: &str, words: &BTreeMap<String, Value>) -> Result<[(String, Value); 2]> {
    let label = format!("{id}Text");
    let text = words
        .get(&label)
        .with_context(|| format!("Duluth text for {id}"))?;
    Ok([
        (id.into(), json!([command(action, &[&label])])),
        (label, text.clone()),
    ])
}

// The split event list drives incoming warps. Keep that list, the numbered
// command rows and the loaded map synchronized after adding doors or people.
fn add_neighbors(
    data: &mut GameDataSet,
    name: &str,
    people: &[Resident],
    entrances: Vec<Value>,
    words: &BTreeMap<String, Value>,
) -> Result<()> {
    let map = data
        .maps
        .get_mut(name)
        .context("Duluth street or business")?;
    let label = map
        .attributes
        .map_events_label
        .clone()
        .context("Duluth event list")?;
    let mut rows: Vec<_> = map
        .map_event_section_commands
        .iter()
        .map(|row| json!({"command":row.command,"args":row.args}))
        .collect();
    if !entrances.is_empty() {
        let end = rows
            .iter()
            .position(|row| row["command"] == "def_coord_events")
            .context("Duluth warp section")?;
        rows.splice(end..end, entrances);
    }
    let mut scripts = BTreeMap::new();
    for &person in people {
        scripts.extend(lines(person.3, "jumptextfaceplayer", words)?);
        map.objects.push(talker(person, &mut rows));
    }
    let events = Value::Array(rows);
    map.map_event_section_commands =
        crate::parse_map_event_section_commands(name, &label, &events)?;
    if name == TOWN {
        map.events = crate::parse_map_events(name, &events)?;
    }
    map.script_text_bodies
        .extend(crate::parse_script_text_bodies(name, &scripts)?);
    map.script_text_commands
        .extend(crate::parse_script_text_commands(name, &scripts)?);
    map.script_runtime_commands
        .extend(crate::parse_script_runtime_commands(name, &scripts)?);
    map.script_control_commands
        .extend(crate::parse_script_control_commands(name, &scripts)?);
    map.script_object_commands
        .extend(crate::parse_script_object_commands(name, &scripts)?);
    data.npcs
        .insert(name.into(), serde_json::to_value(&map.objects)?);
    data.map_scripts.insert(label, events);
    data.map_scripts.extend(scripts.clone());
    map.scripts.extend(scripts);
    Ok(())
}

fn vacant(data: &GameDataSet, room: &MapModule, point: Tile, terrain: &str) -> bool {
    let (x, y) = point;
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let offset = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    let Some(block) = room.blocks.get(offset) else {
        return false;
    };
    data.tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|tiles| tiles.collision.get(&format!("{block:02x}")))
        .and_then(|cells| cells.get(usize::from(y % 2 * 2 + x % 2)))
        .is_some_and(|t| t == terrain)
        && !room
            .objects
            .iter()
            .any(|o| o.x.abs_diff(x) <= o.move_range_x && o.y.abs_diff(y) <= o.move_range_y)
        && !room.events.warps.iter().any(|w| (w.x, w.y) == point)
        && !room.events.bg_events.iter().any(|e| (e.x, e.y) == point)
        && !room.events.coord_events.iter().any(|e| (e.x, e.y) == point)
}

impl GameDataSet {
    pub(super) fn materialize_duluth_neighborhoods(&mut self) -> Result<()> {
        let (Some(city), Some(mart)) = (self.maps.get(TOWN), self.runtime_map_metadata.get(MART))
        else {
            return Ok(());
        };
        if city.attributes.tileset_name != "mn_duluth_expanded"
            || (city.attributes.width, city.attributes.height) != (64, 46)
            || city.events.warps.len() != 76
            || city.objects.len() < 32
            || mart.group_id != 68
            || !self.map_attributes.contains_key("MnDuluthMart")
            || self
                .runtime_map_metadata
                .values()
                .any(|m| m.group_id == 68 && m.map_id > 48)
            || HOMES.iter().any(|h| {
                self.map_attributes.contains_key(h.name)
                    || self.runtime_map_metadata.contains_key(h.constant)
                    || !vacant(self, city, h.door, "WALL")
            })
            || OUTSIDE.iter().any(|p| !vacant(self, city, p.0, "WALL"))
        {
            return Ok(());
        }
        let Ok(mut blocks) = city
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()
        else {
            return Ok(());
        };
        if format!("{:x}", Sha256::digest(&blocks)) != BLOCKS {
            return Ok(());
        }
        let label = city
            .attributes
            .blocks_label
            .clone()
            .context("Duluth blocks")?;
        let words: BTreeMap<String, Value> =
            serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/duluth.json")))?;
        // Respect newer or independently scripted residents.
        if words.keys().any(|key| {
            self.map_scripts.contains_key(key)
                || key
                    .strip_suffix("Text")
                    .is_some_and(|id| self.map_scripts.contains_key(id))
        }) {
            return Ok(());
        }
        streets(&mut blocks);
        let mut visits = landmarks::install(self, &mut blocks)?;
        self.map_blocks
            .insert(label, crate::encode_base64_bytes(&blocks));
        self.maps.get_mut(TOWN).context("Duluth")?.blocks =
            blocks.into_iter().map(u16::from).collect();
        let mut doors = Vec::new();
        for (i, home) in (0_u16..).zip(HOMES) {
            let (x, y) = home.door;
            let return_slot = 78 + i * 2;
            doors.push(warp(home.door, home.constant, 3));
            doors.push(warp((x, y + 1), CITY, return_slot));
            self.add_duluth_home(home, 49 + i, return_slot, &words)?;
        }
        let mut outside = OUTSIDE.to_vec();
        let clear = |point| vacant(self, &self.maps[TOWN], point, "FLOOR");
        outside.extend(PARKS.iter().copied().filter(|p| clear(p.0)));
        for &(walker, (w, h)) in WALKS {
            let (x, y) = walker.0;
            if (x..=x + w).all(|i| (y..=y + h).all(|j| clear((i, j)))) {
                outside.push(walker);
            }
        }
        doors.append(&mut visits);
        add_neighbors(self, TOWN, &outside, doors, &words)?;
        for &(name, person) in VISITORS {
            if self
                .maps
                .get(name)
                .is_some_and(|room| vacant(self, room, person.0, "FLOOR"))
            {
                add_neighbors(self, name, &[person], vec![], &words)?;
            }
        }
        Ok(())
    }

    fn register_duluth_room(
        &mut self,
        name: &str,
        constant: &str,
        id: u16,
        plan: &crate::timber_interiors::st_cloud::Plan,
    ) -> Result<String> {
        let width = plan.width;
        let height = u16::try_from(plan.blocks.len() / usize::from(width))?;
        let bytes = plan
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let blocks = format!("{name}_Blocks");
        let events = format!("{name}_MapEvents");
        let scripts = format!("{name}_MapScripts");
        let mut attrs = self.map_attributes["MnDuluthMart"].clone();
        attrs.width = width;
        attrs.height = height;
        attrs.tileset_name = plan.bank.into();
        attrs.music.clone_from(&self.maps[TOWN].attributes.music);
        attrs.map_constant = Some(constant.into());
        attrs.blocks_label = Some(blocks.clone());
        attrs.map_events_label = Some(events.clone());
        attrs.map_scripts_label = Some(scripts.clone());
        let mut meta = self.runtime_map_metadata[MART].clone();
        meta.constant = constant.into();
        meta.name = name.into();
        meta.map_id = id;
        meta.width = width;
        meta.height = height;
        self.runtime_map_metadata.insert(constant.into(), meta);
        self.map_attributes.insert(name.into(), attrs);
        self.map_dimensions
            .insert(constant.into(), json!({"width":width,"height":height}));
        self.map_blocks
            .insert(blocks, crate::encode_base64_bytes(&bytes));
        if let Some(mark) = self.pokegear_landmarks.map_to_landmark.get(TOWN).cloned() {
            self.pokegear_landmarks
                .map_to_landmark
                .insert(name.into(), mark);
        }
        self.map_scripts.insert(
            scripts,
            json!([
                command("def_scene_scripts", &[]),
                command("def_callbacks", &[])
            ]),
        );
        Ok(events)
    }

    fn add_duluth_home(
        &mut self,
        home: &Home,
        id: u16,
        return_slot: u16,
        words: &BTreeMap<String, Value>,
    ) -> Result<()> {
        let name = home.name;
        let plan = duluth::plan(name).context("Duluth house plan")?;
        let events = self.register_duluth_room(name, home.constant, id, &plan)?;
        let (x, y) = plan.exit;
        let ((fx, fy), fixture) = home.fixture;
        let mut rows = vec![
            command("db", &["0", "0"]),
            command("def_warp_events", &[]),
            warp((x, y), CITY, return_slot),
            warp((x + 1, y), CITY, return_slot),
            warp((x, y - 1), CITY, return_slot),
            command("def_coord_events", &[]),
            command("def_bg_events", &[]),
            command(
                "bg_event",
                &[&fx.to_string(), &fy.to_string(), "BGEVENT_READ", fixture],
            ),
            command("def_object_events", &[]),
        ];
        self.map_scripts.extend(lines(fixture, "jumptext", words)?);
        let mut people = Vec::new();
        for &person in home.people {
            self.map_scripts
                .extend(lines(person.3, "jumptextfaceplayer", words)?);
            people.push(talker(person, &mut rows));
        }
        self.npcs.insert(name.into(), serde_json::to_value(people)?);
        self.map_scripts.insert(events, Value::Array(rows));
        let room = self.assemble_map_module_from_compiled_payloads(name)?;
        ensure!(
            room.script_text_bodies.len() == home.people.len() + 1,
            "Duluth dialogue for {name}"
        );
        self.maps.insert(name.into(), room);
        Ok(())
    }
}
