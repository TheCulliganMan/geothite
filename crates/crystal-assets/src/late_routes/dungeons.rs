//! New optional depth below the existing route shelters. Old map IDs, player
//! coordinates, warp indices, quest speakers and upper crossings stay intact.
#[path = "dungeon_plans.rs"]
mod plans;

use crate::minnesota_talk::street_homes::warp;
use crate::{
    GameDataSet,
    runtime_script_authoring::{command as op, refresh_event_section},
};
use anyhow::{Context, Result, ensure};
use crystal_core::map::WarpEvent;
use serde_json::{Value, json};

struct Level {
    name: &'static str,
    upper: &'static str,
    parent_at: (u16, u16), // metatile; ignored for an authored lower floor
    next: Option<&'static str>,
    bank: &'static str,
    rows: &'static [&'static str],
    reward: &'static str,
    label: &'static str,
    clue: &'static [&'static str],
    first: &'static [&'static str],
    switch: &'static [&'static str],
    opened: &'static [&'static str],
}

const LEVELS: &[Level] = &[
    Level {
        name: "MnR13CaveB1F",
        upper: "MnR13Cave1F",
        parent_at: (10, 3),
        next: None,
        bank: "cave",
        rows: plans::CEDAR_AQUIFER,
        reward: "MAX_ELIXER",
        label: "CedarAquifer",
        clue: &[
            "CEDAR AQUIFER",
            "The spillway is",
            "shut. Walk round",
            "the western pool.",
            "Pull iron ring.",
        ],
        first: &[],
        switch: &["Old sluice ring.", "Release the water?"],
        opened: &[
            "You hear the rush.",
            "Spillway drops.",
            "The east cache",
            "is now reachable.",
        ],
    },
    Level {
        name: "MnR10CaveB1F",
        upper: "MnR10Cave1F",
        parent_at: (14, 11),
        next: None,
        bank: "cave",
        rows: plans::TACONITE_SIGNALS,
        reward: "PP_UP",
        label: "TaconiteSignals",
        clue: &[
            "TACONITE SIGNAL",
            "Follow the west",
            "survey marks to",
            "the brass token.",
            "Then turn the",
            "south signal.",
        ],
        first: &["BRASS TOKEN", "The signal number", "is etched on it."],
        switch: &["The signal wheel.", "Set the token?"],
        opened: &[
            "The hoist clanks.",
            "Two passages open.",
            "Use the lower",
            "return shortcut.",
        ],
    },
    Level {
        name: "MnR17CaveB1F",
        upper: "MnR17Cave1F",
        parent_at: (13, 4),
        next: Some("MnR17CaveB2F"),
        bank: "cave",
        rows: plans::GRANITE_SURVEY,
        reward: "HARD_STONE",
        label: "GraniteSurvey",
        clue: &[
            "GRANITE SURVEY",
            "Two old markers:",
            "northwest number,",
            "southeast latch.",
            "The latch opens",
            "the frost stairs.",
        ],
        first: &["SURVEY NUMBER 6", "Remember this", "before the latch."],
        switch: &["An old latch.", "Set marker SIX?"],
        opened: &["The stone shifts.", "The northeast", "stairs are clear."],
    },
    Level {
        name: "MnR17CaveB2F",
        upper: "MnR17CaveB1F",
        parent_at: (0, 0),
        next: None,
        bank: "ice_path",
        rows: plans::GRANITE_FROST,
        reward: "NEVERMELTICE",
        label: "GraniteFrost",
        clue: &[
            "GRANITE FROST",
            "Slide along ice.",
            "Use rock pillars",
            "to turn. Cache",
            "is northeast.",
            "Ladder is south.",
        ],
        first: &[],
        switch: &[],
        opened: &[],
    },
    Level {
        name: "MnR20CaveB1F",
        upper: "MnR20Cave1F",
        parent_at: (20, 5),
        next: None,
        bank: "ice_path",
        rows: plans::RAINY_ICE_LENS,
        reward: "MAX_REVIVE",
        label: "RainyIceLens",
        clue: &[
            "RAINY ICE LENS",
            "Use rock stops",
            "to turn on ice.",
            "The old pack lies",
            "on the east shelf.",
            "Return south.",
        ],
        first: &[],
        switch: &[],
        opened: &[],
    },
];

