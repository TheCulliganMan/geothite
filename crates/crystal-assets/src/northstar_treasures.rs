//! Trail notices and optional pickup detours for the Minnesota Gyms editions.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::{self, command};
use crate::northstar_treasure_puzzles::Puzzle;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, authored_town_publication,
    northstar_journey_revision, northstar_maze_tiles,
};

const GYMS: [(&str, &str); 2] = [
    (
        "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
        "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
    ),
    (
        "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
        "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
    ),
];

const LOCATIONS: &str =
    include_str!("../../../planning/minnesota/discoveries/treasures-v01/locations.json");
const BOARDS: &str =
    include_str!("../../../planning/minnesota/discoveries/treasures-v01/boards.json");
const HIDDEN: &str =
    include_str!("../../../planning/minnesota/discoveries/treasures-v01/hints.json");
const VISIBLE: &str =
    include_str!("../../../planning/minnesota/discoveries/treasures-v01/ball-hints.json");
const PUZZLES: &str =
    include_str!("../../../planning/minnesota/discoveries/treasures-v01/puzzles.json");

type Notices = BTreeMap<String, Vec<String>>;
type Clues = BTreeMap<String, Vec<AuthoredDialoguePage>>;

/// Builds native and hosted Treasures packs with the Gyms save lineage.
///
/// # Errors
/// Rejects unrecognized parents, incomplete or conflicting clues, unsafe map
/// edits, changed pickup receipts and differences between the two overlays.
pub fn build_northstar_treasures(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        GYMS,
        18,
        "northstar-treasures-v1",
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut boards: Notices = serde_json::from_str(BOARDS)?;
    let mut balls: Clues = serde_json::from_str(VISIBLE)?;
    let mut hidden: Clues = serde_json::from_str(HIDDEN)?;
    let mut moves: BTreeMap<String, [u16; 2]> = serde_json::from_str(LOCATIONS)?;
    let puzzles: Vec<Puzzle> = serde_json::from_str(PUZZLES)?;
    let mut flags = BTreeMap::new();
    let mut clues = BTreeMap::new();
    let mut affected = BTreeSet::new();
    for map in pack
        .data
        .maps
        .values()
        .filter(|map| map.id.starts_with("Mn"))
    {
        for row in &map.script_field_pickups {
            let id = &row.source_script;
            let source = match row.command.as_str() {
                "hiddenitem" => &mut hidden,
                "itemball" => &mut balls,
                _ => continue,
            };
            let pages = source
                .remove(id)
                .with_context(|| format!("missing or duplicate clue for {id}"))?;
            clues.insert(
                id.clone(),
                authored_dialogue::compile(&pages).with_context(|| format!("clue for {id}"))?,
            );
            flags.insert(
                id.clone(),
                row.event_flag.clone().context("one-time pickup flag")?,
            );
            if moves.contains_key(id) || wildflower(id).is_some() {
                affected.insert(map.id.clone());
            }
        }
        if map
            .events
            .bg_events
            .iter()
            .any(|e| boards.contains_key(&e.script))
        {
            affected.insert(map.id.clone());
        }
    }
    ensure!(
        hidden.is_empty() && balls.is_empty(),
        "unmatched regional clues"
    );
    for puzzle in &puzzles {
        ensure!(
            puzzle.map.starts_with("Mn")
                && clues.contains_key(&puzzle.pickup)
                && moves.insert(puzzle.pickup.clone(), puzzle.to).is_none(),
            "invalid or duplicate puzzle {}",
            puzzle.pickup
        );
        affected.insert(puzzle.map.clone());
    }
    for id in affected {
        let mut map = pack.data.map_module(&id)?.clone();
        mark_banks(pack, &mut map)?;
        let mut changed = false;
        for puzzle in puzzles.iter().filter(|p| p.map == id) {
            puzzle.build(pack, &mut map)?;
        }
        for pickup in &map.script_field_pickups {
            let script = &pickup.source_script;
            let Some(to) = moves.remove(script) else {
                continue;
            };
            let [x, y] = to;
            ensure!(
                !map.objects.iter().any(|o| [o.x, o.y] == to)
                    && !map.events.bg_events.iter().any(|e| [e.x, e.y] == to)
                    && !map.events.coord_events.iter().any(|e| [e.x, e.y] == to)
                    && !map.events.warps.iter().any(|e| [e.x, e.y] == to),
                "occupied destination {id} {to:?}"
            );
            if pickup.command == "itemball" {
                ensure!(
                    matches!(kind(pack, &map, to)?, "FLOOR" | "TALL_GRASS"),
                    "bad footing for {script}"
                );
                let actor = map
                    .objects
                    .iter_mut()
                    .find(|o| o.object_type == "OBJECTTYPE_ITEMBALL" && &o.script == script)
                    .context("missing item ball")?;
                (actor.x, actor.y) = (x, y);
            } else {
                let event = map
                    .events
                    .bg_events
                    .iter_mut()
                    .find(|e| e.event_type == "BGEVENT_ITEM" && &e.script == script)
                    .context("missing hidden item")?;
                (event.x, event.y) = (x, y);
            }
            changed = true;
        }
        for puzzle in puzzles.iter().filter(|p| p.map == id) {
            puzzle
                .verify(pack, &map)
                .with_context(|| format!("{} detour", puzzle.pickup))?;
        }
        for event in &map.events.bg_events {
            if let Some(order) = boards.remove(&event.script) {
                ensure!(
                    event.event_type == "BGEVENT_READ",
                    "expected an ordinary sign in {id}"
                );
                post(&mut map.scripts, &event.script, &order, &flags, &mut clues)?;
            }
        }
        if changed {
            authoring::refresh_event_section(&mut map);
            if let Some(label) = &map.attributes.map_events_label
                && let Some(rows) = map.scripts.get_mut(label)
            {
                *rows = map
                    .map_event_section_commands
                    .iter()
                    .map(|row| json!({"command":row.command,"args":row.args}))
                    .collect();
            }
        }
        // Earlier releases appended hidden entries after balls. Re-parsing
        // visits labels alphabetically. Keep the parent table in its original
        // order and compare the complete, uniquely named programs.
        let parsed = crate::parse_script_field_pickups(&id, &map.scripts, &map.objects)?;
        ensure!(
            parsed.len() == map.script_field_pickups.len()
                && map
                    .script_field_pickups
                    .iter()
                    .all(|row| parsed.contains(row)),
            "changed pickup program in {id}"
        );
        map.script_flag_commands = crate::parse_script_flag_commands(&id, &map.scripts)?;
        map.script_control_commands = crate::parse_script_control_commands(&id, &map.scripts)?;
        map.script_text_commands = crate::parse_script_text_commands(&id, &map.scripts)?;
        map.script_text_bodies = crate::parse_script_text_bodies(&id, &map.scripts)?;
        authored_town_publication::replace(pack, map).with_context(|| format!("publish {id}"))?;
    }
    ensure!(
        boards.is_empty() && moves.is_empty() && clues.is_empty(),
        "unused boards, moves or clues"
    );
    Ok(())
}

