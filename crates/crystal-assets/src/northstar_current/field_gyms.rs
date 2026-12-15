//! The first vote sets Brannic's opening. Either shore can start the float puzzle.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::{choice, dialogue, places, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{
    CompiledGamePack, MapModule, authored_town_geometry, northstar_lair_authoring as native,
};

const SOURCE: &str = "revisions/fieldwork-v07/gyms.json";
const ARCHIVE: &str = "EVENT_MN_GYM_4_TRAINER_1_DEFEATED";
const WORKSHOP: &str = "EVENT_MN_GYM_4_TRAINER_2_DEFEATED";
const FIRST: &str = "EVENT_MN_GYM_4_WORKSHOP_FIRST";
const SKATUFF: &str = "MN_GYM_4_WORKSHOP";
const WEST: &str = "EVENT_MN_GYM_6_WEST_CALL";
const EAST: &str = "EVENT_MN_GYM_6_EAST_CALL";
const FOUND: &str = "EVENT_MN_GYM_6_FLOAT_FOUND";
const MAGNET: &str = "EVENT_MN_GYM_6_MAGNET";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plans {
    dialogue: Value,
    calls: [String; 3],
}

pub(super) fn install(pack: &mut CompiledGamePack, root: &Path) -> Result<()> {
    let plans: Plans = serde_json::from_slice(&fs::read(root.join(SOURCE))?)?;
    for event in [FIRST, WEST, EAST, FOUND, MAGNET] {
        native::flag(pack, event)?;
    }
    workshop_team(pack)?;
    let capitol = pack.data.maps.get_mut("MnStPaulGym").context("Capitol")?;
    dialogue(capitol, &plans.dialogue)?;
    first_vote(capitol)?;

    let item = pack.data.items.get("MAGNET").context("buoy prize")?;
    ensure!(item.held_effect == "HELD_ELECTRIC_BOOST" && item.parameter > 0);
    let lake = pack.data.maps.get("MnBrainerdGym").context("sandbar")?;
    let approach = authored_town_geometry::reachable(pack, lake, [8, 12], false)?;
    for tile in [[4, 4], [11, 5]] {
        ensure!(approach.contains(&tile), "cannot reach buoy from {tile:?}");
    }
    for tile in [[5, 4], [4, 5], [10, 5], [11, 4]] {
        ensure!(authored_town_geometry::kind(pack, lake, tile)? == "WATER");
    }
    let lake = pack.data.maps.get_mut("MnBrainerdGym").context("sandbar")?;
    dialogue(lake, &plans.dialogue)?;
    float_puzzle(lake, &plans.calls)
}

// A distinct trainer identity lets an in-progress battle load with exactly
// the same order. The original team remains authoritative for levels and AI.
fn workshop_team(pack: &mut CompiledGamePack) -> Result<()> {
    let mut team = pack
        .data
        .trainers
        .get("MN_GYM_4")
        .context("Brannic")?
        .clone();
    let roster = RegionalRoster::current()?;
    ensure!(
        team.trainer_class == "MN_LEADER_BRANNIC"
            && team.party.iter().map(|p| p.species.as_str()).eq([
                "PATCHEBEE",
                "SKATUFF",
                "TROLLURE"
            ])
            && team.party[0].moves.iter().any(|m| m.name == "FURY_CUTTER")
            && team.party[1].moves.iter().any(|m| m.name == "ICE_SHARD"),
        "Brannic's opening tactics changed"
    );
    for p in &team.party {
        ensure!(roster.target(pack, &p.species, Some(p.level))? == p.species);
    }
    let constants = &mut pack.data.story_event_script_constants.global;
    let next = pack
        .data
        .trainers
        .trainers
        .values()
        .filter(|t| t.trainer_class == team.trainer_class)
        .filter_map(|t| constants.get(&t.trainer_id))
        .max()
        .and_then(|n| n.checked_add(1))
        .context("Brannic trainer number")?;
    ensure!(next <= 255 && constants.insert(SKATUFF.into(), next).is_none());
    team.trainer_id = SKATUFF.into();
    team.party.swap(0, 1);
    pack.data.trainers.insert(team)?;
    Ok(())
}

