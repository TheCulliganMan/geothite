//! Compile the photography trip onto the two Ice-Out campaigns.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::authored_town_geometry;
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_friend::{ICE_OUT, MANIFEST, STOPS};
use crate::northstar_friend_teams as teams;
use crate::northstar_lair_authoring as native;
use crate::northstar_rival_arc::{self as arc, put};
use crate::{CompiledGamePack, LoadedCompiledGamePack, MapModule, northstar_journey_revision};

#[path = "northstar_friend_opening.rs"]
mod opening;

type Dialogue = BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>;

const LOCATIONS: [(&str, [u16; 2]); STOPS.len()] = [
    ("MnR01C00R00", [60, 23]),
    ("MnR01Farmhouse", [8, 4]),
    ("MnR01C00R00", [29, 13]),
    ("MnR02C00R00", [33, 24]),
    ("MnBrainerd", [46, 22]),
    ("MnDuluth", [47, 60]),
    ("MnEly", [24, 16]),
    ("MnWinona", [24, 18]),
];

/// Build the standard and hosted campaigns with Josie's field test and photo trip.
///
/// # Errors
/// Rejects an unrecognized parent, occupied actor or script, unavailable team,
/// invalid native page, unreachable location or incompatible hosted overlay.
pub fn build_northstar_friend_revision(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let mut story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let dialogue: Dialogue = serde_json::from_value(story["friend_dialogue"].take())?;
    northstar_journey_revision::build_pair(standard, hosted, ICE_OUT, 18, MANIFEST, |pack| {
        install(pack, &dialogue)
    })
}

fn install(pack: &mut CompiledGamePack, dialogue: &Dialogue) -> Result<()> {
    // Ice-Out and the live Lakelight release are sibling editions of Harbor.
    // Keep all 21 additional moves and lessons before choosing Josie's team.
    crate::northstar_battles_revision::install_moves(pack)?;
    crate::lakelight_revision::install(pack)?;
    teams::install(pack)?;
    for (index, stop) in STOPS.iter().enumerate() {
        native::flag(pack, stop.done)?;
        if index >= 2 {
            native::flag(pack, &seen_flag(stop.name))?;
        }
        if let Some(event) = stop.milestone {
            ensure!(
                pack.data
                    .story_event_script_constants
                    .global
                    .contains_key(event),
                "missing milestone {event}"
            );
        }
    }
    for (id, labels) in dialogue {
        let mut room = arc::map(pack, id)?;
        for (label, pages) in labels {
            let text =
                authored_dialogue::compile(pages).with_context(|| format!("{id}/{label}"))?;
            ensure!(
                label.starts_with("MnJosie") && room.scripts.insert(label.clone(), text).is_none(),
                "invalid or occupied friend text {id}/{label}"
            );
        }
        for (index, (map, at)) in LOCATIONS.iter().enumerate() {
            if map != id {
                continue;
            }
            place(pack, &mut room, index, *at)?;
            match index {
                0 => opening::trail(&mut room),
                1 => opening::farm(&mut room),
                _ => battle(&mut room, index),
            }
        }
        match id.as_str() {
            "MnRochesterGym" => opening::gym(pack, &mut room)?,
            "MnRochester" => opening::plaque(&mut room)?,
            "MnR01C00R00" => opening::validate_route(pack, &room)?,
            _ => {}
        }
        // A missing text must fail here, before either edition can be written.
        for row in room.scripts.values().filter_map(Value::as_array).flatten() {
            for label in row["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if label.starts_with("MnJosie") {
                    ensure!(room.scripts.contains_key(label), "absent {id}/{label}");
                }
            }
        }
        arc::publish(pack, room)?;
    }
    for (id, _) in LOCATIONS
        .into_iter()
        .chain([("MnRochesterGym", [0; 2]), ("MnRochester", [0; 2])])
    {
        ensure!(dialogue.contains_key(id), "missing Josie dialogue on {id}");
    }
    Ok(())
}

