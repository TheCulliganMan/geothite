//! A public spur west of Ely. The yard and Dry House are ordinary maps.
//! Only the two counters change function after Hall of Fame induction.
use anyhow::{Context, Result, ensure};
use crystal_core::map::MapConnection;
use serde_json::{Value, json};

use crate::minnesota_talk::northern_towns::install_room;
use crate::minnesota_talk::street_homes::{resident, warp};
use crate::runtime_script_authoring::{command as op, scene_line, scene_pages};
use crate::timber_interiors::northern_towns::SOUDAN;
use crate::{GameDataSet, MapModule, encode_base64_bytes};

/// Lake Vermilion overlook and No. 8 headframe.
pub const MINE: &str = "MnSoudan";
/// Registration and Battle Point counters.
pub const DRY_HOUSE: &str = "MnSoudanDryHouse";
/// Shift registrar, directly across the aisle from the entrance.
pub const REGISTRAR: &str = "MnSoudanDryHouseTalk0";
/// Battle Point clerk on the east side.
pub const EXCHANGE: &str = "MnSoudanDryHouseTalk1";

const ELY: &str = "MnEly";
const CONSTANT: &str = "MN_SOUDAN";
const WIDTH: usize = 20;
const HEIGHT: usize = 18;

// One character per 2x2 block. Public paths loop past the lake and ore
// yard, with a direct two-wide walk from Ely to the registration door.
// The rock breakwater keeps the lake separate from the public paths.
const YARD: [&[u8; WIDTH]; HEIGHT] = [
    b"####################",
    b"#~~~~~~~~~~~~~~~~~~#",
    b"#~~~~~~~~~~~~~~~rr~#",
    b"#~~~~rr##rr#~~rr#r##",
    b"#~~~r#HHHHH#rrS..###",
    b"#~~r#.HHHHH.,ppp.###",
    b"#~r#..HHHHH..pp.r###",
    b"###.,.HHDHH#.pp.,.##",
    b"##..#r..p.Sr.pp..###",
    b"##.ppppppppppppppppp",
    b"###p..r.p..,.p.,####",
    b"##.p,#..p.#..p.r####",
    b"##.p..S.p..#.p..####",
    b"##.ppppppppppp.#####",
    b"###..#.,.#..r..#####",
    b"####r...#.##r#######",
    b"#########r##########",
    b"####################",
];

// These are the native ground, shoreline and house panels in mn_ely_snow.
// The neighbouring town can move a street without repainting this yard.
const PATH: u8 = 0x31;

fn grounds() -> Result<String> {
    let mut blocks = Vec::with_capacity(WIDTH * HEIGHT);
    for row in YARD {
        for &symbol in row {
            let block = match symbol {
                b'#' => 0x83, // pines
                b'.' => 0x0a, // meadow
                b',' => 0x74, // wildflowers
                b'p' => PATH,
                b'~' => 0x43, // open water
                b'r' => 0x13, // granite
                b'S' => 0x08, // sign
                b'H' => 0x85, // solid frontage
                b'D' => 0x8e, // door on SE quadrant
                _ => anyhow::bail!("unrecognized Soudan yard block"),
            };
            blocks.push(block);
        }
    }
    Ok(encode_base64_bytes(&blocks))
}

