//! Declared Minnesota party/prior access, followed exclusively by native input.
use super::super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::super::northstar_ice_lair::{event, page};
use super::super::rochester_earned::try_league_battle;
use super::super::winona::{at, continued, load};
use super::ely_league::{
    accept_first_match, enter_lobby, registrar, restore_partner_with, run, until_map,
};
use super::north_shore_story::choice;
use super::{finish, interact, press, walk_to};
use crystal_core::input::GameButton;
use crystal_core::models::{Dv, LearnedMove};
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
const ACTIVE: &str = "EVENT_MN_LEAGUE_RUN_ACTIVE";
const CHAMPION: &str = "EVENT_MN_LEAGUE_CHAMPION";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const CLINIC: &str = "MnElyPokecenter1F";

fn setup(
    map: &str,
    tile: [u16; 2],
    champion: bool,
    completed: u8,
) -> (
    crystal_assets::AssetRoot,
    crystal_runtime::CrystalRuntime,
    VisibleShellController,
) {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: map.into(),
            tile_x: i16::try_from(tile[0]).expect("fixture x fits native coordinates"),
            tile_y: i16::try_from(tile[1]).expect("fixture y fits native coordinates"),
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("declared League scene fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto = [true; 8];
    for flag in &BADGE_ENGINE_FLAGS[..8] {
        state
            .flags
            .set_engine_flag(flag, true)
            .expect("prior badge");
    }
    state
        .flags
        .set_event_flag(RESTORED, true)
        .expect("prior restoration");
    state
        .flags
        .set_event_flag(CHAMPION, champion)
        .expect("prior championship");
    if map.starts_with("MnLeague") {
        state
            .flags
            .set_event_flag(ACTIVE, true)
            .expect("declared registered run");
        state
            .script_runtime
            .memory
            .insert("wMnLeagueRun".into(), completed.to_string());
    }
    for species in [
        "BOREALYNX",
        "VOYAGEAR",
        "FORTIGARD",
        "FLOURGEIST",
        "GOUGECREST",
        "BEETYNAMO",
    ] {
        let mut p = r
            .data()
            .create_pokemon(species, 100, Dv::default())
            .expect("active Minnesota review partner");
        let legal = [
            "FLAMETHROWER",
            "ICE_BEAM",
            "THUNDERBOLT",
            "EARTHQUAKE",
            "SURF",
            "PSYCHIC_M",
            "SHADOW_BALL",
            "HEADBUTT",
            "IRON_TAIL",
        ]
        .into_iter()
        .filter(|m| p.species.tmhm_learnset.iter().any(|v| v == m))
        .take(4)
        .collect::<Vec<_>>();
        if !legal.is_empty() {
            p.moves = legal
                .into_iter()
                .map(|m| LearnedMove {
                    name: m.into(),
                    current_pp: r.data().moves[m].pp,
                    pp_ups: 0,
                })
                .collect();
        }
        assert!(state.storage.party.add_pokemon(p));
    }
    state.sync_party_from_storage();
    for item in ["FULL_RESTORE", "REVIVE"] {
        state
            .bag
            .add_item(&r.data().items[item], 99)
            .expect("declared carried medicine");
    }
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(64).expect("presentation");
    // No direct state, position, result or RNG changes below the setup boundary.
    (root, r, c)
}

#[test]
#[ignore = "requires written League pack; declared prior access and strong native party"]
fn league_finale_five_native_wins_hall_of_fame_and_rematch_continue() {
    let (root, r, mut c) = setup("MnEly", [24, 1], false, 0);
    // Six level-100 Minnesota partners and medicine are declared review inputs.
    // This proves native dialogue/progression, not earned campaign balance.
    enter_lobby(&mut c, &r);
    registrar(&mut c, &r);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, ACTIVE) && run(&c) == 0);
    registrar(&mut c, &r);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, "MnLeagueRoom1", (4, 16));
    assert!(event(&c, ACTIVE));
    c = continued(c, &root, &r, "league-written-registered");
    for index in 1..=5 {
        let map = if index == 5 {
            "MnLeagueChampion".into()
        } else {
            format!("MnLeagueRoom{index}")
        };
        assert_eq!(
            c.snapshot()
                .expect("sequential League room")
                .overworld
                .map_name,
            map
        );
        assert_eq!(run(&c), index - 1);
        for slot in 0..c.snapshot().expect("party").party.slots.len() {
            if c.snapshot().expect("party").party.slots[slot].pokemon.hp == 0 {
                restore_partner_with(&mut c, &r, "REVIVE", slot);
            }
            restore_partner_with(&mut c, &r, "FULL_RESTORE", slot);
        }
        walk_to(&mut c, &r, (4, 4));
        if index < 5 {
            press(&mut c, GameButton::Up);
            let here = c.snapshot().expect("closed exit").overworld.tile;
            press(&mut c, GameButton::Up);
            assert_eq!(
                c.snapshot()
                    .expect("exit blocks skipping battle")
                    .overworld
                    .tile,
                here
            );
        }
        walk_to(&mut c, &r, (5, 8));
        c = continued(c, &root, &r, &format!("league-written-before-{index}"));
        interact(&mut c, &r, (5, 7));
        page(&mut c, &format!("{map}BeforeText"));
        let id = accept_first_match(&mut c, &r, index);
        assert!(try_league_battle(&mut c, &r, id, index));
        finish(&mut c);
        assert_eq!(run(&c), index, "only actual win advances the run");
        assert!(!event(&c, CHAMPION), "Hall of Fame recording is separate");
        let money = c.shell.shell.session().state().money;
        interact(&mut c, &r, (5, 7));
        finish(&mut c);
        assert_eq!(
            c.shell.shell.session().state().money,
            money,
            "repeat cannot award battle money"
        );
        c = continued(c, &root, &r, &format!("league-written-win-{index}"));
        walk_to(&mut c, &r, if index == 5 { (4, 2) } else { (4, 3) });
        let next = if index == 5 {
            "MnLeagueHallOfFame".into()
        } else if index == 4 {
            "MnLeagueChampion".into()
        } else {
            format!("MnLeagueRoom{}", index + 1)
        };
        until_map(&mut c, GameButton::Up, &next);
    }
    assert_eq!(run(&c), 5);
    let path = std::env::var_os("CRYSTAL_ELY_HOF_SAVE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("ely-hof-{}.crystalsave", std::process::id()))
        });
    c.shell.quick_save_path = Some(path.clone());
    let team = c.shell.shell.session().state().storage.party.clone();
    interact(&mut c, &r, (5, 5));
    for _ in 0..128 {
        if c.shell.credits_screen.is_some() {
            break;
        }
        press(&mut c, GameButton::A);
    }
    assert!(
        c.shell
            .credits_screen
            .as_ref()
            .is_some_and(|s| s.hall_of_fame.is_some())
    );
    assert!(event(&c, CHAMPION) && !event(&c, ACTIVE) && run(&c) == 0);
    assert_eq!(c.shell.shell.session().state().hall_of_fame.count, 1);
    assert!(
        path.is_file(),
        "native ceremony autosaves the winning party"
    );
    for _ in 0..2048 {
        if c.shell.credits_screen.is_none() {
            break;
        }
        c.wait_frames(64)
            .expect("native ceremony and credits clock");
        press(&mut c, GameButton::A);
    }
    assert!(c.shell.credits_screen.is_none(), "credits return to title");
    let mut c = VisibleShellController::load_save(root.clone(), r.clone(), path, None)
        .expect("postgame Continue");
    at(&mut c, CLINIC, (3, 5));
    let state = c.shell.shell.session().state();
    assert!(event(&c, CHAMPION) && event(&c, RESTORED) && !event(&c, ACTIVE));
    assert_eq!(state.storage.party, team);
    assert_eq!(state.hall_of_fame.count, 1);
    assert!(state.hall_of_fame.spawn_after_champion.is_none());
    walk_to(&mut c, &r, (3, 6));
    until_map(&mut c, GameButton::Down, "MnEly");
    enter_lobby(&mut c, &r);
    registrar(&mut c, &r);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, "MnLeagueRoom1", (4, 16));
    assert!(
        event(&c, ACTIVE) && event(&c, CHAMPION) && run(&c) == 0,
        "rematch registration preserves past championship"
    );
    walk_to(&mut c, &r, (5, 16));
    until_map(&mut c, GameButton::Down, "MnLeagueLobby");
    assert!(
        !event(&c, ACTIVE) && run(&c) == 0,
        "leaving ends the rematch run"
    );
}

