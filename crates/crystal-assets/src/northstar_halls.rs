//! The eight city gyms, their public signs and their working exhibition floors.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::grand_marais_modpack::authoring::command;
use crate::northstar_gym_design::MAPS;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, authored_town_geometry,
    northstar_cave_overhaul, northstar_friend, northstar_gym_floors, northstar_gym_sight,
    northstar_hall_art, northstar_hall_challenges, northstar_hall_teams,
    northstar_journey_revision, northstar_lair_authoring, northstar_shore_roster_repair,
    northstar_story_revision,
};

const PLANS: &str = include_str!("../../../planning/minnesota/gyms/halls.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hall {
    stations: [[u16; 2]; 3],
    leader: [u16; 2],
    guide: [u16; 2],
    trainers: Vec<[u16; 2]>,
    rows: Vec<String>,
}

impl Hall {
    // Coordinates in event programs are in steps. Each entry in a plan spans
    // two steps on both axes. Keep the gates and light circuits at their
    // original addresses even when the room gains a wing.
    fn lay_out(&self, room: &mut MapModule, slot: usize) -> Result<()> {
        let width = self
            .rows
            .first()
            .context("empty hall")?
            .split_ascii_whitespace()
            .count();
        let mut blocks = Vec::new();
        for row in &self.rows {
            ensure!(
                row.split_ascii_whitespace().count() == width,
                "uneven hall rows"
            );
            for block in row.split_ascii_whitespace() {
                blocks.push(u16::from(u8::from_str_radix(block, 16)?));
            }
        }
        let old_width = usize::from(room.attributes.width);
        ensure!(width >= old_width && self.rows.len() == usize::from(room.attributes.height));
        for change in crate::parse_script_block_changes(&room.id, &room.scripts)? {
            let (x, y) = (usize::from(change.x / 2), usize::from(change.y / 2));
            ensure!(
                room.blocks[y * old_width + x] == blocks[y * width + x],
                "moved a gate or light at block {x},{y}"
            );
        }
        room.attributes.width = u16::try_from(width)?;
        room.blocks = blocks;
        let mut positions = BTreeMap::from([
            (format!("{}Leader", room.id), self.leader),
            (format!("{}Guide", room.id), self.guide),
        ]);
        for (i, &at) in self.trainers.iter().enumerate() {
            positions.insert(format!("MN_GYM_{slot}_TRAINER_{}", i + 1), at);
        }
        for actor in &mut room.objects {
            let [x, y] = positions
                .remove(&actor.script)
                .with_context(|| format!("unexpected actor {}", actor.script))?;
            (actor.x, actor.y) = (x, y);
        }
        ensure!(positions.is_empty(), "missing actors {positions:?}");
        Ok(())
    }
}

fn check_room(
    pack: &CompiledGamePack,
    room: &MapModule,
    slot: usize,
    roster: &RegionalRoster,
) -> Result<()> {
    northstar_cave_overhaul::validate_native_art(pack, room)?;
    northstar_shore_roster_repair::validate_visible_species(pack, room)?;
    let mut occupied = BTreeSet::new();
    for actor in &room.objects {
        let at = [actor.x, actor.y];
        ensure!(
            occupied.insert(at) && authored_town_geometry::kind(pack, room, at)? == "FLOOR",
            "blocked position for {}",
            actor.script
        );
    }
    for warp in &room.events.warps {
        let at = [warp.x, warp.y];
        let kind = match warp.index {
            1 | 2 => "WARP_CARPET_DOWN",
            3 => "FLOOR",
            _ => "WARP_PANEL",
        };
        ensure!(
            occupied.insert(at) && authored_town_geometry::kind(pack, room, at)? == kind,
            "obstructed warp {}",
            warp.index
        );
    }
    for bg in &room.events.bg_events {
        let at = [bg.x, bg.y];
        ensure!(
            occupied.insert(at) && authored_town_geometry::kind(pack, room, at)? == "WALL",
            "blocked or misplaced fixture {}",
            bg.script
        );
    }
    let leader = format!("MN_GYM_{slot}");
    for id in [leader.clone(), format!("{leader}_REMATCH")]
        .iter()
        .chain(room.trainer_scripts.keys())
    {
        let team = pack.data.trainers.get(id).context("missing Gym battle")?;
        for member in &team.party {
            ensure!(
                roster.target(pack, &member.species, Some(member.level))? == member.species,
                "inactive or underlevel partner {} on {id}",
                member.species
            );
        }
    }
    Ok(())
}

/// Publishes the gym halls and their city signs in both Northstar editions.
///
/// # Errors
/// Rejects unexpected parent identities, moved mechanisms, invalid speaker
/// or trainer bindings and any inconsistency between the two editions.
pub fn build_northstar_halls(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let plans: BTreeMap<String, Hall> = serde_json::from_str(PLANS)?;
    let inlays: BTreeMap<String, BTreeMap<String, northstar_hall_art::Inlay>> =
        serde_json::from_str(include_str!(
            "../../../planning/minnesota/gyms/hall-inlays.json"
        ))?;
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let dialogue = &story["gym_halls_dialogue"];
    let roster = RegionalRoster::current()?;
    ensure!(
        plans.len() == MAPS.len()
            && dialogue.as_object().context("hall dialogue")?.len() == 2 * MAPS.len(),
        "each gym needs a plan, its conversations and a city sign"
    );
    let (parents, schema) = if standard.pack_content_hash()? == northstar_friend::LIFELINE[0].1 {
        (northstar_friend::LIFELINE, 25)
    } else {
        (northstar_friend::CURTAIN, 24)
    };
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        parents,
        schema,
        "northstar-halls-v1",
        |pack| {
            northstar_hall_teams::install(pack)?;
            for (index, name) in MAPS.into_iter().enumerate() {
                let slot = index + 1;
                let mut room = pack.data.maps.get(name).context(name)?.clone();
                ensure!(
                    dialogue[name.trim_end_matches("Gym")].is_object()
                        && dialogue[name][format!("{name}LeaderGiftText")].is_array(),
                    "missing sign or badge speech for {name}"
                );
                let plan = plans.get(name).context(name)?;
                northstar_hall_art::install(pack, &mut room, slot, plan.stations).context(name)?;
                northstar_gym_sight::install(&mut room, slot)?;
                plan.lay_out(&mut room, slot).context(name)?;
                for (mark, at) in ["Sun", "Moon", "Star"].into_iter().zip(plan.stations) {
                    let label = format!("{name}{mark}");
                    let text = format!("{label}Text");
                    ensure!(
                        dialogue[name][&text].is_array(),
                        "missing inscription {text}"
                    );
                    northstar_lair_authoring::read(&mut room, at, &label);
                    ensure!(
                        room.scripts
                            .insert(label, json!([command("jumptext", &[&text])]))
                            .is_none()
                    );
                    ensure!(
                        room.scripts
                            .insert(text, json!([command("done", &[])]))
                            .is_none()
                    );
                }
                northstar_hall_challenges::install(&mut room, slot).context(name)?;
                northstar_gym_floors::install(pack, &mut room, slot)?;
                northstar_hall_art::inlay(pack, &mut room, inlays.get(name).context(name)?)
                    .context(name)?;
                check_room(pack, &room, slot, &roster).context(name)?;
                northstar_story_revision::publish(pack, room)?;
            }
            northstar_journey_revision::install_dialogue_section(pack, dialogue)
        },
    )
}