fn approach(data: &mut GameDataSet, mut ely: MapModule) -> Result<()> {
    ely.blocks[9 * WIDTH..9 * WIDTH + 3].fill(u16::from(PATH));
    ely.blocks[8 * WIDTH + 2] = 0x08;
    ely.attributes.connections.push(MapConnection {
        direction: "west".into(),
        target_map: MINE.into(),
        offset: 0,
    });
    ely.attributes.connection_flags = Some(
        ely.attributes
            .connections
            .iter()
            .map(|c| c.direction.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(" | "),
    );
    let sign = "MnElySoudanSign";
    scene_line(&mut ely, sign)?;
    let mut events = ely
        .map_event_section_commands
        .iter()
        .map(|row| json!({"command": row.command, "args": row.args}))
        .collect::<Vec<_>>();
    let before_people = events
        .iter()
        .position(|row| row["command"] == "def_object_events")
        .context("Ely object section")?;
    events.insert(
        before_people,
        op("bg_event", &["5", "17", "BGEVENT_READ", sign]),
    );
    data.map_attributes.insert(ELY.into(), ely.attributes.clone());
    data.publish_street(ely, events)
}

fn scene(data: &mut GameDataSet, script: &str, command: &str) -> Result<()> {
    let label = format!("{script}Text");
    data.map_scripts.insert(label.clone(), scene_pages(&label)?);
    data.map_scripts
        .insert(script.into(), json!([op(command, &[&label])]));
    Ok(())
}

fn yard_events(data: &mut GameDataSet, events: String) -> Result<()> {
    let [x, y] = SOUDAN.door;
    let mut rows = vec![
        op("db", &["0", "0"]),
        op("def_warp_events", &[]),
        warp(x, y, &SOUDAN.constant, 3),
        warp(x, y + 1, CONSTANT, 2),
        op("def_coord_events", &[]),
        op("def_bg_events", &[]),
    ];
    for (x, y, sign) in [
        ("21", "17", "MnSoudanEntry"),
        ("29", "9", "MnSoudanOverlook"),
        ("13", "25", "MnSoudanOreYard"),
    ] {
        scene(data, sign, "jumptext")?;
        rows.push(op("bg_event", &[x, y, "BGEVENT_READ", sign]));
    }
    rows.push(op("def_object_events", &[]));
    let mut people = Vec::new();
    for (script, sprite, position, facing) in [
        ("MnSoudanGuide", "SPRITE_MN_VAR_FIELD_RANGER", (15, 17), "RIGHT"),
        ("MnSoudanRetiree", "SPRITE_GRAMPS", (29, 11), "UP"),
        ("MnSoudanChallenger", "SPRITE_MN_VAR_QUARRY_WORKER", (9, 22), "DOWN"),
    ] {
        let (person, event) = resident(script, sprite, position, facing);
        people.push(person);
        rows.push(event);
        scene(data, script, "jumptextfaceplayer")?;
    }
    data.npcs.insert(MINE.into(), json!(people));
    data.map_scripts.insert(events, Value::Array(rows));
    Ok(())
}

impl GameDataSet {
    /// Add the Soudan spur after the save-bound town overlays. Append the
    /// two map IDs so all earlier room and warp numbers remain stable.
    /// Returns an error for missing native data on a matching Minnesota map.
    pub fn materialize_soudan(&mut self) -> Result<()> {
        if self.maps.contains_key(MINE) {
            return Ok(());
        }
        let Some(ely) = self.maps.get(ELY).cloned() else {
            return Ok(());
        };
        let mut attrs = ely.attributes.clone();
        if attrs.tileset_name != "mn_ely_snow"
            || (usize::from(attrs.width), usize::from(attrs.height)) != (WIDTH, HEIGHT)
            || attrs.connections.iter().any(|c| c.direction == "west")
        {
            return Ok(());
        }
        ensure!(ely.blocks.len() == WIDTH * HEIGHT, "Ely block count");
        let mut meta = self
            .runtime_map_metadata
            .get(attrs.map_constant.as_deref().context("Ely constant")?)
            .context("Ely map group")?
            .clone();
        meta.map_id = self
            .runtime_map_metadata
            .values()
            .filter(|m| m.group_id == meta.group_id)
            .map(|m| m.map_id)
            .max()
            .and_then(|id| id.checked_add(1))
            .context("Soudan map group full")?;
        meta.name = MINE.into();
        meta.constant = CONSTANT.into();
        self.runtime_map_metadata.insert(CONSTANT.into(), meta);
        self.map_dimensions.insert(
            CONSTANT.into(),
            json!({"width": attrs.width, "height": attrs.height}),
        );
        let blocks = format!("{MINE}_Blocks");
        let events = format!("{MINE}_MapEvents");
        let scripts = format!("{MINE}_MapScripts");
        attrs.map_constant = Some(CONSTANT.into());
        attrs.blocks_label = Some(blocks.clone());
        attrs.map_scripts_label = Some(scripts.clone());
        attrs.map_events_label = Some(events.clone());
        attrs.border_block = 0x83;
        attrs.connection_flags = Some("EAST".into());
        attrs.connections = vec![MapConnection {
            direction: "east".into(),
            target_map: ELY.into(),
            offset: 0,
        }];
        self.map_attributes.insert(MINE.into(), attrs);
        self.map_blocks.insert(blocks, grounds()?);
        let marks = &mut self.pokegear_landmarks.map_to_landmark;
        if let Some(mark) = marks.get(ELY).cloned() {
            marks.insert(MINE.into(), mark);
        }
        self.map_scripts.insert(
            scripts,
            json!([op("def_scene_scripts", &[]), op("def_callbacks", &[])]),
        );
        yard_events(self, events)?;
        let yard = self.assemble_map_module_from_compiled_payloads(MINE)?;
        install_room(self, &yard, &SOUDAN, 2)?;
        self.maps.insert(MINE.into(), yard);
        approach(self, ely)
    }
}