fn first_vote(room: &mut MapModule) -> Result<()> {
    // This callback already runs on entry and after either real victory.
    // Two old wins carry no order information, so retain the original lead.
    let refresh = script(room, "MnStPaulGymRefreshGates")?;
    ensure!(refresh.pop() == Some(c("end", &[])));
    refresh.extend([
        c("checkevent", &[ARCHIVE]),
        c("iftrue", &["MnCapitolCounted"]),
        c("checkevent", &[WORKSHOP]),
        c("iffalse", &["MnCapitolCounted"]),
        c("setevent", &[FIRST]),
        c("end", &[]),
    ]);
    put(room, "MnCapitolCounted", vec![c("end", &[])])?;

    // Keep the badge, vote checks and original loadtrainer/startbattle
    // offsets. Both matches resume the very same badge and TM program.
    let leader = script(room, "MnStPaulGymLeader")?;
    ensure!(
        leader.get(5..11)
            == Some(
                [
                    c("checkevent", &["EVENT_MN_GYM_4_COURT_OPEN"]),
                    c("iffalse", &["MnStPaulGymCourtRequirements"]),
                    c("opentext", &[]),
                    c("writetext", &["MnStPaulGymLeaderSeenText"]),
                    c("waitbutton", &[]),
                    c("closetext", &[]),
                ]
                .as_slice()
            )
            && leader.get(12..16)
                == Some(
                    [
                        c("loadtrainer", &["MN_LEADER_BRANNIC", "MN_GYM_4"]),
                        c("startbattle", &[]),
                        c("reloadmapafterbattle", &[]),
                        c("setflag", &["ENGINE_FOGBADGE"]),
                    ]
                    .as_slice()
                ),
        "changed Capitol challenge"
    );
    let victory = leader.split_off(15);
    let mut workshop = leader[7..].to_vec();
    workshop[1] = c("writetext", &["MnCapitolWorkshopText"]);
    workshop[5] = c("loadtrainer", &["MN_LEADER_BRANNIC", SKATUFF]);
    let mut archive = leader[8..11].to_vec();
    archive.push(c("end", &[]));
    leader.splice(
        7..11,
        [
            c("checkevent", &[FIRST]),
            c("iftrue", &["MnCapitolWorkshop"]),
            c("opentext", &[]),
            c("scall", &["MnCapitolArchive"]),
        ],
    );
    for rows in [leader, &mut workshop] {
        rows.push(c("sjump", &["MnCapitolWon"]));
    }
    put(room, "MnCapitolWorkshop", workshop)?;
    put(room, "MnCapitolArchive", archive)?;
    put(room, "MnCapitolWon", victory)
}

fn float_puzzle(room: &mut MapModule, calls: &[String; 3]) -> Result<()> {
    // Cover both water faces of each buoy. Neither the entrance placards
    // nor the sandbar's collision or victory flags are part of this puzzle.
    for (label, tiles, here, other) in [
        ("MnFloatWest", [[5, 4], [4, 5]], WEST, EAST),
        ("MnFloatEast", [[10, 5], [11, 4]], EAST, WEST),
    ] {
        for tile in tiles {
            ensure!(room.events.bg_events.iter().all(|e| [e.x, e.y] != tile));
            native::read(room, tile, label);
        }
        put(
            room,
            label,
            vec![
                c("checkevent", &[MAGNET]),
                c("iftrue", &["MnFloatDone"]),
                c("checkevent", &[FOUND]),
                c("iftrue", &["MnFloatMagnet"]),
                c("checkevent", &["EVENT_MN_GYM_6_TRAINER_1_DEFEATED"]),
                c("iffalse", &["MnFloatDark"]),
                c("checkevent", &["EVENT_MN_GYM_6_TRAINER_2_DEFEATED"]),
                c("iffalse", &["MnFloatDark"]),
                c("setevent", &[here]),
                c("opentext", &[]),
                c("writetext", &[&format!("{label}Text")]),
                c("waitbutton", &[]),
                c("checkevent", &[other]),
                c("iftrue", &["MnFloatCall"]),
                c("sjump", &["MnFloatLeave"]),
            ],
        )?;
    }
    for label in ["MnFloatDark", "MnFloatDone"] {
        put(room, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    choice(
        room,
        "MnFloatCall",
        "MnFloatCallText",
        &[
            (&calls[0], "MnFloatWrong"),
            (&calls[1], "MnFloatFound"),
            (&calls[2], "MnFloatWrong"),
        ],
        "MnFloatLeave",
    )?;
    put(
        room,
        "MnFloatWrong",
        vec![
            c("writetext", &["MnFloatWrongText"]),
            c("waitbutton", &[]),
            c("sjump", &["MnFloatLeave"]),
        ],
    )?;
    put(
        room,
        "MnFloatLeave",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    put(
        room,
        "MnFloatFound",
        vec![
            c("writetext", &["MnFloatFoundText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[FOUND]),
            c("sjump", &["MnFloatMagnet"]),
        ],
    )?;
    // Ring the same notes the printed clue describes. The response is
    // untimed and can be solved from the text alone.
    for (label, sounds) in [
        ("MnFloatEast", ["SFX_STOMP", "SFX_STOMP", "SFX_GLASS_TING"]),
        ("MnFloatFound", ["SFX_GLASS_TING", "SFX_STOMP", "SFX_STOMP"]),
    ] {
        let rows = script(room, label)?;
        let index = rows
            .iter()
            .position(|row| row["command"] == "writetext")
            .context("buoy call")?;
        rows.splice(
            index..index,
            sounds
                .into_iter()
                .flat_map(|sound| [c("playsound", &[sound]), c("waitsfx", &[])]),
        );
    }
    places::gift(room, "MnFloatMagnet", "MAGNET", MAGNET)
}

#[cfg(test)]
mod tests;