fn place(pack: &CompiledGamePack, room: &mut MapModule, index: usize, at: [u16; 2]) -> Result<()> {
    let stop = &STOPS[index];
    let actor = stop.actor;
    ensure!(
        authored_town_geometry::kind(pack, room, at)? == "FLOOR"
            && !room.events.warps.iter().any(|w| [w.x, w.y] == at)
            && !room.events.bg_events.iter().any(|e| [e.x, e.y] == at)
            && !room.events.coord_events.iter().any(|e| [e.x, e.y] == at)
            && !room.scripts.contains_key(actor),
        "unsafe location for {actor}"
    );
    native::actor(pack, room, actor, teams::SPRITE, at)?;
    // Each field location has an open tile below it and a second approach.
    let entry = [at[0], at[1] + 1];
    let reachable = authored_town_geometry::reachable(pack, room, entry, false)?;
    ensure!(
        reachable.len() > 12
            && [[at[0] - 1, at[1]], [at[0] + 1, at[1]], [at[0], at[1] - 1]]
                .iter()
                .any(|tile| reachable.contains(tile)),
        "inaccessible {actor}"
    );

    let callback = format!("MnJosie{}Actors", stop.name);
    let hide = format!("{callback}Hide");
    let mut rows = Vec::new();
    if index > 0 {
        rows.extend([
            c("checkevent", &[STOPS[index - 1].done]),
            c("iffalse", &[&hide]),
        ]);
    }
    if index + 1 < STOPS.len() {
        rows.extend([c("checkevent", &[stop.done]), c("iftrue", &[&hide])]);
    }
    rows.extend([c("appear", &[actor]), c("endcallback", &[])]);
    put(room, &callback, rows);
    put(
        room,
        &hide,
        vec![c("disappear", &[actor]), c("endcallback", &[])],
    );
    native::callback(room, "MAPCALLBACK_OBJECTS", &callback);
    Ok(())
}

fn seen_flag(name: &str) -> String {
    format!("EVENT_MN_JOSIE_{}_SEEN", name.to_ascii_uppercase())
}

fn battle(room: &mut MapModule, index: usize) {
    let stop = &STOPS[index];
    let prefix = format!("MnJosie{}", stop.name);
    let final_stop = index + 1 == STOPS.len();
    let seen = seen_flag(stop.name);
    let invite = format!("{prefix}Invite");
    let ready = format!("{prefix}Ready");
    let mut rows = vec![c("faceplayer", &[])];
    if let Some(milestone) = stop.milestone {
        let wait = format!("{prefix}Wait");
        rows.extend([c("checkevent", &[milestone]), c("iffalse", &[&wait])]);
        arc::jump(room, &wait, &format!("{wait}Text"));
    } else {
        opening::practice(room, &mut rows, &ready);
    }
    rows.push(c("sjump", &[&ready]));
    put(room, stop.actor, rows);
    let mut ready_rows = vec![c("checkevent", &[&seen]), c("iftrue", &[&invite])];
    ready_rows.extend(native::say(&format!("{prefix}SeenText")));
    ready_rows.extend([c("setevent", &[&seen]), c("sjump", &[&invite])]);
    put(room, &ready, ready_rows);

    let choose = format!("{prefix}Choose");
    let no = format!("{prefix}No");
    let mut offer = Vec::new();
    if final_stop {
        let again = format!("{prefix}Again");
        offer.extend([c("checkevent", &[stop.done]), c("iftrue", &[&again])]);
        put(
            room,
            &again,
            vec![
                c("opentext", &[]),
                c("writetext", &[&format!("{again}Text")]),
                c("sjump", &[&choose]),
            ],
        );
    }
    offer.extend([
        c("opentext", &[]),
        c("writetext", &[&format!("{prefix}OfferText")]),
        c("sjump", &[&choose]),
    ]);
    put(room, &invite, offer);
    put(
        room,
        &no,
        vec![
            c("writetext", &[&format!("{prefix}DeclineText")]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    );

    let victory = format!("{prefix}Victory");
    let mut dispatch = vec![c("yesorno", &[]), c("iffalse", &[&no]), c("closetext", &[])];
    for (flag, partner) in teams::CHOICES {
        let fight = format!("{prefix}Battle{partner}");
        dispatch.extend([c("checkevent", &[flag]), c("iftrue", &[&fight])]);
        let trainer = teams::trainer_id(stop.name, partner);
        put(
            room,
            &fight,
            vec![
                c(
                    "winlosstext",
                    &[&format!("{prefix}WonText"), &format!("{prefix}LostText")],
                ),
                c("loadtrainer", &[teams::TRAINER_CLASS, &trainer]),
                c("startbattle", &[]),
                c("reloadmapafterbattle", &[]),
                c("sjump", &[&victory]),
            ],
        );
    }
    dispatch.push(c("end", &[]));
    put(room, &choose, dispatch);

    // A loss exits at reloadmapafterbattle. The photographer stays for a retry.
    let mut won = vec![c("special", &["HealParty"])];
    if final_stop {
        won.extend([
            c("checkevent", &[stop.done]),
            c("iftrue", &["MnJosieHomeRematch"]),
        ]);
        arc::jump(room, "MnJosieHomeRematch", "MnJosieHomeRematchText");
    }
    won.push(c("setevent", &[stop.done]));
    won.extend(native::say(&format!("{prefix}AfterText")));
    if !final_stop {
        won.push(c("disappear", &[stop.actor]));
    }
    won.push(c("end", &[]));
    put(room, &victory, won);
}
