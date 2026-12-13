//! Short training battles along the roads to the first four gyms.

use anyhow::{Context, Result, ensure};

use super::{Practice, add_trainer};
use crate::northstar_cave_geometry::resting_tiles_avoiding;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, LoadedCompiledGamePack, MapModule};

const ROUTE_TWO: &str =
    include_str!("../../../planning/minnesota/revisions/early-routes-v01/route-2.json");
const ROUTE_THREE: &str =
    include_str!("../../../planning/minnesota/revisions/early-routes-v01/route-3.json");
const ROUTE_FOUR: &str =
    include_str!("../../../planning/minnesota/revisions/early-routes-v01/route-4.json");

type Tile = [u16; 2];

/// Build a paired revision of the Route 1 campaign with two required fights
/// per road, optional practice, and the existing trainers' victory flags.
///
/// # Errors
/// Rejects unrelated inputs, illegal parties, blocked paths, skippable
/// required battles, and differences between standard and hosted content.
pub fn build_northstar_early_routes(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    crate::northstar_journey_revision::build_pair(
        standard,
        hosted,
        crate::northstar_friend::ROUTE_ONE,
        18,
        "northstar-early-routes-v1",
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    // Give Art's second partner to an optional trainer. Route 1 keeps all
    // twenty opponents and the same XP without requiring a two-part battle.
    let teams = &mut pack.data.trainers.trainers;
    let nibbin = teams
        .get_mut("MN_R01_T15")
        .and_then(|t| t.party.pop())
        .context("Art's second partner")?;
    ensure!(nibbin.species == "NIBBIN", "unexpected Route 1 team");
    teams
        .get_mut("MN_R01_T10")
        .context("Gus")?
        .party
        .push(nibbin);

    // Preserve the original opponents and their conversations on Routes 2–4.
    for (id, levels) in [
        ("MN_R02_T01", &[6, 6][..]),
        ("MN_R02_T02", &[7]),
        ("MN_R02_T03", &[6, 7]),
        ("MN_R03_T01", &[9, 9]),
        ("MN_R03_T02", &[11, 12]),
        ("MN_R03_T03", &[10, 11]),
        ("MN_R03_T04", &[10]),
        ("MN_R04_T01", &[13, 14]),
        ("MN_R04_T02", &[15, 16]),
    ] {
        let team = teams.get_mut(id).context("original route trainer")?;
        ensure!(team.party.len() == levels.len(), "unexpected team for {id}");
        for (member, &level) in team.party.iter_mut().zip(levels) {
            ensure!(level < member.level, "expected easier match for {id}");
            member.level = level;
        }
    }

    let roster = RegionalRoster::current()?;
    let second: [Practice; 12] = serde_json::from_str(ROUTE_TWO)?;
    let third: [Practice; 12] = serde_json::from_str(ROUTE_THREE)?;
    let fourth: [Practice; 12] = serde_json::from_str(ROUTE_FOUR)?;
    let mut third = third.into_iter();
    for (route, room, new, entry, exit, required) in [
        (
            1,
            "MnR01C00R00",
            vec![],
            [63, 24],
            [0, 24],
            &["MN_R01_T04", "MN_R01_T15"][..],
        ),
        (
            2,
            "MnR02C00R00",
            Vec::from(second),
            [59, 14],
            [0, 30],
            &["MN_R02_T11", "MN_R02_T15"],
        ),
        (
            3,
            "MnR03C00R01",
            third.by_ref().take(4).collect(),
            [18, 15],
            [36, 0],
            &["MN_R03_T07"],
        ),
        (
            3,
            "MnR03C00R00",
            third.collect(),
            [36, 47],
            [20, 0],
            &["MN_R03_T11"],
        ),
        (
            4,
            "MnR04C00R00",
            Vec::from(fourth),
            [0, 18],
            [55, 18],
            &["MN_R04_T09", "MN_R04_T13"],
        ),
    ] {
        let mut map = pack.data.maps.get(room).context(room)?.clone();
        for trainer in new {
            add_trainer(pack, &mut map, route, trainer)?;
        }
        for actor in &mut map.objects {
            if actor.object_type != "OBJECTTYPE_TRAINER" {
                continue;
            }
            let id = actor.script.as_str();
            if matches!(id, "MN_R01_T04" | "MN_R01_T15") {
                if id == "MN_R01_T15" {
                    [actor.x, actor.y] = [7, 25];
                }
                actor.spritemovedata = "SPRITEMOVEDATA_STANDING_UP".into();
                actor.sightline_direction_override = Some("UP".into());
            }
            // Runa watches both lanes of the southern pass on Route 3.
            actor.radius = if id == "MN_R03_T07" { 2 } else { 1 };
            practice_team(pack, &roster, id, required.contains(&id))?;
        }
        validate_path(pack, &map, entry, exit, required).context(room)?;
        crate::northstar_story_revision::publish(pack, map)?;
    }
    Ok(())
}

fn practice_team(
    pack: &mut CompiledGamePack,
    roster: &RegionalRoster,
    id: &str,
    required: bool,
) -> Result<()> {
    let mut party = pack
        .data
        .trainers
        .get(id)
        .context("practice team")?
        .party
        .clone();
    ensure!(
        (1..=2).contains(&party.len()) && (!required || party.len() == 1),
        "practice team size: {id}"
    );
    for member in &mut party {
        crate::minnesota_biome_ecology::validate_species(
            pack,
            roster,
            &member.species,
            member.level,
        )?;
        member.item = None;
        // Use the species' own starting moves, including basic attacks that
        // have already fallen off the four most recently learned moves.
        member.moves = pack
            .data
            .create_pokemon(&member.species, 1, member.dvs)?
            .moves;
        member.moves.retain(|m| {
            matches!(
                m.name.as_str(),
                "POUND"
                    | "TACKLE"
                    | "SCRATCH"
                    | "PECK"
                    | "GROWL"
                    | "GROWTH"
                    | "STRING_SHOT"
                    | "SWEET_SCENT"
            )
        });
        ensure!(
            member
                .moves
                .iter()
                .any(|m| matches!(m.name.as_str(), "POUND" | "TACKLE" | "SCRATCH" | "PECK")),
            "missing basic attack for {id}"
        );
    }
    let trainer = pack
        .data
        .trainers
        .trainers
        .get_mut(id)
        .context("practice team")?;
    trainer.party = party;
    trainer.items.clear();
    Ok(())
}

fn validate_path(
    pack: &CompiledGamePack,
    map: &MapModule,
    entry: Tile,
    exit: Tile,
    required: &[&str],
) -> Result<()> {
    let mut blocked: Vec<_> = map.events.warps.iter().map(|w| [w.x, w.y]).collect();
    blocked.extend(map.events.bg_events.iter().map(|e| [e.x, e.y]));
    let mut free = resting_tiles_avoiding(pack, map, entry, false, &blocked)?;
    let mut optional = blocked.clone();
    let mut mandatory = Vec::new();
    for actor in &map.objects {
        if actor.object_type != "OBJECTTYPE_TRAINER" {
            continue;
        }
        let id = actor.script.as_str();
        let mut line = Vec::new();
        for distance in 1..=actor.radius {
            let (x, y) = (actor.x, actor.y);
            let tile = match actor.sightline_direction_override.as_deref() {
                Some("UP") => [x, y - distance],
                Some("DOWN") => [x, y + distance],
                Some("LEFT") => [x - distance, y],
                Some("RIGHT") => [x + distance, y],
                _ => anyhow::bail!("missing facing for {id}"),
            };
            ensure!(
                free.remove(&tile),
                "blocked or shared sightline for {id} at {tile:?}"
            );
            line.push(tile);
        }
        if required.contains(&id) {
            mandatory.push((id, line));
        } else {
            optional.extend(line);
        }
    }
    ensure!(
        mandatory.len() == required.len(),
        "missing required trainer"
    );
    for (start, end) in [(entry, exit), (exit, entry)] {
        // A player can skip every optional battle at once in either direction.
        let short = resting_tiles_avoiding(pack, map, start, false, &optional)?;
        ensure!(
            short.contains(&end),
            "optional practice blocks {start:?} to {end:?}"
        );
        // Blocking just one required trainer's view must break the crossing.
        for (id, line) in &mandatory {
            let mut closed = blocked.clone();
            closed.extend_from_slice(line);
            let bypass = resting_tiles_avoiding(pack, map, start, false, &closed)?;
            ensure!(!bypass.contains(&end), "{id} can be skipped from {start:?}");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "northstar_early_routes_tests.rs"]
mod tests;
