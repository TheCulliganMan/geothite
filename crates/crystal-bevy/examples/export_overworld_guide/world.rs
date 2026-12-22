//! Human-readable, runtime-backed world index. Never export a raw script dump.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use serde_json::{Value, json};

fn dialogue(data: &GameDataSet, map: &str, label: &str, seen: &mut BTreeSet<String>) -> String {
    if !seen.insert(label.to_owned()) {
        return format!("[circular text reference: {label}]");
    }
    let text = if let Ok(body) = data.script_text_body_for_map(map, label) {
        let mut text = String::new();
        for part in &body.commands {
            match part.command.as_str() {
                "text" | "text_block" => {
                    if let Some(line) = part.args.first() { text.push_str(line); }
                }
                "line" | "cont" | "next" | "para" => {
                    text.push_str(if part.command == "para" { "\n\n" } else { "\n" });
                    if let Some(line) = part.args.first() { text.push_str(line); }
                }
                "text_far" => {
                    if let Some(next) = part.args.first() {
                        text.push_str(&dialogue(data, map, next, seen));
                    }
                }
                "text_ram" | "text_decimal" | "text_today" | "text_asm" => {
                    text.push_str(&format!("[dynamic: {}]", part.args.first().map(String::as_str).unwrap_or(&part.command)));
                }
                _ => {}
            }
        }
        text
    } else if let Some(text) = data.asm_text.get(label) {
        text.clone()
    } else {
        format!("[unresolved text: {label}]")
    };
    seen.remove(label);
    text
}

pub(super) fn export(data: &GameDataSet, manifest: &Value, output: &Path) -> Result<()> {
    let capture = &manifest["capture"];
    let mut sections = BTreeMap::new();
    for view in manifest["maps"].as_array().context("map views")? {
        let id = view["id"].as_str().context("view id")?;
        for section in view["sections"].as_array().context("sections")? {
            let map = section["map"].as_str().context("section map")?;
            ensure!(sections.insert(map.to_owned(), (id, section["x"].as_u64().context("section x")?, section["y"].as_u64().context("section y")?)).is_none(), "duplicate view for {map}");
        }
    }
    let mut maps = Vec::new();
    let mut flag_refs: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut source_objects = 0usize;
    let mut source_dialogues = 0usize;
    let mut source_events = 0usize;
    for (map_id, room) in &data.maps {
        // Include published Minnesota maps and any additional authored Minnesota room.
        if !map_id.starts_with("Mn") && !sections.contains_key(map_id) { continue; }
        let (view, offset_x, offset_y) = *sections.get(map_id).with_context(|| format!("Missing render for active world map {map_id}"))?;
        let objects: Vec<_> = room.objects.iter().enumerate().map(|(i,o)| json!({
            "id": format!("{map_id}:object:{}", i+1), "label": o.label.as_ref().or(o.object_identifier.as_ref()).unwrap_or(&o.script),
            "sprite": o.sprite, "kind": o.object_type, "script": o.script,
            "x": u64::from(o.x)+offset_x, "y": u64::from(o.y)+offset_y,
            "localX": o.x, "localY": o.y, "visibilityFlag": o.event_flag,
            "sightRange": o.radius, "movement": o.spritemovedata
        })).collect();
        let mut texts = BTreeMap::<String, String>::new();
        let mut scripts = BTreeMap::<String, Vec<Value>>::new();
        let mut push = |source: &str, item: Value| { scripts.entry(source.to_owned()).or_default().push(item); };
        for (label, _) in &room.script_text_bodies {
            texts.insert(label.clone(), dialogue(data, map_id, label, &mut BTreeSet::new()));
        }
        for t in &room.script_text_commands {
            if let Some(label) = &t.text_label {
                texts.entry(label.clone()).or_insert_with(|| dialogue(data,map_id,label,&mut BTreeSet::new()));
                push(&t.source_script, json!({"at":t.command_index,"kind":"dialogue","label":label}));
            }
        }
        for f in &room.script_flag_commands {
            let action = if f.command.starts_with("check") { "requires/checks" } else if f.command.starts_with("clear") { "clears" } else if f.command.starts_with("set") { "sets" } else { "uses" };
            let event = json!({"at":f.command_index,"kind":"flag","action":action,"flag":f.flag_id});
            push(&f.source_script,event.clone());
            flag_refs.entry(f.flag_id.clone()).or_default().push(json!({"map":map_id,"view":view,"script":f.source_script,"action":action,"at":f.command_index}));
        }
        for c in &room.script_control_commands {
            if let Some(target) = c.resolved_target_script.as_ref().or(c.target_label.as_ref()) {
                let branch = if c.command.starts_with("if") { "conditional" } else if c.command.contains("call") { "call" } else { "transfer" };
                push(&c.source_script,json!({"at":c.command_index,"kind":"branch","branch":branch,"target":target,"condition":c.compare_value}));
            }
        }
        for c in &room.script_scene_commands {
            push(&c.source_script,json!({"at":c.command_index,"kind":"scene","scene":c.scene_id,"destination":c.map_id}));
        }
        for b in &room.scripted_trainer_battles {
            push(&b.source_script,json!({"at":b.startbattle_command_index,"kind":"battle","trainer":b.request.trainer_id}));
        }
        for g in &room.script_item_grants {
            push(&g.source_script,json!({"at":g.command_index,"kind":"reward","item":g.item_id,"quantity":g.quantity}));
        }
        for w in &room.script_map_commands {
            if let Some(target) = &w.target_map {
                push(&w.source_script,json!({"at":w.command_index,"kind":"map transition","destination":target,"x":w.x,"y":w.y}));
            }
        }
        for events in scripts.values_mut() {
            events.sort_by_key(|event| event["at"].as_u64().unwrap_or_default());
            source_events += events.len();
        }
        // Preserve every interaction trigger, including room doors, signs and scenes.
        let triggers: Vec<Value> = room.events.coord_events.iter().map(|e| json!({"kind":"walk over","script":e.script_name,"scene":e.scene_id,"x":u64::from(e.x)+offset_x,"y":u64::from(e.y)+offset_y})).chain(room.events.bg_events.iter().map(|e|json!({"kind":"interact","script":e.script,"x":u64::from(e.x)+offset_x,"y":u64::from(e.y)+offset_y}))).collect();
        let doors:Vec<_> = room.events.warps.iter().map(|w| {
            let target = sections.get(&w.target_map).map(|record|record.0);
            json!({"x":u64::from(w.x)+offset_x,"y":u64::from(w.y)+offset_y,"toMap":w.target_map,"toView":target,"targetWarp":w.target_warp_id})
        }).collect();
        source_objects += objects.len();
        source_dialogues += texts.len();
        maps.push(json!({
            "id":map_id,"view":view,"name":room.attributes.location,"environment":room.attributes.environment,
            "objects":objects,"triggers":triggers,"doors":doors,"dialogue":texts,"scripts":scripts,
        }));
    }
    let index = json!({"schema":1,"source":capture["source"],"packSha256":capture["packSha256"],"contentSha256":capture["contentSha256"],"edition":capture["hostedEdition"],"version":capture["hostedVersion"],
        "coverage":{"mapSections":maps.len(),"objects":source_objects,"dialogueLabels":source_dialogues,"storySteps":source_events},"maps":maps,"flags":flag_refs});
    fs::write(output.join("world-audit.json"),serde_json::to_vec(&index)?)?;
    Ok(())
}
