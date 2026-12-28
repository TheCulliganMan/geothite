//! Optional destinations: native subquests and repeat services, with no badge gates.
//! Existing object indices, old script bodies and the entire old flag range survive.
use anyhow::{Context, Result, ensure};
use crystal_core::world::encounters::{WildEncounterData, WildEncounterZone};

use crate::{GameDataSet, MapModule};

use crate::runtime_script_authoring::{choice, command as c, put, refresh_event_section};

const MILL: &str = "EVENT_MN_QT_MILL_TUNED";
const FALLS: &str = "EVENT_MN_QT_FALLS_FIELD";
const MOOR: &str = "EVENT_MN_QT_MOOR_PRAIRIE";
const DETROIT: &str = "EVENT_MN_QT_DETROIT_SHORE";
const MILLE: &str = "EVENT_MN_QT_MILLE_BIRDS";
const LEECH: &str = "EVENT_MN_QT_LEECH_PINE";
const ROOST: &str = "EVENT_MN_QT_MILLE_ROOST_VISITED";

impl GameDataSet {
    pub fn materialize_quality_optional_towns(&mut self) -> Result<()> {
        if self.saved_story_event_constant_declares_flag(MILL) {
            return Ok(());
        }
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .unwrap_or(0);
        for flag in [MILL, FALLS, MOOR, DETROIT, MILLE, LEECH, ROOST] {
            next += 1;
            ensure!(next <= i64::from(u16::MAX), "optional town flag capacity");
            ensure!(!constants.global.contains_key(flag), "duplicate {flag}");
            constants.global.insert(flag.into(), next);
        }
        mill(self)?;
        // Small, deliberate local habitats outside all mandatory walkways.
        grass(
            self,
            "MnMoorhead",
            "MnR16C00R00",
            &[(20, 2), (22, 2), (24, 2), (20, 4)],
            "LASSERP",
            "CROWSCARE",
        )?;
        grass(
            self,
            "MnInternationalFalls",
            "MnRainyRiverIcefields",
            &[(8, 12), (10, 12), (12, 12), (8, 14)],
            "MITWIST",
            "MISPAIR",
        )?;
        grass(
            self,
            "MnDetroitLakes",
            "MnDetroitLakesApproach",
            &[(34, 30), (36, 30), (38, 30)],
            "HATCHRUSH",
            "HATCHRUSH",
        )?;
        field(
            self,
            "MnMoorhead",
            "MN_NEIGHBOR_MOORHEAD_NURSERY",
            MOOR,
            None,
            &["LASSERP", "CROWSCARE"],
            "MIRACLE_SEED",
            &[
                "We're restoring",
                "the native prairie.",
                "Find LASSERP by",
                "day or CROWSCARE",
                "after dark in the",
                "north garden.",
                "Bring one here",
                "in your party.",
            ],
            &["That's a native", "prairie partner!", "Take this seed."],
            "MART_MN_QT_PRAIRIE",
            &["HEAL_POWDER", "REVIVAL_HERB", "MAX_REPEL"],
        )?;
        field(
            self,
            "MnInternationalFallsWeatherStation",
            "MnInternationalFallsWeatherStationTalk1",
            FALLS,
            Some("EVENT_MN_EXTRA_FALLS_SKIER"),
            &["MITWIST", "MISPAIR"],
            "NEVERMELTICE",
            &[
                "Field survey!",
                "The west meadow",
                "shelters MITWIST",
                "by day and",
                "MISPAIR at night.",
                "Bring either one",
                "here in your party.",
                "First, show MARIT",
                "your battle skills.",
                "She trains by the",
                "center of town.",
            ],
            &["A fine specimen!", "Take my cold gear."],
            "MART_MN_QT_COLD_GEAR",
            &["ICE_HEAL", "FULL_HEAL", "MAX_REPEL"],
        )?;
        field(
            self,
            "MnDetroitLakesCanoeCabin",
            "MN_DETROIT_CANOE_APPRENTICE",
            DETROIT,
            None,
            &["HATCHRUSH"],
            "QUICK_CLAW",
            &[
                "The beach sandbar",
                "has quick hatchling",
                "POKEMON. Look in",
                "the southeast dune",
                "grass for HATCHRUSH.",
                "Show me one and",
                "I'll share my kit.",
            ],
            &["Quick on its feet!", "This suits it."],
            "MART_MN_QT_CANOE",
            &["FAST_BALL", "LURE_BALL", "MAX_REPEL"],
        )?;
        zone(
            self,
            "MnMilleLacs",
            "MN_QT_MILLE_ROOST",
            [34, 30, 37, 31],
            "DARTDUCK",
            "MOTHOSAIC",
        )?;
        roost(self)?;
        field(
            self,
            "MnMilleLacs",
            "MN_ML_PARK_BIRDER",
            MILLE,
            Some(ROOST),
            &["DARTDUCK", "MOTHOSAIC"],
            "SHARP_BEAK",
            &[
                "Look out at the",
                "small eastern isle.",
                "DARTDUCK visits",
                "during the day.",
                "MOTHOSAIC flies",
                "there at night.",
                "Land on that isle",
                "and walk its grass.",
                "Then bring either",
                "bird or moth here.",
            ],
            &["A lovely sight!", "Take this field kit."],
            "MART_MN_QT_BIRDER",
            &["GREAT_BALL", "ULTRA_BALL", "MAX_REPEL"],
        )?;
        field(
            self,
            "MnLeechLakeFisherHouse",
            "MN_LEECH_SHORE_DIARIST",
            LEECH,
            Some("EVENT_MN_EXTRA_LEECH_ISLAND_NATURALIST"),
            &["LOOBIT", "YODELOON"],
            "SCOPE_LENS",
            &[
                "I keep a record",
                "of the lake birds.",
                "Bring LOOBIT or",
                "YODELOON here,",
                "in your party.",
                "YODELOON nests in",
                "pine island grass.",
                "Reach the island",
                "from its west gap.",
                "KNOX is east of",
                "the rocky ledge.",
                "Win his battle.",
                "Bring either bird",
                "here afterward.",
            ],
            &["Good to see a", "lake bird up close!"],
            "MART_MN_QT_LEECH",
            &["LURE_BALL", "FAST_BALL", "FULL_HEAL"],
        )?;
        Ok(())
    }
}

