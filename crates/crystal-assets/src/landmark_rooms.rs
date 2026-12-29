//! Landmark-specific floor plans: trained staff, working stairs and clear
//! through-checkpoints. Preserve every existing map ID, native service and
//! warp record; new lighthouse levels append within their original groups.
use std::collections::{BTreeSet, VecDeque};
use std::sync::LazyLock;

use anyhow::{Context, Result, ensure};
use crystal_core::map::{BackgroundEvent, ObjectEvent, WarpEvent};
use serde::Deserialize;
use serde_json::json;

use crate::character_continuity::refresh_existing_scenes;
use crate::runtime_script_authoring::{command as c, refresh_event_section, scene_pages};
use crate::{GameDataSet, MapModule};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Plan {
    pub(crate) id: String,
    pub(crate) bank: String,
    pub(crate) width: u16,
    pub(crate) height: u16,
    old_width: Option<u16>,
    old_height: Option<u16>,
    old_blocks: Option<Vec<u16>>,
    pub(crate) blocks: Vec<u16>,
    pub(crate) draw: Vec<Option<String>>,
    new: bool,
}

static PLANS: LazyLock<Vec<Plan>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1227-landmarks/rooms.json"
    ))
    .expect("native landmark floor plans")
});

pub(crate) fn plan(map: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|p| p.id == map)
}

fn conversation(room: &mut MapModule, label: &str, face: bool) -> Result<()> {
    let text = format!("{label}Text");
    ensure!(
        room.scripts.insert(text.clone(), scene_pages(&text)?).is_none()
            && room
                .scripts
                .insert(
                    label.into(),
                    json!([c(
                        if face {
                            "jumptextfaceplayer"
                        } else {
                            "jumptext"
                        },
                        &[&text]
                    )])
                )
                .is_none(),
        "occupied landmark dialogue {label}"
    );
    Ok(())
}
fn sign(room: &mut MapModule, at: [u16; 2], label: &str) -> Result<()> {
    ensure!(
        !room.events.bg_events.iter().any(|e| [e.x, e.y] == at),
        "overlap landmark sign"
    );
    conversation(room, label, false)?;
    room.events.bg_events.push(BackgroundEvent {
        x: at[0],
        y: at[1],
        event_type: "BGEVENT_READ".into(),
        script: label.into(),
    });
    Ok(())
}
fn resident(label: &str, sprite: &str, at: [u16; 2]) -> ObjectEvent {
    ObjectEvent {
        sprite: sprite.into(),
        sprite_has_facings: true,
        x: at[0],
        y: at[1],
        spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: label.into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(label.into()),
        sightline_direction_override: None,
    }
}
fn warp(room: &mut MapModule, at: [u16; 2], name: &str, constant: &str, index: i16) -> Result<()> {
    ensure!(
        !room.events.warps.iter().any(|w| [w.x, w.y] == at),
        "occupied landmark stairs"
    );
    let next = room.events.warps.last().map(|w| w.index + 1).unwrap_or(1);
    room.events.warps.push(WarpEvent {
        index: next,
        x: at[0],
        y: at[1],
        target_map_constant: constant.into(),
        target_map: name.into(),
        target_warp_id: index,
    });
    Ok(())
}
fn cell<'a>(
    data: &'a GameDataSet,
    bank: &str,
    width: u16,
    blocks: &[u16],
    at: [u16; 2],
) -> Option<&'a str> {
    let [x, y] = at;
    if x / 2 >= width || y / 2 >= u16::try_from(blocks.len() / usize::from(width)).ok()? {
        return None;
    }
    let b = blocks[usize::from(y / 2) * usize::from(width) + usize::from(x / 2)];
    data.tilesets
        .get(bank)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}
