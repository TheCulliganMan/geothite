//! Human-readable world audit built from the installed runtime data.
//! The guide exposes dialogue, meaningful actions and references, not bytecode.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use crystal_core::battle::start::{TrainerBattleRequest, TrainerBattleStartStatus};
use crystal_core::state::GameState;
use crystal_runtime::CrystalRuntime;
use serde_json::{Value, json};

use super::guide_catalog::{GateWarp, guide_warp};

type Scripts = BTreeMap<String, Vec<Value>>;
type Sections<'a> = BTreeMap<String, (&'a str, u64, u64)>;

fn literal(s: &str) -> String {
    // The compiled pack retains RGBDS quotes around authored strings.
    serde_json::from_str::<String>(s).unwrap_or_else(|_| {
        s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s).to_owned()
    })
}

fn dialogue(data: &GameDataSet, map: &str, label: &str, seen: &mut BTreeSet<String>) -> String {
    if !seen.insert(label.to_owned()) {
        return format!("[circular text reference: {label}]");
    }
    let body = data.script_text_body_for_map(map, label).ok().or_else(|| {
        data.global_scripts.as_ref()?.script_text_bodies.get(label)
    });
    let text = if let Some(body) = body {
        let mut text = String::new();
        for part in &body.commands {
            let arg = part.args.first();
            match part.command.as_str() {
                "text" | "text_block" => {
                    if let Some(line) = arg { text.push_str(&literal(line)); }
                }
                "line" | "cont" | "next" | "para" => {
                    text.push_str(if part.command == "para" { "\n\n" } else { "\n" });
                    if let Some(line) = arg { text.push_str(&literal(line)); }
                }
                "text_far" => {
                    if let Some(next) = arg { text.push_str(&dialogue(data, map, next, seen)); }
                }
                "done" | "prompt" | "text_end" | "text_promptbutton" | "text_pause" => {}
                other => {
                    // Runtime substitutions (names, numbers, clocks, assembly
                    // routines) cannot truthfully be shown as fixed text.
                    let detail = arg.map(String::as_str).unwrap_or(other);
                    text.push_str(&format!("[dynamic: {detail}]"));
                }
            }
        }
        text
    } else if let Some(text) = data.asm_text.get(label) {
        literal(text)
    } else {
        format!("[unresolved text: {label}]")
    };
    seen.remove(label);
    text
}

fn map_key<'a>(data: &'a GameDataSet, token: &str) -> Option<&'a str> {
    data.maps.get_key_value(token).map(|(name, _)| name.as_str()).or_else(|| {
        data.maps.iter().find(|(_, m)| m.attributes.map_constant.as_deref() == Some(token))
            .map(|(name, _)| name.as_str())
    })
}

fn destination<'a>(data: &'a GameDataSet, token: &str, sections: &Sections<'_>) -> Result<Option<&'a str>> {
    let target = map_key(data, token);
    if let Some(target) = target {
        ensure!(sections.contains_key(target), "missing rendered destination {target}");
    } else {
        ensure!(matches!(token, "LAST_MAP" | "MAP_NONE" | "0" | "MAP_DYNAMIC"), "unknown static destination {token}");
    }
    Ok(target)
}

fn push(scripts: &mut Scripts, source: &str, item: Value) {
    scripts.entry(source.to_owned()).or_default().push(item);
}

fn text_ref(data: &GameDataSet, map: &str, texts: &mut BTreeMap<String, String>, label: &str) {
    if !label.is_empty() && label != "-1" {
        texts.entry(label.to_owned()).or_insert_with(|| dialogue(data, map, label, &mut BTreeSet::new()));
    }
}

fn flag_ref(flags: &mut BTreeMap<String, Vec<Value>>, map: &str, view: &str, script: &str, flag: &str, action: &str, at: Option<usize>) {
    if flag.is_empty() || flag == "-1" { return; }
    flags.entry(flag.to_owned()).or_default().push(json!({"map":map,"view":view,"script":script,"action":action,"at":at}));
}

