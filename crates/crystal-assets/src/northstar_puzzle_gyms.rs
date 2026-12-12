//! Install the eight first-visit courses over the Masters edition.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::northstar_gym_design::MAPS;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, northstar_gym_interiors_art, northstar_gym_puzzles,
    northstar_gym_sight, northstar_journey_revision, northstar_story_revision,
};

const MASTERS: [(&str, &str); 2] = [
    (
        "d0918fad221dc84e837240db4854694da3397544e7865585f8bfd7ed9b4a8820",
        "8d0d8c82ae9c650929ba8c2600964efa83719c38d26215a67bc332f53395f848",
    ),
    (
        "0ef61fc884fc9227d775fc989f87fc17fe10591a9bb35f7394239eee0b2e3e7a",
        "03c7709a4f7a195b83eb828da566a2b319aa7b4c6a40edf4a46834dec1385368",
    ),
];

/// Builds standard and hosted editions with working Gym floors and wall controls.
///
/// # Errors
/// Rejects other parent archives, unexpected course scripts, inactive partners,
/// invalid native art or text, and any mismatch between the two editions.
pub fn build_northstar_puzzle_gyms(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let mut story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let dialogue: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>> =
        serde_json::from_value(story["gym_puzzle_dialogue"].take())?;
    ensure!(dialogue.len() == MAPS.len(), "expected eight Gym scripts");
    let roster = RegionalRoster::current()?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        MASTERS,
        19,
        "northstar-puzzle-gyms-v1",
        |pack| {
            for (index, name) in MAPS.into_iter().enumerate() {
                let slot = index + 1;
                let mut room = pack.data.maps.get(name).context("installed Gym")?.clone();
                let leader = format!("MN_GYM_{slot}");
                for id in [
                    leader.clone(),
                    format!("{leader}_REMATCH"),
                    format!("{leader}_MASTER"),
                ]
                .iter()
                .chain(room.trainer_scripts.keys())
                {
                    let trainer = pack.data.trainers.get(id).context("Gym team")?;
                    for member in &trainer.party {
                        ensure!(
                            roster.target(pack, &member.species, Some(member.level))?
                                == member.species,
                            "inactive partner {} on {id}",
                            member.species
                        );
                    }
                }
                northstar_gym_interiors_art::install(pack, &room, slot)
                    .with_context(|| format!("interior art in {name}"))?;
                northstar_gym_sight::install(&mut room, slot)?;
                for (label, pages) in dialogue.get(name).context("Gym clues")? {
                    ensure!(
                        room.script_text_bodies.contains_key(label)
                            || (label.starts_with(&format!("{name}Puzzle"))
                                && label.ends_with("Text")),
                        "unknown Gym clue {label}"
                    );
                    room.scripts.insert(
                        label.clone(),
                        authored_dialogue::compile(pages)
                            .with_context(|| format!("native pages for {label}"))?,
                    );
                }
                northstar_gym_puzzles::install(pack, &mut room, slot)
                    .with_context(|| format!("puzzle in {name}"))?;
                room.script_menu_definitions =
                    crate::parse_script_menu_definitions(name, &room.scripts)?;
                room.script_vertical_menus = crate::parse_script_vertical_menus(
                    name,
                    &room.scripts,
                    &room.script_menu_definitions,
                )?;
                northstar_story_revision::publish(pack, room)?;
            }
            Ok(())
        },
    )
}