fn at(level: &Level, symbol: u8) -> Option<(u16, u16)> {
    level.rows.iter().enumerate().find_map(|(y, row)| {
        row.bytes()
            .position(|b| b == symbol)
            .map(|x| (x as u16, y as u16))
    })
}
fn pos(p: (u16, u16)) -> (u16, u16) {
    (2 * p.0 + 1, 2 * p.1 + 1)
}
fn flag(level: &Level, suffix: &str) -> String {
    format!(
        "EVENT_MN_DEEP_{}_{}",
        level.label.to_ascii_uppercase(),
        suffix
    )
}
fn label(level: &Level, suffix: &str) -> String {
    format!("Mn{}{}", level.label, suffix)
}
fn text(data: &mut GameDataSet, label: &str, lines: &[&str]) -> Result<()> {
    ensure!(
        lines.iter().all(|s| s.chars().count() <= 18),
        "deep cave text too long {label}"
    );
    let mut body = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        body.push(op(
            if i == 0 {
                "text"
            } else if i % 2 == 1 {
                "line"
            } else {
                "para"
            },
            &[&format!("\"{line}\"")],
        ));
    }
    body.push(op("done", &[]));
    put(data, label, body)
}
fn put(data: &mut GameDataSet, label: &str, body: Vec<Value>) -> Result<()> {
    ensure!(
        data.map_scripts
            .insert(label.to_owned(), Value::Array(body))
            .is_none(),
        "occupied deep cave script {label}"
    );
    Ok(())
}
fn jump(data: &mut GameDataSet, level: &Level, suffix: &str, lines: &[&str]) -> Result<()> {
    let id = label(level, suffix);
    let msg = format!("{id}Text");
    text(data, &msg, lines)?;
    put(data, &id, vec![op("jumptext", &[&msg])])
}
fn changes(level: &Level) -> Vec<Value> {
    let mut out = Vec::new();
    for (y, row) in level.rows.iter().enumerate() {
        for (x, b) in row.bytes().enumerate() {
            if matches!(b, b'g' | b'w') {
                out.push(op(
                    "changeblock",
                    &[&(x * 2).to_string(), &(y * 2).to_string(), "111"],
                ));
            }
        }
    }
    out
}
fn draw(level: &Level) -> Result<Vec<u8>> {
    let width = level.rows[0].len();
    let h = level.rows.len();
    ensure!(
        level.rows.iter().all(|row| row.len() == width),
        "lower cave rectangular"
    );
    let ice = level.bank == "ice_path";
    let mut blocks = Vec::new();
    for (y, row) in level.rows.iter().enumerate() {
        for (x, b) in row.bytes().enumerate() {
            let grain = (x * 19 + y * 7 + x * y) % 3;
            let open_neighbor = [
                (x.checked_sub(1), Some(y)),
                (Some(x + 1), Some(y)),
                (Some(x), y.checked_sub(1)),
                (Some(x), Some(y + 1)),
            ]
            .iter()
            .any(|&(u, v)| {
                u.zip(v)
                    .is_some_and(|(u, v)| u < width && v < h && level.rows[v].as_bytes()[u] != b'#')
            });
            let v = match (ice, b) {
                (false, b'#') if open_neighbor => 0x34,
                (false, b'#') => [0x6b, 0x6c, 0x6e][grain],
                (false, b'.') => [0x6f, 0x70, 0x71][grain],
                (false, b'~' | b'w') => 0x0f,
                (false, b'u') => 0x07,
                (false, b'd') => 0x0b,
                (false, b'g') => 0x34,
                (false, b's') => 0x60,
                (false, b't') => 0x61,
                (false, b'r') => 0x50,
                (true, b'#') if open_neighbor => 0x47,
                (true, b'#') => [0x4d, 0x4e, 0x4f][grain],
                (true, b'.') => 0x02,
                (true, b'i') => 0x1f,
                (true, b'u') => 0x07,
                (true, b'd') => 0x03,
                (true, b'r') => 0x48,
                _ => anyhow::bail!("unexpected {} lower cavern symbol {b}", level.name),
            };
            blocks.push(v);
        }
    }
    Ok(blocks)
}

