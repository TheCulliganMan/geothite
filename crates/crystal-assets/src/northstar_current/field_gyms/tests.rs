//! Inspect the published halls directly. No campaign or player save is needed.

use std::env;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use crystal_core::battle::start::TrainerBattleStartStatus;
use crystal_core::state::GameState;
use serde_json::Value;

use super::{ARCHIVE, EAST, FIRST, FOUND, MAGNET, Plans, SKATUFF, SOURCE, WEST, WORKSHOP};
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{MapModule, authored_town_geometry, read_verified_compiled_game_pack};

#[test]
fn the_call_can_be_solved_from_native_text_alone() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota");
    let plans: Plans = serde_json::from_slice(&fs::read(root.join(SOURCE))?)?;
    let labels = &plans.dialogue["MnBrainerdGym"];
    assert_eq!(labels["MnFloatEastText"][1][0], "TAP. TAP. DING!");
    assert!(labels["MnFloatWestText"].to_string().contains("backwards"));
    assert_eq!(
        plans.calls,
        ["TAP TAP DING", "DING TAP TAP", "TAP DING TAP"]
    );
    for room in ["MnStPaulGym", "MnBrainerdGym"] {
        for (label, pages) in plans.dialogue[room].as_object().context("hall text")? {
            let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
            authored_dialogue::compile(&pages).with_context(|| format!("{room}/{label}"))?;
        }
    }
    Ok(())
}

