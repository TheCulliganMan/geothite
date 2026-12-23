//! Append ordinary numbered road trainers without renumbering existing map objects.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use crystal_core::map::{MapEventSectionCommand, ObjectEvent};
use crystal_core::models::{PARTY_SIZE, Trainer, TrainerPartyPokemon};
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::northstar_regional_roster::RegionalRoster;
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recruit {
    pub(super) map: String,
    pub(super) id: String,
    pub(super) template: String,
    pub(super) name: String,
    pub(super) tile: [u16; 2],
    pub(super) facing: String,
    pub(super) range: u16,
    pub(super) party: Vec<(String, u8)>,
    pub(super) seen: Vec<String>,
    pub(super) won: Vec<String>,
    pub(super) lost: Vec<String>,
    pub(super) after: Vec<String>,
}

#[derive(Default)]
struct Additions {
    actors: Vec<ObjectEvent>,
    scripts: BTreeMap<String, Value>,
}

fn numbers(id: &str) -> Result<(&str, &str)> {
    let (road, number) = id
        .strip_prefix("MN_R")
        .and_then(|tail| tail.split_once("_T"))
        .with_context(|| format!("expected a numbered Minnesota road trainer: {id}"))?;
    for part in [road, number] {
        ensure!(
            part.len() == 2 && part != "00" && part.bytes().all(|b| b.is_ascii_digit()),
            "invalid numbered road trainer {id}"
        );
    }
    Ok((road, number))
}

// Prefer appending to the native namespace. A reserved high value must not
// prevent use of a free, nonzero index below it.
fn reserve(used: &mut BTreeSet<u16>, limit: u16) -> Result<i64> {
    let next = used
        .last()
        .copied()
        .unwrap_or_default()
        .checked_add(1)
        .filter(|n| *n <= limit)
        .or_else(|| (1..=limit).find(|n| !used.contains(n)))
        .context("no free native indices")?;
    used.insert(next);
    Ok(i64::from(next))
}

// Other overlays can own flags without a numeric constant. Collect their
// references once at load time, even for a large group of road recruits.
fn road_flags(data: &GameDataSet) -> BTreeSet<&str> {
    let mut flags = BTreeSet::new();
    for room in data.maps.values() {
        flags.extend(room.trainer_scripts.values().map(|r| r.event_flag.as_str()));
        flags.extend(room.scripted_trainer_battles.iter().map(|b| b.request.event_flag.as_str()));
        flags.extend(room.script_flag_commands.iter().map(|c| c.flag_id.as_str()));
        flags.extend(room.objects.iter().map(|o| o.event_flag.as_str()));
    }
    if let Some(global) = &data.global_scripts {
        flags.extend(global.script_flag_commands.iter().map(|c| c.flag_id.as_str()));
    }
    flags.extend(data.initialize_events.event_flags.iter().map(String::as_str));
    flags
}

fn victory_flag(data: &GameDataSet, row: &Recruit, used: &BTreeSet<&str>) -> Result<String> {
    let (road, number) = numbers(&row.id)?;
    let flag = format!("EVENT_MN_R{road}_TRAINER_{number}");
    ensure!(
        row.map.starts_with(&format!("MnR{road}C"))
            && !data.saved_story_event_constant_declares_flag(&flag)
            && !used.contains(flag.as_str()),
        "occupied or mismatched trainer flag {flag}"
    );
    Ok(flag)
}

fn check_tile(room: &MapModule, pending: &[ObjectEvent], row: &Recruit) -> Result<()> {
    let tile = row.tile;
    ensure!(
        room.objects.len() + pending.len() < MAX_MAP_OBJECTS
            && tile[0] / 2 < room.attributes.width
            && tile[1] / 2 < room.attributes.height
            && !room.objects.iter().chain(pending).any(|o| {
                [o.x, o.y] == tile || o.object_identifier.as_ref() == Some(&row.id)
            })
            && !room.events.warps.iter().any(|e| [e.x, e.y] == tile)
            && !room.events.coord_events.iter().any(|e| [e.x, e.y] == tile)
            && !room.events.bg_events.iter().any(|e| [e.x, e.y] == tile),
        "invalid or occupied trainer tile for {}",
        row.id
    );
    Ok(())
}