// A single bloom (a patch of scuffed snow in Bemidji) distinguishes these
// bare search squares from the surrounding bank. Keep the other three
// quadrants intact, particularly where the path meets a bridge or a dock.
fn wildflower(script: &str) -> Option<u16> {
    match script {
        "MN_HIDDEN_STPAUL" => Some(0x74),
        "MN_HIDDEN_BEMIDJI"
        | "MN_HIDDEN_BRAINERD"
        | "MN_HIDDEN_DETROITLAKES"
        | "MN_HIDDEN_GRANDMARAIS"
        | "MN_HIDDEN_LAKEITASCA"
        | "MN_HIDDEN_LEECHLAKE"
        | "MN_HIDDEN_MANKATO"
        | "MN_HIDDEN_MINNEAPOLIS"
        | "MN_HIDDEN_ROCHESTER"
        | "MN_HIDDEN_STCLOUD" => Some(4),
        _ => None,
    }
}

fn mark_banks(pack: &mut CompiledGamePack, map: &mut MapModule) -> Result<()> {
    let mut edits = Vec::new();
    for event in &map.events.bg_events {
        let Some(donor) = wildflower(&event.script) else {
            continue;
        };
        let (x, y) = (event.x / 2, event.y / 2);
        let index = usize::from(y) * usize::from(map.attributes.width) + usize::from(x);
        let old = map.blocks[index];
        ensure!(
            matches!(old, 1 | 2) && event.event_type == "BGEVENT_ITEM",
            "bank changed in {}",
            map.id
        );
        let quadrant = 2 * (event.y % 2) + event.x % 2;
        let mut sources = [0, 1, 2, 3].map(|q| 4 * old + q);
        sources[usize::from(quadrant)] = 4 * donor + quadrant;
        edits.push((x, y, old, sources));
    }
    if !edits.is_empty() {
        northstar_maze_tiles::install(pack, map, &edits)?;
    }
    Ok(())
}

