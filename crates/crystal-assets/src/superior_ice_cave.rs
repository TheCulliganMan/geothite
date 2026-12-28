//! A seasonal North Shore discovery. Only active snowfall opens the cliff; the
//! sheltered return landing is always dry, even after the front has passed.
use crate::minnesota_talk::street_homes::{resident, warp};
use crate::{
    GameDataSet, MapModule,
    runtime_script_authoring::{command as c, refresh_event_section},
};
use anyhow::{Context, Result, ensure};
use crystal_core::{
    map::WarpEvent,
    northstar::weather::Sky,
    systems::time::TimeState,
    world::{
        encounters::WildEncounter,
        map::{OverworldMapData, RuntimeMapMetadata},
    },
};
use serde_json::{Value, json};

pub const EXTERIOR: &str = "MnR11C00R02";
pub const ONE: &str = "MnSuperiorIceCave1F";
pub const TWO: &str = "MnSuperiorIceCaveB1F";
const EXT: &str = "MN_R11_C00R02";
const C1: &str = "MN_SUPERIOR_ICE_CAVE_1F";
const C2: &str = "MN_SUPERIOR_ICE_CAVE_B1F";
pub const MOUTH: (u16, u16) = (26, 21);
pub const LANDING: (u16, u16) = (26, 22);
const INDEX: usize = 10 * 32 + 13;
pub const CLOSED: u16 = 0x72;
pub const OPEN: u16 = 0x73;
const FLAG: &str = "EVENT_MN_SUPERIOR_ICE_CAVE_REWARD";
const REWARD: &str = "NEVERMELTICE";

pub fn gate_index(name: &str, width: u16, height: u16, warps: &[WarpEvent]) -> Option<usize> {
    (name == EXTERIOR
        && (width, height) == (32, 24)
        && warps
            .iter()
            .any(|w| (w.x, w.y) == MOUTH && w.target_map_constant == C1))
    .then_some(INDEX)
}
pub fn gate_block(time: &TimeState) -> u16 {
    if Sky::at(time, EXTERIOR).weather.snowing() {
        OPEN
    } else {
        CLOSED
    }
}

impl GameDataSet {
    pub(crate) fn sync_superior_ice_cave_gate(&self, time: &TimeState, map: &mut OverworldMapData) {
        let Some(room) = self.maps.get(&map.name) else {
            return;
        };
        if let Some(i) = gate_index(
            &map.name,
            room.attributes.width,
            room.attributes.height,
            &room.events.warps,
        ) {
            map.metatile_ids[i] = gate_block(time);
        }
    }
}

// Native ice_path metatile vocabulary: # rugged rock, % alternate rock,
// i natural ice sheet, . traversable rock, L dry ladder, M native trail plaque.
// Two distinct chambers with dry connected edges; ice is explorable without
// requiring Surf or any badge. These are native collision-bearing blocks.
const FLOOR1: [&str; 10] = [
    "##%###%###%###",
    "##....##.....#",
    "#..ii.##.ii.L#",
    "#..ii....ii..#",
    "#.....#......#",
    "###.##...###.#",
    "#...iiii.....#",
    "M.##iiii.##..#", // wall plaque, readable from the original dry aisle
    "#L...........#",
    "###%####%#####",
];
const FLOOR2: [&str; 10] = [
    "###%##%######%",
    "#L...##....###",
    "#.ii..##.ii..#",
    "#.ii.....ii..#",
    "#...####.....#",
    "###....###...#",
    "#....ii....#.#",
    "#.##.ii.##...#",
    "#............#",
    "##%####%###%%#", // twin frost drips mark the optional hidden cache
];

const TRAIL_MARK_PAGES: &[&[&str]] = &[
    &["SUPERIOR ICE CAVE", "Trail marker"],
    &["East ladder goes", "to the lower cave."],
    &["Southwest ladder", "returns to shore."],
    &["Below, find twin", "frost drips on the"],
    &["southeast wall.", "Look behind them."],
];
const NOTICE_PAGES: &[&[&str]] = &[
    &["See that cliff?", "Snowfall opens it."],
    &["Falling snow only.", "Not old snowpack."],
    &["Even if it thaws,", "you can climb out."],
    &["Read the blue", "trail sign inside."],
];