fn rows<'a>(room: &'a MapModule, label: &str) -> Result<&'a [Value]> {
    room.scripts[label]
        .as_array()
        .map(Vec::as_slice)
        .with_context(|| format!("{}/{label}", room.id))
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn both_capitol_orders_keep_the_badge_prize_and_saved_party() -> Result<()> {
    let mut pack = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Fieldwork pack")?,
    )?;
    pack.data.minnesota_trainer_scaling = true;
    let data = pack.data();
    let gym = &data.maps["MnStPaulGym"];
    for id in ["MN_GYM_4_TRAINER_1After", "MN_GYM_4_TRAINER_2After"] {
        assert_eq!(rows(gym, id)?[0], c("scall", &["MnStPaulGymRefreshGates"]));
    }
    assert!(rows(gym, "MnStPaulGymRefreshGates")?.ends_with(&[
        c("checkevent", &[ARCHIVE]),
        c("iftrue", &["MnCapitolCounted"]),
        c("checkevent", &[WORKSHOP]),
        c("iffalse", &["MnCapitolCounted"]),
        c("setevent", &[FIRST]),
        c("end", &[]),
    ]));
    let challenge = rows(gym, "MnStPaulGymLeader")?;
    assert_eq!(
        challenge[5..9],
        [
            c("checkevent", &["EVENT_MN_GYM_4_COURT_OPEN"]),
            c("iffalse", &["MnStPaulGymCourtRequirements"]),
            c("checkevent", &[FIRST]),
            c("iftrue", &["MnCapitolWorkshop"]),
        ]
    );
    let victory = rows(gym, "MnCapitolWon")?;
    assert_eq!(victory[0], c("setflag", &["ENGINE_FOGBADGE"]));
    assert_eq!(victory[1], c("setevent", &["EVENT_MN_GYM_4_DEFEATED"]));
    assert_eq!(
        victory.last(),
        Some(&c("sjump", &["MnStPaulGymLeaderReward"]))
    );
    let roster = RegionalRoster::current()?;
    for (source, id, first, kind) in [
        ("MnStPaulGymLeader", "MN_GYM_4", "PATCHEBEE", "BUG"),
        ("MnCapitolWorkshop", SKATUFF, "SKATUFF", "ICE"),
    ] {
        assert!(rows(gym, source)?.ends_with(&[
            c("startbattle", &[]),
            c("reloadmapafterbattle", &[]),
            c("sjump", &["MnCapitolWon"]),
        ]));
        let battle = gym
            .scripted_trainer_battles
            .iter()
            .find(|b| b.source_script == source)
            .context("vote battle")?;
        assert_eq!(battle.request.trainer_id, id);
        let trainer = data.trainers.get(id).context("Capitol team")?;
        assert_eq!(trainer.party[0].species, first);
        for level in [25, 30, 32, 45, 100] {
            let mut state = GameState::reset_wram_for_new_game();
            assert!(state.storage.party.add_pokemon(data.create_pokemon(
                "POUCHID",
                level,
                Default::default()
            )?));
            state.sync_party_from_storage();
            let TrainerBattleStartStatus::Started(start) =
                data.trainer_battle_start(&state, battle.request.clone())?
            else {
                anyhow::bail!("could not prepare {id} at level {level}");
            };
            assert_eq!(start.enemy_pokemon.species.type1, kind);
            assert_eq!(start.enemy_pokemon.species.type2, "STEEL");
            assert_eq!(start.enemy_party[2].level, level);
            assert!(
                start
                    .enemy_party
                    .iter()
                    .flat_map(|p| &p.moves)
                    .any(|m| m.name == "STEEL_WING")
            );
            for p in &start.enemy_party {
                assert_eq!(
                    roster.target(&pack, &p.species.id, Some(p.level))?,
                    p.species.id
                );
            }
            data.validate_saved_trainer_enemy_party_for_script(
                trainer,
                &start.enemy_party,
                &start.enemy_pokemon,
                &start.source_script,
            )?;
        }
    }
    assert!(
        gym.scripted_trainer_battles
            .iter()
            .any(|b| b.request.trainer_id == "MN_GYM_4_REMATCH")
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn either_bank_can_finish_the_optional_float_and_retry_a_full_pack() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Fieldwork pack")?,
    )?;
    let mut lake = pack.data.maps["MnBrainerdGym"].clone();
    // Apply both lit buoys and the open sandbar before checking the banks.
    for label in [
        "MnBrainerdGymSignal4At4Lit",
        "MnBrainerdGymSignal10At4Lit",
        "MnBrainerdGymPuzzlePassageOpen",
    ] {
        for op in lake.scripts[label].as_array().context("buoy lights")? {
            if op["command"] == "changeblock" {
                let arg = |i: usize| op["args"][i].as_str().context("block operand");
                let x = arg(0)?.parse::<usize>()? / 2;
                let y = arg(1)?.parse::<usize>()? / 2;
                lake.blocks[y * usize::from(lake.attributes.width) + x] = arg(2)?.parse()?;
            }
        }
    }
    let floor = authored_town_geometry::reachable(&pack, &lake, [8, 12], false)?;
    assert!(floor.contains(&[8, 3]), "the sandbar remains open");
    for (label, tile, bank, here, other) in [
        ("MnFloatWest", [5, 4], [4, 4], WEST, EAST),
        ("MnFloatEast", [10, 5], [11, 5], EAST, WEST),
    ] {
        assert!(floor.contains(&bank));
        assert_eq!(authored_town_geometry::kind(&pack, &lake, tile)?, "WATER");
        assert!(
            lake.events
                .bg_events
                .iter()
                .any(|e| e.script == label && [e.x, e.y] == tile)
        );
        let script = rows(&lake, label)?;
        assert!(script.starts_with(&[
            c("checkevent", &[MAGNET]),
            c("iftrue", &["MnFloatDone"]),
            c("checkevent", &[FOUND]),
            c("iftrue", &["MnFloatMagnet"]),
        ]));
        assert!(script.contains(&c("setevent", &[here])));
        assert!(script.contains(&c("checkevent", &[other])));
    }
    let menu = lake
        .script_vertical_menus
        .values()
        .find(|m| m.source_script == "MnFloatCall")
        .context("call menu")?;
    let call = rows(&lake, "MnFloatCall")?;
    for (i, option) in menu.options.iter().enumerate() {
        let branch = if option == "DING TAP TAP" {
            "MnFloatFound"
        } else {
            "MnFloatWrong"
        };
        assert!(call.contains(&c("ifequal", &[&(i + 1).to_string(), branch])));
    }
    assert_eq!(call.last(), Some(&c("sjump", &["MnFloatLeave"])));
    for label in [
        "MnFloatWrong",
        "MnFloatLeave",
        "MnFloatMagnetFull",
        "MnFloatDone",
    ] {
        assert!(rows(&lake, label)?.iter().all(|op| !matches!(
            op["command"].as_str(),
            Some("giveitem" | "setevent" | "clearevent")
        )));
    }
    assert!(
        rows(&lake, "MnFloatFound")?
            .ends_with(&[c("setevent", &[FOUND]), c("sjump", &["MnFloatMagnet"])])
    );
    assert!(rows(&lake, "MnFloatMagnet")?.starts_with(&[
        c("giveitem", &["MAGNET", "1"]),
        c("iffalse", &["MnFloatMagnetFull"]),
        c("setevent", &[MAGNET]),
    ]));
    Ok(())
}
