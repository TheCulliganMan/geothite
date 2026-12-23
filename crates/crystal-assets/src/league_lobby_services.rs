//! The last stop for care, party changes and supplies before registration.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::map::{BackgroundEvent, MapEventSectionCommand};
use serde_json::{Value, json};

use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

const MART: &str = "MART_MN_LEAGUE";
const STOCK: [&str; 16] = [
    "FULL_RESTORE",
    "REVIVE",
    "FULL_HEAL",
    "HYPER_POTION",
    "MAX_POTION",
    "GOLD_BERRY",
    "MYSTERYBERRY",
    "X_ATTACK",
    "X_DEFEND",
    "X_SPEED",
    "X_SPECIAL",
    "X_ACCURACY",
    "DIRE_HIT",
    "GUARD_SPEC",
    "ULTRA_BALL",
    "MAX_REPEL",
];

pub(super) fn install(data: &mut GameDataSet, lobby: &mut MapModule) -> Result<()> {
    for id in STOCK {
        ensure!(
            data.items.get(id).is_some_and(|item| item.price > 0),
            "missing or unpriced League supply {id}"
        );
    }
    data.marts
        .0
        .insert(MART.into(), STOCK.into_iter().map(str::to_owned).collect());
    let mut scripts: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/league_lobby.json"
    )))?;
    // The preparation edition offers team advice after three pages of
    // directions. Replace the directions but keep the promised advice.
    const DECLINE: &str = "MnElyPrepareOutsideText";
    if let Some(old) = lobby.scripts.get(DECLINE).and_then(Value::as_array)
        && old.get(6).is_some_and(|row| row["command"] == "para")
    {
        let pages = scripts
            .get_mut(DECLINE)
            .and_then(Value::as_array_mut)
            .context("League directions")?;
        pages.pop();
        pages.extend_from_slice(&old[6..]);
    }
    // The shared nurse handles time-of-day greetings, consent, healing and
    // the machine sequence. Only registration changes the blackout point.
    scripts.insert(
        "MnLeagueNurse".into(),
        json!([command("jumpstd", &["PokecenterNurseScript"])]),
    );
    scripts.insert(
        "MnLeaguePC".into(),
        json!([
            command("opentext", &[]),
            command("special", &["PokemonCenterPC"]),
            command("closetext", &[]),
            command("end", &[]),
        ]),
    );
    scripts.insert(
        "MnLeagueClerk".into(),
        json!([
            command("faceplayer", &[]),
            command("opentext", &[]),
            command("pokemart", &["MARTTYPE_STANDARD", MART]),
            command("closetext", &[]),
            command("end", &[]),
        ]),
    );
    scripts.insert(
        "MnLeagueChallenger".into(),
        json!([command("jumptextfaceplayer", &["MnLeagueChallengerText"])]),
    );
    let map = &lobby.id;
    lobby
        .script_text_bodies
        .extend(crate::parse_script_text_bodies(map, &scripts)?);
    lobby
        .script_text_commands
        .extend(crate::parse_script_text_commands(map, &scripts)?);
    lobby
        .script_object_commands
        .extend(crate::parse_script_object_commands(map, &scripts)?);
    lobby
        .script_runtime_commands
        .extend(crate::parse_script_runtime_commands(map, &scripts)?);
    lobby
        .script_control_commands
        .extend(crate::parse_script_control_commands(map, &scripts)?);
    lobby
        .script_shop_commands
        .extend(crate::parse_script_shop_commands(map, &scripts)?);
    lobby.scripts.extend(scripts);
    add_counters(lobby)
}

fn add_counters(lobby: &mut MapModule) -> Result<()> {
    let events = &mut lobby.map_event_section_commands;
    let objects = events
        .iter()
        .position(|row| row.command == "def_object_events")
        .context("League lobby object section")?;
    let pc = BackgroundEvent {
        x: 1,
        y: 3,
        event_type: "BGEVENT_READ".into(),
        script: "MnLeaguePC".into(),
    };
    events.insert(
        objects,
        MapEventSectionCommand {
            command: "bg_event".into(),
            args: vec![
                pc.x.to_string(),
                pc.y.to_string(),
                pc.event_type.clone(),
                pc.script.clone(),
            ],
            command_index: objects,
        },
    );
    lobby.events.bg_events.push(pc);
    for (index, event) in events.iter_mut().enumerate().skip(objects + 1) {
        event.command_index = index;
    }

    // Append to preserve the registrar's original slot and any saved facing.
    let registrar = lobby.objects.first().context("League registrar")?.clone();
    let template = events
        .iter()
        .find(|event| {
            event.command == "object_event"
                && event.args.len() == 13
                && event.args[11] == registrar.script
        })
        .context("League registrar event")?
        .clone();
    for (script, sprite, x, y, facing) in [
        ("MnLeagueNurse", "SPRITE_NURSE", 3, 2, "DOWN"),
        ("MnLeagueClerk", "SPRITE_CLERK", 8, 2, "DOWN"),
        ("MnLeagueChallenger", "SPRITE_COOLTRAINER_M", 9, 6, "LEFT"),
    ] {
        let mut actor = registrar.clone();
        actor.x = x;
        actor.y = y;
        actor.sprite = sprite.into();
        actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{facing}");
        actor.script = script.into();
        actor.object_identifier = Some(format!("MNLEAGUELOBBY_NPC{}", lobby.objects.len() + 1));
        let mut row = template.clone();
        row.command_index = events.len();
        row.args[0] = x.to_string();
        row.args[1] = y.to_string();
        row.args[2].clone_from(&actor.sprite);
        row.args[3].clone_from(&actor.spritemovedata);
        row.args[11].clone_from(&actor.script);
        events.push(row);
        lobby.objects.push(actor);
    }
    Ok(())
}
