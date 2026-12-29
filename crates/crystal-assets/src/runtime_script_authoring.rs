//! Shared map script and event-wire constructors, available to runtime
//! regional overlays and the offline authoring pipeline alike.
use anyhow::{Context, Result, ensure};
use crystal_core::map::{MapEventSectionCommand, MapScriptSectionCommand};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::MapModule;

use self::command as c;

pub(crate) fn command(name: &str, args: &[&str]) -> Value {
    json!({"command":name,"args":args})
}

/// Compiled story lines keyed by their authored scene labels.
pub(crate) fn scene_dialogue() -> &'static BTreeMap<String, Value> {
    static PAGES: LazyLock<BTreeMap<String, Value>> = LazyLock::new(|| {
        serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/scene_dialogue.json")))
            .expect("build script emits compiled Northstar scene dialogue")
    });
    &PAGES
}

/// Return the native pages for a scene, including scenes with local script labels.
pub(crate) fn scene_pages(label: &str) -> Result<Value> {
    scene_dialogue().get(label).cloned().with_context(|| format!("missing scene text {label}"))
}

/// Add a local clue after the original sign or conversation, in the same window.
pub(crate) fn append_scene(room: &mut MapModule, label: &str, clue: &str) -> Result<()> {
    let body = room.scripts.get_mut(label).with_context(|| format!("missing dialogue for {label}"))?;
    append_pages(body, clue)
}

/// Add a clue to native text before building the local map script table.
pub(crate) fn append_pages(original: &mut Value, clue: &str) -> Result<()> {
    let mut pages = scene_pages(clue)?;
    let extra = pages.as_array_mut().context("compiled clue pages")?;
    extra.first_mut().context("empty clue")?["command"] = "para".into();
    let body = original.as_array_mut().context("native dialogue commands")?;
    ensure!(
        body.last().is_some_and(|op| op["command"] == "done"),
        "expected native dialogue terminator before {clue}"
    );
    // An installed sign may already include this clue before later pages.
    let clue_rows = &extra[..extra.len() - 1];
    if !clue_rows.is_empty() && body.windows(clue_rows.len()).any(|rows| rows == clue_rows) {
        return Ok(());
    }
    body.pop();
    body.append(extra);
    Ok(())
}

/// Keep a native menu or the next speaker in charge of closing the window.
pub(crate) fn preserve_prompt(original: &Value, revised: &mut Value) -> Result<()> {
    if let Some(last) = original.as_array().and_then(|ops| ops.last())
        && last["command"] == "prompt"
    {
        let terminator = revised
            .as_array_mut()
            .and_then(|ops| ops.last_mut())
            .context("compiled dialogue terminator")?;
        *terminator = last.clone();
    }
    Ok(())
}

/// Update dialogue without changing the selected partner or the window owner.
pub(crate) fn preserve_dialogue_commands(original: &Value, revised: &mut Value) -> Result<()> {
    preserve_prompt(original, revised)?;
    // Partner scenes begin with a speaker prefix (or the printer's empty
    // sentinel) and a native nickname. Keep the variable selected by the
    // original event, including the preview while choosing a helper.
    if let Some(name) = original.get(1).filter(|op| op["command"] == "text_ram") {
        let lines = revised.as_array_mut().context("compiled partner dialogue")?;
        ensure!(
            lines.first().and_then(|op| op["args"][0].as_str())
                .is_some_and(|line| line.ends_with("{name}\"")),
            "missing partner name on first line"
        );
        lines[0] = original[0].clone();
        lines.insert(1, name.clone());
    }
    Ok(())
}

/// Install authored pages at the point where the scene creates its speaker.
pub(crate) fn scene_text(room: &mut MapModule, label: &str) -> Result<()> {
    let mut pages = scene_pages(label)?;
    if let Some(original) = room.scripts.get(label) {
        preserve_prompt(original, &mut pages)?;
    }
    room.scripts.insert(label.to_owned(), pages);
    Ok(())
}

/// Install an independent conversation that ends after its last page.
pub(crate) fn scene_line(room: &mut MapModule, label: &str) -> Result<()> {
    let body = format!("{label}Text");
    scene_text(room, &body)?;
    put(room, label, vec![c("jumptext", &[&body])])
}

/// Display a line in its own window, then continue the caller's script.
pub(crate) fn say(label: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[label]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
}

/// Use the same native challenge, outcomes and return visit for field trainers.
pub(crate) fn field_trainer_scripts(
    class: &str,
    id: &str,
    flag: &str,
) -> Result<BTreeMap<String, Value>> {
    let seen = format!("{id}Seen");
    let won = format!("{id}Won");
    let lost = format!("{id}Lost");
    let after = format!("{id}After");
    let revisit = format!("{id}ReturnText");
    let mut scripts = BTreeMap::from([
        (
            id.to_owned(),
            json!([c("trainer", &[class, id, flag, &seen, &won, &lost, &after])]),
        ),
        (
            after,
            json!([
                c("endifjustbattled", &[]),
                c("jumptextfaceplayer", &[&revisit])
            ]),
        ),
    ]);
    for label in [seen, won, lost, revisit] {
        let pages = scene_pages(&label)?;
        scripts.insert(label, pages);
    }
    Ok(scripts)
}

#[cfg(test)]
pub(crate) fn scene_words(label: &str) -> Result<String> {
    let pages = scene_pages(label)?;
    let commands = pages.as_array().context("compiled scene dialogue")?;
    Ok(commands
        .iter()
        .filter_map(|op| op["args"][0].as_str())
        .map(|line| line.trim_matches('"'))
        .collect::<Vec<_>>()
        .join(" "))
}