#[test]
#[ignore = "requires written League pack; declared prior title/run for rematch scenes"]
fn league_finale_all_five_rematch_intros_require_recorded_championship() {
    for (index, map) in [
        "MnLeagueRoom1",
        "MnLeagueRoom2",
        "MnLeagueRoom3",
        "MnLeagueRoom4",
        "MnLeagueChampion",
    ]
    .into_iter()
    .enumerate()
    {
        for champion in [false, true] {
            let axis = if index < 2 { 11 } else { 13 };
            let y = if index == 4 { 8 } else { 7 };
            let (_, _, mut c) = setup(map, [axis, y + 2], champion, index as u8);
            straight_up_step(&mut c, map, axis as i16, (y + 1) as i16);
            page(
                &mut c,
                &format!("{map}{}Text", if champion { "Rematch" } else { "Before" }),
            );
            assert_eq!(run(&c), index as u8, "reading an intro cannot award a win");
            assert!(c.snapshot().expect("intro").battle.is_none());
        }
    }
}

/// Small, isolated 2602 regression: no escort, no lateral detour, no early exit.
#[test]
#[ignore = "requires the written League pack; isolated first challenge and save"]
fn centered_league_walk_up_challenge_opens_north_gate() {
    const ROOM: &str = "MnLeagueRoom1";
    let (root, r, mut c) = setup(ROOM, [11, 16], false, 0);
    // A separate fixture starts at the northern gate to prove it is closed.
    let (_, _, mut blocked) = setup(ROOM, [11, 4], false, 0);
    for _ in 0..4 { press(&mut blocked, GameButton::Up); }
    let before = blocked.snapshot().expect("blocked gate").overworld.tile;
    press(&mut blocked, GameButton::Up);
    assert_eq!(blocked.snapshot().expect("closed gate").overworld.tile, before);
    assert_eq!(run(&blocked), 0);
    assert_eq!(blocked.snapshot().expect("still inside").overworld.map_name, ROOM);

    at(&mut c, ROOM, (11, 16));
    c = continued(c, &root, &r, "centered-league-arrival");
    for y in (8..16).rev() {
        straight_up_step(&mut c, ROOM, 11, y);
    }
    page(&mut c, "MnLeagueRoom1BeforeText");
    assert_eq!(run(&c), 0);
    let id = accept_first_match(&mut c, &r, 1);
    assert!(try_league_battle(&mut c, &r, id, 1));
    finish(&mut c);
    assert_eq!(run(&c), 1);
    c = continued(c, &root, &r, "centered-league-first-win");
    walk_to(&mut c, &r, (11, 3));
    until_map(&mut c, GameButton::Up, "MnLeagueRoom2");
    assert_eq!(run(&c), 1);
}