fn battle_event(data: &GameDataSet, request: &TrainerBattleRequest, at: usize, endpoints: &[GameState; 2]) -> Result<Value> {
    let trainer = data.trainers.get(&request.trainer_id).context("script trainer catalog entry")?;
    let mut teams = Vec::new();
    // Ask the battle runtime with explicitly declared example party endpoints.
    // Do not force a story state, step the campaign, or imply an adapter is fixed.
    for (state, label) in endpoints.iter().zip(["level 1 Kindlit", "level 100 Kindlit"]) {
        let result = data.trainer_battle_start(state, request.clone());
        if let Ok(TrainerBattleStartStatus::Started(start)) = result {
            teams.push(json!({"sample":label,"members":start.enemy_party.iter().map(|p|json!({"species":p.species.id,"level":p.level})).collect::<Vec<_>>() }));
        } else {
            teams.push(json!({"sample":label,"dynamic":true,"members":[]}));
        }
    }
    Ok(json!({"at":at,"kind":"battle","trainer":request.trainer_id,"trainerName":trainer.name,
        "trainerClass":trainer.trainer_class,"teams":teams,"seenText":request.seen_text,
        "winText":request.win_text,"lossText":request.loss_text,"callback":request.callback,"defeatFlag":request.event_flag}))
}