fn kind<'a>(data: &'a GameDataSet, room: &MapModule, at: [u16; 2]) -> Option<&'a str> {
    cell(
        data,
        &room.attributes.tileset_name,
        room.attributes.width,
        &room.blocks,
        at,
    )
}
fn adjacent([x, y]: [u16; 2]) -> impl Iterator<Item = [u16; 2]> {
    [
        x.checked_sub(1).map(|x| [x, y]),
        y.checked_sub(1).map(|y| [x, y]),
        x.checked_add(1).map(|x| [x, y]),
        y.checked_add(1).map(|y| [x, y]),
    ]
    .into_iter()
    .flatten()
}
fn traversable(k: Option<&str>) -> bool {
    matches!(
        k,
        Some(
            "FLOOR"
                | "STAIRCASE"
                | "LADDER"
                | "WARP_CARPET_DOWN"
                | "WARP_CARPET_LEFT"
                | "WARP_CARPET_RIGHT"
        )
    )
}
fn reachable(data: &GameDataSet, room: &MapModule, start: [u16; 2]) -> BTreeSet<[u16; 2]> {
    let mut seen = BTreeSet::from([start]);
    let bodies: BTreeSet<_> = room.objects.iter().map(|o| [o.x, o.y]).collect();
    let mut queue = VecDeque::from([start]);
    while let Some(pos) = queue.pop_front() {
        for next in adjacent(pos) {
            if traversable(kind(data, room, next)) && !bodies.contains(&next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}
fn validate(data: &GameDataSet, room: &MapModule) -> Result<()> {
    let warps = &room.events.warps;
    ensure!(
        !warps.is_empty() && room.objects.len() <= 255,
        "landmark event capacity"
    );
    let start = [warps[0].x, warps[0].y];
    let seen = reachable(data, room, start);
    for w in warps {
        ensure!(
            traversable(kind(data, room, [w.x, w.y])) && seen.contains(&[w.x, w.y]),
            "unreachable warp {} {},{}",
            room.id,
            w.x,
            w.y
        );
    }
    let mut placements = BTreeSet::new();
    for o in &room.objects {
        let pos = [o.x, o.y];
        ensure!(
            kind(data, room, pos) == Some("FLOOR") && placements.insert(pos),
            "blocked landmark actor {} {}",
            room.id,
            o.script
        );
        let mut access = adjacent(pos).any(|p| seen.contains(&p));
        // The existing staffed counter deliberately sits between a clerk
        // and the customer. The interaction goes through one counter tile.
        for [x, y] in adjacent(pos) {
            if kind(data, room, [x, y]) == Some("COUNTER") {
                let next = [
                    x.checked_add_signed(i16::try_from(i32::from(x) - i32::from(o.x))?)
                        .unwrap_or(x),
                    y.checked_add_signed(i16::try_from(i32::from(y) - i32::from(o.y))?)
                        .unwrap_or(y),
                ];
                access |= seen.contains(&next);
            }
        }
        ensure!(
            access,
            "unreachable landmark actor {} {}",
            room.id,
            o.script
        );
    }
    for e in &room.events.bg_events {
        let p = [e.x, e.y];
        ensure!(
            seen.contains(&p) || adjacent(p).any(|p| seen.contains(&p)),
            "unreachable landmark display {}",
            e.script
        );
    }
    Ok(())
}
fn install_geometry(data: &GameDataSet, room: &mut MapModule, p: &Plan) -> Result<()> {
    ensure!(
        p.old_width == Some(room.attributes.width)
            && p.old_height == Some(room.attributes.height)
            && p.old_blocks.as_ref() == Some(&room.blocks)
            && p.bank == room.attributes.tileset_name,
        "landmark layout preimage {}",
        p.id
    );
    for y in 0..room.attributes.height * 2 {
        for x in 0..room.attributes.width * 2 {
            if kind(data, room, [x, y]) == Some("FLOOR") {
                ensure!(
                    cell(data, &p.bank, p.width, &p.blocks, [x, y]) == Some("FLOOR"),
                    "old save floor blocked by landmark {}",
                    p.id
                );
            }
        }
    }
    for w in &room.events.warps {
        let tile = [w.x, w.y];
        ensure!(
            kind(data, room, tile) == cell(data, &p.bank, p.width, &p.blocks, tile),
            "landmark warp role changed"
        );
    }
    room.attributes.width = p.width;
    room.attributes.height = p.height;
    room.blocks.clone_from(&p.blocks);
    Ok(())
}
fn publish(data: &mut GameDataSet, mut room: MapModule) -> Result<()> {
    validate(data, &room)?;
    refresh_event_section(&mut room);
    let id = room.id.clone();
    let attrs = &room.attributes;
    let constant = attrs
        .map_constant
        .as_ref()
        .context("landmark constant")?
        .clone();
    let blocks_label = attrs
        .blocks_label
        .as_ref()
        .context("landmark blocks")?
        .clone();
    data.map_blocks.insert(
        blocks_label,
        crate::encode_base64_bytes(
            &room
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?,
        ),
    );
    data.map_attributes.insert(id.clone(), attrs.clone());
    data.map_dimensions.insert(
        constant.clone(),
        json!({"width":attrs.width,"height":attrs.height}),
    );
    let meta = data
        .runtime_map_metadata
        .get_mut(&constant)
        .context("landmark map metadata")?;
    meta.width = attrs.width;
    meta.height = attrs.height;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        attrs
            .map_scripts_label
            .as_deref()
            .context("landmark scripts")?,
        attrs
            .map_events_label
            .as_deref()
            .context("landmark events")?,
        &room,
    )?;
    data.maps.remove(&id);
    let mut loaded = data
        .assemble_map_module_from_compiled_payloads(&id)
        .with_context(|| format!("landmark native scripts {id}"))?;
    loaded.blocks = room.blocks;
    data.maps.insert(id, loaded);
    Ok(())
}

fn store(data: &mut GameDataSet, p: &Plan) -> Result<()> {
    let mut room = data.maps.get(&p.id).context("department floor")?.clone();
    install_geometry(data, &mut room, p)?;
    let n =
        p.id.strip_suffix('F')
            .context("floor number")?
            .chars()
            .last()
            .context("floor")?
            .to_digit(10)
            .context("floor")? as usize;
    sign(&mut room, [19, 1], &format!("MnWestDept{n}Directory"))?;
    sign(&mut room, [23, 1], &format!("MnWestDept{n}Display"))?;
    let label = format!("MnWestDept{n}Specialist");
    conversation(&mut room, &label, true)?;
    room.objects.push(resident(
        &label,
        [
            "SPRITE_TEACHER",
            "SPRITE_NURSE",
            "SPRITE_SUPER_NERD",
            "SPRITE_POKEFAN_F",
            "SPRITE_GENTLEMAN",
        ][n - 1],
        [24, 8],
    ));
    // One actual shopper per department uses the old lobby rather than
    // standing in the east-side showcase. Conversations explain why the
    // department matters in play; no additional city population churn.
    let shopper = format!("MnWestDept{n}Shopper");
    let (at, sprite, display) = [
        ([11, 6], "SPRITE_POKEFAN_M", [12, 8]),
        ([7, 7], "SPRITE_LASS", [2, 8]),
        ([9, 5], "SPRITE_SUPER_NERD", [6, 8]),
        ([3, 8], "SPRITE_POKEFAN_F", [8, 8]),
        ([10, 7], "SPRITE_GENTLEMAN", [2, 8]),
    ][n - 1];
    conversation(&mut room, &shopper, true)?;
    room.objects.push(resident(&shopper, sprite, at));
    sign(&mut room, display, &format!("MnWestDept{n}StockPlaque"))?;
    publish(data, room)
}

fn gate(data: &mut GameDataSet, p: &Plan) -> Result<()> {
    let mut room = data.maps.get(&p.id).context("checkpoint room")?.clone();
    install_geometry(data, &mut room, p)?;
    let tag = p.id.trim_start_matches("Mn");
    sign(&mut room, [3, 10], &format!("MnWest{tag}TrailBoard"))?;
    sign(&mut room, [6, 10], &format!("MnWest{tag}FieldBoard"))?;
    let display = match p.id.as_str() {
        "MnItascaGatehouse" => [4, 14],
        "MnGrandMaraisShoreGate" => [0, 8],
        "MnTallTaleForestGate" => [6, 14],
        _ => anyhow::bail!("unknown landmark gate {tag}"),
    };
    sign(&mut room, display, &format!("MnWest{tag}Exhibit"))?;
    publish(data, room)
}

fn tower_constant(base: &str, suffix: &str) -> String {
    let root = if base == "MnGrandMaraisLighthouse" {
        "MN_GRAND_MARAIS_LIGHTHOUSE"
    } else {
        "MN_R11_SPLIT_ROCK_LIGHTHOUSE"
    };
    if suffix.is_empty() {
        root.into()
    } else {
        format!("{root}_{}", suffix.to_ascii_uppercase())
    }
}
fn new_level(data: &mut GameDataSet, p: &Plan, base: &str, suffix: &str) -> Result<()> {
    let parent = &data.maps[base].attributes;
    let mut attrs = parent.clone();
    let constant = tower_constant(base, suffix);
    attrs.map_constant = Some(constant.clone());
    attrs.width = p.width;
    attrs.height = p.height;
    attrs.border_block = 0x3e;
    attrs.connections.clear();
    let bank = format!("{}_Blocks", p.id);
    let events = format!("{}_MapEvents", p.id);
    let programs = format!("{}_MapScripts", p.id);
    attrs.blocks_label = Some(bank.clone());
    attrs.map_events_label = Some(events.clone());
    attrs.map_scripts_label = Some(programs.clone());
    let mut meta = data
        .runtime_map_metadata
        .get(
            parent
                .map_constant
                .as_ref()
                .context("lighthouse map constant")?,
        )
        .context("native lighthouse metadata")?
        .clone();
    meta.map_id = data
        .runtime_map_metadata
        .values()
        .filter(|m| m.group_id == meta.group_id)
        .map(|m| m.map_id)
        .max()
        .and_then(|i| i.checked_add(1))
        .context("lighthouse map capacity")?;
    ensure!(
        !data.maps.contains_key(&p.id) && !data.runtime_map_metadata.contains_key(&constant),
        "occupied lighthouse level"
    );
    meta.name = p.id.clone();
    meta.constant = constant.clone();
    meta.width = p.width;
    meta.height = p.height;
    data.runtime_map_metadata.insert(constant.clone(), meta);
    data.map_attributes.insert(p.id.clone(), attrs);
    data.map_dimensions
        .insert(constant, json!({"width":p.width,"height":p.height}));
    data.map_blocks.insert(
        bank,
        crate::encode_base64_bytes(
            &p.blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?,
        ),
    );
    if let Some(mark) = data.pokegear_landmarks.map_to_landmark.get(base).cloned() {
        data.pokegear_landmarks
            .map_to_landmark
            .insert(p.id.clone(), mark);
    }
    data.map_scripts.insert(
        programs,
        json!([c("def_scene_scripts", &[]), c("def_callbacks", &[])]),
    );
    data.map_scripts.insert(
        events,
        json!([
            c("db", &["0", "0"]),
            c("def_warp_events", &[]),
            c("def_coord_events", &[]),
            c("def_bg_events", &[]),
            c("def_object_events", &[])
        ]),
    );
    data.npcs.insert(p.id.clone(), json!([]));
    Ok(())
}
fn tower(data: &mut GameDataSet, base: &str) -> Result<()> {
    let split = base == "MnR11SplitRockLighthouse";
    let ground = plan(base).context("beacon plan")?;
    let quarters_id = format!("{base}Quarters");
    let lantern_id = format!("{base}Lantern");
    let q = plan(&quarters_id).context("keeper quarters")?;
    let l = plan(&lantern_id).context("lantern gallery")?;
    new_level(data, q, base, "Quarters")?;
    new_level(data, l, base, "Lantern")?;
    let mut room = data.maps[base].clone();
    install_geometry(data, &mut room, ground)?;
    let stair = ground.old_width.context("ground width")? * 2;
    warp(
        &mut room,
        [stair, 2],
        &quarters_id,
        &tower_constant(base, "Quarters"),
        1,
    )?;
    sign(&mut room, [stair, 4], &format!("{base}Drive"))?;
    if split {
        sign(&mut room, [12, 6], "MnR11SplitRockFogExhibit")?;
    }
    publish(data, room)?;
    let mut room = data.assemble_map_module_from_compiled_payloads(&quarters_id)?;
    warp(&mut room, [2, 2], base, &tower_constant(base, ""), 3)?;
    warp(
        &mut room,
        [12, 2],
        &lantern_id,
        &tower_constant(base, "Lantern"),
        1,
    )?;
    let log = if split { [4, 8] } else { [10, 8] };
    sign(&mut room, log, &format!("{base}KeeperLog"))?;
    let label = format!("{base}Caretaker");
    conversation(&mut room, &label, true)?;
    room.objects.push(resident(
        &label,
        if split {
            "SPRITE_GENTLEMAN"
        } else {
            "SPRITE_SAILOR"
        },
        if split { [6, 7] } else { [8, 7] },
    ));
    publish(data, room)?;
    let mut room = data.assemble_map_module_from_compiled_payloads(&lantern_id)?;
    warp(
        &mut room,
        [2, 2],
        &quarters_id,
        &tower_constant(base, "Quarters"),
        2,
    )?;
    let telescope = [(l.width - 2) * 2, 8];
    sign(&mut room, telescope, &format!("{base}Telescope"))?;
    if split {
        sign(&mut room, [7, 7], "MnR11SplitRockFresnelExhibit")?;
    }
    let signal = format!("{base}SignalPanel");
    let signal_text = format!("{signal}Text");
    let after = format!("{signal}After");
    let after_text = format!("{after}Text");
    room.scripts.insert(signal_text.clone(), scene_pages(&signal_text)?);
    let done = if split { &signal_text } else { &after_text };
    room.scripts.insert(after_text.clone(), scene_pages(done)?);
    room.scripts
        .insert(after.clone(), json!([c("jumptext", &[&after_text])]));
    let panel = if split {
        json!([c("jumptext", &[&signal_text])])
    } else {
        json!([
            c("checkevent", &["EVENT_MN_GRAND_MARAIS_SIGNAL"]),
            c("iftrue", &[&after]),
            c("jumptext", &[&signal_text])
        ])
    };
    room.scripts.insert(signal.clone(), panel);
    room.events.bg_events.push(BackgroundEvent {
        x: l.width * 2 - 5,
        y: 1,
        event_type: "BGEVENT_READ".into(),
        script: signal,
    });
    publish(data, room)
}
// Split Rock's independent cliff lighthouse cannot change its optical display
// merely because the player repaired Grand Marais's modern harbor beacon.
const SPLIT_MAP: &str = "MnR11SplitRockLighthouseLantern";
const SPLIT_PANEL: &str = "MnR11SplitRockLighthouseSignalPanel";
const SPLIT_TEXT: &str = "MnR11SplitRockLighthouseSignalPanelText";
const SPLIT_AFTER: &str = "MnR11SplitRockLighthouseSignalPanelAfter";
const SPLIT_AFTER_TEXT: &str = "MnR11SplitRockLighthouseSignalPanelAfterText";

fn historic_split_pages() -> Result<serde_json::Value> {
    // Exact independent-optic pages from the prior landmark source. Present
    // saved-dialogue aliases carrying these pages need not be rewritten.
    use crate::authored_dialogue::{AuthoredDialoguePage, compile};
    compile(&[
        AuthoredDialoguePage { lines: vec!["FRESNEL LENS".into(), "The cliff beacon".into()] },
        AuthoredDialoguePage { lines: vec!["sweeps open water.".into(), "A fog horn guides".into()] },
        AuthoredDialoguePage { lines: vec!["ships below it.".into()] },
    ])
}

fn split_optic_alias(
    panel: Option<&serde_json::Value>,
    text: Option<&serde_json::Value>,
    after: [Option<&serde_json::Value>; 2],
    aliases: [Option<&serde_json::Value>; 2],
) -> Result<(serde_json::Value, serde_json::Value)> {
    let old = json!([
        c("checkevent", &["EVENT_MN_GRAND_MARAIS_SIGNAL"]),
        c("iftrue", &[SPLIT_AFTER]),
        c("jumptext", &[SPLIT_TEXT]),
    ]);
    let local = json!([c("jumptext", &[SPLIT_TEXT])]);
    let return_alias = json!([c("jumptext", &[SPLIT_AFTER_TEXT])]);
    ensure!(panel == Some(&old) || panel == Some(&local), "changed Split Rock optical panel");
    ensure!(after.iter().flatten().all(|v| *v == &return_alias), "changed historic Split Rock optical alias");
    let optics = scene_pages(SPLIT_TEXT)?;
    let historic = historic_split_pages()?;
    ensure!(text.is_some_and(|v| v == &optics || v == &historic), "changed Split Rock optical text");
    ensure!(aliases.iter().flatten().all(|v| *v == &optics || *v == &historic), "changed historic Split Rock optical text");
    // Fresh landmark assembly intentionally drops unreachable labels once its
    // public panel is local-only. A missing alias is therefore not a missing
    // optical exhibit. Preserve the exact historical page if already present.
    let alias = aliases.into_iter().flatten().next().cloned().unwrap_or_else(|| optics.clone());
    Ok((optics, alias))
}

fn separate_split_rock_optics(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps.get(SPLIT_MAP).context("native Split Rock lantern")?.clone();
    let local = json!([c("jumptext", &[SPLIT_TEXT])]);
    let return_alias = json!([c("jumptext", &[SPLIT_AFTER_TEXT])]);
    let (optics, alias) = split_optic_alias(
        room.scripts.get(SPLIT_PANEL),
        room.scripts.get(SPLIT_TEXT),
        [room.scripts.get(SPLIT_AFTER), data.map_scripts.get(SPLIT_AFTER)],
        [room.scripts.get(SPLIT_AFTER_TEXT), data.map_scripts.get(SPLIT_AFTER_TEXT)],
    )?;
    if room.scripts.get(SPLIT_PANEL) != Some(&local) || room.scripts.get(SPLIT_TEXT) != Some(&optics) {
        room.scripts.insert(SPLIT_PANEL.into(), local);
        room.scripts.insert(SPLIT_TEXT.into(), optics);
        publish(data, room)?;
    }
    // Historical saved text lookup still works, without putting the old
    // harbor-controlled branch back in the reachable script program.
    let room = data.maps.get_mut(SPLIT_MAP).context("native Split Rock lantern")?;
    let alias_text = std::collections::BTreeMap::from([(SPLIT_AFTER_TEXT.into(), alias.clone())]);
    room.script_text_bodies.extend(crate::parse_script_text_bodies(SPLIT_MAP, &alias_text)?);
    room.scripts.insert(SPLIT_AFTER_TEXT.into(), alias.clone());
    room.scripts.insert(SPLIT_AFTER.into(), return_alias.clone());
    data.map_scripts.insert(SPLIT_AFTER_TEXT.into(), alias);
    data.map_scripts.insert(SPLIT_AFTER.into(), return_alias);
    Ok(())
}
impl GameDataSet {
    /// Public checkpoint, store and lighthouse modernization. No new
    /// progression flag or story gate is imposed by visiting these rooms.
    pub fn materialize_landmark_rooms(&mut self) -> Result<()> {
        if self.maps.contains_key("MnGrandMaraisLighthouseQuarters") {
            for p in PLANS.iter() {
                refresh_existing_scenes(self, &p.id, |label| {
                    label.starts_with("MnWest")
                        || label.starts_with("MnR11SplitRock")
                        || label.starts_with("MnGrandMaraisLighthouse")
                })?;
            }
            return separate_split_rock_optics(self);
        }
        for p in PLANS.iter().filter(|p| !p.new) {
            if p.id.starts_with("MnMinneapolisDepartmentStore") {
                store(self, p)?;
            } else if !p.id.ends_with("Lighthouse") {
                gate(self, p)?;
            }
        }
        tower(self, "MnGrandMaraisLighthouse")?;
        tower(self, "MnR11SplitRockLighthouse")?;
        separate_split_rock_optics(self)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_rock_local_optics_accepts_pruned_historic_alias_and_rejects_foreign_programs() -> Result<()> {
        let local = json!([c("jumptext", &[SPLIT_TEXT])]);
        let return_alias = json!([c("jumptext", &[SPLIT_AFTER_TEXT])]);
        let optics = scene_pages(SPLIT_TEXT)?;
        let historic = historic_split_pages()?;
        let harbor = scene_pages("MnGrandMaraisLighthouseSignalPanelAfterText")?;
        let foreign = json!([c("setevent", &["EVENT_MN_GRAND_MARAIS_SIGNAL"])]);
        assert_eq!(split_optic_alias(Some(&local), Some(&optics), [None, None], [None, None])?, (optics.clone(), optics.clone()));
        assert_eq!(split_optic_alias(Some(&local), Some(&optics), [None, Some(&return_alias)], [None, Some(&historic)])?, (optics.clone(), historic.clone()));
        assert_eq!(split_optic_alias(Some(&local), Some(&historic), [Some(&return_alias), None], [Some(&historic), None])?, (optics.clone(), historic));
        assert!(split_optic_alias(Some(&local), None, [None, None], [None, None]).is_err());
        assert!(split_optic_alias(Some(&local), Some(&harbor), [None, None], [None, None]).is_err());
        assert!(split_optic_alias(Some(&local), Some(&optics), [None, None], [None, Some(&harbor)]).is_err());
        assert!(split_optic_alias(Some(&local), Some(&optics), [Some(&return_alias), Some(&foreign)], [None, None]).is_err());
        assert!(split_optic_alias(Some(&foreign), Some(&optics), [None, None], [None, None]).is_err());
        Ok(())
    }
    #[test]
    fn reviewed_plans_have_unique_maps_and_native_block_geometry() {
        let mut ids = BTreeSet::new();
        assert_eq!(PLANS.len(), 14);
        assert_eq!(PLANS.iter().filter(|p| p.new).count(), 4);
        for p in PLANS.iter() {
            assert!(ids.insert(&p.id));
            assert_eq!(p.blocks.len(), usize::from(p.width) * usize::from(p.height));
            assert_eq!(p.draw.len(), p.blocks.len() * 4);
            assert!(p.blocks.iter().all(|&b| b <= 255));
            if !p.new {
                assert_eq!(
                    p.old_blocks.as_ref().unwrap().len(),
                    usize::from(p.old_width.unwrap()) * usize::from(p.old_height.unwrap())
                );
            }
        }
        for floor in 1..=5 {
            for role in ["Directory", "Display", "Specialist", "Shopper", "StockPlaque"] {
                let label = format!("MnWestDept{floor}{role}Text");
                scene_pages(&label).expect("each floor has its own staff and display text");
            }
        }
    }
}
