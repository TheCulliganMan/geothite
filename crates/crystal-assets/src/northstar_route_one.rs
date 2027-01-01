//! Short, optional practice battles on the road from Winona to Rochester.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::northstar_lair_authoring as native;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, LoadedCompiledGamePack, MapModule, northstar_cave_geometry};

#[path = "northstar_early_routes.rs"]
mod early_routes;
pub use early_routes::build_northstar_early_routes;

const ROUTE: &str = "MnR01C00R00";
const PRACTICE: &str =
    include_str!("../../../planning/minnesota/revisions/route-one-v01/practice.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Practice {
    number: u8,
    name: String,
    trainer_class: String,
    sprite: String,
    tile: [u16; 2],
    facing: String,
    party: Vec<(String, u8)>,
    seen: AuthoredDialoguePage,
    won: AuthoredDialoguePage,
    lost: AuthoredDialoguePage,
    after: AuthoredDialoguePage,
}

/// Build the standard and hosted Route 1 update from the matching Wilds pair.
///
/// # Errors
/// Rejects unknown parents, illegal teams, blocked approaches, incomplete
/// dialogue and mismatched hosted overlays.
pub fn build_northstar_route_one(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    crate::northstar_journey_revision::build_pair(
        standard,
        hosted,
        crate::northstar_harbor::WILDS,
        17,
        "northstar-route-one-v1",
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut map = pack.data.maps.get(ROUTE).context(ROUTE)?.clone();
    let roster = RegionalRoster::current()?;
    let trainers: [Practice; 12] = serde_json::from_str(PRACTICE)?;
    ensure!(map.trainer_scripts.len() == 3, "unexpected Route 1 roster");

    // Keep each original actor, conversation and victory flag. Josie now
    // brings only her duck, so a short practice fight cannot leave poison.
    for (id, species, level) in [
        ("MN_R01_T01", "NIBBIN", 2),
        ("MN_R01_T02", "TAPDUCK", 3),
        ("MN_R01_T03", "NIBBIN", 4),
    ] {
        let trainer = pack
            .data
            .trainers
            .trainers
            .get_mut(id)
            .context("local trainer")?;
        trainer.party.retain(|member| member.species == species);
        let [partner] = trainer.party.as_mut_slice() else {
            anyhow::bail!("unexpected practice partner for {id}");
        };
        ensure!(level < partner.level, "expected an easier match for {id}");
        partner.level = level;
    }
    for practice in trainers {
        ensure!(
            (4..=15).contains(&practice.number),
            "unexpected practice number"
        );
        add_trainer(pack, &mut map, 1, practice)?;
    }

    for actor in &mut map.objects {
        if actor.object_type != "OBJECTTYPE_TRAINER" {
            continue;
        }
        actor.radius = 1;
        let id = &actor.script;
        let trainer = pack.data.trainers.get(id).context("practice team")?;
        ensure!(
            (1..=2).contains(&trainer.party.len()),
            "practice team size: {id}"
        );
        for member in &trainer.party {
            ensure!((2..=4).contains(&member.level), "practice level: {id}");
            crate::minnesota_biome_ecology::validate_species(
                pack,
                &roster,
                &member.species,
                member.level,
            )?;
        }
        let trainer = pack
            .data
            .trainers
            .trainers
            .get_mut(id)
            .context("practice team")?;
        trainer.items.clear();
        for member in &mut trainer.party {
            member.item = None;
            // Only basic hits and harmless support. No poison, priority,
            // defense stacking or long sequences of accuracy drops.
            member.moves.retain(|m| {
                matches!(
                    m.name.as_str(),
                    "POUND" | "TACKLE" | "SCRATCH" | "GROWL" | "GROWTH" | "STRING_SHOT"
                )
            });
            ensure!(
                member
                    .moves
                    .iter()
                    .any(|m| matches!(m.name.as_str(), "POUND" | "TACKLE" | "SCRATCH")),
                "missing basic attack for {id}"
            );
        }
    }
    validate_road(pack, &map)?;
    crate::northstar_story_revision::publish(pack, map)
}

fn add_trainer(
    pack: &mut CompiledGamePack,
    map: &mut MapModule,
    route: u8,
    practice: Practice,
) -> Result<()> {
    let number = practice.number;
    let id = format!("MN_R{route:02}_T{number:02}");
    let flag = format!("EVENT_MN_R{route:02}_TRAINER_{number:02}");
    let at = practice.tile;
    ensure!(
        crate::authored_town_geometry::kind(pack, map, at)? == "FLOOR"
            && !map.events.warps.iter().any(|w| [w.x, w.y] == at)
            && !map.events.bg_events.iter().any(|e| [e.x, e.y] == at)
            && !map.events.coord_events.iter().any(|e| [e.x, e.y] == at),
        "unsafe practice tile for {id}"
    );
    let party: Vec<_> = practice
        .party
        .iter()
        .map(|(s, l)| (s.as_str(), *l))
        .collect();
    native::flag(pack, &flag)?;
    native::trainer(pack, &id, &practice.trainer_class, &practice.name, &party)?;
    native::actor(pack, map, &id, &practice.sprite, at)?;
    let actor = map.objects.last_mut().context("appended trainer")?;
    actor.object_type = "OBJECTTYPE_TRAINER".into();
    actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{}", practice.facing);
    actor.sightline_direction_override = Some(practice.facing);
    actor.sprite_has_facings = true;

    let seen = format!("{id}Seen");
    let won = format!("{id}Won");
    let lost = format!("{id}Lost");
    let after = format!("{id}After");
    let revisit = format!("{id}ReturnText");
    let battle = command(
        "trainer",
        &[
            &practice.trainer_class,
            &id,
            &flag,
            &seen,
            &won,
            &lost,
            &after,
        ],
    );
    let callback = json!([
        command("endifjustbattled", &[]),
        command("jumptextfaceplayer", &[&revisit]),
    ]);
    for (label, script) in [
        (id, json!([battle])),
        (after, callback),
        (seen, authored_dialogue::compile(&[practice.seen])?),
        (won, authored_dialogue::compile(&[practice.won])?),
        (lost, authored_dialogue::compile(&[practice.lost])?),
        (revisit, authored_dialogue::compile(&[practice.after])?),
    ] {
        ensure!(
            !pack.data.map_scripts.contains_key(&label)
                && map.scripts.insert(label.clone(), script).is_none(),
            "occupied Route {route} script {label}"
        );
    }
    Ok(())
}

fn validate_road(pack: &CompiledGamePack, map: &MapModule) -> Result<()> {
    let mut blocked: Vec<_> = map.events.warps.iter().map(|w| [w.x, w.y]).collect();
    blocked.extend(map.events.bg_events.iter().map(|e| [e.x, e.y]));
    let reachable =
        northstar_cave_geometry::resting_tiles_avoiding(pack, map, [63, 24], false, &blocked)?;
    for actor in &map.objects {
        if actor.object_type != "OBJECTTYPE_TRAINER" {
            continue;
        }
        let (x, y) = (actor.x, actor.y);
        let sight = match actor.sightline_direction_override.as_deref() {
            Some("UP") => [x, y - 1],
            Some("DOWN") => [x, y + 1],
            Some("LEFT") => [x - 1, y],
            Some("RIGHT") => [x + 1, y],
            _ => anyhow::bail!("missing facing for {}", actor.script),
        };
        ensure!(
            reachable.contains(&sight) && !blocked.contains(&sight),
            "invalid practice approach {sight:?}"
        );
        blocked.push(sight);
    }
    // Treat even the squares watched by undefeated trainers as impassable.
    let bypass =
        northstar_cave_geometry::resting_tiles_avoiding(pack, map, [63, 24], false, &blocked)?;
    for tile in [[0, 24], [49, 17], [18, 19], [36, 21], [25, 35], [29, 14]] {
        ensure!(bypass.contains(&tile), "Route 1 practice cuts off {tile:?}");
    }
    Ok(())
}

#[cfg(test)]
#[path = "northstar_route_one_tests.rs"]
mod tests;