pub(super) fn export(runtime: &CrystalRuntime, manifest: &Value, output: &Path) -> Result<()> {
    let data = runtime.data();
    let interior_visitor_names: BTreeMap<String, String> = serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-interior-quality/visitor-names.json"
    )).context("authored public room resident names")?;
    let capture = &manifest["capture"];
    let mut sections = Sections::new();
    for view in manifest["maps"].as_array().context("map views")? {
        let id = view["id"].as_str().context("view id")?;
        for section in view["sections"].as_array().context("sections")? {
            let map = section["map"].as_str().context("section map")?;
            ensure!(data.maps.contains_key(map), "view refers to unknown runtime map {map}");
            ensure!(sections.insert(map.to_owned(), (id, section["x"].as_u64().context("section x")?, section["y"].as_u64().context("section y")?)).is_none(), "duplicate view for {map}");
        }
    }
    let endpoints = [super::endpoint(data,1)?, super::endpoint(data,100)?];
    let mut maps = Vec::new();
    let mut flag_refs = BTreeMap::<String,Vec<Value>>::new();
    let (mut source_objects,mut source_dialogues,mut source_events,mut source_scripts,mut source_triggers,mut source_doors) = (0usize,0usize,0usize,0usize,0usize,0usize);
    let mut authored_text_count = 0usize;
    let mut authored_script_count = 0usize;
    let mut missing_texts = 0usize;
    let mut global_script_labels = BTreeSet::<String>::new();
    for (map_id, room) in &data.maps {
        if !map_id.starts_with("Mn") && !sections.contains_key(map_id) { continue; }
        let (view, offset_x, offset_y) = *sections.get(map_id).with_context(|| format!("Missing render for active world map {map_id}"))?;
        let mut texts = BTreeMap::<String, String>::new();
        let mut scripts = Scripts::new();
        authored_text_count += room.script_text_bodies.len();
        authored_script_count += room.scripts.labels().count();
        for label in room.scripts.labels() { scripts.entry(label.clone()).or_default(); }
        for label in room.script_text_bodies.keys() { text_ref(data,map_id,&mut texts,label); }

        // Find runtime standard scripts reachable from local calls, transitively.
        // Local labels take precedence when both scopes define a name.
        let mut global_labels = BTreeSet::<String>::new();
        if let Some(global) = &data.global_scripts {
            let targets = |c: &crystal_core::systems::script_control::ScriptControlCommand| {
                c.resolved_target_script.as_ref().or(c.target_label.as_ref()).cloned()
            };
            let mut pending: Vec<_> = room.script_control_commands.iter().filter_map(targets).collect();
            pending.extend(room.objects.iter().map(|o| o.script.clone()));
            pending.extend(room.scenes.scenes.iter().filter_map(|s| s.script_name.clone()));
            pending.extend(room.map_script_section_commands.iter().filter(|c| c.command=="callback").filter_map(|c|c.args.get(1).cloned()));
            for contact in data.phone_contacts.0.values().filter(|c|c.map_constant.as_deref().and_then(|m|map_key(data,m))==Some(map_id.as_str())) {
                pending.extend([contact.caller_script.clone(),contact.callee_script.clone()].into_iter().flatten());
            }
            while let Some(name) = pending.pop() {
                if !room.scripts.contains_key(&name) && global.scripts.contains_key(&name) && global_labels.insert(name.clone()) {
                    pending.extend(global.script_control_commands.iter().filter(|c| c.source_script==name).filter_map(targets));
                }
            }
            for label in &global_labels { scripts.entry(label.clone()).or_default(); }
            global_script_labels.extend(global_labels.iter().cloned());
        }
        // Shared typed arrays give both map-local and referenced standard
        // scripts identical semantics; unrelated global content is not copied.
        macro_rules! commands {
            ($field:ident) => {
                room.$field.iter().chain(data.global_scripts.iter().flat_map(|g| g.$field.iter())
                    .filter(|c| global_labels.contains(&c.source_script)))
            };
        }
        for t in commands!(script_text_commands) {
            if let Some(label) = &t.text_label {
                text_ref(data,map_id,&mut texts,label);
                push(&mut scripts,&t.source_script,json!({"at":t.command_index,"kind":"dialogue","label":label}));
            } else if t.command == "yesorno" {
                push(&mut scripts,&t.source_script,json!({"at":t.command_index,"kind":"choice","choice":"Yes / No"}));
            }
        }
        for f in commands!(script_flag_commands) {
            let action = if f.command.starts_with("check") { "requires/checks" } else if f.command.starts_with("clear") { "clears" } else if f.command.starts_with("set") { "sets" } else { "uses" };
            push(&mut scripts,&f.source_script,json!({"at":f.command_index,"kind":"flag","action":action,"flag":f.flag_id}));
            flag_ref(&mut flag_refs,map_id,view,&f.source_script,&f.flag_id,action,Some(f.command_index));
        }
        for g in commands!(script_item_grants) {
            push(&mut scripts,&g.source_script,json!({"at":g.command_index,"kind":"reward","item":g.item_id,"quantity":g.quantity}));
        }
        for g in commands!(script_item_checks) {
            push(&mut scripts,&g.source_script,json!({"at":g.command_index,"kind":"item gate","action":"checks","item":g.item_id}));
        }
        for g in commands!(script_item_takes) {
            push(&mut scripts,&g.source_script,json!({"at":g.command_index,"kind":"item effect","action":"takes","item":g.item_id}));
        }
        for e in commands!(script_economy_commands) {
            let action = if e.command.starts_with("check") {
                "checks"
            } else if e.command.starts_with("give") {
                "adds"
            } else {
                "takes"
            };
            let currency = if e.command.ends_with("coins") { "coins" } else { "money" };
            push(&mut scripts, &e.source_script, json!({
                "at": e.command_index, "kind": "balance", "action": action,
                "currency": currency, "account": e.account, "amount": e.amount_tokens,
            }));
        }
        for v in commands!(script_variable_commands) {
            let action = match v.command.as_str() {
                "readvar" | "readmem" => "reads",
                "writevar" | "writemem" => "writes",
                "checktime" => "checks time",
                "checkcode" | "checkver" => "checks",
                _ => "sets",
            };
            push(&mut scripts,&v.source_script,json!({"at":v.command_index,"kind":"variable","action":action,"variable":v.target,"values":v.value_tokens}));
        }
        for c in commands!(script_scene_commands) {
            push(&mut scripts,&c.source_script,json!({"at":c.command_index,"kind":"scene","scene":c.scene_id,"action":if c.command.starts_with("check") {"checks"}else{"sets"},"destination":c.map_id}));
        }
        for c in commands!(script_object_commands) {
            if matches!(c.command.as_str(),"appear"|"disappear"|"moveobject"|"showobject"|"hideobject") {
                push(&mut scripts,&c.source_script,json!({"at":c.command_index,"kind":"actor effect","action":c.command,"object":c.object_id,"x":c.x,"y":c.y}));
            }
        }
        for w in commands!(script_map_commands) {
            if let Some(token) = &w.target_map {
                let target = destination(data,token,&sections)?;
                push(&mut scripts,&w.source_script,json!({"at":w.command_index,"kind":"map transition","destination":target.unwrap_or(token),"toView":target.and_then(|k|sections.get(k).map(|v|v.0)),"x":w.x,"y":w.y,"dynamic":target.is_none()}));
            }
        }
        for phone in commands!(script_phone_commands) {
            let contact = data.phone_contacts.0.get(&phone.contact_id);
            push(&mut scripts,&phone.source_script,json!({"at":phone.command_index,"kind":"phone","action":phone.command,
                "contact":phone.contact_id,"callerScript":contact.and_then(|c|c.caller_script.as_deref()),"calleeScript":contact.and_then(|c|c.callee_script.as_deref())}));
        }
        let global_menus = data.global_scripts.iter()
            .flat_map(|g| g.script_vertical_menus.values())
            .filter(|menu| global_labels.contains(&menu.source_script));
        for menu in room.script_vertical_menus.values().chain(global_menus) {
            push(&mut scripts,&menu.source_script,json!({"at":menu.verticalmenu_command_index,"kind":"choice","options":menu.options.iter().map(|s|literal(s)).collect::<Vec<_>>()}));
        }
        for operation in commands!(script_runtime_commands) {
            let op=operation.command.as_str();
            if op == "trade" {
                let id = operation.args.first().context("missing NPC trade ID")?;
                let rule = data.npc_trades.get(id).with_context(|| {
                    format!("missing trade {id} at {map_id}/{}", operation.source_script)
                })?;
                // Use the player's perspective in both the event and the resident card.
                let step = json!({
                    "at": operation.command_index,
                    "kind": "Pokemon trade",
                    "trade": {
                        "id": id,
                        "trader": rule.original_trainer_name,
                        "playerGives": rule.requested_species,
                        "playerReceives": rule.offered_species,
                        "nickname": rule.nickname
                    }
                });
                push(&mut scripts, &operation.source_script, step);
            }
            if matches!(op,"special"|"callasm"|"halloffame"|"blackoutmod"|"elevator"|"specialcall") {
                push(&mut scripts,&operation.source_script,json!({"at":operation.command_index,"kind":"runtime event",
                    "action":match op{"halloffame"=>"Hall of Fame","blackoutmod"=>"Set recovery location","elevator"=>"Choose floor",_=>"Runtime routine"},
                    "routine":operation.args.first().map(|s|literal(s)),"dynamic":true}));
            }
        }
        for g in &room.gift_pokemon_scripts {
            for label in [&g.nickname_label,&g.ot_label].into_iter().flatten() { text_ref(data,map_id,&mut texts,label); }
            push(&mut scripts,&g.source_script,json!({"at":g.command_index,"kind":"Pokemon gift","species":g.species_id,"level":g.level,"egg":g.egg,"item":g.held_item_id}));
        }
        for g in &room.script_field_pickups {
            push(&mut scripts,&g.source_script,json!({"at":g.command_index,"kind":"pickup","item":g.item_id,"quantity":g.quantity,"flag":g.event_flag,"tree":g.fruit_tree_id}));
            if let Some(flag)=&g.event_flag { flag_ref(&mut flag_refs,map_id,view,&g.source_script,flag,"sets on collection",Some(g.command_index)); }
        }
        for b in &room.scripted_wild_battles {
            push(&mut scripts,&b.source_script,json!({"at":b.startbattle_command_index,"kind":"wild battle","species":b.request.species,"level":b.request.level}));
        }
        for (source,request) in &room.trainer_scripts {
            for label in [&request.seen_text,&request.win_text,&request.loss_text] { text_ref(data,map_id,&mut texts,label); }
            flag_ref(&mut flag_refs,map_id,view,source,&request.event_flag,"sets on trainer defeat",None);
            push(&mut scripts,source,battle_event(data,request,0,&endpoints)?);
        }
        for b in &room.scripted_trainer_battles {
            let request=&b.request;
            for label in [&request.seen_text,&request.win_text,&request.loss_text] { text_ref(data,map_id,&mut texts,label); }
            flag_ref(&mut flag_refs,map_id,view,&b.source_script,&request.event_flag,"sets on trainer defeat",Some(b.startbattle_command_index));
            push(&mut scripts,&b.source_script,battle_event(data,request,b.startbattle_command_index,&endpoints)?);
        }
        for c in commands!(script_control_commands) {
            if let Some(target) = c.resolved_target_script.as_ref().or(c.target_label.as_ref()) {
                let conditional=c.command.starts_with("if");
                let branch=if conditional { "conditional" } else if c.command.contains("call") { "call" } else { "transfer" };
                // A subroutine may return its own result. The badge check
                // before the call does not describe the returned value.
                let after_call = c.command_index.checked_sub(1)
                    .and_then(|i| room.scripts.get(&c.source_script)?.get(i))
                    .is_some_and(|op| op["command"] == "scall");
                let predicate = if conditional && !after_call {
                    scripts.get(&c.source_script).into_iter().flatten().filter(|event|
                        event["at"].as_u64().is_some_and(|at|at<c.command_index as u64)
                        && (matches!(event["kind"].as_str(),Some("item gate"|"choice"|"reward"|"Pokemon gift"|"Pokemon trade"|"runtime event"))
                            ||matches!(event["kind"].as_str(),Some("flag"|"scene"|"variable"|"balance"))&&matches!(event["action"].as_str(),Some("requires/checks"|"checks"|"reads"|"checks time"))))
                        .max_by_key(|event|event["at"].as_u64().unwrap_or_default()).cloned()
                } else {None};
                let condition=match c.command.as_str() {
                    "iftrue"=>Some("true / yes".to_owned()),"iffalse"=>Some("false / no".to_owned()),
                    "ifequal"=>c.compare_value.as_ref().map(|v|format!("equals {v}")),
                    "ifnotequal"=>c.compare_value.as_ref().map(|v|format!("does not equal {v}")),
                    "ifless"=>c.compare_value.as_ref().map(|v|format!("less than {v}")),
                    "ifgreater"=>c.compare_value.as_ref().map(|v|format!("greater than {v}")),
                    _=>c.compare_value.clone()
                };
                let scope=if room.scripts.contains_key(target) {"local"}else if global_labels.contains(target){"global"}else{"dynamic"};
                push(&mut scripts,&c.source_script,json!({"at":c.command_index,"kind":"branch","branch":branch,"target":target,"condition":condition,"predicate":predicate,"targetScope":scope}));
            } else if matches!(c.command.as_str(),"end"|"endcallback"|"endifjustbattled"|"return") {
                push(&mut scripts,&c.source_script,json!({"at":c.command_index,"kind":"end","condition":if c.command=="endifjustbattled"{Some("if just battled")}else{None}}));
            }
        }

        let objects:Vec<_>=room.objects.iter().enumerate().map(|(i,o)| {
            let flag=(!o.event_flag.is_empty()&&o.event_flag!="-1").then_some(o.event_flag.as_str());
            if let Some(flag)=flag {flag_ref(&mut flag_refs,map_id,view,&o.script,flag,"object visibility",None);}
            let ids = super::guide_catalog::trainer_ids(room, &o.script);
            let trainer = ids.first().and_then(|id| data.trainers.get(id));
            let name=trainer.map(|t|t.name.as_str())
                .or_else(|| (o.sprite == "SPRITE_MN_CABIN_ADENA").then_some("Adena"))
                .or_else(|| (o.script == "MnCanoeShopOwner").then_some("Canoe Shop owner"))
                .or_else(|| crystal_assets::organization_actor_name(map_id, &o.script))
                .or_else(|| interior_visitor_names.get(&o.script).map(String::as_str));
            let mut actor = json!({"id":format!("{map_id}:object:{}",i+1),"label":o.label.as_ref().or(o.object_identifier.as_ref()).unwrap_or(&o.script),
                "name":name,"sprite":o.sprite,"kind":o.object_type,"script":o.script,
                "x":u64::from(o.x)+offset_x,"y":u64::from(o.y)+offset_y,"localX":o.x,"localY":o.y,
                "visibilityFlag":flag,"sightRange":o.radius,"movement":o.spritemovedata});
            if crystal_assets::link_club::is_link_peer_proxy(&room.id,o) {
                actor["name"]=json!("Connected link partner");
                actor["connectedPeerOnly"]=json!(true);
            }
            if let Some(t) = trainer.filter(|t| t.trainer_id.starts_with("MN_")) {
                actor["portrait"] = json!(runtime.trainer_portrait(&t.trainer_id, &t.trainer_class));
            }
            if let Some(trade) = scripts.get(&o.script)
                .and_then(|steps| steps.iter().find_map(|step| step.get("trade")))
            {
                actor["trade"] = trade.clone();
                if name.is_none() {
                    actor["name"] = trade["trader"].clone();
                }
            }
            actor
        }).collect();

        let mut triggers:Vec<Value>=room.events.coord_events.iter().map(|e|json!({"kind":"walk over","script":e.script_name,"scene":e.scene_id,"x":u64::from(e.x)+offset_x,"y":u64::from(e.y)+offset_y}))
            .chain(room.events.bg_events.iter().map(|e|json!({"kind":"interact","eventType":e.event_type,"script":e.script,"x":u64::from(e.x)+offset_x,"y":u64::from(e.y)+offset_y}))).collect();
        for scene in &room.scenes.scenes {
            if let Some(script)=&scene.script_name {triggers.push(json!({"kind":"scene","script":script,"scene":scene.scene_id}));}
        }
        for contact in data.phone_contacts.0.values().filter(|c|c.map_constant.as_deref().and_then(|m|map_key(data,m))==Some(map_id.as_str())) {
            if let Some(script)=&contact.caller_script {
                triggers.push(json!({"kind":"phone call","script":script,"contact":contact.contact_id,"timeMask":contact.caller_time_mask}));
            }
            if let Some(script)=&contact.callee_script {
                triggers.push(json!({"kind":"phone answer","script":script,"contact":contact.contact_id,"timeMask":contact.callee_time_mask}));
            }
        }
        for callback in &room.map_script_section_commands {
            if callback.command=="callback" && callback.args.len()==2 {
                triggers.push(json!({"kind":"callback","script":callback.args[1],"scene":callback.args[0]}));
            }
        }
        let mut doors=Vec::new();
        for w in &room.events.warps {
            let target=destination(data,&w.target_map,&sections)?;
            let target_view=target.and_then(|key|sections.get(key));
            // The runtime uses a one-based destination warp index.
            let dest = if w.target_warp_id > 0 {
                let index = (w.target_warp_id - 1) as usize;
                Some(target.and_then(|key|data.maps[key].events.warps.get(index))
                    .with_context(||format!("unmapped destination warp {} from {map_id} to {}",w.target_warp_id,w.target_map))?)
            } else { None };
            let to_x=dest.zip(target_view).map(|(w,v)|u64::from(w.x)+v.1);
            let to_y=dest.zip(target_view).map(|(w,v)|u64::from(w.y)+v.2);
            let mut door = json!({"x":u64::from(w.x)+offset_x,"y":u64::from(w.y)+offset_y,"toMap":target.unwrap_or(&w.target_map),
                "toView":target_view.map(|v|v.0),"targetWarp":w.target_warp_id,"toX":to_x,"toY":to_y,"dynamic":target.is_none()||w.target_warp_id<1});
            match guide_warp(data, room, w)? {
                GateWarp::Other => {}
                GateWarp::ArrivalOnly => door["arrivalOnly"] = json!(true),
                GateWarp::Exit { direction, landing, walk_trigger } => {
                    let (_, left, top) = target_view.context("gate or trail landing view")?;
                    door["direction"] = json!(direction);
                    door["toX"] = json!(left + u64::try_from(landing.x)?);
                    door["toY"] = json!(top + u64::try_from(landing.y)?);
                    if let Some(i) = walk_trigger {
                        // Keep the raw warp index for script references. The
                        // active event is the walk-over trigger at this tile.
                        door["walkTrigger"] = json!(i);
                        for key in ["toMap", "toView", "toX", "toY"] {
                            triggers[i][key] = door[key].clone();
                        }
                    }
                }
            }
            if room.id == "MnR11C00R02" && (w.x,w.y) == crystal_assets::superior_ice_cave::MOUTH {
                door["weatherCondition"] = json!("snowing");
            }
            doors.push(door);
        }
        // Retain every script referenced by an actor or scene even if it uses
        // a native built-in handler rather than a local scripted action.
        for o in &room.objects { scripts.entry(o.script.clone()).or_default(); }
        for t in &triggers { if let Some(script)=t["script"].as_str(){ scripts.entry(script.to_owned()).or_default(); } }
        for events in scripts.values_mut() { events.sort_by_key(|e|e["at"].as_u64().unwrap_or_default()); source_events+=events.len(); }
        source_objects+=objects.len(); source_dialogues+=texts.len(); source_scripts+=scripts.len(); source_doors+=doors.len(); source_triggers+=triggers.len();
        missing_texts+=texts.values().filter(|t|t.contains("[unresolved text:")).count();
        maps.push(json!({"id":map_id,"view":view,"name":room.attributes.location,"environment":room.attributes.environment,"objects":objects,
            "triggers":triggers,"doors":doors,"dialogue":texts,"scripts":scripts}));
    }
    ensure!(maps.len()==sections.len(),"runtime audit skipped manifest maps");
    let index=json!({"schema":1,"source":capture["source"],"packSha256":capture["packSha256"],"contentSha256":capture["contentSha256"],"edition":capture["hostedEdition"],"version":capture["hostedVersion"],
        "coverage":{"mapSections":maps.len(),"objects":source_objects,"dialogueLabels":source_dialogues,"authoredDialogueLabels":authored_text_count,"storySteps":source_events,
            "scripts":source_scripts,"authoredScripts":authored_script_count,"globalScripts":global_script_labels.len(),"triggers":source_triggers,"doors":source_doors,"unresolvedDialogueLabels":missing_texts},
        "maps":maps,"flags":flag_refs});
    fs::write(output.join("world-audit.json"),serde_json::to_vec(&index)?)?;
    Ok(())
}