fn straight_up_step(c: &mut VisibleShellController, map: &str, x: i16, y: i16) {
    // The actual classic input may first turn the character. Never issue a
    // sideways direction to reach the challenge.
    for _ in 0..6 {
        press(c, GameButton::Up);
        let s=c.snapshot().expect("northward step");
        assert_eq!(s.overworld.map_name,map);
        assert_eq!(s.overworld.tile.x,x);
        if s.overworld.tile.y==y { break; }
        assert_eq!(s.overworld.tile.y,y+1);
    }
    at(c,map,(x,y));
}


#[test]
#[ignore = "local native Champion art and retained gate/approach proof"]
fn champion_ceremonial_court_native_review() -> anyhow::Result<()> {
    const MAP: &str = "MnLeagueChampion";
    let (root, r, mut c) = setup(MAP, [13, 22], false, 4);
    let out = std::path::PathBuf::from(std::env::var("NORTHSTAR_CHAMPION_REVIEW_DIR")?);
    crate::bevy_shell::tests::overworld_explorer::review_views(
        &root, &r, &out, &["room-mnleaguechampion", "room-mnleaguehalloffame"],
    )?;
    let room = &r.data().maps[MAP];
    assert_eq!((room.attributes.width, room.attributes.height), (13, 12));
    // Recessed lamps occupy only the six genuine original blocked wall
    // bays, never the central approach, former columns or live gate.
    for y in [4,10,16] {for x in [1,22] {for yy in y..y+2 {for xx in x..x+3 {
        assert_eq!(room.blocks[yy/2*13+xx/2],0);
        assert_ne!(super::super::interior_life::collision(&r,room,(xx as i16,yy as i16)),Some("FLOOR"));
    }}}}
    // No isolated columns remain at the six old metatile addresses.
    for y in [2, 5, 8] {
        for x in [3, 9] {
            assert_eq!(room.blocks[y * 13 + x], 16);
        }
    }
    let (_, _, mut blocked) = setup(MAP, [13, 2], false, 4);
    for _ in 0..4 {
        press(&mut blocked, GameButton::Up);
    }
    let blocked_at = blocked.snapshot()?.overworld;
    assert_eq!(blocked_at.map_name, MAP);
    assert_eq!(blocked_at.tile.y, 2);
    assert_eq!(run(&blocked), 4);

    for y in (9..22).rev() {
        for _ in 0..6 {
            press(&mut c, GameButton::Up);
            let s = c.snapshot()?;
            assert_eq!(s.overworld.map_name, MAP);
            assert_eq!(s.overworld.tile.x, 13);
            if s.overworld.tile.y == y { break; }
            assert_eq!(s.overworld.tile.y, y+1);
        }
        at(&mut c, MAP, (13, y));
    }
    page(&mut c, "MnLeagueChampionBeforeText");
    assert_eq!(run(&c), 4);
    let id = accept_first_match(&mut c, &r, 5);
    assert!(try_league_battle(&mut c, &r, id, 5));
    finish(&mut c);
    assert_eq!(run(&c), 5);
    assert!(!event(&c, CHAMPION));
    c = continued(c, &root, &r, "champion-court-win");
    walk_to(&mut c, &r, (13, 2));
    until_map(&mut c, GameButton::Up, "MnLeagueHallOfFame");

    let (_, _, mut rematch) = setup(MAP, [13, 10], true, 4);
    for _ in 0..6 {
        press(&mut rematch, GameButton::Up);
        if rematch.snapshot()?.overworld.tile.y == 9 { break; }
    }
    at(&mut rematch, MAP, (13, 9));
    page(&mut rematch, "MnLeagueChampionRematchText");
    assert_eq!(run(&rematch), 4);
    Ok(())
}