impl GameDataSet {
    /// Install all lower levels as one map-catalog operation after the
    /// previously shipped post-League and northern story rooms.
    pub(super) fn materialize_late_dungeons(&mut self) -> Result<()> {
        if self.maps.contains_key(LEVELS[0].name) {
            return Ok(());
        }
        if !LEVELS.iter().filter(|l| l.parent_at != (0, 0)).all(|l| {
            self.maps
                .get(l.upper)
                .is_some_and(|m| m.attributes.tileset_name == "cave")
        }) {
            return Ok(());
        }
        let mut last = self
            .story_event_script_constants
            .global
            .iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(key, _)| key.starts_with("EVENT_"))
            .filter_map(|(_, v)| u16::try_from(*v).ok())
            .max()
            .context("regional flags")?;
        for level in LEVELS {
            for suffix in ["FOUND", "OPEN", "LOOT"] {
                last = last.checked_add(1).context("deep cave flag capacity")?;
                ensure!(
                    self.story_event_script_constants
                        .global
                        .insert(flag(level, suffix), i64::from(last))
                        .is_none(),
                    "deep cave event occupied"
                );
            }
        }
        // Register every destination before compiling any warp closure.
        for level in LEVELS {
            let parent = self
                .map_attributes
                .get(level.upper)
                .context("upper cavern")?;
            let mut attrs = parent.clone();
            let source_const = attrs
                .map_constant
                .as_ref()
                .context("upper cave ID")?
                .clone();
            attrs.map_constant = Some(level.name.into());
            attrs.tileset_name = level.bank.into();
            attrs.width = u16::try_from(level.rows[0].len())?;
            attrs.height = u16::try_from(level.rows.len())?;
            attrs.border_block = if level.bank == "ice_path" { 0x47 } else { 0x50 };
            attrs.connections.clear();
            attrs.connection_flags = None;
            let blocks = format!("{}_Blocks", level.name);
            attrs.blocks_label = Some(blocks.clone());
            attrs.map_scripts_label = Some(format!("{}_MapScripts", level.name));
            attrs.map_events_label = Some(format!("{}_MapEvents", level.name));
            let mut meta = self
                .runtime_map_metadata
                .get(&source_const)
                .context("upper cave metadata")?
                .clone();
            meta.map_id = self
                .runtime_map_metadata
                .values()
                .filter(|m| m.group_id == meta.group_id)
                .map(|m| m.map_id)
                .max()
                .and_then(|v| v.checked_add(1))
                .context("lower map capacity")?;
            meta.name = level.name.into();
            meta.constant = level.name.into();
            meta.width = attrs.width;
            meta.height = attrs.height;
            self.runtime_map_metadata.insert(level.name.into(), meta);
            self.map_dimensions.insert(
                level.name.into(),
                json!({"width":attrs.width,"height":attrs.height}),
            );
            self.map_blocks
                .insert(blocks, crate::encode_base64_bytes(&draw(level)?));
            self.map_attributes.insert(level.name.into(), attrs);
            if let Some(mark) = self
                .pokegear_landmarks
                .map_to_landmark
                .get(level.upper)
                .cloned()
            {
                self.pokegear_landmarks
                    .map_to_landmark
                    .insert(level.name.into(), mark);
            }
            if let Some(mut encounters) = self.wild_encounters.get(level.upper).cloned() {
                encounters.map_name = level.name.into();
                self.wild_encounters.insert(level.name.into(), encounters);
            }
        }
        // Install upper ladders only on old all-floor cells. The old scene,
        // original exits, objects and every old map coordinate are retained.
        let mut upper_ids = std::collections::BTreeMap::new();
        for level in LEVELS {
            if level.parent_at == (0, 0) {
                upper_ids.insert(level.name, 2u16);
                continue;
            }
            let room = self.maps.get_mut(level.upper).context("upper cavern")?;
            let (x, y) = level.parent_at;
            let i = usize::from(y * room.attributes.width + x);
            let old = room.blocks[i];
            ensure!(
                self.tilesets["cave"].collision[&format!("{old:02x}")] == ["FLOOR"; 4],
                "lower ladder would replace obstacle"
            );
            let (x, y) = pos((x, y));
            ensure!(
                !room.objects.iter().any(|o| o.x == x && o.y == y)
                    && !room.events.warps.iter().any(|o| o.x == x && o.y == y)
                    && !room.events.bg_events.iter().any(|o| o.x == x && o.y == y),
                "lower ladder overlaps event"
            );
            room.blocks[i] = 0x0b;
            let index = u16::try_from(room.events.warps.len() + 1)?;
            let target = level.name.to_owned();
            room.events.warps.push(WarpEvent {
                index,
                x,
                y,
                target_map_constant: target.clone(),
                target_map: target,
                target_warp_id: 1,
            });
            refresh_event_section(room);
            upper_ids.insert(level.name, index);
            self.publish_approach(level.upper)?;
        }
        for level in LEVELS {
            self.install_lower_cave(level, upper_ids[level.name])?;
        }
        for level in LEVELS {
            let new = self.assemble_map_module_from_compiled_payloads(level.name)?;
            self.maps.insert(level.name.to_owned(), new);
        }
        for (label, lines) in [
            (
                "MN_R13_HARPERText",
                &["The north ladder", "leads to the seep."][..],
            ),
            (
                "MN_R10_GALLERY_READERText",
                &["Take east ladder.", "Old signal below."],
            ),
            (
                "MN_INTERIOR_R20_CLEFT_SCOUTInteriorText",
                &["East ladder leads", "to the ice lens."],
            ),
        ] {
            if let Some(Value::Array(body)) = self.map_scripts.get_mut(label) {
                if body.last().is_some_and(|c| c["command"] == "done") {
                    let end = body.pop().expect("text terminator");
                    for (i, line) in lines.iter().enumerate() {
                        body.push(op(
                            if i == 0 { "para" } else { "line" },
                            &[&format!("\"{line}\"")],
                        ));
                    }
                    body.push(end);
                }
            }
        }
        for level in LEVELS.iter().filter(|l| l.parent_at != (0, 0)) {
            self.maps.remove(level.upper);
            let revised = self.assemble_map_module_from_compiled_payloads(level.upper)?;
            self.maps.insert(level.upper.to_owned(), revised);
        }
        Ok(())
    }

    fn install_lower_cave(&mut self, level: &Level, return_id: u16) -> Result<()> {
        let upper = self.map_attributes[level.upper]
            .map_constant
            .as_ref()
            .context("upper cave ID")?
            .clone();
        let (x, y) = pos(at(level, b'u').context("lower entry ladder")?);
        let mut events = vec![
            op("db", &["0", "0"]),
            op("def_warp_events", &[]),
            warp(x, y, &upper, return_id),
        ];
        if let Some(next) = level.next {
            let (x, y) = pos(at(level, b'd').context("lower exit ladder")?);
            events.push(warp(x, y, next, 1));
        }
        events.extend([op("def_coord_events", &[]), op("def_bg_events", &[])]);
        // Entry clue is the visible rock directly beside the ladder, not a
        // hidden coordinate the player must randomly inspect. A nearby scout
        // provides the same directions when spoken to.
        for (symbol, suffix) in [(b't', "First"), (b's', "Switch"), (b'r', "Reward")] {
            if let Some((x, y)) = at(level, symbol) {
                for dx in [0, 1] {
                    for dy in [0, 1] {
                        events.push(op(
                            "bg_event",
                            &[
                                &(2 * x + dx).to_string(),
                                &(2 * y + dy).to_string(),
                                "BGEVENT_READ",
                                &label(level, suffix),
                            ],
                        ));
                    }
                }
            }
        }
        events.push(op("def_object_events", &[]));
        let (actor, event) = crate::minnesota_talk::street_homes::resident(
            &label(level, "Scout"),
            match level.name {
                "MnR10CaveB1F" => "SPRITE_MN_VAR_TUNNEL_ENGINEER",
                "MnR13CaveB1F" => "SPRITE_MN_VAR_PARK_RANGER",
                "MnR17CaveB1F" => "SPRITE_MN_VAR_FOSSIL_RESEARCHER",
                "MnR17CaveB2F" => "SPRITE_MN_VAR_PROSPECTOR",
                _ => "SPRITE_MN_VAR_ICE_ANGLER_F",
            },
            (x - 2, y - 1),
            "DOWN",
        );
        events.push(event);
        self.npcs.insert(level.name.into(), json!([actor]));
        self.map_scripts
            .insert(format!("{}_MapEvents", level.name), Value::Array(events));
        let mut init = vec![op("def_scene_scripts", &[]), op("def_callbacks", &[])];
        let has_switch = at(level, b's').is_some();
        let has_first = at(level, b't').is_some();
        if has_switch {
            init.push(op(
                "callback",
                &["MAPCALLBACK_TILES", &label(level, "Restore")],
            ))
        }
        self.map_scripts
            .insert(format!("{}_MapScripts", level.name), Value::Array(init));
        jump(self, level, "Scout", level.clue)?;
        if has_first {
            jump(self, level, "Wait", &["Find the first", "survey marker."])?;
        }
        jump(self, level, "Empty", &["Empty cache."])?;
        jump(
            self,
            level,
            "Full",
            &["Your pack is full.", "Come back later."],
        )?;
        if has_switch {
            jump(
                self,
                level,
                "Sealed",
                &["Still sealed.", "Try the mechanism."],
            )?;
            jump(self, level, "Done", &["Latch is open."])?;
        }
        if has_first {
            text(self, &label(level, "FirstText"), level.first)?;
            put(
                self,
                &label(level, "First"),
                vec![
                    op("setevent", &[&flag(level, "FOUND")]),
                    op("jumptext", &[&label(level, "FirstText")]),
                ],
            )?;
        }
        if has_switch {
            text(self, &label(level, "SwitchText"), level.switch)?;
            text(self, &label(level, "OpenedText"), level.opened)?;
            let mut trigger = vec![
                op("checkevent", &[&flag(level, "OPEN")]),
                op("iftrue", &[&label(level, "Done")]),
            ];
            if has_first {
                trigger.extend([
                    op("checkevent", &[&flag(level, "FOUND")]),
                    op("iffalse", &[&label(level, "Wait")]),
                ]);
            }
            trigger.extend([
                op("opentext", &[]),
                op("writetext", &[&label(level, "SwitchText")]),
                op("yesorno", &[]),
                op("iffalse", &[&label(level, "Cancel")]),
                op("closetext", &[]),
            ]);
            trigger.extend(changes(level));
            trigger.extend([
                op("setevent", &[&flag(level, "OPEN")]),
                op("refreshmap", &[]),
                op("jumptext", &[&label(level, "OpenedText")]),
            ]);
            put(self, &label(level, "Switch"), trigger)?;
            put(
                self,
                &label(level, "Cancel"),
                vec![op("closetext", &[]), op("end", &[])],
            )?;
            let mut resume = vec![
                op("checkevent", &[&flag(level, "OPEN")]),
                op("iffalse", &[&label(level, "RestoreEnd")]),
            ];
            resume.extend(changes(level));
            resume.push(op("endcallback", &[]));
            put(self, &label(level, "Restore"), resume)?;
            put(
                self,
                &label(level, "RestoreEnd"),
                vec![op("endcallback", &[])],
            )?;
        }
        let mut reward = vec![
            op("checkevent", &[&flag(level, "LOOT")]),
            op("iftrue", &[&label(level, "Empty")]),
        ];
        if has_switch {
            reward.extend([
                op("checkevent", &[&flag(level, "OPEN")]),
                op("iffalse", &[&label(level, "Sealed")]),
            ]);
        }
        reward.extend([
            op("giveitem", &[level.reward, "1"]),
            op("iffalse", &[&label(level, "Full")]),
            op("setevent", &[&flag(level, "LOOT")]),
            op("jumptext", &[&label(level, "FoundText")]),
        ]);
        let item = level.reward.replace('_', " ");
        text(
            self,
            &label(level, "FoundText"),
            &["Inside the cache:", &item, "You take it."],
        )?;
        put(self, &label(level, "Reward"), reward)?;
        Ok(())
    }
}