fn text(pages: &[&[&str]]) -> Result<Value> {
    crate::authored_dialogue::compile(
        &pages
            .iter()
            .map(|p| crate::authored_dialogue::AuthoredDialoguePage {
                lines: p.iter().map(|l| l.to_string()).collect(),
            })
            .collect::<Vec<_>>(),
    )
}
fn install_room(
    data: &mut GameDataSet,
    exterior: &MapModule,
    name: &str,
    constant: &str,
    floor: &[&str; 10],
    events: Vec<Value>,
) -> Result<()> {
    let mut attrs = data.maps["MnVoyageursIce1F"].attributes.clone();
    // The real ice_path plaque (4c) and dangling frost (49) are wall
    // decorations with exactly the same collision as the old dark wall (48).
    // Reject a changed tileset rather than creating or blocking walking lanes.
    let bank = &data.tilesets[&attrs.tileset_name];
    ensure!(attrs.tileset_name == "ice_path"
        && ["48", "49", "4c"].iter().all(|id| bank.collision.get(*id)
            .is_some_and(|v| v.as_slice() == ["WALL"; 4])),
        "Superior native plaque and frost marker footing");
    attrs
        .map_group_constant
        .clone_from(&exterior.attributes.map_group_constant);
    attrs.location.clone_from(&exterior.attributes.location);
    attrs.width = 14;
    attrs.height = 10;
    attrs.border_block = 0x48;
    attrs.connections.clear();
    attrs.connection_flags = None;
    attrs.fishing_group = None;
    let block = format!("{name}_Blocks");
    let script = format!("{name}_MapScripts");
    let event = format!("{name}_MapEvents");
    attrs.map_constant = Some(constant.into());
    attrs.blocks_label = Some(block.clone());
    attrs.map_scripts_label = Some(script.clone());
    attrs.map_events_label = Some(event.clone());
    let meta = data.runtime_map_metadata[EXT].clone();
    let map_id = data
        .runtime_map_metadata
        .values()
        .filter(|m| m.group_id == meta.group_id)
        .map(|m| m.map_id)
        .max()
        .and_then(|id| id.checked_add(1))
        .context("Superior room ID")?;
    let mut bytes = Vec::new();
    for row in floor {
        ensure!(
            row.len() == usize::from(attrs.width),
            "Superior room dimensions"
        );
        for tile in row.bytes() {
            bytes.push(match tile {
                b'#' => 0x48,
                b'%' => 0x49,
                b'M' => 0x4c,
                b'.' => 0x02,
                b'i' => 0x1f,
                b'L' => 0x03,
                _ => anyhow::bail!("unknown Superior tile"),
            });
        }
    }
    data.runtime_map_metadata.insert(
        constant.into(),
        RuntimeMapMetadata {
            name: name.into(),
            constant: constant.into(),
            map_id,
            width: attrs.width,
            height: attrs.height,
            environment: "CAVE".into(),
            phone_service: attrs.phone_service,
            ..meta
        },
    );
    data.map_dimensions.insert(
        constant.into(),
        json!({"width":attrs.width,"height":attrs.height}),
    );
    data.map_blocks
        .insert(block, crate::encode_base64_bytes(&bytes));
    data.map_attributes.insert(name.into(), attrs);
    data.map_scripts.insert(
        script,
        json!([c("def_scene_scripts", &[]), c("def_callbacks", &[])]),
    );
    data.map_scripts.insert(event, Value::Array(events));
    data.npcs.insert(name.into(), json!([]));
    if let Some(landmark) = data
        .pokegear_landmarks
        .map_to_landmark
        .get(EXTERIOR)
        .cloned()
    {
        data.pokegear_landmarks
            .map_to_landmark
            .insert(name.into(), landmark);
    }
    let room = data.assemble_map_module_from_compiled_payloads(name)?;
    data.maps.insert(name.into(), room);
    Ok(())
}