/// Scoped review of Champion staging through the actual 160├ù144 play camera.
/// No real user saves, no campaign travel and no current release build.
#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK and NORTHSTAR_CHAMPION_CAMERA_DIR"]
fn champion_ceremonial_court_player_camera() -> anyhow::Result<()> {
    use bevy::prelude::{Assets, Image, Mut, PostUpdate};
    use crystal_core::systems::time::GameDate;
    use crystal_core::world::map::Direction;
    use std::path::PathBuf;
    use crate::bevy_shell::{
        BevyRuntimeShell, NativeRtcSource, RenderedViewport, RuntimeRtcSample,
        minnesota_field_ink,
    };
    use crate::bevy_shell::tests::{
        menu_render_test_app, pokemon_overworld_context_canvas_scaled,
    };

    const MAP: &str = "MnLeagueChampion";
    let out = PathBuf::from(std::env::var("NORTHSTAR_CHAMPION_CAMERA_DIR")?);
    std::fs::create_dir_all(&out)?;
    for (label, at_tile, trigger) in [
        ("arrival", [13, 22], false),
        ("approach", [13, 10], false),
        ("challenge", [13, 10], true),
    ] {
        for (period, hour) in [("day", 12), ("night", 22)] {
            let (_, _, mut c) = setup(MAP, at_tile, false, 4);
            c.shell.shell.session_mut().overworld_mut().set_player_facing(Direction::Up);
            if trigger {
                for _ in 0..6 {
                    press(&mut c, GameButton::Up);
                    if c.snapshot()?.overworld.tile.y == 9 { break; }
                }
                at(&mut c, MAP, (13, 9));
                page(&mut c, "MnLeagueChampionBeforeText");
            }
            let expected = c.snapshot()?.overworld.tile;
            let date = GameDate::new(2000, 1, 1);
            c.shell.shell.update_clock_from_datetime(date, hour, 0, 0)?;
            mark_runtime_snapshot_dirty(&mut c.shell);
            let mut app = menu_render_test_app(c.shell);
            app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
                date, hour, minute: 0, second: 0,
            }));
            app.add_systems(PostUpdate, minnesota_field_ink::animate);
            app.update();
            app.update();
            let world = app.world_mut();
            let shell = world.resource::<BevyRuntimeShell>();
            assert_eq!(shell.last_error, None, "{label}-{period}");
            assert_eq!(world.resource::<RenderedViewport>().map_name.as_deref(), Some(MAP));
            assert_eq!(shell.shell.snapshot()?.overworld.tile, expected);
            assert_eq!(shell.shell.session().state().time.registers.hours, hour);
            let frame = world.resource_scope(|world, images: Mut<Assets<Image>>| {
                pokemon_overworld_context_canvas_scaled(world, &images, 1)
            });
            assert_eq!(frame.dimensions(), (640, 576));
            frame.save(out.join(format!("{label}-{period}-4x.png")))?;
            image::imageops::resize(&frame, 160, 144, image::imageops::FilterType::Nearest)
                .save(out.join(format!("{label}-{period}-1x.png")))?;
        }
    }
    Ok(())
}