fn team(data: &GameDataSet, row: &Recruit, active: &BTreeSet<String>) -> Result<Trainer> {
    let template = data
        .trainers
        .get(&row.template)
        .with_context(|| format!("missing road trainer {}", row.template))?;
    ensure!(
        (1..=10).contains(&row.name.len())
            && !row.name.trim().is_empty()
            && row.name.is_ascii()
            && !row.name.chars().any(char::is_control),
        "invalid trainer name"
    );
    ensure!(
        (1..=PARTY_SIZE).contains(&row.party.len()),
        "invalid party size"
    );
    let dvs = template.party.first().context("road trainer DVs")?.dvs;
    let mut party = Vec::with_capacity(row.party.len());
    let mut seen = BTreeSet::new();
    for (species, level) in &row.party {
        ensure!(
            seen.insert(species)
                && (1..=100).contains(level)
                && active.contains(species)
                && active.contains(&data.rematch_evolved_species(species, 100)?),
            "invalid Minnesota partner or evolution: {species} at level {level}"
        );
        let partner = data.create_pokemon(species, *level, dvs)?;
        party.push(TrainerPartyPokemon {
            species: species.clone(),
            level: *level,
            moves: partner.moves,
            dvs,
            item: None,
        });
    }
    Ok(Trainer {
        name: row.name.to_ascii_uppercase(),
        trainer_id: row.id.clone(),
        trainer_class: template.trainer_class.clone(),
        party,
        win_quote: String::new(),
        lose_quote: String::new(),
        items: Vec::new(),
        base_reward: template.base_reward,
        ai_move_flags: template.ai_move_flags,
        ai_item_switch_flags: template.ai_item_switch_flags,
        encounter_music: template.encounter_music.clone(),
        ai_layers: template.ai_layers.clone(),
    })
}

fn actor(data: &GameDataSet, row: &Recruit, class: &str) -> Result<ObjectEvent> {
    let (road, _) = numbers(&row.template)?;
    let prefix = format!("MnR{road}C");
    let source = data
        .maps
        .values()
        .filter(|room| room.id.starts_with(&prefix))
        .find_map(|room| {
            let request = room.trainer_scripts.get(&row.template)?;
            room.objects.iter().find(|object| {
                request.trainer_class == class
                    && request.trainer_id == row.template
                    && object.script == row.template
                    && object.object_type == "OBJECTTYPE_TRAINER"
            })
        })
        .with_context(|| format!("missing road trainer actor {}", row.template))?;
    ensure!(
        matches!(row.facing.as_str(), "UP" | "DOWN" | "LEFT" | "RIGHT"),
        "invalid trainer facing"
    );
    Ok(ObjectEvent {
        sprite: source.sprite.clone(),
        sprite_has_facings: source.sprite_has_facings,
        x: row.tile[0],
        y: row.tile[1],
        spritemovedata: format!("SPRITEMOVEDATA_STANDING_{}", row.facing),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: source.pal,
        object_type: "OBJECTTYPE_TRAINER".into(),
        radius: row.range,
        script: row.id.clone(),
        label: None,
        // Winning changes the trainer's dialogue. It never hides the actor.
        event_flag: "-1".into(),
        object_identifier: Some(row.id.clone()),
        sightline_direction_override: Some(row.facing.clone()),
    })
}

fn event(actor: &ObjectEvent, command_index: usize) -> MapEventSectionCommand {
    MapEventSectionCommand {
        command: "object_event".into(),
        command_index,
        args: vec![
            actor.x.to_string(),
            actor.y.to_string(),
            actor.sprite.clone(),
            actor.spritemovedata.clone(),
            actor.move_range_x.to_string(),
            actor.move_range_y.to_string(),
            actor.hram_x.to_string(),
            actor.hram_y.to_string(),
            actor.pal.to_string(),
            actor.object_type.clone(),
            actor.radius.to_string(),
            actor.script.clone(),
            actor.event_flag.clone(),
        ],
    }
}

fn scripts(row: &Recruit, class: &str, flag: &str) -> Result<BTreeMap<String, Value>> {
    let id = &row.id;
    let seen = format!("{id}Seen");
    let won = format!("{id}Won");
    let lost = format!("{id}Lost");
    let after = format!("{id}After");
    let revisit = format!("{id}ReturnText");
    let mut scripts = BTreeMap::new();
    scripts.insert(
        id.clone(),
        json!([command(
            "trainer",
            &[class, id, flag, &seen, &won, &lost, &after]
        )]),
    );
    scripts.insert(
        after,
        json!([
            command("endifjustbattled", &[]),
            command("jumptextfaceplayer", &[&revisit])
        ]),
    );
    for (label, lines) in [
        (seen, &row.seen),
        (won, &row.won),
        (lost, &row.lost),
        (revisit, &row.after),
    ] {
        let pages: Vec<_> = lines
            .chunks(2)
            .map(|page| AuthoredDialoguePage {
                lines: page.to_vec(),
            })
            .collect();
        scripts.insert(label, compile(&pages)?);
    }
    Ok(scripts)
}

