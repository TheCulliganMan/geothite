//! The two banks of St. Cloud. Append addresses to the installed city so the
//! original eight warp slots, route connections and saved positions stay valid.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::GameDataSet;
use crate::timber_interiors::st_cloud;
use crate::trainer_rematches::command;

const CITY: &str = "MnStCloud";
const TOWN: &str = "MN_ST_CLOUD";
const MART: &str = "MN_ST_CLOUD_MART";
const CAFE: &str = "MART_MN_ST_CLOUD_RIVER_CAFE";
const MENU: [&str; 4] = [
    "MN_CARDAMOM_BUN",
    "MN_BUTTER_ROLL",
    "BERRY_JUICE",
    "FRESH_WATER",
];
const ORIGINAL: &str = "baa84a2e3920665372a7a3d034af5e34431cc1ef583c4f2e00d384410a672ac9";

type Tile = (u16, u16);
type Resident = (Tile, &'static str, &'static str, &'static str);

struct Address {
    name: &'static str,
    constant: &'static str,
    door: Tile,
    people: &'static [Resident],
    fixture: (Tile, &'static str),
}

// Order is persistent. Each door owns the next two exterior warp slots.
const ADDRESSES: &[Address] = &[
    Address {
        name: "MnStCloudCampusLibrary",
        constant: "MN_ST_CLOUD_CAMPUS_LIBRARY",
        door: (7, 3),
        people: &[
            ((3, 3), "TEACHER", "DOWN", "MN_SC_LIBRARIAN"),
            ((8, 4), "SUPER_NERD", "RIGHT", "MN_SC_GEOLOGY_MAJOR"),
        ],
        fixture: ((10, 3), "MN_SC_QUARRY_BOOK"),
    },
    Address {
        name: "MnStCloudStudentFlat",
        constant: "MN_ST_CLOUD_STUDENT_FLAT",
        door: (13, 3),
        people: &[
            ((3, 2), "COOLTRAINER_F", "RIGHT", "MN_SC_FLATMATE"),
            ((8, 3), "ROCKER", "UP", "MN_SC_SKETCHER"),
        ],
        fixture: ((8, 1), "MN_SC_SKETCHBOOK"),
    },
    Address {
        name: "MnStCloudStoneWorks",
        constant: "MN_ST_CLOUD_STONE_WORKS",
        door: (19, 5),
        people: &[
            ((8, 3), "BLACK_BELT", "DOWN", "MN_SC_ENGRAVER"),
            ((4, 3), "YOUNGSTER", "RIGHT", "MN_SC_APPRENTICE"),
        ],
        fixture: ((3, 7), "MN_SC_STONE_SAMPLE"),
    },
    Address {
        name: "MnStCloudRiverCafe",
        constant: "MN_ST_CLOUD_RIVER_CAFE",
        door: (29, 11),
        people: &[
            ((4, 3), "POKEFAN_F", "DOWN", "MN_SC_BAKER"),
            ((9, 5), "GENTLEMAN", "LEFT", "MN_SC_CAFE_GUEST"),
        ],
        fixture: ((2, 4), "MN_SC_PASTRY_CASE"),
    },
    Address {
        name: "MnStCloudDepotDuplex",
        constant: "MN_ST_CLOUD_DEPOT_DUPLEX",
        door: (45, 11),
        people: &[((3, 2), "POKEFAN_M", "DOWN", "MN_SC_NIGHT_PORTER")],
        fixture: ((5, 1), "MN_SC_DUTY_BOARD"),
    },
    Address {
        name: "MnStCloudCutterHome",
        constant: "MN_ST_CLOUD_CUTTER_HOME",
        door: (3, 27),
        people: &[
            ((7, 3), "BEAUTY", "RIGHT", "MN_SC_CARVER"),
            ((2, 2), "TWIN", "DOWN", "MN_SC_CARVERS_KID"),
        ],
        fixture: ((8, 3), "MN_SC_LETTER_BENCH"),
    },
    Address {
        name: "MnStCloudBridgeHouse",
        constant: "MN_ST_CLOUD_BRIDGE_HOUSE",
        door: (17, 27),
        people: &[
            ((2, 4), "SAILOR", "DOWN", "MN_SC_BRIDGE_TENDER"),
            ((7, 4), "LASS", "LEFT", "MN_SC_TENDERS_KID"),
        ],
        fixture: ((1, 5), "MN_SC_BRIDGE_BOOK"),
    },
];

fn warp((x, y): Tile, destination: &str, slot: u16) -> Value {
    command(
        "warp_event",
        &[
            &x.to_string(),
            &y.to_string(),
            destination,
            &slot.to_string(),
        ],
    )
}

fn conversation(id: &str) -> Value {
    let text = format!("{id}Text");
    if id == "MN_SC_BAKER" {
        return json!([
            command("faceplayer", &[]),
            command("opentext", &[]),
            command("writetext", &[&text]),
            command("waitbutton", &[]),
            command("pokemart", &["MARTTYPE_STANDARD", CAFE]),
            command("closetext", &[]),
            command("end", &[]),
        ]);
    }
    json!([command("jumptextfaceplayer", &[&text])])
}

impl GameDataSet {
    pub(super) fn materialize_st_cloud_neighborhoods(&mut self) -> Result<()> {
        let (Some(city), Some(base)) = (self.maps.get(CITY), self.runtime_map_metadata.get(MART))
        else {
            return Ok(());
        };
        // A different shoreline, custom room or extended group owns its own
        // addresses. Never move existing ids to insert the neighborhood.
        if city.attributes.tileset_name != "mn_outdoor_modern_stairs_glacier_rail"
            || (city.attributes.width, city.attributes.height) != (24, 18)
            || city.events.warps.len() != 8
            || self
                .runtime_map_metadata
                .values()
                .any(|m| m.group_id == base.group_id && m.map_id > 5)
            || ADDRESSES.iter().any(|a| {
                self.map_attributes.contains_key(a.name)
                    || self.runtime_map_metadata.contains_key(a.constant)
            })
            || !MENU.iter().all(|item| self.items.contains_key(*item))
            || self.marts.0.contains_key(CAFE)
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
        if format!("{:x}", Sha256::digest(&blocks)) != ORIGINAL {
            return Ok(());
        }
        let events_label = city
            .attributes
            .map_events_label
            .clone()
            .context("city events")?;
        let blocks_label = city
            .attributes
            .blocks_label
            .clone()
            .context("city blocks")?;
        let mut events: Vec<_> = city
            .map_event_section_commands
            .iter()
            .map(|row| json!({"command": row.command, "args": row.args}))
            .collect();
        let split = events
            .iter()
            .position(|c| c["command"] == "def_coord_events")
            .context("end of city warps")?;
        let mut additions = Vec::new();
        let texts: BTreeMap<String, Value> =
            serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/st_cloud.json")))?;
        self.map_scripts.extend(texts);
        self.marts
            .0
            .insert(CAFE.into(), MENU.map(String::from).to_vec());
        // Rows of walkable stone in player coordinates. Keep the Route 6
        // approach and the rock plugs above the bridge tender's house intact.
        // Plain ground also supplies the backdrop between the new gables.
        for (left, right, y) in [
            (6, 14, 4),
            (10, 10, 6),
            (10, 10, 8),
            (18, 18, 6),
            (18, 18, 8),
            (6, 20, 10),
            (26, 44, 12),
            (36, 38, 8),
            (36, 38, 10),
            (2, 2, 28),
            (6, 22, 28),
            (12, 12, 30),
        ] {
            for x in (left..=right).step_by(2) {
                blocks[y / 2 * 24 + x / 2] = 0x01;
            }
        }
        // Granite retaining wall behind the workshop. The railway removes
        // tree canopies under its tracks, including trees under a new roof.
        for y in [0, 2, 4] {
            blocks[y / 2 * 24 + 9..y / 2 * 24 + 12].fill(0x0a);
        }
        // Tie the pocket garden behind the Gym sign into the south walk.
        for (x, y) in [(4, 30), (6, 32), (14, 30)] {
            blocks[y / 2 * 24 + x / 2] = 0x04;
        }
        for (index, address) in (0_u16..).zip(ADDRESSES) {
            let (x, y) = address.door;
            let sidewalk = 10 + 2 * index;
            blocks[usize::from(y / 2 * 24 + x / 2)] = 0x1a;
            additions.push(warp(address.door, address.constant, 3));
            additions.push(warp((x, y + 1), TOWN, sidewalk));
            self.install_st_cloud_room(address, 6 + index, sidewalk)?;
        }
        events.splice(split..split, additions);
        let events = Value::Array(events);
        let city = self.maps.get_mut(CITY).context("St. Cloud")?;
        city.blocks = blocks.iter().copied().map(u16::from).collect();
        city.events = crate::parse_map_events(CITY, &events)?;
        city.map_event_section_commands =
            crate::parse_map_event_section_commands(CITY, &events_label, &events)?;
        self.map_scripts.insert(events_label, events);
        self.map_blocks
            .insert(blocks_label, crate::encode_base64_bytes(&blocks));
        Ok(())
    }

    fn install_st_cloud_room(&mut self, address: &Address, id: u16, sidewalk: u16) -> Result<()> {
        let name = address.name;
        let constant = address.constant;
        let plan = st_cloud::plan(name).context("St. Cloud room plan")?;
        let width = plan.width;
        let height = u16::try_from(plan.blocks.len() / usize::from(width))?;
        let blocks = plan
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let blocks_label = format!("{name}_Blocks");
        let scripts_label = format!("{name}_MapScripts");
        let events_label = format!("{name}_MapEvents");
        let mut attributes = self.map_attributes["MnStCloudMart"].clone();
        attributes.tileset_name = plan.bank.into();
        attributes.map_constant = Some(constant.into());
        attributes.blocks_label = Some(blocks_label.clone());
        attributes.map_scripts_label = Some(scripts_label.clone());
        attributes.map_events_label = Some(events_label.clone());
        attributes.width = width;
        attributes.height = height;
        attributes
            .music
            .clone_from(&self.map_attributes[CITY].music);
        let mut metadata = self.runtime_map_metadata[MART].clone();
        metadata.name = name.into();
        metadata.constant = constant.into();
        metadata.map_id = id;
        metadata.width = width;
        metadata.height = height;
        self.runtime_map_metadata.insert(constant.into(), metadata);
        self.map_attributes.insert(name.into(), attributes);
        self.map_dimensions
            .insert(constant.into(), json!({"width": width, "height": height}));
        self.map_blocks
            .insert(blocks_label, crate::encode_base64_bytes(&blocks));
        if let Some(mark) = self.pokegear_landmarks.map_to_landmark.get(CITY).cloned() {
            self.pokegear_landmarks
                .map_to_landmark
                .insert(name.into(), mark);
        }
        let (x, y) = plan.exit;
        let ((fx, fy), fixture) = address.fixture;
        let mut events = vec![
            command("db", &["0", "0"]),
            command("def_warp_events", &[]),
            warp((x, y), TOWN, sidewalk),
            warp((x + 1, y), TOWN, sidewalk),
            warp((x, y - 1), TOWN, sidewalk),
            command("def_coord_events", &[]),
            command("def_bg_events", &[]),
            command(
                "bg_event",
                &[&fx.to_string(), &fy.to_string(), "BGEVENT_READ", fixture],
            ),
            command("def_object_events", &[]),
        ];
        self.map_scripts.insert(
            fixture.into(),
            json!([command("jumptext", &[&format!("{fixture}Text")])]),
        );
        let mut people = Vec::new();
        for &((px, py), role, facing, script) in address.people {
            let sprite = format!("SPRITE_{role}");
            let pose = format!("SPRITEMOVEDATA_STANDING_{facing}");
            events.push(command(
                "object_event",
                &[
                    &px.to_string(),
                    &py.to_string(),
                    &sprite,
                    &pose,
                    "0",
                    "0",
                    "-1",
                    "-1",
                    "0",
                    "OBJECTTYPE_SCRIPT",
                    "0",
                    script,
                    "-1",
                ],
            ));
            people.push(json!({
                "x": px, "y": py, "sprite": sprite, "sprite_has_facings": true,
                "spritemovedata": pose, "move_range_x": 0, "move_range_y": 0,
                "hram_x": -1, "hram_y": -1, "pal": 0, "object_type": "OBJECTTYPE_SCRIPT",
                "radius": 0, "script": script, "label": null, "event_flag": "-1",
                "object_identifier": script, "sightline_direction_override": null,
            }));
            self.map_scripts.insert(script.into(), conversation(script));
        }
        self.npcs.insert(name.into(), Value::Array(people));
        self.map_scripts.insert(events_label, Value::Array(events));
        self.map_scripts.insert(
            scripts_label,
            json!([
                command("def_scene_scripts", &[]),
                command("def_callbacks", &[]),
            ]),
        );
        let room = self.assemble_map_module_from_compiled_payloads(name)?;
        self.maps.insert(name.into(), room);
        Ok(())
    }
}
