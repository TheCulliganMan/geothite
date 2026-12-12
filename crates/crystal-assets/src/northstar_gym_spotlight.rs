//! The badge circuit. Keep the established routes, return shortcuts and rewards.

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::grand_marais_modpack::authoring::command;
use crate::northstar_gym_design::MAPS;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, authored_town_publication,
    northstar_gym_art, northstar_gym_tactics, northstar_journey_revision,
};

pub(crate) const BATTLES: [(&str, &str); 2] = [
    (
        "a50767eeb18431883f2dbd2fea20c764df57578c115c3021c107d7ba7f228029",
        "f3eb661281f187fffb26d587a71235029fe47e0d9cc18bbbbd851c9a3733408b",
    ),
    (
        "792546e9d19cca983bd7f99ccde6bfebd0810301905823f7cf51cd6466bd7a3f",
        "dc4155ac03c6a2cb02fedef2e5de900d1a201e0c823dcda05113b5c5dab3e025",
    ),
];

/// Builds the standard and hosted Gym editions from their Battles predecessors.
///
/// # Errors
/// Rejects unknown parents, mismatched overlays, invalid art, changed movement
/// permissions, or missing course scripts and party members.
pub fn build_northstar_gyms(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let dialogue = &story["gym_spotlight_dialogue"];
    ensure!(
        dialogue
            .as_object()
            .is_some_and(|d| d.len() == 8 && MAPS.iter().all(|id| d.contains_key(*id))),
        "expected all eight gyms"
    );
    let art = northstar_gym_art::Gallery::load()?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        BATTLES,
        17,
        "northstar-gyms-v1",
        |pack| {
            northstar_gym_tactics::install(pack)?;
            for (index, id) in MAPS.iter().enumerate() {
                let mut room = pack.data.maps.get(*id).context("installed gym")?.clone();
                if *id == "MnBrainerdGym" {
                    shore_choice(&mut room)?;
                }
                art.install(pack, &mut room, index + 1)
                    .with_context(|| format!("art for {id}"))?;
                let scripts = &room.scripts;
                room.script_block_changes = crate::parse_script_block_changes(id, scripts)?;
                room.script_flag_commands = crate::parse_script_flag_commands(id, scripts)?;
                room.script_control_commands = crate::parse_script_control_commands(id, scripts)?;
                room.script_text_commands = crate::parse_script_text_commands(id, scripts)?;
                room.script_text_bodies = crate::parse_script_text_bodies(id, scripts)?;
                room.script_object_commands = crate::parse_script_object_commands(id, scripts)?;
                room.script_runtime_commands = crate::parse_script_runtime_commands(id, scripts)?;
                ensure!(
                    room.scripted_trainer_battles
                        == crate::parse_scripted_trainer_battles(id, scripts)?,
                    "moved battle command in {id}"
                );
                authored_town_publication::replace(pack, room)?;
            }
            northstar_journey_revision::install_dialogue_section(pack, dialogue)
        },
    )
}

fn shore_choice(room: &mut MapModule) -> Result<()> {
    const ACCEPT: &str = "MnBrainerdGymV2QualifyAccepted";
    const DENY: &str = "MnBrainerdGymV2QualifyDenied";
    const CHECK: &str = "MnBrainerdGymCheckShore";
    const HINT: &str = "MnBrainerdGymCourtRequirements";
    let qualify = room
        .scripts
        .get_mut("MnBrainerdGymV2Qualify")
        .context("lake gate")?;
    *qualify = json!([
        command("checkevent", &["EVENT_MN_GYM_6_DEFEATED"]),
        command("iftrue", &[ACCEPT]),
        command("checkevent", &["EVENT_MN_GYM_6_TRAINER_1_DEFEATED"]),
        command("iftrue", &[ACCEPT]),
        command("checkevent", &["EVENT_MN_GYM_6_TRAINER_2_DEFEATED"]),
        command("iffalse", &[DENY]),
        command("sjump", &[ACCEPT]),
    ]);
    // A player may have saved on the sandbar with the old always-open flag.
    // Recheck the actual receipts even without leaving the room. Keep every
    // battle / reward command index stable for the existing typed programs.
    let leader = room
        .scripts
        .get_mut("MnBrainerdGymLeader")
        .and_then(Value::as_array_mut)
        .context("Sivren")?;
    ensure!(
        leader.first() == Some(&command("faceplayer", &[]))
            && leader.get(5) == Some(&command("checkevent", &["EVENT_MN_GYM_6_COURT_OPEN"]))
            && leader.get(6) == Some(&command("iffalse", &["MnBrainerdGymRequirements"])),
        "Sivren's qualification changed"
    );
    leader[0] = command("scall", &[CHECK]);
    leader[6] = command("iffalse", &[HINT]);
    room.scripts.insert(
        CHECK.into(),
        json!([
            command("faceplayer", &[]),
            command("scall", &["MnBrainerdGymRefreshGates"]),
            command("end", &[]),
        ]),
    );
    room.scripts.insert(
        HINT.into(),
        json!([command("jumptext", &["MnBrainerdGymCourtRequirementsText"])]),
    );
    // Supply the normal terminator for the dialogue installer.
    room.scripts.insert(
        "MnBrainerdGymCourtRequirementsText".into(),
        json!([command("done", &[])]),
    );
    Ok(())
}
