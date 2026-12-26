//! Step-triggered League invitations. A guarded native movement sequence
//! escorts an eligible participant to the existing instructor interaction;
//! the original battle and recovery scripts keep their label/command indices.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use anyhow::{Context, Result, ensure};
use crystal_core::map::CoordEvent;
use serde_json::{Value, json};

use super::kind;
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};

const RUN_ACTIVE: &str = "EVENT_MN_LEAGUE_RUN_ACTIVE";
const WINS: &str = "wMnLeagueRun";

const DIRECTIONS: [(i32, i32, &str); 4] = [
    (0, -1, "UP"),
    (-1, 0, "LEFT"),
    (1, 0, "RIGHT"),
    (0, 1, "DOWN"),
];

type Tile = [u16; 2];

fn adjacent(room: &MapModule, [x, y]: Tile) -> impl Iterator<Item = (Tile, &'static str)> + '_ {
    DIRECTIONS
        .into_iter()
        .filter_map(move |(dx, dy, direction)| {
            let xx = u16::try_from(i32::from(x) + dx).ok()?;
            let yy = u16::try_from(i32::from(y) + dy).ok()?;
            (xx < room.attributes.width * 2 && yy < room.attributes.height * 2)
                .then_some(([xx, yy], direction))
        })
}

fn dry_floor(data: &GameDataSet, room: &MapModule, tile: Tile) -> Result<bool> {
    Ok(kind(data, room, tile)? == "FLOOR"
        && !room.objects.iter().any(|actor| [actor.x, actor.y] == tile))
}

/// Return all floor cells along the first northbound row reachable from
/// either arrival without walking into the hall. Both entry lane warps stay
/// passive and free for bag/party prep. A wider foyer cannot sidestep the cue.
fn threshold(data: &GameDataSet, room: &MapModule) -> Result<Vec<Tile>> {
    let arrivals = room
        .events
        .warps
        .iter()
        .filter(|warp| matches!(warp.index, 5 | 6))
        .map(|warp| [warp.x, warp.y])
        .collect::<Vec<_>>();
    ensure!(
        arrivals.len() == 2 && arrivals[0][1] == arrivals[1][1] && arrivals[0][1] > 0,
        "League entry lanes for {}",
        room.id
    );
    let row = arrivals[0][1] - 1;
    let mut seen = arrivals.iter().copied().collect::<BTreeSet<_>>();
    let mut queue = VecDeque::from(arrivals);
    while let Some(tile) = queue.pop_front() {
        for (next, _) in adjacent(room, tile) {
            if next[1] >= row && dry_floor(data, room, next)? && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    let entries = seen
        .into_iter()
        .filter(|tile| tile[1] == row)
        .collect::<Vec<_>>();
    ensure!(
        entries.contains(&[4, row]) && entries.contains(&[5, row]),
        "{} marked League threshold must be accessible",
        room.id
    );
    Ok(entries)
}

/// Shortest native big-step route to the existing battle actor's front tile.
/// Avoid collision, all scripted doors/arrivals and every occupied object.
fn route(
    data: &GameDataSet,
    room: &MapModule,
    start: Tile,
    destination: Tile,
) -> Result<Vec<&'static str>> {
    ensure!(
        dry_floor(data, room, destination)?,
        "{} battle stance",
        room.id
    );
    let warps = room
        .events
        .warps
        .iter()
        .map(|warp| [warp.x, warp.y])
        .collect::<BTreeSet<_>>();
    let mut queue = VecDeque::from([start]);
    let mut paths = BTreeMap::from([(start, Vec::new())]);
    while let Some(tile) = queue.pop_front() {
        if tile == destination {
            return paths.remove(&tile).context("League movement route");
        }
        for (next, direction) in adjacent(room, tile) {
            if paths.contains_key(&next) || warps.contains(&next) || !dry_floor(data, room, next)? {
                continue;
            }
            let mut path = paths[&tile].clone();
            path.push(direction);
            paths.insert(next, path);
            queue.push_back(next);
        }
    }
    anyhow::bail!("{} League participant cannot reach battle stance", room.id)
}

/// Add only new script labels and derived rows. The original member script
/// is never rewritten, so manual interaction still works from old saves
/// already inside the room, including interrupted challenges and rematches.
pub(super) fn install(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    let prior_wins = match room.id.as_str() {
        "MnLeagueRoom1" => "0",
        "MnLeagueRoom2" => "1",
        "MnLeagueRoom3" => "2",
        "MnLeagueRoom4" => "3",
        "MnLeagueChampion" => "4",
        _ => return Ok(()),
    };
    let challenge = format!("{}Challenge", room.id);
    let actor = room
        .objects
        .iter()
        .find(|object| object.script == challenge)
        .context("existing League challenge actor")?;
    let object_id = actor
        .object_identifier
        .clone()
        .context("League actor identifier")?;
    let destination = [
        actor.x,
        actor
            .y
            .checked_add(1)
            .context("League approach coordinate")?,
    ];
    let original = room
        .scripts
        .get(&challenge)
        .context("League challenge body")?
        .clone();
    let body = original.as_array().context("League challenge program")?;
    ensure!(
        body.contains(&c("checkevent", &[RUN_ACTIVE])) && body.contains(&c("readmem", &[WINS])),
        "existing League challenge safeguards {}",
        room.id
    );
    ensure!(
        room.events.coord_events.is_empty(),
        "existing League coordinate scripts"
    );
    let prefix = format!("{}Auto", room.id);
    let done = format!("{prefix}Done");
    let speak = format!("{prefix}Speak");
    let mut edits: BTreeMap<String, Value> = BTreeMap::from([
        (done.clone(), json!([c("end", &[])])),
        (
            speak.clone(),
            json!([
                c("turnobject", &["PLAYER", "UP"]),
                c("setlasttalked", &[&object_id]),
                c("sjump", &[&challenge])
            ]),
        ),
    ]);
    for tile in threshold(data, room)? {
        let [x, y] = tile;
        let trigger = format!("{prefix}At{x}x{y}");
        let movement = format!("{trigger}Walk");
        let path = route(data, room, tile, destination)?;
        // The visible shell uses half normal walking-frame hold for big_step.
        // Bound the automatic escort to under two seconds at normal 60Hz.
        ensure!(
            !path.is_empty() && path.len() <= 28,
            "{} excessive auto approach from {tile:?}",
            room.id
        );
        let mut steps = path
            .iter()
            .map(|direction| c("big_step", &[direction]))
            .collect::<Vec<_>>();
        steps.push(c("step_end", &[]));
        edits.insert(movement.clone(), Value::Array(steps));
        // Quietly finish on an inactive run, or whenever the exact previous
        // win count does not match. Never replay a member already beaten.
        edits.insert(
            trigger.clone(),
            json!([
                c("checkevent", &[RUN_ACTIVE]),
                c("iffalse", &[&done]),
                c("readmem", &[WINS]),
                c("ifnotequal", &[prior_wins, &done]),
                c("applymovement", &["PLAYER", &movement]),
                c("sjump", &[&speak])
            ]),
        );
        room.events.coord_events.push(CoordEvent {
            x,
            y,
            scene_id: "-1".into(),
            script_name: trigger,
        });
    }
    ensure!(
        edits.keys().all(|key| !room.scripts.contains_key(key)),
        "duplicate League approach script in {}",
        room.id
    );
    let objects = crate::parse_script_object_commands(&room.id, &edits)?;
    let movements = crate::parse_script_movements(&room.id, &edits, &objects)?;
    room.script_object_commands.extend(objects);
    room.script_movements.extend(movements);
    room.script_flag_commands
        .extend(crate::parse_script_flag_commands(&room.id, &edits)?);
    room.script_variable_commands
        .extend(crate::parse_script_variable_commands(&room.id, &edits)?);
    room.script_runtime_commands
        .extend(crate::parse_script_runtime_commands(&room.id, &edits)?);
    room.scripts.extend(edits.clone());
    // Resolve jumps against all scripts so the existing challenge label is
    // resolved by the native branch parser; keep old derived rows intact.
    let controls = crate::parse_script_control_commands(&room.id, &room.scripts)?;
    room.script_control_commands.extend(
        controls
            .into_iter()
            .filter(|row| edits.contains_key(&row.source_script)),
    );
    ensure!(
        room.scripts.get(&challenge) == Some(&original),
        "League challenge program changed"
    );
    refresh_event_section(room);
    Ok(())
}

/// The existing registrar still explains the run, retreat and clinic. Insert
/// a small prep instruction immediately before the final registration prompt.
pub(super) fn hint(data: &mut GameDataSet) -> Result<()> {
    const LOBBY: &str = "MnLeagueLobby";
    const TEXT: &str = "MnElyRegistrationText";
    let Some(room) = data.maps.get_mut(LOBBY) else {
        return Ok(());
    };
    let Some(body) = room.scripts.get_mut(TEXT).and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let question = c("para", &["\"Sign you in?\""]);
    let Some(index) = body.iter().position(|row| *row == question) else {
        // Custom dialogue is not overwritten.
        return Ok(());
    };
    let instructions = [
        c("para", &["\"Prep in each hall.\""]),
        c("line", &["\"Step on the gold\""]),
        c("para", &["\"mark when ready.\""]),
        c("line", &["\"We'll escort you.\""]),
    ];
    body.splice(index..index, instructions);
    let updated = Value::Array(body.clone());
    let edits = BTreeMap::from([(TEXT.to_owned(), updated.clone())]);
    room.script_text_bodies
        .extend(crate::parse_script_text_bodies(LOBBY, &edits)?);
    data.map_scripts.insert(TEXT.to_owned(), updated);
    Ok(())
}