// The original sign is always the first page. Only the first outstanding
// clue is shown. Full bags leave the receipt unset, so the note stays up.
fn post(
    scripts: &mut BTreeMap<String, Value>,
    sign: &str,
    order: &[String],
    flags: &BTreeMap<String, String>,
    clues: &mut BTreeMap<String, Value>,
) -> Result<()> {
    let original = scripts.get(sign).context("noticeboard")?;
    let text = original[0]["args"][0]
        .as_str()
        .context("sign text")?
        .to_owned();
    ensure!(
        !order.is_empty() && original == &json!([command("jumptext", &[&text])]),
        "unexpected sign {sign}"
    );
    let mut script = Vec::new();
    for id in order {
        let flag = flags
            .get(id)
            .with_context(|| format!("unknown pickup {id}"))?;
        let clue = clues
            .remove(id)
            .with_context(|| format!("duplicate note {id}"))?;
        let branch = format!("MnNote_{id}");
        let body = format!("{branch}Text");
        script.push(command("checkevent", &[flag]));
        script.push(command("iffalse", &[&branch]));
        let show = json!([
            command("opentext", &[]),
            command("writetext", &[&text]),
            command("promptbutton", &[]),
            command("writetext", &[&body]),
            command("waitbutton", &[]),
            command("closetext", &[]),
            command("end", &[])
        ]);
        ensure!(
            scripts.insert(branch, show).is_none() && scripts.insert(body, clue).is_none(),
            "occupied note {id}"
        );
    }
    script.push(command("jumptext", &[&text]));
    scripts.insert(sign.to_owned(), Value::Array(script));
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use anyhow::Result;

    use super::{BOARDS, Clues, HIDDEN, LOCATIONS, Notices, PUZZLES, Puzzle, VISIBLE};
    use crate::authored_dialogue;

    #[test]
    fn treasure_notes_cover_every_pickup_once() -> Result<()> {
        let boards: Notices = serde_json::from_str(BOARDS)?;
        let balls: Clues = serde_json::from_str(VISIBLE)?;
        let hidden: Clues = serde_json::from_str(HIDDEN)?;
        let moves: BTreeMap<String, [u16; 2]> = serde_json::from_str(LOCATIONS)?;
        let puzzles: Vec<Puzzle> = serde_json::from_str(PUZZLES)?;
        assert_eq!((balls.len(), hidden.len()), (123, 59));
        let mut pending = BTreeSet::new();
        for (id, pages) in balls.iter().chain(&hidden) {
            assert!(pending.insert(id), "duplicate clue for {id}");
            authored_dialogue::compile(pages)?;
        }
        for (board, order) in &boards {
            assert!(!order.is_empty(), "empty noticeboard {board}");
            for id in order {
                assert!(pending.remove(id), "duplicate or unknown note {id}");
            }
        }
        assert!(pending.is_empty(), "unposted notes {pending:?}");
        let mut relocated = BTreeSet::new();
        for id in moves.keys().chain(puzzles.iter().map(|p| &p.pickup)) {
            assert!(
                balls.contains_key(id) || hidden.contains_key(id),
                "unknown pickup {id}"
            );
            assert!(relocated.insert(id), "duplicate destination for {id}");
        }
        Ok(())
    }
}
