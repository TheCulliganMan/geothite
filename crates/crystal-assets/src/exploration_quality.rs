//! Optional field discoveries: physically readable lookout boards, a dry return trail,
//! and rare-local habitats. No story gate, trainer, existing pickup or warp is moved.
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule, TilesetDefinition};
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use crystal_core::world::encounters::WildEncounterZone;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Point = (u16, u16);
const DETROIT: &str = "MnDetroitLakesApproach";
const PRESERVE: &str = "MnPreservePineEntry";
const RAINY: &str = "MnRainyRiverIcefields";
const SHORES: &str = "MnFormerShores";
const BOARD: &str = "MN_COHESION_DETROIT_SIGN";
const NORTH: &str = "EVENT_MN_EXPL_DETROIT_NORTH";
const SOUTH: &str = "EVENT_MN_EXPL_DETROIT_SOUTH";
const CLAIM: &str = "EVENT_MN_EXPL_DETROIT_CLAIMED";
const PRIZE: &str = "SILVERPOWDER";
const PINE_FANG: &str = "EVENT_MN_EXPL_PINE_FANG";

fn token<'a>(room: &MapModule, tiles: &'a TilesetDefinition, (x, y): Point) -> Option<&'a str> {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return None;
    }
    let at = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    let block = *room.blocks.get(at)?;
    tiles
        .collision
        .get(&format!("{block:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}
fn occupied(room: &MapModule, (x, y): Point) -> bool {
    room.objects
        .iter()
        .any(|o| x.abs_diff(o.x) < o.move_range_x.max(1) && y.abs_diff(o.y) < o.move_range_y.max(1))
        || room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        || room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        || room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
        || room
            .script_block_changes
            .iter()
            .any(|e| e.x / 2 == x / 2 && e.y / 2 == y / 2)
}
fn neighbours((x, y): Point) -> impl Iterator<Item = Point> {
    [
        (x.checked_sub(1), Some(y)),
        (x.checked_add(1), Some(y)),
        (Some(x), y.checked_sub(1)),
        (Some(x), y.checked_add(1)),
    ]
    .into_iter()
    .filter_map(|(x, y)| Some((x?, y?)))
}
fn walkable(room: &MapModule, tiles: &TilesetDefinition, at: Point) -> bool {
    matches!(token(room, tiles, at), Some("FLOOR" | "TALL_GRASS"))
}
fn reachable(room: &MapModule, tiles: &TilesetDefinition, start: Point) -> BTreeSet<Point> {
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    if walkable(room, tiles, start) {
        seen.insert(start);
        queue.push_back(start);
    }
    while let Some(at) = queue.pop_front() {
        for p in neighbours(at) {
            if walkable(room, tiles, p) && seen.insert(p) {
                queue.push_back(p);
            }
        }
    }
    seen
}
fn metatile(room: &MapModule, (x, y): Point) -> usize {
    usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)
}
fn clear_wall_block(room: &MapModule, tiles: &TilesetDefinition, at: Point) -> Result<()> {
    ensure!(
        at.0 % 2 == 0
            && at.1 % 2 == 0
            && at.0 >= 2
            && at.1 >= 2
            && at.0 + 2 < room.attributes.width * 2
            && at.1 + 2 < room.attributes.height * 2,
        "discovery must stay clear of map borders: {} {at:?}",
        room.id
    );
    for p in [at, (at.0 + 1, at.1), (at.0, at.1 + 1), (at.0 + 1, at.1 + 1)] {
        ensure!(
            token(room, tiles, p) == Some("WALL") && !occupied(room, p),
            "occupied discovery footprint {} {p:?}",
            room.id
        );
    }
    Ok(())
}
fn pages(lines: &[&[&str]]) -> Result<Value> {
    compile(
        &lines
            .iter()
            .map(|p| AuthoredDialoguePage {
                lines: p.iter().map(|s| s.to_string()).collect(),
            })
            .collect::<Vec<_>>(),
    )
}
fn text(room: &mut MapModule, label: &str, lines: &[&[&str]]) -> Result<()> {
    ensure!(
        room.scripts.insert(label.into(), pages(lines)?).is_none(),
        "occupied discovery text {}:{label}",
        room.id
    );
    Ok(())
}
fn rows(room: &mut MapModule, label: &str, program: Vec<Value>) -> Result<()> {
    ensure!(
        room.scripts
            .insert(label.into(), Value::Array(program))
            .is_none(),
        "occupied discovery script {}:{label}",
        room.id
    );
    Ok(())
}
fn append(room: &mut MapModule, label: &str, extra: &[&[&str]]) -> Result<()> {
    let body = room
        .scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("{}:{label} clue", room.id))?;
    ensure!(
        body.last().is_some_and(|x| x["command"] == "done"),
        "discovery clue must have native terminator"
    );
    let end = body.pop().context("dialogue done")?;
    let mut add = pages(extra)?
        .as_array()
        .context("new discovery pages")?
        .clone();
    add[0]["command"] = "para".into();
    add.pop();
    body.extend(add);
    body.push(end);
    Ok(())
}
fn marker(
    room: &mut MapModule,
    tiles: &TilesetDefinition,
    donor: Point,
    at: Point,
    label: &str,
) -> Result<()> {
    clear_wall_block(room, tiles, at)?;
    ensure!(
        room.events
            .bg_events
            .iter()
            .any(|e| (e.x, e.y) == donor && e.event_type == "BGEVENT_READ"),
        "missing native trail sign donor {}",
        room.id
    );
    let old = room.blocks[metatile(room, donor)];
    let index = metatile(room, at);
    room.blocks[index] = old;
    ensure!(
        token(room, tiles, at) == Some("WALL") && neighbours(at).any(|p| walkable(room, tiles, p)),
        "unreadable trail sign {} {at:?}",
        room.id
    );
    room.events.bg_events.push(BackgroundEvent {
        x: at.0,
        y: at.1,
        event_type: "BGEVENT_READ".into(),
        script: label.into(),
    });
    Ok(())
}
fn flag(data: &mut GameDataSet, name: &str) -> Result<()> {
    let global = &mut data.story_event_script_constants.global;
    ensure!(
        !global.contains_key(name),
        "occupied exploration flag {name}"
    );
    let next = global
        .iter()
        .filter(|(k, _)| k.starts_with("EVENT_"))
        .map(|(_, v)| *v)
        .max()
        .context("native events")?
        .checked_add(1)
        .context("exploration event overflow")?;
    u16::try_from(next)?;
    global.insert(name.into(), next);
    Ok(())
}
fn publish(data: &mut GameDataSet, mut room: MapModule) -> Result<()> {
    let name = room.id.clone();
    refresh_event_section(&mut room);
    let label = room
        .attributes
        .blocks_label
        .clone()
        .context("discovery block label")?;
    let bytes = room
        .blocks
        .iter()
        .map(|&block| u8::try_from(block))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    data.map_blocks
        .insert(label, crate::encode_base64_bytes(&bytes));
    let scripts = room
        .attributes
        .map_scripts_label
        .clone()
        .context("discovery map scripts")?;
    let events = room
        .attributes
        .map_events_label
        .clone()
        .context("discovery map events")?;
    // Publish native wire and reassemble exactly as new maps do; do not leave
    // stale script item/flag indexes or drop existing script identities.
    data.map_scripts.extend(room.scripts.clone());
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &name,
        &scripts,
        &events,
        &room,
    )?;
    data.maps.remove(&name);
    let revised = data.assemble_map_module_from_compiled_payloads(&name)?;
    ensure!(
        revised.objects == room.objects
            && revised.events.warps == room.events.warps
            && revised.blocks == room.blocks,
        "discovery publication changed existing room data {name}"
    );
    data.maps.insert(name, revised);
    Ok(())
}
fn local_habitat(
    data: &mut GameDataSet,
    map: &str,
    id: &str,
    min: Point,
    max: Point,
    entry: Point,
) -> Result<()> {
    let room = &data.maps[map];
    let tiles = &data.tilesets[&room.attributes.tileset_name];
    let reach = reachable(room, tiles, entry);
    let wild = data
        .wild_encounters
        .get_mut(map)
        .context("exploration habitat")?;
    ensure!(
        !wild.zones.iter().any(|z| z.id == id),
        "duplicate exploration habitat"
    );
    for y in min.1..=max.1 {
        for x in min.0..=max.0 {
            ensure!(
                token(room, tiles, (x, y)) == Some("TALL_GRASS")
                    && reach.contains(&(x, y))
                    && wild.zone_at(x as i16, y as i16).is_none(),
                "bad exploration grass {map} {x},{y}"
            );
        }
    }
    let mut grass = wild.grass.clone().context("native exploration grass")?;
    for slots in [&mut grass.morning, &mut grass.day, &mut grass.night] {
        ensure!(
            slots.len() == 7,
            "exploration needs standard seven native slots"
        );
        // Promote only a map's existing 1% species to the 10% slot; its
        // native level and time-of-day identity are retained. The rest of
        // the route and all other tables stay exactly as installed.
        slots.swap(3, 6);
    }
    wild.zones.push(WildEncounterZone {
        id: id.into(),
        min_x: min.0 as i16,
        min_y: min.1 as i16,
        max_x: max.0 as i16,
        max_y: max.1 as i16,
        grass_rates: wild.grass_rates.clone().context("exploration step rates")?,
        grass,
    });
    Ok(())
}
fn detroit(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps[DETROIT].clone();
    let tiles = &data.tilesets[&room.attributes.tileset_name];
    ensure!(
        room.attributes.width == 24
            && room.attributes.height == 18
            && data.items.contains_key(PRIZE),
        "Detroit discovery parent"
    );
    let before = reachable(&room, tiles, (0, 18));
    // Two-block dry shortcut between the west clearing and the deep north
    // meadow. Exact untouched forest only; no formerly walkable cell changed.
    let donor = room.blocks[metatile(&room, (36, 10))];
    ensure!(
        (0..4).all(|q| tiles.collision[&format!("{donor:02x}")][q] == "FLOOR"),
        "Detroit return trail floor donor"
    );
    for at in [(34, 6), (36, 6)] {
        clear_wall_block(&room, tiles, at)?;
        let i = metatile(&room, at);
        room.blocks[i] = donor;
    }
    marker(
        &mut room,
        tiles,
        (8, 12),
        (14, 30),
        "MnExplDetroitSouthLookout",
    )?;
    marker(
        &mut room,
        tiles,
        (8, 12),
        (40, 2),
        "MnExplDetroitNorthLookout",
    )?;
    let after = reachable(&room, tiles, (0, 18));
    ensure!(
        before.is_subset(&after)
            && after.contains(&(35, 6))
            && after.contains(&(37, 6))
            && [(14, 30), (40, 2)]
                .into_iter()
                .all(|p| neighbours(p).any(|n| after.contains(&n))),
        "optional Detroit path has no return"
    );
    append(
        &mut room,
        "MN_COHESION_DETROIT_SIGNText",
        &[
            &["WILDLIFE TRAIL"],
            &["Two lookout posts;", "check them both."],
            &["One in the far", "southwest grove."],
            &["The other by the", "northeast pines."],
            &["Bring both marks", "back to this sign."],
        ],
    )?;
    text(
        &mut room,
        "MnExplDetroitSouthText",
        &[
            &["SOUTH LOOKOUT"],
            &["Fresh tracks in", "the tall grass."],
            &["Mark recorded."],
        ],
    )?;
    text(
        &mut room,
        "MnExplDetroitNorthText",
        &[
            &["NORTH LOOKOUT"],
            &["SHEDSTAG and", "HATCHRUSH roam"],
            &["this quiet meadow."],
            &["The narrow trail", "west is a return."],
        ],
    )?;
    text(
        &mut room,
        "MnExplDetroitReturn",
        &[
            &["Both marks saved!"],
            &["A trail volunteer", "left SILVERPOWDER."],
            &["It boosts Bug-type", "moves when held."],
        ],
    )?;
    text(
        &mut room,
        "MnExplDetroitDoneText",
        &[
            &["Both marks saved."],
            &["The quiet meadow", "is always here."],
        ],
    )?;
    rows(
        &mut room,
        "MnExplDetroitSouthLookout",
        vec![
            c("setevent", &[SOUTH]),
            c("jumptext", &["MnExplDetroitSouthText"]),
        ],
    )?;
    rows(
        &mut room,
        "MnExplDetroitNorthLookout",
        vec![
            c("setevent", &[NORTH]),
            c("jumptext", &["MnExplDetroitNorthText"]),
        ],
    )?;
    rows(
        &mut room,
        "MnExplDetroitHelp",
        vec![c("jumptext", &["MN_COHESION_DETROIT_SIGNText"])],
    )?;
    rows(
        &mut room,
        "MnExplDetroitDone",
        vec![c("jumptext", &["MnExplDetroitDoneText"])],
    )?;
    rows(
        &mut room,
        "MnExplDetroitClose",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    ensure!(
        room.scripts.contains_key(BOARD),
        "missing Detroit entrance board"
    );
    room.scripts.insert(
        BOARD.into(),
        json!([
            c("checkevent", &[CLAIM]),
            c("iftrue", &["MnExplDetroitDone"]),
            c("checkevent", &[SOUTH]),
            c("iffalse", &["MnExplDetroitHelp"]),
            c("checkevent", &[NORTH]),
            c("iffalse", &["MnExplDetroitHelp"]),
            c("opentext", &[]),
            c("writetext", &["MnExplDetroitReturn"]),
            c("waitbutton", &[]),
            c("verbosegiveitem", &[PRIZE, "1"]),
            c("iffalse", &["MnExplDetroitClose"]),
            c("setevent", &[CLAIM]),
            c("closetext", &[]),
            c("end", &[])
        ]),
    );
    for f in [NORTH, SOUTH, CLAIM] {
        flag(data, f)?;
    }
    publish(data, room)?;
    local_habitat(
        data,
        DETROIT,
        "MN_EXPL_DETROIT_QUIET_MEADOW",
        (36, 2),
        (39, 5),
        (0, 18),
    )
}
fn preserve(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps[PRESERVE].clone();
    let tiles = &data.tilesets[&room.attributes.tileset_name];
    marker(&mut room, tiles, (12, 10), (36, 6), "MnExplPineBlind")?;
    append(
        &mut room,
        "MN_COHESION_PRESERVE_NOTICEText",
        &[
            &["For REVERLOON,", "take the east loop"],
            &["to the pine blind", "at the north end."],
        ],
    )?;
    text(
        &mut room,
        "MnExplPineBlindText",
        &[
            &["PINE BLIND"],
            &["Listen for loon", "calls in the tall"],
            &["grass north of", "this board."],
            &["A shed BANDRAKE", "fang lies beneath"],
            &["the lookout board."],
        ],
    )?;
    text(
        &mut room,
        "MnExplPineBlindAgainText",
        &[&["PINE BLIND"], &["REVERLOON favors", "the north grass."]],
    )?;
    rows(
        &mut room,
        "MnExplPineBlindAgain",
        vec![c("jumptext", &["MnExplPineBlindAgainText"])],
    )?;
    rows(
        &mut room,
        "MnExplPineBlindClose",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    rows(
        &mut room,
        "MnExplPineBlind",
        vec![
            c("checkevent", &[PINE_FANG]),
            c("iftrue", &["MnExplPineBlindAgain"]),
            c("opentext", &[]),
            c("writetext", &["MnExplPineBlindText"]),
            c("waitbutton", &[]),
            c("verbosegiveitem", &["DRAGON_FANG", "1"]),
            c("iffalse", &["MnExplPineBlindClose"]),
            c("setevent", &[PINE_FANG]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    ensure!(
        data.items.contains_key("DRAGON_FANG"),
        "pine discovery held item"
    );
    flag(data, PINE_FANG)?;
    publish(data, room)?;
    local_habitat(
        data,
        PRESERVE,
        "MN_EXPL_PINE_BLIND",
        (34, 2),
        (37, 5),
        (16, 31),
    )
}
fn rainy(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps[RAINY].clone();
    append(
        &mut room,
        "MnFallswarden_linesText",
        &[
            &["Watch VERNACAPE", "in the deep grass"],
            &["on the east bank,", "above the inlet."],
        ],
    )?;
    publish(data, room)?;
    local_habitat(
        data,
        RAINY,
        "MN_EXPL_RAINY_EAST_BANK",
        (58, 28),
        (59, 33),
        (63, 44),
    )
}
fn former(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps[SHORES].clone();
    append(
        &mut room,
        "MnBasinText_surveyor_compare",
        &[
            &["SILOHAWK nests in", "the grass between"],
            &["the middle and", "lower terraces."],
        ],
    )?;
    publish(data, room)?;
    local_habitat(
        data,
        SHORES,
        "MN_EXPL_FORMER_SHORES_TERRACE",
        (12, 16),
        (15, 19),
        (14, 0),
    )
}
impl GameDataSet {
    /// Install on the current regional campaign after the route and creature
    /// layers. Repeat loads return without duplicating receipts.
    pub fn materialize_exploration_quality(
        &mut self,
        _files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        if ![DETROIT, PRESERVE, RAINY, SHORES]
            .iter()
            .all(|name| self.maps.contains_key(*name))
            || self.story_event_script_constants.global.contains_key(CLAIM)
        {
            return Ok(());
        }
        detroit(self)?;
        preserve(self)?;
        rainy(self)?;
        former(self)?;
        Ok(())
    }
}
