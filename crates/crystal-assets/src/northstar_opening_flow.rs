//! Give the Winona field supplies with the first assignment.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::CompiledGamePack;
use crate::grand_marais_modpack::authoring::command;

const STATION: &str = "MnWinonaFieldStation";
const OLD_SUPPLY_SCENES: [&str; 6] = [
    "MnOverhaulAideScene",
    "MnOverhaulAideRightScene",
    "MnOverhaulAideApproaches",
    "MnOverhaulAideReturns",
    "MnOverhaulAideRightApproaches",
    "MnOverhaulAideRightReturns",
];

pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut station = pack.data.maps.get(STATION).context(STATION)?.clone();
    let handoff = station
        .scripts
        .get_mut("MnWFollowup")
        .and_then(Value::as_array_mut)
        .context("Winona assignment script")?;
    ensure!(
        handoff.ends_with(&[
            command("scall", &["MnNSEReedEncounter"]),
            command("end", &[])
        ]),
        "Winona assignment has a different final scene"
    );
    // Give the supplies before Reed so a loss cannot strand the grant behind
    // the one-time assignment flag.
    handoff.insert(handoff.len() - 2, command("scall", &["MnWSupplies"]));

    // Keep the existing aide interaction for full pockets and older saves.
    let retry = station.scripts["MnRewardDexOriginal"]
        .as_array()
        .context("Winona aide retry")?;
    ensure!(
        retry.contains(&command("scall", &["MnWSupplies"])),
        "Winona aide must still offer field supplies"
    );
    let previous_count = station.events.coord_events.len();
    station
        .events
        .coord_events
        .retain(|event| !OLD_SUPPLY_SCENES[..2].contains(&event.script_name.as_str()));
    ensure!(
        station.events.coord_events.len() + 2 == previous_count,
        "expected the two Winona doorway scenes"
    );
    for label in OLD_SUPPLY_SCENES {
        station
            .scripts
            .remove(label)
            .with_context(|| format!("missing Winona supply scene {label}"))?;
    }
    crate::northstar_story_revision::publish(pack, station)
}
