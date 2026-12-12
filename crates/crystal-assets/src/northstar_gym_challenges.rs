//! Gym entrance previews, progress-aware coaching, and original leader tactics.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::northstar_battle_balance::{AuthoredMember, build_member};
use crate::northstar_gym_design::MAPS;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, MapModule, authored_town_publication};

const PLAQUES: [(&str, &str); 8] = [
    ("MnRochester", "MnRCGymSignText"),
    ("MnMankato", "MnMKGymSignText"),
    ("MnMinneapolis", "MN_MP_GYM_SIGNText"),
    ("MnStPaul", "MN_ST_PAUL_SIGN_GYMText"),
    ("MnStCloud", "MN_ST_CLOUD_GYMText"),
    ("MnBrainerd", "MN_BRAINERD_GYM_SIGNText"),
    ("MnBemidji", "MN_BEMIDJI_GYMText"),
    ("MnDuluth", "MnDuluth_GYM_SIGNText"),
];

// Priority runs from the most advanced condition to the earliest. All of these
// receipts are already owned by the room's native battles or control scripts.
const GUIDE_PROGRESS: &[(&str, &[(&str, &str)])] = &[
    (
        "MnRochesterGym",
        &[
            ("EVENT_MN_GYM_1_DEFEATED", "Badge"),
            ("EVENT_MN_GYM_1_TRAINER_1_DEFEATED", "Open"),
        ],
    ),
    (
        "MnMankatoGym",
        &[
            ("EVENT_MN_GYM_2_DEFEATED", "Badge"),
            ("EVENT_MN_GYM_2_COURT_OPEN", "Open"),
            ("EVENT_MN_GYM_2_TRAINER_1_DEFEATED", "West"),
        ],
    ),
    (
        "MnMinneapolisGym",
        &[
            ("EVENT_MN_GYM_3_DEFEATED", "Badge"),
            ("EVENT_MN_GYM_3_COURT_OPEN", "Open"),
            ("EVENT_MN_GYM_3_V2_WEST_FEED_ON", "East"),
            ("EVENT_MN_GYM_3_TRAINER_1_DEFEATED", "West"),
        ],
    ),
    (
        "MnStPaulGym",
        &[
            ("EVENT_MN_GYM_4_DEFEATED", "Badge"),
            ("EVENT_MN_GYM_4_TRAINER_1_DEFEATED", "Archive"),
            ("EVENT_MN_GYM_4_TRAINER_2_DEFEATED", "Workshop"),
        ],
    ),
    (
        "MnStCloudGym",
        &[
            ("EVENT_MN_GYM_5_DEFEATED", "Badge"),
            ("EVENT_MN_GYM_5_TRAINER_2_DEFEATED", "Catwalk"),
            ("EVENT_MN_GYM_5_TRAINER_1_DEFEATED", "Relay"),
        ],
    ),
    (
        "MnDuluthGym",
        &[
            ("EVENT_MN_GYM_8_DEFEATED", "Badge"),
            ("EVENT_MN_GYM_8_COURT_OPEN", "Open"),
            ("EVENT_MN_GYM_8_TRAINER_1_DEFEATED", "Upper"),
        ],
    ),
];

type Texts = BTreeMap<String, Vec<AuthoredDialoguePage>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    dialogue: BTreeMap<String, Texts>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BattleTactic {
    species: String,
    level: u8,
    item: String,
    move_edit: Option<[String; 2]>,
}

/// Applies the eight initial Gym challenge updates to an installed Northstar pack.
///
/// # Errors
/// Returns an error if the parent lost a required trainer, script or saved
/// event, or if the authored team tactics and native pages are invalid.
pub(crate) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let revision: Revision = serde_json::from_value(story["gym_challenge_revision"].clone())
        .context("Gym challenge dialogue")?;
    ensure!(
        revision.dialogue.len() == 16,
        "eight Gym rooms and city plaques"
    );
    install_parties(pack)?;
    for (index, ((city, plaque), room)) in PLAQUES.into_iter().zip(MAPS).enumerate() {
        let leader = format!("MN_GYM_{}", index + 1);
        let level = pack.data.trainers.trainers[&leader]
            .party
            .iter()
            .map(|member| member.level)
            .max()
            .context("Gym leader has no party")?;
        let city_text = revision.dialogue.get(city).context("Gym city dialogue")?;
        let pages = city_text.get(plaque).context("Gym entrance plaque text")?;
        let preview = format!("Ace Lv. {level}");
        ensure!(
            city_text.len() == 1
                && pages
                    .iter()
                    .flat_map(|page| &page.lines)
                    .any(|line| *line == preview),
            "wrong level preview for {leader}"
        );
        install_room(pack, city, city_text)?;
        install_room(
            pack,
            room,
            revision.dialogue.get(room).context("Gym room dialogue")?,
        )?;
    }
    Ok(())
}