fn words(room: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    ensure!(!room.scripts.contains_key(label), "duplicate {label}");
    crate::runtime_script_authoring::text(room, label, lines);
    Ok(())
}
fn end_text(room: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    let t = format!("{label}Text");
    words(room, &t, lines)?;
    put(
        room,
        label,
        vec![
            c("writetext", &[&t]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )
}
fn bind(room: &mut MapModule, old: &str, new: &str) -> Result<()> {
    let actor = room
        .objects
        .iter_mut()
        .find(|a| a.script == old)
        .with_context(|| format!("{} / {old}", room.id))?;
    actor.script = new.into();
    Ok(())
}
fn publish(data: &mut GameDataSet, mut room: MapModule) -> Result<()> {
    refresh_event_section(&mut room);
    let id = room.id.clone();
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("town scripts")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("town events")?,
        &room,
    )?;
    data.map_blocks.insert(
        room.attributes
            .blocks_label
            .clone()
            .context("town blocks")?,
        crate::encode_base64_bytes(
            &room
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?,
        ),
    );
    data.maps.remove(&id);
    let mut rebuilt = data.assemble_map_module_from_compiled_payloads(&id)?;
    rebuilt.blocks = room.blocks;
    rebuilt.attributes = room.attributes;
    data.maps.insert(id, rebuilt);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn field(
    data: &mut GameDataSet,
    id: &str,
    actor: &str,
    flag: &str,
    prerequisite: Option<&str>,
    species: &[&str],
    item: &str,
    offer: &[&str],
    thanks: &[&str],
    mart: &str,
    stock: &[&str],
) -> Result<()> {
    for it in std::iter::once(&item).chain(stock.iter()) {
        ensure!(data.items.contains_key(*it), "unknown field item {it}");
    }
    for mon in species {
        ensure!(
            data.pokemon.contains_key(*mon),
            "unknown field species {mon}"
        );
    }
    let mut room = data.maps.get(id).with_context(|| id.to_owned())?.clone();
    let p = flag.trim_start_matches("EVENT_MN_QT_");
    let stem = format!("MnQt{p}");
    let name = |s: &str| format!("{stem}{s}");
    let host = name("Host");
    let info = name("Info");
    let reward = name("Reward");
    let close = name("Close");
    let again = name("Again");
    let shop = name("Shop");
    let prompt = name("Prompt");
    let menu = name("Menu");
    let full = name("Full");
    let prize = name("Prize");
    let story = name("Story");
    words(
        &mut room,
        &prompt,
        &["Field supplies", "are ready.", "Need anything?"],
    )?;
    end_text(&mut room, &info, offer)?;
    end_text(
        &mut room,
        &full,
        &["Your bag is full.", "I'll hold the gift."],
    )?;
    words(&mut room, &prize, thanks)?;
    put(&mut room, &close, vec![c("closetext", &[]), c("end", &[])])?;
    put(
        &mut room,
        &reward,
        vec![
            c("writetext", &[&prize]),
            c("waitbutton", &[]),
            c("verbosegiveitem", &[item, "1"]),
            c("iffalse", &[&full]),
            c("setevent", &[flag]),
            c("sjump", &[&close]),
        ],
    )?;
    put(
        &mut room,
        &story,
        vec![c("closetext", &[]), c("sjump", &[actor])],
    )?;
    choice(
        &mut room,
        &menu,
        &prompt,
        &[
            ("SUPPLIES", &shop),
            ("FIELD NOTES", &info),
            ("LOCAL TALK", &story),
        ],
        &close,
    )?;
    put(&mut room, &again, vec![c("sjump", &[&menu])])?;
    put(
        &mut room,
        &shop,
        vec![
            c("pokemart", &["MARTTYPE_STANDARD", mart]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    let mut rows = vec![
        c("faceplayer", &[]),
        c("opentext", &[]),
        c("checkevent", &[flag]),
        c("iftrue", &[&again]),
    ];
    if let Some(required) = prerequisite {
        ensure!(
            data.saved_story_event_constant_declares_flag(required),
            "unknown trainer receipt {required}"
        );
        rows.extend([c("checkevent", &[required]), c("iffalse", &[&info])]);
    }
    for mon in species {
        rows.extend([c("checkpoke", &[mon]), c("iftrue", &[&reward])]);
    }
    rows.push(c("sjump", &[&info]));
    put(&mut room, &host, rows)?;
    bind(&mut room, actor, &host)?;
    data.marts
        .0
        .insert(mart.into(), stock.iter().map(|s| (*s).into()).collect());
    publish(data, room)
}

fn mill(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps["MnGrandRapidsMillwrightHall"].clone();
    bind(
        &mut room,
        "MnGrandRapidsMillwrightHallTalk0",
        "MnQtMillHost",
    )?;
    words(
        &mut room,
        "MnQtMillStart",
        &[
            "Our working model",
            "has seized. Read",
            "the wheel plate",
            "and sluice plate.",
            "What comes first?",
        ],
    )?;
    words(
        &mut room,
        "MnQtMillSecond",
        &["The axle is free.", "Now where should", "the water go?"],
    )?;
    end_text(
        &mut room,
        "MnQtMillWrong",
        &[
            "That won't work.",
            "Read the model.",
            "Keep the water",
            "moving downstream.",
        ],
    )?;
    end_text(&mut room, "MnQtMillCancel", &["Come back anytime."])?;
    words(
        &mut room,
        "MnQtMillFixed",
        &[
            "The model turns!",
            "Water runs freely.",
            "We tune your",
            "partner's moves",
            "here for 500.",
        ],
    )?;
    words(&mut room, "MnQtMillFee", &["Relearn a move", "for 500?"])?;
    end_text(&mut room, "MnQtMillPoor", &["You need 500."])?;
    end_text(&mut room, "MnQtMillDone", &["A fine tune-up!"])?;
    put(
        &mut room,
        "MnQtMillHost",
        vec![
            c("faceplayer", &[]),
            c("opentext", &[]),
            c("checkevent", &[MILL]),
            c("iftrue", &["MnQtMillService"]),
            c("sjump", &["MnQtMillChoice1"]),
        ],
    )?;
    choice(
        &mut room,
        "MnQtMillChoice1",
        "MnQtMillStart",
        &[
            ("GREASE AXLE", "MnQtMillChoice2"),
            ("DAM WATER", "MnQtMillWrong"),
        ],
        "MnQtMillCancel",
    )?;
    choice(
        &mut room,
        "MnQtMillChoice2",
        "MnQtMillSecond",
        &[
            ("OPEN SLUICE", "MnQtMillRepair"),
            ("BLOCK OUTLET", "MnQtMillWrong"),
        ],
        "MnQtMillCancel",
    )?;
    put(
        &mut room,
        "MnQtMillRepair",
        vec![
            c("setevent", &[MILL]),
            c("writetext", &["MnQtMillFixed"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    put(
        &mut room,
        "MnQtMillService",
        vec![
            c("writetext", &["MnQtMillFee"]),
            c("yesorno", &[]),
            c("iffalse", &["MnQtMillCancel"]),
            c("checkmoney", &["YOUR_MONEY", "500"]),
            c("ifequal", &["HAVE_LESS", "MnQtMillPoor"]),
            c("special", &["MoveReminder"]),
            c("ifnotequal", &["0", "MnQtMillCancel"]),
            c("sjump", &["MnQtMillDone"]),
        ],
    )?;
    publish(data, room)
}

fn grass(
    data: &mut GameDataSet,
    map: &str,
    source: &str,
    blocks: &[(u16, u16)],
    day: &str,
    night: &str,
) -> Result<()> {
    let mut room = data.maps[map].clone();
    let collision = &data.tilesets[&room.attributes.tileset_name].collision;
    ensure!(
        collision
            .get("03")
            .is_some_and(|q| q.iter().all(|s| s == "TALL_GRASS")),
        "no native grass {map}"
    );
    for &(x, y) in blocks {
        let at = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
        let before = room.blocks[at];
        ensure!(
            collision
                .get(&format!("{before:02x}"))
                .is_some_and(|q| q.iter().all(|s| s == "FLOOR")),
            "occupied terrain {map}:{x},{y}"
        );
        for dx in 0..2 {
            for dy in 0..2 {
                let (x, y) = (x + dx, y + dy);
                ensure!(
                    !room.objects.iter().any(|a| (a.x, a.y) == (x, y))
                        && !room.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
                        && !room.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y))
                        && !room
                            .events
                            .coord_events
                            .iter()
                            .any(|a| (a.x, a.y) == (x, y)),
                    "blocked grass {map}:{x},{y}"
                );
            }
        }
        room.blocks[at] = 3;
    }
    publish(data, room)?;
    let original = data
        .wild_encounters
        .get(source)
        .with_context(|| source.to_owned())?;
    let mut table = original.grass.clone().context("local grass table")?;
    let rates = original.grass_rates.clone().context("local grass rate")?;
    // Signature local species high enough to find, but not ubiquitous. Retain
    // the common route slots and the original levels within each time pool.
    for pool in [&mut table.morning, &mut table.day] {
        ensure!(pool.len() == 7, "seven native grass slots");
        pool[3].species = day.into();
    }
    ensure!(table.night.len() == 7, "seven native grass slots");
    table.night[3].species = night.into();
    let target = data
        .wild_encounters
        .entry(map.into())
        .or_insert_with(|| WildEncounterData {
            map_name: map.into(),
            ..Default::default()
        });
    target.grass_rates = Some(rates);
    target.grass = Some(table);
    Ok(())
}

fn zone(
    data: &mut GameDataSet,
    map: &str,
    id: &str,
    rect: [i16; 4],
    day: &str,
    night: &str,
) -> Result<()> {
    let target = data.wild_encounters.get_mut(map).context("local island")?;
    let mut grass = target.grass.clone().context("island grass")?;
    let rates = target.grass_rates.clone().context("island rates")?;
    for pool in [&mut grass.morning, &mut grass.day] {
        ensure!(pool.len() == 7, "day grass");
        pool[3].species = day.into();
    }
    ensure!(grass.night.len() == 7, "night grass");
    grass.night[3].species = night.into();
    target.zones.push(WildEncounterZone {
        id: id.into(),
        min_x: rect[0],
        min_y: rect[1],
        max_x: rect[2],
        max_y: rect[3],
        grass_rates: rates,
        grass,
    });
    Ok(())
}

/// The actual island visit is the field survey, not a generic Pokédex check.
/// Every arrival lane reaches the same one-time scene. Neither the lake
/// derby nor the existing held-item pickup is consumed or replaced.
fn roost(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps["MnMilleLacs"].clone();
    let label = "MnQtRoostArrival";
    let collision = &data.tilesets[&room.attributes.tileset_name].collision;
    for y in 30..=31 {
        for x in 34..=37 {
            let block = room.blocks
                [usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)];
            ensure!(
                collision[&format!("{block:02x}")][usize::from(y % 2 * 2 + x % 2)] == "TALL_GRASS",
                "roost native grass {x},{y}"
            );
            ensure!(
                !room.objects.iter().any(|o| (o.x, o.y) == (x, y))
                    && !room.events.warps.iter().any(|w| (w.x, w.y) == (x, y))
                    && !room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
                    && !room
                        .events
                        .coord_events
                        .iter()
                        .any(|e| (e.x, e.y) == (x, y)),
                "blocked island survey {x},{y}"
            );
            room.events
                .coord_events
                .push(crystal_core::map::CoordEvent {
                    x,
                    y,
                    scene_id: "-1".into(),
                    script_name: label.into(),
                });
        }
    }
    words(
        &mut room,
        "MnQtRoostText",
        &[
            "Wings rustle in",
            "the island grass.",
            "You record the",
            "roost's location.",
            "Show the birder",
            "a local partner!",
        ],
    )?;
    put(&mut room, "MnQtRoostEnd", vec![c("end", &[])])?;
    put(
        &mut room,
        label,
        vec![
            c("checkevent", &[ROOST]),
            c("iftrue", &["MnQtRoostEnd"]),
            c("opentext", &[]),
            c("writetext", &["MnQtRoostText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[ROOST]),
            c("end", &[]),
        ],
    )?;
    publish(data, room)
}
