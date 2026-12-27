//! Shared map script and event-wire constructors, available to runtime
//! regional overlays and the offline authoring pipeline alike.
use anyhow::{Result, ensure};
use crystal_core::map::{MapEventSectionCommand, MapScriptSectionCommand};
use serde_json::{Value, json};

use crate::MapModule;

use self::command as c;

pub(crate) fn command(name: &str, args: &[&str]) -> Value {
    json!({"command":name,"args":args})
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