fn install_parties(pack: &mut CompiledGamePack) -> Result<()> {
    let source: Value = serde_json::from_str(include_str!(
        "../../../planning/minnesota/story-pokemon.json"
    ))?;
    let tactics: BTreeMap<String, BattleTactic> =
        serde_json::from_value(source["gym_challenge_revision"].clone())?;
    ensure!(tactics.len() == 8, "one challenge tactic per leader");
    let roster = RegionalRoster::current()?;
    for slot in 1..=8 {
        let id = format!("MN_GYM_{slot}");
        let tactic = tactics.get(&id).context("authored Gym tactic")?;
        let party = &pack
            .data
            .trainers
            .get(&id)
            .context("installed Gym leader")?
            .party;
        for member in party {
            ensure!(
                roster.target(pack, &member.species, Some(member.level))? == member.species,
                "inactive or prematurely evolved Gym member: {id}/{}",
                member.species,
            );
        }
        let index = party
            .iter()
            .position(|member| member.species == tactic.species && member.level == tactic.level)
            .with_context(|| format!("{id} lost its level-{} {}", tactic.level, tactic.species))?;
        let original = &party[index];
        ensure!(
            original.item.is_none(),
            "{id} already holds an item in slot {index}"
        );
        let mut moves: Vec<_> = original.moves.iter().map(|m| m.name.clone()).collect();
        if let Some([old, new]) = &tactic.move_edit {
            let move_slot = moves
                .iter_mut()
                .find(|name| name.as_str() == old.as_str())
                .with_context(|| format!("{id}/{} lost {old}", tactic.species))?;
            move_slot.clone_from(new);
        }
        let member = build_member(
            pack,
            &roster,
            &AuthoredMember {
                species: tactic.species.clone(),
                level: tactic.level,
                moves,
                item: Some(tactic.item.clone()),
            },
            original.dvs,
        )?;
        pack.data
            .trainers
            .trainers
            .get_mut(&id)
            .context("retained Gym leader")?
            .party[index] = member;
    }
    Ok(())
}

fn install_room(pack: &mut CompiledGamePack, id: &str, texts: &Texts) -> Result<()> {
    let mut room = pack
        .data
        .maps
        .get(id)
        .with_context(|| format!("retained Gym map {id}"))?
        .clone();
    let progress = GUIDE_PROGRESS.iter().find(|(map, _)| *map == id);
    if let Some((_, branches)) = progress {
        install_progress(pack, &mut room, branches, texts)?;
        room.script_flag_commands = crate::parse_script_flag_commands(id, &room.scripts)?;
        room.script_control_commands = crate::parse_script_control_commands(id, &room.scripts)?;
        room.script_text_commands = crate::parse_script_text_commands(id, &room.scripts)?;
    }
    let mut written = BTreeMap::new();
    for (label, pages) in texts {
        let mut replacement = authored_dialogue::compile(pages)
            .with_context(|| format!("native Gym text {id}/{label}"))?;
        if let Some(old) = room.scripts.get(label) {
            let (ending, lines) = old
                .as_array()
                .and_then(|rows| rows.split_last())
                .context("prior Gym text program")?;
            ensure!(
                room.script_text_bodies.contains_key(label)
                    && matches!(ending["command"].as_str(), Some("done" | "prompt"))
                    && lines.iter().all(|row| matches!(
                        row["command"].as_str(),
                        Some("text" | "line" | "para" | "cont")
                    )),
                "cannot replace executable Gym script {id}/{label}"
            );
            *replacement
                .as_array_mut()
                .and_then(|rows| rows.last_mut())
                .expect("authored compiler emits a terminator") = ending.clone();
        } else {
            ensure!(
                progress.is_some_and(|(_, branches)| branches
                    .iter()
                    .any(|(_, suffix)| *label == format!("{id}Progress{suffix}Text"))),
                "missing installed Gym text {id}/{label}"
            );
        }
        written.insert(label.clone(), replacement);
    }
    room.script_text_bodies
        .extend(crate::parse_script_text_bodies(id, &written)?);
    room.scripts.extend(written);
    authored_town_publication::replace(pack, room)
}

fn install_progress(
    pack: &CompiledGamePack,
    room: &mut MapModule,
    branches: &[(&str, &str)],
    texts: &Texts,
) -> Result<()> {
    let guide = format!("{}CircuitBeforeChampion", room.id);
    let original = command("jumptextfaceplayer", &[&format!("{}GuideText", room.id)]);
    ensure!(
        room.scripts.get(&guide) == Some(&json!([original.clone()])),
        "unexpected original Gym guide {guide}"
    );
    let mut program = Vec::new();
    for (event, suffix) in branches {
        let branch = format!("{}Progress{suffix}", room.id);
        let text = format!("{branch}Text");
        ensure!(
            pack.data
                .story_event_script_constants
                .global
                .contains_key(*event)
                && texts.contains_key(&text)
                && !room.scripts.contains_key(&text)
                && !room.scripts.contains_key(&branch)
                && !pack.data.map_scripts.contains_key(&text)
                && !pack.data.map_scripts.contains_key(&branch),
            "invalid Gym progress branch {branch}"
        );
        room.scripts.insert(
            branch.clone(),
            json!([command("jumptextfaceplayer", &[&text])]),
        );
        program.extend([
            command("checkevent", &[*event]),
            command("iftrue", &[&branch]),
        ]);
    }
    program.push(original);
    room.scripts.insert(guide, Value::Array(program));
    Ok(())
}