#[test]
fn champion_first_victory_yields_native_center_lane_to_hall() -> anyhow::Result<()> {
    const MAP: &str = "MnLeagueChampion";
    const CASEY: &str = "MNLEAGUECHAMPION_NPC1";
    let (root, r, mut c) = setup(MAP,[13,10],false,4);
    straight_up_step(&mut c, MAP,13,9);
    page(&mut c,"MnLeagueChampionBeforeText");
    let id=accept_first_match(&mut c,&r,5);
    assert!(try_league_battle(&mut c,&r,id,5));
    finish(&mut c);
    at(&mut c,MAP,(13,9));
    assert!(event(&c,ACTIVE));
    assert_eq!(run(&c),5);
    assert!(!event(&c,CHAMPION),"only the Hall records the title");
    let pose=crystal_core::world::map::TilePosition::new(15,7);
    assert_eq!(c.snapshot()?.visible_object_runtime_tiles[CASEY],pose);
    if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
        let dir=std::path::PathBuf::from(folder);std::fs::create_dir_all(&dir)?;
        c.save(dir.join("21-casey-yields-hall.crystalsave"))?;
        c=super::super::minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR","21-casey-yields-hall")?;
    }
    // Save/Continue preserves the live actor roster; a new room entry uses the
    // original authored actor source, not a permanently rewritten event tile.
    c=continued(c,&root,&r,"champion-yield-local-win");
    assert_eq!(c.snapshot()?.visible_object_runtime_tiles[CASEY],pose);
    for y in (2..9).rev() {
        straight_up_step(&mut c,MAP,13,y);
    }
    until_map(&mut c,GameButton::Up,"MnLeagueHallOfFame");
    assert_eq!(run(&c),5);
    assert!(!event(&c,CHAMPION));
    let (_,_,mut rematch)=setup(MAP,[13,10],true,4);
    assert_eq!(rematch.snapshot()?.visible_object_runtime_tiles[CASEY],crystal_core::world::map::TilePosition::new(13,8));
    straight_up_step(&mut rematch,MAP,13,9);
    page(&mut rematch,"MnLeagueChampionRematchText");
    assert_eq!(run(&rematch),4);
    Ok(())
}
