//! Dialogue, choices and character staging for live Northstar.
pub(crate) mod fossil_choice;
mod story_choices;

use crate::runtime_script_authoring::{command as c, preserve_dialogue_commands, scene_dialogue};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

// Earlier packs use the opposite display names. Keep script labels, trainer
// IDs and event flags stable for saves and for the original portrait bindings.
fn update_name(text: &mut String, creek: bool, practice: bool) {
    if creek {
        if text.contains("LENA") {
            *text = text.replace("LENA", "JOSIE");
        }
    } else if practice && text.contains("LENA") {
        *text = text.replace("LENA's down by the", "JOSIE's by the").replace("LENA", "JOSIE");
    } else if text.contains("JOSIE") || text.contains("Josie") {
        *text = text.replace("JOSIE", "LENA").replace("Josie", "Lena");
    }
}

impl GameDataSet {
    /// Apply current Route 1 and community names to inherited dialogue.
    pub fn materialize_trail_names(&mut self) {
        if !self.maps.contains_key("MnR01C00R00") {
            return;
        }
        for (id, trainer) in &mut self.trainers.trainers {
            if id.starts_with("MN_JOSIE_") {
                trainer.name = "LENA".into();
            } else if id == "MN_R01_T02" {
                trainer.name = "JOSIE".into();
            }
        }
        for room in self.maps.values_mut().filter(|room| room.id.starts_with("Mn")) {
            for (label, body) in &mut room.script_text_bodies {
                let creek = label == "MN_R01_T02Seen";
                let practice = label == "MnJosieFarmPracticeText";
                if practice && body.commands.iter().flat_map(|row| &row.args)
                    .any(|line| line.contains("LENA:"))
                {
                    continue;
                }
                for row in &mut body.commands {
                    let literal = matches!(
                        row.command.as_str(),
                        "text" | "line" | "cont" | "para" | "next" | "text_block"
                    );
                    for (index, line) in row.args.iter_mut().enumerate() {
                        let character = line.contains("JOSIE") || line.contains("Josie")
                            || ((creek || practice) && line.contains("LENA"));
                        if literal
                            && let Some(revised) = crate::northstar_organizations::legacy_line(label, line)
                        {
                            *line = revised;
                        } else if !character {
                            continue;
                        }
                        if character {
                            update_name(line, creek, practice);
                        }
                        for scripts in [&mut room.scripts, &mut self.map_scripts] {
                            if let Some(args) = scripts.get_mut(label)
                                .and_then(|rows| rows.get_mut(row.command_index))
                                .and_then(|entry| entry.get_mut("args"))
                            {
                                if args.is_string() {
                                    *args = Value::String(line.clone());
                                } else if let Some(arg) = args.get_mut(index) {
                                    *arg = Value::String(line.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

type Dialogue = BTreeMap<String, BTreeMap<String, Value>>;

fn character_dialogue() -> Result<Dialogue> {
    serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/character_dialogue.json")))
        .context("Northstar character dialogue")
}

fn add_reply(
    room: &mut MapModule,
    caller: &str,
    actor: &str,
    peer: &str,
    label: &str,
    before: &str,
) -> Result<()> {
    ensure!(
        room.objects
            .iter()
            .any(|o| o.object_identifier.as_deref() == Some(actor)),
        "cast actor {actor}"
    );
    ensure!(
        room.objects
            .iter()
            .any(|o| o.object_identifier.as_deref() == Some(peer)),
        "cast peer {peer}"
    );
    ensure!(room.scripts.contains_key(label), "missing reply {label}");
    // Stage buckets can fit the main witness but not their companion.
    // Route a reply only from a native stage which actually appeared the
    // companion; never face or speak as a concealed actor on a narrow lane.
    let together = format!("{caller}Together");
    let original = room.scripts.get(caller).context("cast base body")?.clone();
    let mut count = 0;
    for rows in room.scripts.values_mut().filter_map(Value::as_array_mut) {
        if rows.iter().any(|r| *r == c("appear", &[actor]))
            && rows.last() == Some(&c("sjump", &[caller]))
        {
            *rows.last_mut().expect("matching stage jump") = c("sjump", &[&together]);
            count += 1;
        }
    }
    ensure!(count > 0, "no local paired stage for {caller}");
    room.scripts.insert(together.clone(), original);
    if room.id == "MnStCloud" {
        // Keep the essential warning even without room to show Reed.
        let solo = "MnCharacterSeraNarrowWarning";
        ensure!(room.scripts.contains_key(solo), "missing warning {solo}");
        let original = room.scripts.get_mut(caller).and_then(Value::as_array_mut)
            .context("Sera narrow body")?;
        let old = original.iter_mut().find(|r| **r == c("writetext", &["MnN2NorthMnStCloudArrivalText"]))
            .context("Sera original warning")?;
        *old = c("writetext", &[solo]);
    }
    let rows = room
        .scripts
        .get_mut(&together)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("cast scene {together}"))?;
    let at = rows
        .iter()
        .position(|r| *r == c("disappear", &[before]))
        .with_context(|| format!("cast scene {caller} actor departure"))?;
    rows.splice(
        at..at,
        [
            c("faceobject", &[actor, peer]),
            c("faceobject", &[peer, actor]),
            c("setlasttalked", &[actor]),
            c("opentext", &[]),
            c("writetext", &[label]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("turnobject", &[actor, "UP"]),
            c("setlasttalked", &[peer]),
        ],
    );
    Ok(())
}

const DISPATCH_NOTE: &str = "EVENT_MN_DISPATCH_NOTE";
const DISPATCH_RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";

// The baked voices/Beacon editions accidentally award the sketch during
// rescue and again when Ellis gives directions at home. The physical desk
// still owns the real acknowledgement. Remove only the exact extra receipt;
// previously earned save flags are never cleared.
fn remove_dispatch_shortcut(rows: &mut Vec<Value>, before: &[Value], after: &[Value]) -> Result<()> {
    let note=c("setevent", &[DISPATCH_NOTE]);
    let count=rows.iter().filter(|row| **row==note).count();
    let mut expected=before.to_vec();
    expected.push(note);
    expected.extend_from_slice(after);
    if count==1 && rows.ends_with(&expected) {
        let at=rows.len()-after.len()-1;
        rows.remove(at);
    } else {
        let mut corrected=before.to_vec();
        corrected.extend_from_slice(after);
        ensure!(count==0 && rows.ends_with(&corrected), "unexpected dispatch receipt tail");
    }
    Ok(())
}

fn physical_dispatch_receipt(room: &mut MapModule) -> Result<()> {
    if room.id=="MnMinneapolisDispatchOffice" {
        let physical=room.scripts.get("MnMPDispatchCopy").and_then(Value::as_array)
            .context("actual physical dispatch evidence")?;
        for flag in [DISPATCH_RESCUED,"EVENT_MN_ICE_HOLDING_POWER_OFF","EVENT_MN_ICE_ENFORCER_DEFEATED"] {
            ensure!(physical.windows(2).any(|w|w==[c("checkevent",&[flag]),c("iffalse",&["MnMPDispatchLocked"])]),
                "physical dispatch guard {flag}");
        }
        ensure!(room.events.bg_events.iter().any(|e| (e.x,e.y)==(9,11) && e.script=="MnMPDispatchCopy")
            && physical.ends_with(&[c("writetext",&["MnMPDispatchReadText"]),c("promptbutton",&[]),
                c("setevent",&[DISPATCH_NOTE]),c("closetext",&[]),c("end",&[])]),
            "physical dispatch acknowledgement");
        let latch=room.scripts.get_mut("MnMPCellLatch").and_then(Value::as_array_mut)
            .context("actual dispatch rescue")?;
        remove_dispatch_shortcut(latch,&[
            c("applymovement",&["MN_ICE_CAPTIVE_DISPATCHER","MnFlowEllisGoesHome"]),
            c("disappear",&["MN_ICE_CAPTIVE_DISPATCHER"]),
            c("setevent",&[DISPATCH_RESCUED]),
        ],&[c("end",&[])])?;
    } else {
        let ellis=room.scripts.get("MN_MP_RESCUED_DISPATCHER").and_then(Value::as_array)
            .context("actual Ellis home actor")?;
        ensure!(ellis.windows(2).any(|w|w==[c("checkevent",&[DISPATCH_NOTE]),c("iffalse",&["MnSurveyDrawStamp"])]),
            "home directions branch");
        let home=room.scripts.get_mut("MnSurveyDrawStamp").and_then(Value::as_array_mut)
            .context("actual Ellis home directions")?;
        remove_dispatch_shortcut(home,&[c("opentext",&[]),c("writetext",&["MnNICEEllisQuestText"]),c("promptbutton",&[])],
            &[c("closetext",&[]),c("end",&[])])?;
    }
    Ok(())
}

fn scenes(room: &mut MapModule) -> Result<()> {
    match room.id.as_str() {
        "MnMinneapolisDispatchOffice" | "MnMinneapolisDispatcherHouse" => physical_dispatch_receipt(room)?,
        "MnStCloud" => add_reply(
            room,
            "MnN2NorthMnStCloudArrivalBody",
            "MnN2NorthMnStCloudActorReed",
            "MnN2NorthMnStCloudSera",
            "MnCharacterReedSeraReply",
            "MnN2NorthMnStCloudActorReed",
        )?,
        "MnBrainerd" => add_reply(
            room,
            "MnN2NorthMnBrainerdCrisisBody",
            "MnN2NorthMnBrainerdActorJosie",
            "MnN2NorthMnBrainerdRanger",
            "MnCharacterJosieLakeReply",
            "MnN2NorthMnBrainerdActorJosie",
        )?,
        _ => {}
    }
    Ok(())
}

/// Update a room whose speakers and scripts were already built into the pack.
/// Only replace text labels owned by this particular room revision.
pub(crate) fn refresh_existing_scenes(
    data: &mut GameDataSet,
    name: &str,
    owns: impl Fn(&str) -> bool,
) -> Result<()> {
    let Some(room) = data.maps.get(name) else {
        return Ok(());
    };
    let mut updates = BTreeMap::new();
    for (label, original) in &room.scripts {
        if owns(label) && let Some(pages) = scene_dialogue().get(label) {
            let mut pages = pages.clone();
            preserve_dialogue_commands(original, &mut pages)?;
            if &pages != original {
                updates.insert(label.clone(), pages);
            }
        }
    }
    if updates.is_empty() {
        return Ok(());
    }
    install_text(data, name, updates)
}

fn install_text(data: &mut GameDataSet, name: &str, updates: BTreeMap<String, Value>) -> Result<()> {
    let room = data.maps.get_mut(name).context("dialogue map")?;
    room.script_text_bodies.extend(crate::parse_script_text_bodies(name, &updates)?);
    for (label, body) in updates {
        if !data.map_scripts.contains_key(&label)
            || data.map_scripts.get(&label) == room.scripts.get(&label)
        {
            data.map_scripts.insert(label.clone(), body.clone());
        }
        room.scripts.insert(label, body);
    }
    Ok(())
}

// Only the three local witness replies are new labels in this pass.
fn edit(data: &mut GameDataSet, name: &str, mut updates: BTreeMap<String, Value>) -> Result<()> {
    let room = data.maps.get_mut(name).with_context(|| format!("character map {name}"))?;
    for (label, pages) in &mut updates {
        if let Some(original) = room.scripts.get(label) {
            preserve_dialogue_commands(original, pages)
                .with_context(|| format!("dialogue in {name}/{label}"))?;
            continue;
        }
        let reply = matches!(
            (name, label.as_str()),
            ("MnStCloud", "MnCharacterReedSeraReply" | "MnCharacterSeraNarrowWarning")
                | ("MnBrainerd", "MnCharacterJosieLakeReply")
        );
        ensure!(reply, "missing character text {name}/{label}");
    }

    // Text-only rooms need no movement, actor or flag programs rebuilt.
    if !matches!(
        name,
        "MnStCloud" | "MnBrainerd" | "MnMinneapolisDispatchOffice" | "MnMinneapolisDispatcherHouse"
    ) {
        return install_text(data, name, updates);
    }

    let mut room = data.maps.remove(name).context("character scene")?;
    let old = room.scripts.clone();
    room.scripts.extend(updates);
    scenes(&mut room)?;
    let changed: BTreeSet<_> = room
        .scripts
        .iter()
        .filter(|(k, v)| old.get(k.as_str()) != Some(*v))
        .map(|(k, _)| k.clone())
        .collect();
    let body = &room.scripts;
    macro_rules! update {
        ($field:ident,$parse:ident) => {{
            room.$field.retain(|r| !changed.contains(&r.source_script));
            room.$field.extend(
                crate::$parse(name, body)?
                    .into_iter()
                    .filter(|r| changed.contains(&r.source_script)),
            );
        }};
    }
    update!(script_object_commands, parse_script_object_commands);
    update!(script_flag_commands, parse_script_flag_commands);
    update!(script_control_commands, parse_script_control_commands);
    update!(script_text_commands, parse_script_text_commands);
    update!(script_runtime_commands, parse_script_runtime_commands);
    room.script_text_bodies.extend(
        crate::parse_script_text_bodies(name, body)?
            .into_iter()
            .filter(|(k, _)| changed.contains(k)),
    );
    let names = data
        .runtime_map_metadata
        .values()
        .map(|m| (m.constant.clone(), m.name.clone()))
        .collect::<BTreeMap<_, _>>();
    room.script_map_commands
        .retain(|r| !changed.contains(&r.source_script));
    room.script_map_commands.extend(
        crate::parse_script_map_commands(name, body, &names)?
            .into_iter()
            .filter(|r| changed.contains(&r.source_script)),
    );
    let mut split = room.clone();
    split.scripts.retain(|k, _| changed.contains(k));
    split.script_text_bodies.retain(|k, _| changed.contains(k));
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        name,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("character script section")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("character event section")?,
        &split,
    )?;
    data.maps.insert(name.into(), room);
    Ok(())
}

impl GameDataSet {
    /// Install the Basin opening, character scenes and their return conversations.
    /// Earlier editions without the Brainerd crisis keep their own dialogue.
    ///
    /// # Errors
    /// Returns an error if a required speaker, text or scene is missing or malformed.
    pub fn materialize_character_continuity(&mut self) -> Result<()> {
        if !self
            .maps
            .get("MnBrainerd")
            .is_some_and(|m| m.scripts.contains_key("MnN2NorthMnBrainerdCrisisBody"))
        {
            return Ok(());
        }
        for (name, updates) in character_dialogue()? {
            edit(self, &name, updates)?;
        }
        crate::world_quests_north::edit(self, "MnR01C00R00", fossil_choice::install)?;
        story_choices::install(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_dispatch_shortcut_removal_is_exact_and_idempotent() -> Result<()> {
        for (before,after) in [
            (vec![c("applymovement",&["MN_ICE_CAPTIVE_DISPATCHER","MnFlowEllisGoesHome"]),c("disappear",&["MN_ICE_CAPTIVE_DISPATCHER"]),c("setevent",&[DISPATCH_RESCUED])],
                vec![c("end",&[])]),
            (vec![c("opentext",&[]),c("writetext",&["MnNICEEllisQuestText"]),c("promptbutton",&[])],
                vec![c("closetext",&[]),c("end",&[])]),
        ] {
            let mut shortcut=before.clone();
            shortcut.push(c("setevent",&[DISPATCH_NOTE]));
            shortcut.extend(after.clone());
            let mut expected=before.clone();
            expected.extend(after.clone());
            remove_dispatch_shortcut(&mut shortcut,&before,&after)?;
            assert_eq!(shortcut,expected);
            remove_dispatch_shortcut(&mut shortcut,&before,&after)?;
            assert_eq!(shortcut,expected);
            shortcut.insert(0,c("setevent",&[DISPATCH_NOTE]));
            assert!(remove_dispatch_shortcut(&mut shortcut,&before,&after).is_err());
        }
        Ok(())
    }

    #[test]
    fn continuity_omits_retired_exhibit_and_keeps_active_mitwist_clues() -> Result<()> {
        let roster = crate::northstar_regional_roster::RegionalRoster::current()?;
        assert!(!roster.allowed.contains("ICEMYTH"));
        assert!(roster.allowed.contains("MITWIST"));
        let dialogue = character_dialogue()?;
        for entries in dialogue.values() {
            assert!(entries.keys().all(|label| !label.starts_with("MnIcemyth")));
            assert!(!entries.contains_key("MnFenText_folded_path"));
        }
        let labels = dialogue.get("MnLayeredFen").context("active MITWIST continuity")?;
        for required in ["MnFenText_observer_intro", "MnFenText_hollow_open"] {
            assert!(labels.contains_key(required));
        }
        Ok(())
    }
}