/// Register each victory in the same namespace as the pack's authored trainers.
/// Prepare all recruits against the original data before extending any map.
pub(super) fn install(data: &mut GameDataSet, recruits: &[Recruit]) -> Result<()> {
    if recruits.is_empty() {
        return Ok(());
    }
    let mut active = RegionalRoster::current()?.allowed;
    let installed: BTreeSet<_> = data.minnesota_dex_members().collect();
    active.retain(|species| installed.contains(species.as_str()));

    let constants = &data.story_event_script_constants;
    let mut events = constants
        .global
        .iter()
        .chain(constants.maps.values().flatten())
        .filter(|(key, _)| key.starts_with("EVENT_"))
        .filter_map(|(_, value)| u16::try_from(*value).ok())
        .collect();
    let mut class_numbers = BTreeMap::<&str, BTreeSet<u16>>::new();
    for trainer in data.trainers.trainers.values() {
        let numbers = class_numbers.entry(&trainer.trainer_class).or_default();
        if let Some(&number) = constants.global.get(&trainer.trainer_id)
            && let Ok(index) = u8::try_from(number)
        {
            numbers.insert(u16::from(index));
        }
    }

    let flags = road_flags(data);
    let mut maps = BTreeMap::<&str, Additions>::new();
    let mut trainers = Vec::new();
    let mut aliases = BTreeMap::new();
    for row in recruits {
        let id = &row.id;
        ensure!(
            data.trainers.get(id).is_none()
                && !aliases.contains_key(id)
                && !data.saved_story_event_constant_declares_flag(id),
            "occupied trainer identity {id}"
        );
        let flag = victory_flag(data, row, &flags)?;
        let room = data.maps.get(&row.map).context("numbered road map")?;
        let additions = maps.entry(&row.map).or_default();
        check_tile(room, &additions.actors, row)?;

        let trainer = team(data, row, &active).with_context(|| format!("team for {id}"))?;
        let class = &trainer.trainer_class;
        let actor = actor(data, row, class)?;
        let scripts = scripts(row, class, &flag).with_context(|| format!("scripts for {id}"))?;
        for label in scripts.keys() {
            ensure!(
                !room.scripts.contains_key(label)
                    && !data.map_scripts.contains_key(label)
                    && !data.asm_text.contains_key(label)
                    && !data
                        .global_scripts
                        .as_ref()
                        .is_some_and(|g| g.scripts.contains_key(label)),
                "occupied road trainer script {label}"
            );
        }
        let numbers = class_numbers
            .get_mut(class.as_str())
            .context("native trainer class")?;
        aliases.insert(flag, reserve(&mut events, u16::MAX)?);
        aliases.insert(id.clone(), reserve(numbers, u16::from(u8::MAX))?);
        additions.actors.push(actor);
        additions.scripts.extend(scripts);
        trainers.push(trainer);
    }

    for (name, Additions { actors, scripts }) in maps {
        let room = data.maps.get_mut(name).context("numbered road map")?;
        room.trainer_scripts
            .extend(crate::parse_trainer_scripts(name, &scripts)?);
        room.script_object_commands
            .extend(crate::parse_script_object_commands(name, &scripts)?);
        room.script_text_commands
            .extend(crate::parse_script_text_commands(name, &scripts)?);
        room.script_text_bodies
            .extend(crate::parse_script_text_bodies(name, &scripts)?);
        room.script_runtime_commands
            .extend(crate::parse_script_runtime_commands(name, &scripts)?);
        room.script_control_commands
            .extend(crate::parse_script_control_commands(name, &scripts)?);
        data.map_scripts.extend(scripts.clone());
        room.scripts.extend(scripts);
        // Saved object slots use one-based indices into this exact sequence.
        for actor in actors {
            let rows = &mut room.map_event_section_commands;
            rows.push(event(&actor, rows.len()));
            room.objects.push(actor);
        }
    }
    data.story_event_script_constants.global.extend(aliases);
    for trainer in trainers {
        data.trainers.insert(trainer)?;
    }
    Ok(())
}