impl GameDataSet {
    pub fn materialize_superior_ice_cave(&mut self) -> Result<()> {
        if self.maps.contains_key(ONE) {
            ensure!(self.maps.contains_key(TWO), "partial Superior cave");
            return Ok(());
        }
        let prior = self.maps.get(EXTERIOR).context("Split Rock shore")?.clone();
        ensure!(
            prior.attributes.tileset_name == "mn_north_shore"
                && (prior.attributes.width, prior.attributes.height) == (32, 24)
                && prior.blocks[INDEX] == CLOSED,
            "Superior cave cliff preimage"
        );
        ensure!(self.items.contains_key(REWARD), "Superior ice reward");
        let next = self
            .story_event_script_constants
            .global
            .iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("Superior event flag base")?
            .checked_add(1)
            .context("Superior flag")?;
        u16::try_from(next)?;
        self.story_event_script_constants
            .global
            .insert(FLAG.into(), next);
        let e = u16::try_from(prior.events.warps.len())? + 1;
        let ret = e + 1;
        // 1F: south ladder and safe south arrival; north-east ladder and its
        // safe dry arrival. B1F: northern ladder and safe dry anchor.
        let room1 = vec![
            c("db", &["0", "0"]),
            c("def_warp_events", &[]),
            warp(3, 17, EXT, ret),
            warp(3, 16, EXT, ret),
            warp(25, 5, C2, 2),
            warp(25, 4, C2, 2),
            c("def_coord_events", &[]),
            c("def_bg_events", &[]),
            c(
                "bg_event",
                &["1", "15", "BGEVENT_READ", "MnSuperiorCaveTrailMark"],
            ),
            c("def_object_events", &[]),
        ];
        let room2 = vec![
            c("db", &["0", "0"]),
            c("def_warp_events", &[]),
            warp(3, 3, C1, 4),
            warp(3, 4, C1, 4),
            c("def_coord_events", &[]),
            c("def_bg_events", &[]),
            c(
                "bg_event",
                &["24", "18", "BGEVENT_ITEM", "MnSuperiorCaveCrystalCache"],
            ),
            c("def_object_events", &[]),
        ];
        self.map_scripts.insert(
            "MnSuperiorCaveTrailMarkText".into(),
            text(TRAIL_MARK_PAGES).context("Superior cave trail mark text")?,
        );
        self.map_scripts.insert(
            "MnSuperiorCaveTrailMark".into(),
            json!([c("jumptext", &["MnSuperiorCaveTrailMarkText"])]),
        );
        self.map_scripts.insert(
            "MnSuperiorCaveCrystalCache".into(),
            json!([c("hiddenitem", &[REWARD, FLAG])]),
        );
        install_room(self, &prior, ONE, C1, &FLOOR1, room1)?;
        install_room(self, &prior, TWO, C2, &FLOOR2, room2)?;
        let mut room = prior.clone();
        for (index, (x, y)) in [(e, MOUTH), (ret, LANDING)] {
            room.events.warps.push(WarpEvent {
                index,
                x,
                y,
                target_map_constant: C1.into(),
                target_map: C1.into(),
                target_warp_id: 2,
            });
        }
        let label = "MnSuperiorIceCaveNotice";
        let (actor, _) = resident(label, "SPRITE_POKEFAN_M", (28, 23), "DOWN");
        room.objects.push(actor);
        room.scripts.insert(
            format!("{label}Text"),
            text(NOTICE_PAGES).context("Superior cave notice text")?,
        );
        room.scripts.insert(
            label.into(),
            json!([c("jumptext", &[&format!("{label}Text")])]),
        );
        // Runtime overlays have already restored Split Rock's upper-story
        // ground and trainer posts on the live map. The old split block
        // payload is not authoritative at this stage (tower restoration
        // intentionally edits the live module). Sync those exact live
        // blocks/attributes, rather than resurrecting the packaged wall art.
        // Nothing here edits coast terrain: snowfall substitutes the one
        // gated metatile later when rendering/playing the actual map.
        ensure!(
            prior.blocks.len()
                == usize::from(prior.attributes.width) * usize::from(prior.attributes.height),
            "Superior preserved shore dimensions"
        );
        let live_blocks = prior
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        self.map_blocks.insert(
            prior
                .attributes
                .blocks_label
                .clone()
                .context("shore blocks")?,
            crate::encode_base64_bytes(&live_blocks),
        );
        self.map_attributes
            .insert(EXTERIOR.into(), prior.attributes.clone());
        refresh_event_section(&mut room);
        self.map_scripts.extend(room.scripts.clone());
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            EXTERIOR,
            room.attributes
                .map_scripts_label
                .as_deref()
                .context("shore scripts")?,
            room.attributes
                .map_events_label
                .as_deref()
                .context("shore events")?,
            &room,
        )?;
        self.maps.remove(EXTERIOR);
        let revised = self.assemble_map_module_from_compiled_payloads(EXTERIOR)?;
        ensure!(
            revised.blocks == prior.blocks,
            "Superior preserved shore blocks"
        );
        ensure!(
            revised.attributes == prior.attributes,
            "Superior preserved shore attributes"
        );
        ensure!(
            revised.events.warps == room.events.warps
                && revised.events.warps.starts_with(&prior.events.warps),
            "Superior preserved shore warp prefix and exact cave pair"
        );
        ensure!(
            revised.events.coord_events == prior.events.coord_events
                && revised.events.bg_events == prior.events.bg_events
                && revised.scenes == prior.scenes,
            "Superior preserved shore scenes and coordinate/background events"
        );
        ensure!(
            revised.objects == room.objects && revised.objects.starts_with(&prior.objects),
            "Superior preserved shore actors"
        );
        self.maps.insert(EXTERIOR.into(), revised);
        for (name, template, first) in [
            (ONE, "MnVoyageursIce1F", 39u8),
            (TWO, "MnVoyageursIceB1F", 41u8),
        ] {
            let mut wild = self.wild_encounters[template].clone();
            wild.map_name = name.into();
            wild.zones.clear();
            let species = if name == ONE {
                [
                    "DRIFTPEG",
                    "MITWIST",
                    "RIMEPELT",
                    "SKIMNYMPH",
                    "FENCICLE",
                    "SLUDGESKI",
                    "SKATUFF",
                ]
            } else {
                [
                    "RIMEPELT",
                    "SKATUFF",
                    "FENCICLE",
                    "SLUDGESKI",
                    "SKIMNYMPH",
                    "RIMEGUARD",
                    "MITWIST",
                ]
            };
            if let Some(table) = &mut wild.grass {
                let slots = species
                    .iter()
                    .enumerate()
                    .map(|(i, s)| WildEncounter {
                        level: first + (i / 2) as u8,
                        species: (*s).into(),
                    })
                    .collect::<Vec<_>>();
                table.morning = slots.clone();
                table.day = slots.clone();
                table.night = slots;
            }
            self.wild_encounters.insert(name.into(), wild);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn superior_cave_native_notice_and_trail_mark_compile() -> Result<()> {
        text(TRAIL_MARK_PAGES).context("Superior cave trail mark text")?;
        text(NOTICE_PAGES).context("Superior cave notice text")?;
        assert_eq!(FLOOR1[7].as_bytes()[0], b'M');
        assert_eq!(FLOOR1[7].as_bytes()[1], b'.');
        assert_eq!(&FLOOR2[9].as_bytes()[11..13], b"%%");
        assert_eq!(FLOOR2[8].as_bytes()[12], b'.');
        assert!(FLOOR2.iter().filter(|r| r.contains("%%")).count() == 1);
        Ok(())
    }
}
