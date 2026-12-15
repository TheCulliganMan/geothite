//! Each check enters one map with a fresh, isolated state. Use the shipped
//! object and tile callbacks rather than inferring visibility from the script.

use std::env;

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::world::collision::{Terrain, describe_collision, sample_collision};
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::OverworldSession;

use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, GameDataSet};

mod movement;

const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

fn current() -> Result<CompiledGamePack> {
    crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_CURRENT_TARGET").context("Returning Current pack")?,
    )
}

fn enter(
    data: &GameDataSet,
    map: &str,
    [x, y]: [i16; 2],
    events: &[&str],
) -> Result<(GameState, OverworldSession)> {
    let mut state = GameState::reset_wram_for_new_game();
    for event in events {
        state.flags.set_event_flag(event, true)?;
    }
    let mut session = data.overworld_session(map, TilePosition::new(x, y), 0)?;
    session.begin_map_object_setup();
    data.commit_overworld_snapshot(&mut state, &session, SpawnMemoryUpdate::Preserve);
    data.apply_map_setup_callbacks(&mut state, &mut session, map, "MAPSETUP_WARP")?;
    session.finish_map_object_setup()?;
    Ok((state, session))
}

fn visible(session: &OverworldSession, actor: &str) -> Result<bool> {
    let object = session
        .objects
        .iter()
        .find(|o| o.object_identifier.as_deref() == Some(actor))
        .with_context(|| format!("missing actor {actor}"))?;
    Ok(session.is_object_visible(object))
}

fn terrain(session: &OverworldSession, tile: TilePosition) -> Result<Terrain> {
    let sample = sample_collision(&session.map, &session.tileset, tile)
        .with_context(|| format!("outside {} at {tile:?}", session.map.name))?;
    Ok(describe_collision(sample.permission).terrain)
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn restored_water_returns_on_arrival_menu_and_continue() -> Result<()> {
    let pack = current()?;
    let data = pack.data();
    for (map, entry, banks, gained) in [
        (
            "MnWinona",
            [25, 12],
            &[[13, 6], [13, 7], [13, 8], [13, 9]][..],
            3,
        ),
        ("MnDetroitLakes", [22, 23], &[[11, 12], [12, 12]], 1),
        (
            "MnBrainerd",
            [38, 14],
            &[[19, 5], [19, 6], [20, 5], [20, 6]],
            2,
        ),
        (
            "MnMilleLacs",
            [16, 16],
            &[[9, 8], [9, 9], [10, 8], [10, 9]],
            2,
        ),
    ] {
        let (_, low) = enter(data, map, entry, &[])?;
        for rising in [false, true] {
            let (mut state, mut session) =
                enter(data, map, entry, if rising { &[RESTORED] } else { &[] })?;
            for setup in ["MAPSETUP_WARP", "MAPSETUP_SUBMENU", "MAPSETUP_CONTINUE"] {
                if setup != "MAPSETUP_WARP" {
                    data.apply_map_setup_callbacks(&mut state, &mut session, map, setup)?;
                }
                assert_eq!(terrain(&session, session.player.tile)?, Terrain::Land);
                let mut opened = 0;
                for &[x, y] in banks {
                    for (u, v) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let tile = TilePosition::new(2 * x + u, 2 * y + v);
                        let before = terrain(&low, tile)?;
                        assert_ne!(before, Terrain::Land, "{map} {tile:?}");
                        opened += usize::from(before == Terrain::Wall);
                        let expected = if rising { Terrain::Water } else { before };
                        assert_eq!(terrain(&session, tile)?, expected, "{map} {setup} {tile:?}");
                    }
                }
                assert_eq!(opened, 4 * gained, "unexpected low-water line on {map}");
                assert_eq!(state.flags.is_event_flag_set(RESTORED)?, rising);
                if map == "MnBrainerd" {
                    assert_eq!(visible(&session, "MN_PIER_TAPDUCK")?, rising, "{setup}");
                    assert_eq!(terrain(&session, TilePosition::new(43, 19))?, Terrain::Wall);
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn josie_stays_for_repeat_dialogue_until_the_next_arrival() -> Result<()> {
    let pack = current()?;
    let data = pack.data();
    let mut previous = Vec::new();
    for (map, stop, actor, scene, event, entry) in [
        (
            "MnR01C00R00",
            "Trail",
            "TRAIL",
            "MnJosieTrailPlan",
            "MET",
            [60, 24],
        ),
        (
            "MnR01Farmhouse",
            "Nelson",
            "NELSON",
            "MN_FRIEND_NELSON",
            "FARM_VISIT",
            [8, 5],
        ),
        (
            "MnR01C00R00",
            "Bluff",
            "BLUFF",
            "MnJosieFarmVictory",
            "BLUFF_WON",
            [29, 14],
        ),
        (
            "MnR02C00R00",
            "Prairie",
            "PRAIRIE",
            "MnJosiePrairieVictory",
            "PRAIRIE_WON",
            [33, 25],
        ),
        (
            "MnBrainerd",
            "Lake",
            "LAKE",
            "MnJosieLakeVictory",
            "LAKE_WON",
            [46, 23],
        ),
        (
            "MnDuluth",
            "Harbor",
            "HARBOR",
            "MnJosieHarborVictory",
            "HARBOR_WON",
            [47, 61],
        ),
        (
            "MnEly",
            "League",
            "LEAGUE",
            "MnJosieLeagueVictory",
            "LEAGUE_WON",
            [24, 17],
        ),
    ] {
        let actor = format!("MN_FRIEND_{actor}");
        let flag = format!("EVENT_MN_JOSIE_{event}");
        let next = format!("MnJosieNext{stop}");
        let before: Vec<_> = previous.iter().map(String::as_str).collect();
        let (mut state, mut session) = enter(data, map, entry, &before)?;
        assert!(visible(&session, &actor)?, "{stop} on arrival");
        let room = &data.maps[map];
        let script = room.scripts[scene].as_array().context("Josie's scene")?;
        let index = script
            .iter()
            .position(|op| op == &c("setevent", &[&flag]))
            .context("visit flag")?;
        assert!(!script.contains(&c("disappear", &[&actor])));
        data.apply_script_flag_mutation_in_session(&mut state, &mut session, map, scene, index)?;
        assert!(state.flags.is_event_flag_set(&flag)?);
        let greeting = room.scripts[&actor]
            .as_array()
            .context("Josie's greeting")?;
        assert!(greeting.starts_with(&[c("checkevent", &[&flag]), c("iftrue", &[&next])]));
        let label = format!("{next}Text");
        assert_eq!(room.scripts[&next][0], c("jumptextfaceplayer", &[&label]));
        assert!(room.script_text_bodies.contains_key(&label));
        for setup in ["MAPSETUP_SUBMENU", "MAPSETUP_CONTINUE"] {
            data.apply_map_setup_callbacks(&mut state, &mut session, map, setup)?;
            assert!(visible(&session, &actor)?, "{stop} at {setup}");
        }
        data.apply_map_setup_callbacks(&mut state, &mut session, map, "MAPSETUP_WARP")?;
        assert!(!visible(&session, &actor)?, "{stop} after leaving");
        previous.push(flag);
    }
    Ok(())
}