/// Refreshes only event wire rows, preserving all compiled story programs.
pub(crate) fn refresh_event_section(module: &mut MapModule) {
    let mut sections = Vec::new();
    let mut add = |command: &str, args: Vec<String>| {
        sections.push(MapEventSectionCommand {
            command: command.into(),
            args,
            command_index: sections.len(),
        });
    };
    add("db", vec!["0".into(), "0".into()]);
    add("def_warp_events", vec![]);
    for w in &module.events.warps {
        add(
            "warp_event",
            vec![
                w.x.to_string(),
                w.y.to_string(),
                w.target_map_constant.clone(),
                w.target_warp_id.to_string(),
            ],
        );
    }
    add("def_coord_events", vec![]);
    for e in &module.events.coord_events {
        // Typed always-active events use an empty scene; native wire commands
        // require the actual -1 token rather than an empty command argument.
        add(
            "coord_event",
            vec![
                e.x.to_string(),
                e.y.to_string(),
                if e.scene_id.is_empty() {
                    "-1".into()
                } else {
                    e.scene_id.clone()
                },
                e.script_name.clone(),
            ],
        );
    }
    add("def_bg_events", vec![]);
    for e in &module.events.bg_events {
        add(
            "bg_event",
            vec![
                e.x.to_string(),
                e.y.to_string(),
                e.event_type.clone(),
                e.script.clone(),
            ],
        );
    }
    add("def_object_events", vec![]);
    for o in &module.objects {
        add(
            "object_event",
            vec![
                o.x.to_string(),
                o.y.to_string(),
                o.sprite.clone(),
                o.spritemovedata.clone(),
                o.move_range_x.to_string(),
                o.move_range_y.to_string(),
                o.hram_x.to_string(),
                o.hram_y.to_string(),
                o.pal.to_string(),
                o.object_type.clone(),
                o.radius.to_string(),
                o.script.clone(),
                o.event_flag.clone(),
            ],
        );
    }
    module.map_event_section_commands = sections;
}

pub(crate) fn put(room: &mut MapModule, label: &str, rows: Vec<Value>) -> Result<()> {
    ensure!(
        !rows.is_empty() && !room.scripts.contains_key(label),
        "empty or duplicate {}/{label}",
        room.id
    );
    room.scripts.insert(label.to_owned(), Value::Array(rows));
    Ok(())
}

// Keep the printer open for the selected response. B has its own destination,
// so looking at the evidence never implies making a choice.
pub(crate) fn choice(
    room: &mut MapModule,
    label: &str,
    prompt: &str,
    options: &[(&str, &str)],
    cancel: &str,
) -> Result<()> {
    ensure!((2..=4).contains(&options.len()), "menu size for {label}");
    let header = format!("{label}Header");
    let data = format!("{label}Options");
    let height = (2 + options.len() * 2).to_string();
    put(
        room,
        &header,
        vec![
            c("db", &["MENU_BACKUP_TILES"]),
            c("menu_coords", &["0", "0", "18", &height]),
            c("dw", &[&data]),
            c("db", &["1"]),
        ],
    )?;
    let mut titles = vec![
        c("db", &["STATICMENU_CURSOR"]),
        c("db", &[&options.len().to_string()]),
    ];
    let mut rows = vec![
        c("writetext", &[prompt]),
        c("loadmenu", &[&header]),
        c("verticalmenu", &[]),
        c("closewindow", &[]),
    ];
    for (i, (title, target)) in options.iter().enumerate() {
        ensure!(
            (1..=15).contains(&title.len())
                && title.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
                && !title.contains(['@', '"', '<', '>']),
            "menu title {title} for {label}"
        );
        titles.push(c("db", &[&format!("\"{title}@\"")]));
        rows.push(c("ifequal", &[&(i + 1).to_string(), target]));
    }
    rows.push(c("sjump", &[cancel]));
    put(room, &data, titles)?;
    put(room, label, rows)
}

pub(crate) fn text(module: &mut MapModule, label: &str, lines: &[&str]) {
    // Crystal's text box has 18 interior character columns. Keep authored
    // sentences readable in the bitmap client as well as the wider terminal.
    let mut wrapped = Vec::new();
    for line in lines {
        let mut row = String::new();
        for word in line.split_whitespace() {
            if !row.is_empty() && row.chars().count() + 1 + word.chars().count() > 18 {
                wrapped.push(row);
                row = String::new();
            }
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(word);
        }
        if !row.is_empty() {
            wrapped.push(row);
        }
    }
    let lines = wrapped;
    let mut commands = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        commands.push(command(
            if index == 0 {
                "text"
            } else if index % 2 == 0 {
                "para"
            } else {
                "line"
            },
            &[&format!("\"{line}\"")],
        ));
    }
    commands.push(command("done", &[]));
    module.scripts.insert(label.into(), Value::Array(commands));
}

pub(crate) fn callback(map: &mut MapModule, kind: &str, script: &str) {
    if map.map_script_section_commands.is_empty() {
        for command in ["def_scene_scripts", "def_callbacks"] {
            map.map_script_section_commands
                .push(MapScriptSectionCommand {
                    command: command.into(),
                    args: vec![],
                    command_index: map.map_script_section_commands.len(),
                });
        }
    }
    map.map_script_section_commands
        .push(MapScriptSectionCommand {
            command: "callback".into(),
            args: vec![kind.into(), script.into()],
            command_index: map.map_script_section_commands.len(),
        });
}
