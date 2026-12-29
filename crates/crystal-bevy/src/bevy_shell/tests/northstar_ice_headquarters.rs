//! Isolated Dispatch entry. Every floor and switch uses native input.
#[path = "northstar_ice_headquarters_current.rs"]
mod current;
#[path = "northstar_ice_headquarters_ports.rs"]
mod ports;
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::RuntimeBattleKind;
use serde_json::Value;

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::northstar_ice_lair::{choice, event, page, path, save, talk};
use super::winona::{at, finish, load, press, travel};

const KEY: &str = "EVENT_MN_ICE_HQ_CARD_RECEIVED";
const POWER: &str = "EVENT_MN_ICE_HOLDING_POWER_OFF";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";

#[test]
#[ignore = "two local native Records pad checkpoints, no full campaign"]
fn cinematic_ada_real_staff_pad_handoff_and_separate_records_pocket() -> anyhow::Result<()> {
    const ADA:&str="MN_ICE_HQ_ADA";
    const SEARCH:&str="EVENT_MN_N2_JO_SEARCH_STARTED";
    // The second case is a deliberately old/local checkpoint in a distinct
    // Transfer pocket: its actual E crossing may not magically hand the key
    // through the upper Records wall, even if a legacy bag lacks the key.
    for (start,landing,staff) in [((13,5),(20,5),true),((21,5),(20,19),false)] {
        let (root,r)=load();
        let shell=initialize_bevy_runtime_shell(root.clone(),r.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier:r.title_new_game_spawn_identifier()?,map_name:"MnIceTransfer".into(),
                tile_x:start.0,tile_y:start.1,
            },BevyShellConfig{smoke_player_name:Some("CHRIS".into()),..Default::default()})?;
        let mut c=VisibleShellController{shell};
        complete_visible_smoke_player_name_if_needed(&mut c.shell,Some("CHRIS"))?;
        let state=c.shell.shell.session_mut().state_mut();
        state.flags.set_event_flag(SEARCH,true)?;
        state.flags.set_event_flag("EVENT_MN_REED_JOINED_ICE",true)?;
        state.badges.johto[0]=true;state.badges.johto[1]=true;
        for flag in &crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..2] {state.flags.set_engine_flag(flag,true)?;}
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c,GameButton::Up,"MnIceRecords",landing);
        if !staff {
            c.wait_frames(180)?;
            assert!(!c.has_pending_script_work());
            assert!(!event(&c,KEY));
            assert!(path(&mut c,&r,(24,5)).is_none(),"Pad E's pocket cannot physically reach Ada");
            assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id(ADA)?,crystal_core::world::map::TilePosition::new(25,5));
            continue;
        }
        page(&mut c,"MnIceHQCardOfferText");
        assert!(!event(&c,KEY));
        assert_eq!(c.snapshot()?.visible_object_runtime_tiles[ADA],crystal_core::world::map::TilePosition::new(22,5));
        assert_eq!(c.snapshot()?.visible_object_facings[ADA],crystal_core::world::map::Direction::Left);
        if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
            let dir=std::path::PathBuf::from(folder);std::fs::create_dir_all(&dir)?;
            c.save(dir.join("17-ada-staff-key.crystalsave"))?;
            c=super::minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR","17-ada-staff-key")?;
        }
        page(&mut c,"MnIceHQCardGivenText");
        assert!(event(&c,KEY));
        super::winona::cinematic_read(&mut c,"MnIceHQCardGivenText",&["PAD H","RETURN shutter","OPERATIONS shutter",
            "CARGO feed is already off","southeast RELAY stairs","ELLIS","RAIL DISPATCH"]);
        assert!(event(&c,KEY));
        assert_eq!(c.shell.shell.session().state().bag.quantity(&r.data().items["CARD_KEY"]),1);
        assert_eq!(c.snapshot()?.visible_object_runtime_tiles[ADA],crystal_core::world::map::TilePosition::new(25,5));
        let c=save(&mut c,&root,&r,"ada-local-card-continue");
        assert!(event(&c,KEY));
        assert!(!event(&c,POWER));assert!(!event(&c,RESCUED));
    }
    Ok(())
}

#[test]
#[ignore = "isolated current Headquarters holding switch checkpoint, no campaign"]
fn cinematic_ice_holding_switch_names_actual_dispatch_return() -> anyhow::Result<()> {
    use crystal_core::world::map::TilePosition;
    let (root,r)=load();
    let maps=&r.data().maps;
    let warp=|map:&str,x,y,target:&str|maps[map].events.warps.iter().any(|w|
        (w.x,w.y)==(x,y)&&r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==target));
    // These are the compiled six-floor headquarters, not the retired direct
    // Cargo-to-Relay connection: every named segment is real and reversible.
    assert!(warp("MnIceCargoBasement",23,4,"MnIceOperations")&&warp("MnIceOperations",5,18,"MnIceCargoBasement"));
    assert!(warp("MnIceOperations",27,18,"MnIceRelayFloor")&&warp("MnIceRelayFloor",5,14,"MnIceOperations"));
    assert!(warp("MnIceRecords",27,8,"MnIceOperations")&&warp("MnIceOperations",5,4,"MnIceRecords"));
    assert!(warp("MnIceCargoBasement",5,18,"MnMinneapolisDispatchOffice")&&warp("MnMinneapolisDispatchOffice",5,4,"MnIceCargoBasement"));
    assert!(maps["MnMinneapolisDispatchOffice"].events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(12,6,"MnMPCellLatch")));
    assert!(maps["MnIceRelayFloor"].events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(20,2,"MnNICEHolding")));
    let mut c=super::interior_life::fixture(&root,&r,"MnIceRelayFloor",(20,3));
    let state=c.shell.shell.session_mut().state_mut();
    for flag in [KEY,"EVENT_MN_REED_JOINED_ICE","EVENT_MN_N2_JO_SEARCH_STARTED",
        "EVENT_MN_ICE_CARGO_FEED_OFF","EVENT_MN_REED_RELAY_DEFEATED"] {
        state.flags.set_event_flag(flag,true)?;
    }
    for i in 0..2 {state.badges.johto[i]=true;state.flags.set_engine_flag(crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[i],true)?;}
    mark_runtime_snapshot_dirty(&mut c.shell);c.wait_frames(48)?;
    assert_eq!(c.snapshot()?.overworld.tile,TilePosition::new(20,3));
    talk(&mut c,GameButton::Up);choice(&mut c,false);finish(&mut c);
    assert!(!event(&c,POWER)&&!event(&c,RESCUED));
    talk(&mut c,GameButton::Up);choice(&mut c,true);
    page(&mut c,"MnNICEHoldingDoneText");
    assert!(!event(&c,POWER),"the switch receipt follows the chosen action's text");
    super::winona::cinematic_read(&mut c,"MnNICEHoldingDoneText",&["RAIL DISPATCH","southwest stairs to OPERATIONS",
        "southwest CARGO stairs","loading stair","VOSS","east wall","west latch"]);
    assert!(event(&c,POWER)&&!event(&c,RESCUED)&&!event(&c,"EVENT_MN_ICE_ENFORCER_DEFEATED"));
    talk(&mut c,GameButton::Up);
    super::winona::cinematic_read(&mut c,"MnNICEHoldingAfterText",&["CELL LOCK OFF","Southwest stairs to OPERATIONS",
        "southwest CARGO stairs","RAIL DISPATCH","west side of the cell"]);
    assert!(event(&c,POWER)&&!event(&c,RESCUED)&&!event(&c,"EVENT_MN_ICE_ENFORCER_DEFEATED"));
    Ok(())
}

fn source() -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../planning/minnesota/lairs/ice-headquarters/network.json"),
        )
        .expect("authored floor graph"),
    )
    .expect("network JSON")
}

fn point(value: &Value) -> (i16, i16) {
    (
        value[0].as_i64().expect("x") as i16,
        value[1].as_i64().expect("y") as i16,
    )
}

fn encounter(c: &mut VisibleShellController, r: &crystal_runtime::CrystalRuntime) {
    for _ in 0..64 {
        let snapshot = c.snapshot().expect("native sight encounter");
        if let Some(battle) = snapshot.battle {
            let RuntimeBattleKind::Trainer { trainer_id, .. } = battle.kind else {
                panic!("unexpected wild battle")
            };
            assert!(
                trainer_id.starts_with("MN_ICE_HQ_")
                    || matches!(
                        trainer_id.as_str(),
                        "MN_ICE_RELAY_GUARD" | "MN_ICE_CARGO_GUARD"
                    )
            );
            assert!(super::rochester_earned::try_battle(
                c,
                r,
                &trainer_id,
                &format!("EVENT_{trainer_id}_DEFEATED")
            ));
            finish(c);
            return;
        }
        if !snapshot.ui.text_window_open && !c.has_pending_script_work() {
            return;
        }
        press(c, GameButton::A);
    }
    panic!("sight trainer did not release input");
}

fn walk(c: &mut VisibleShellController, r: &crystal_runtime::CrystalRuntime, to: (i16, i16)) {
    let name = c.snapshot().expect("walking start").overworld.map_name;
    for _ in 0..512 {
        let before = c.snapshot().expect("live tile").overworld.tile;
        if (before.x, before.y) == to {
            at(c, &name, to);
            return;
        }
        let button = *path(c, r, to)
            .unwrap_or_else(|| panic!("{name}: no live route to {to:?}"))
            .first()
            .expect("remaining step");
        for _ in 0..8 {
            press(c, button);
            encounter(c, r);
            if c.snapshot().expect("actual step").overworld.tile != before {
                break;
            }
        }
        assert_ne!(
            c.snapshot().expect("walked tile").overworld.tile,
            before,
            "blocked native step"
        );
        assert_eq!(
            c.snapshot().expect("same floor").overworld.map_name,
            name,
            "unplanned pad crossing"
        );
    }
    let last = c.snapshot().expect("last step").overworld.tile;
    panic!("bounded route on {name} stopped at {last:?} toward {to:?}");
}

fn cross(
    c: &mut VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
    n: &Value,
    id: &str,
    reverse: bool,
) {
    let link = n["links"]
        .as_array()
        .expect("links")
        .iter()
        .find(|v| v["id"] == id)
        .expect("paired link");
    let (from, to) = if reverse {
        (&link["b"], &link["a"])
    } else {
        (&link["a"], &link["b"])
    };
    assert_eq!(
        c.snapshot().expect("port floor").overworld.map_name,
        from["map"].as_str().expect("map")
    );
    let (x, y) = point(&from["active"]);
    walk(c, r, (x, y + 1));
    travel(
        c,
        GameButton::Up,
        to["map"].as_str().expect("destination"),
        point(&to["arrival"]),
    );
    encounter(c, r);
}

fn door(
    c: &mut VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
    n: &Value,
    id: &str,
    east: bool,
) {
    let d = n["doors"]
        .as_array()
        .expect("doors")
        .iter()
        .find(|v| v["id"] == id)
        .expect("door");
    let (x, y) = point(&d["metatile"]);
    let (tile, facing) = if id == "RETURN" {
        ((x * 2, y * 2 - 1), GameButton::Down)
    } else if east {
        ((x * 2 + 2, y * 2), GameButton::Left)
    } else {
        ((x * 2 - 1, y * 2), GameButton::Right)
    };
    walk(c, r, tile);
    talk(c, facing);
    finish(c);
    assert!(event(c, d["flag"].as_str().expect("door result")));
}

#[test]
#[ignore = "requires the cross-floor regional headquarters and isolated saves"]
fn ice_headquarters_cross_floor_card_eight_pads_six_doors_optional_rooms_and_rescue() {
    headquarters_course(None);
}

#[test]
#[ignore = "requires revised external pack, an isolated party and native headquarters battles"]
fn overhaul_tess_leaves_after_actual_rescue_and_stays_gone_after_continue() {
    let (_, runtime) = load();
    let tess = runtime.data().maps["MnIceTransfer"]
        .objects
        .iter()
        .find(|actor| actor.script == "MN_ICE_HQ_TESS")
        .expect("existing captive");
    assert_eq!(tess.event_flag, RESCUED);
    headquarters_course(None);
}

#[test]
#[ignore = "requires regional headquarters; intended-level full headquarters course"]
fn ice_headquarters_intended_level_three_starters_complete_the_gauntlet() {
    for starter in ["SLIPPERINA", "RIMEPELT", "PORTABEAU"] {
        headquarters_course(Some(starter));
    }
}

fn headquarters_course(starter: Option<&str>) {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: "MnMinneapolisDispatchOffice".into(),
            tile_x: 10,
            tile_y: 14,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("Dispatch entry fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    let state = c.shell.shell.session_mut().state_mut();
    let party = if let Some(starter) = starter {
        vec![
            (starter, 23),
            ("GILLPUP", 22),
            ("CINDORE", 22),
            ("NOTCHBILL", 22),
        ]
    } else {
        vec![
            ("BOREALYNX", 45),
            ("MUDMENDER", 43),
            ("GOOSNIDE", 42),
            ("PORTABEAU", 42),
        ]
    };
    for (species, level) in party {
        assert!(
            state.storage.party.add_pokemon(
                r.data()
                    .create_pokemon(species, level, Dv::from_non_hp(8, 9, 8, 9))
                    .expect("regional geometry partner")
            )
        );
    }
    state.sync_party_from_storage();
    assert!(
        state
            .bag
            .add_item(&r.data().items["SUPER_POTION"], 4)
            .expect("geometry supplies")
    );
    state.badges.johto = [true, true, false, false, false, false, false, false];
    for f in &crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..2] {
        state.flags.set_engine_flag(f, true).expect("prior badges");
    }
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(64).expect("settled fixture");
    let mut c = play_chapter(c, &root, &r, true, starter.is_some());
    if r.data().maps["MnIceTransfer"]
        .objects
        .iter()
        .any(|actor| actor.script == "MN_ICE_HQ_TESS" && actor.event_flag == RESCUED)
    {
        if starter.is_some() {
            // The optional Tess return can meet another guard. Recover at the
            // actual city clinic after the enforcer before entering again.
            let (outside, inside) = ports::city_port(&r, "MnMinneapolisDispatchOffice");
            walk(&mut c, &r, (10, 14));
            travel(&mut c, GameButton::Down, "MnMinneapolis", outside);
            super::minnesota_gyms::northstar_campaign_ice::care(&mut c, &r);
            super::authored_route_fixture::indoor_walk(&mut c, &r, outside);
            travel(
                &mut c,
                GameButton::Up,
                "MnMinneapolisDispatchOffice",
                inside,
            );
            c = save(&mut c, &root, &r, "hq-return-care-complete");
        }
        let n = source();
        walk(&mut c, &r, (5, 3));
        travel(&mut c, GameButton::Up, "MnIceCargoBasement", (4, 19));
        cross(&mut c, &r, &n, "cargo_stair", false);
        cross(&mut c, &r, &n, "G", false);
        walk(&mut c, &r, (24, 5));
        assert!(event(&c, RESCUED) && event(&c, "EVENT_MN_ICE_HQ_TESS_HELPED"));
        assert!(
            !c.snapshot()
                .expect("safe transfer room")
                .visible_objects
                .iter()
                .any(|actor| actor.object_identifier.as_deref() == Some("MN_ICE_HQ_TESS"))
        );
        walk(&mut c, &r, (25, 5));
        at(&mut c, "MnIceTransfer", (25, 5));
        walk(&mut c, &r, (24, 5));
        c = save(&mut c, &root, &r, "hq-tess-left-after-rescue");
        assert!(
            !c.snapshot()
                .expect("staff departure after Continue")
                .visible_objects
                .iter()
                .any(|actor| actor.object_identifier.as_deref() == Some("MN_ICE_HQ_TESS"))
        );
    }
}

pub(super) fn play_chapter(
    mut c: VisibleShellController,
    root: &crystal_assets::AssetRoot,
    r: &crystal_runtime::CrystalRuntime,
    with_cargo: bool,
    normal: bool,
) -> VisibleShellController {
    let n = source();
    // No state writes beyond setup. Intended-level variants use ordinary DVs,
    // four shop potions and the real optional nurse. Their complete office-to-
    // rescue route earns recruitment and cargo access; party/badges are setup.
    assert!(!event(&c, POWER) && !event(&c, RESCUED));
    assert!(
        normal || !event(&c, KEY),
        "fresh fixture starts before the card"
    );
    if with_cargo {
        if !event(&c, "EVENT_MN_REED_JOINED_ICE") {
            super::northstar_ice_lair::join(&mut c, r, root);
        }
        walk(&mut c, r, (5, 3));
        travel(&mut c, GameButton::Up, "MnIceCargoBasement", (4, 19));
        if !event(&c, "EVENT_MN_ICE_CARGO_FEED_OFF") {
            assert!(path(&mut c, r, (23, 4)).is_none());
            walk(&mut c, r, (23, 18));
            talk(&mut c, GameButton::Up);
            choice(&mut c, true);
            super::winona::cinematic_read(&mut c,"MnNICEBreakerDoneText",&["cargo belt stops","northeast stairs",
                "OPERATIONS","CARD KEY","southeast RELAY stairs"]);
        }
        assert!(event(&c, "EVENT_MN_ICE_CARGO_FEED_OFF"));
        cross(&mut c, r, &n, "cargo_stair", false);
    }
    if !event(&c, KEY) {
        walk(&mut c, r, (15, 14));
        talk(&mut c, GameButton::Right);
        page(&mut c, "MnIceHQDoorOPERATIONSLockedText");
        finish(&mut c);
    }
    assert!(path(&mut c, r, (26, 19)).is_none(), "relay side is sealed");
    // A patrol may be facing away when we arrive. Challenge the guard
    // directly if we weren't caught in the sight line.
    walk(&mut c, r, (11, 12));
    if !event(&c, "EVENT_MN_ICE_HQ_OPERATIONS_GUARD_DEFEATED") {
        walk(&mut c, r, (11, 14));
        if !event(&c, "EVENT_MN_ICE_HQ_OPERATIONS_GUARD_DEFEATED") {
            talk(&mut c, GameButton::Down);
            encounter(&mut c, r);
        }
    }
    assert!(event(&c, "EVENT_MN_ICE_HQ_OPERATIONS_GUARD_DEFEATED"));
    cross(&mut c, r, &n, "C", false);
    walk(&mut c, r, (25, 18));
    talk(&mut c, GameButton::Up);
    finish(&mut c);
    cross(&mut c, r, &n, "D", false);
    assert!(
        path(&mut c, r, (24, 5)).is_none(),
        "public stair hall cannot reach Ada's room"
    );
    cross(&mut c, r, &n, "records_stair", true);
    cross(&mut c, r, &n, "records_stair", false);
    cross(&mut c, r, &n, "workshop_stair", false);
    cross(&mut c, r, &n, "A", false);
    cross(&mut c, r, &n, "B", false);
    walk(&mut c, r, (24, 5));
    if !event(&c, KEY) {
        talk(&mut c, GameButton::Right);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, KEY));
        c = save(&mut c, root, r, "hq-card-declined");
        talk(&mut c, GameButton::Right);
        choice(&mut c, true);
        finish(&mut c);
    }
    assert!(event(&c, KEY));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["CARD_KEY"]),
        1
    );
    c = save(&mut c, root, r, "hq-card-held");
    talk(&mut c, GameButton::Right);
    page(&mut c, "MnIceHQCardAfterText");
    finish(&mut c);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["CARD_KEY"]),
        1
    );
    cross(&mut c, r, &n, "H", false);
    assert!(
        path(&mut c, r, (4, 19)).is_none(),
        "pad returns into a separate earlier-floor pocket"
    );
    door(&mut c, r, &n, "RETURN", false);
    c = save(&mut c, root, r, "hq-return-open");
    assert!(path(&mut c, r, (4, 19)).is_some());
    door(&mut c, r, &n, "OPERATIONS", false);
    cross(&mut c, r, &n, "records_stair", false);
    door(&mut c, r, &n, "REST", false);
    walk(&mut c, r, (24, 17));
    talk(&mut c, GameButton::Right);
    choice(&mut c, true);
    finish(&mut c);
    assert!(
        c.snapshot()
            .expect("native recovery")
            .party
            .slots
            .iter()
            .all(|s| s.pokemon.hp == s.pokemon.max_hp)
    );
    cross(&mut c, r, &n, "E", false);
    walk(&mut c, r, (24, 5));
    talk(&mut c, GameButton::Right);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_ICE_HQ_TESS_HELPED") && !event(&c, RESCUED));
    assert!(
        c.snapshot()
            .expect("Tess waits before the release")
            .visible_objects
            .iter()
            .any(|actor| actor.object_identifier.as_deref() == Some("MN_ICE_HQ_TESS"))
    );
    press(&mut c, GameButton::Right);
    at(&mut c, "MnIceTransfer", (24, 5));
    c = save(&mut c, root, r, "hq-tess-waiting-for-rescue");
    door(&mut c, r, &n, "CELLS", true);
    door(&mut c, r, &n, "ANNEX", false);
    cross(&mut c, r, &n, "F", false);
    walk(&mut c, r, (24, 7));
    let before = c
        .shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&r.data().items["SUPER_POTION"]);
    talk(&mut c, GameButton::Right);
    finish(&mut c);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["SUPER_POTION"]),
        before + 2
    );
    talk(&mut c, GameButton::Right);
    finish(&mut c);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["SUPER_POTION"]),
        before + 2
    );
    door(&mut c, r, &n, "WORKSHOP", true);
    cross(&mut c, r, &n, "F", true);
    cross(&mut c, r, &n, "G", true);
    c = save(&mut c, root, r, "hq-all-doors-and-eight-pads");
    for d in n["doors"].as_array().expect("six doors") {
        assert!(event(&c, d["flag"].as_str().expect("flag")));
    }
    if normal {
        // The optional nurse is now reachable through the opened floor graph.
        // Use that actual service before the rival as well as the final boss.
        recover_at_records(&mut c, r, &n);
    }
    cross(&mut c, r, &n, "relay_stair", false);
    walk(&mut c, r, (5, 10));
    walk(&mut c, r, (17, 10));
    walk(&mut c, r, (17, 15));
    walk(&mut c, r, (21, 15));
    walk(&mut c, r, (21, 5));
    talk(&mut c, GameButton::Up);
    assert!(super::rochester_earned::try_battle(
        &mut c,
        r,
        "MN_REED_RELAY",
        "EVENT_MN_REED_RELAY_DEFEATED"
    ));
    if c.snapshot()
        .expect("Reed aftermath")
        .ui
        .pending_yes_no
        .is_some()
    {
        page(&mut c, "MnBlueSlipAskText");
        choice(&mut c, false);
    }
    finish(&mut c);
    assert!(!event(&c, POWER));
    walk(&mut c, r, (20, 3));
    talk(&mut c, GameButton::Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, POWER));
    talk(&mut c, GameButton::Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, POWER) && !event(&c, RESCUED));
    c = save(&mut c, root, r, "hq-holding-power-off");
    finish_from_relay(c, root, r, &n, normal)
}

pub(super) fn resume_from_relay(
    c: VisibleShellController,
    root: &crystal_assets::AssetRoot,
    r: &crystal_runtime::CrystalRuntime,
) -> VisibleShellController {
    assert!(event(&c, KEY) && event(&c, POWER) && !event(&c, RESCUED));
    assert!(event(&c, "EVENT_MN_REED_RELAY_DEFEATED"));
    finish_from_relay(c, root, r, &source(), true)
}

fn finish_from_relay(
    mut c: VisibleShellController,
    root: &crystal_assets::AssetRoot,
    r: &crystal_runtime::CrystalRuntime,
    n: &Value,
    normal: bool,
) -> VisibleShellController {
    assert!(event(&c, POWER) && !event(&c, RESCUED));
    at(&mut c, "MnIceRelayFloor", (20, 3));
    cross(&mut c, r, n, "relay_stair", true);
    if normal {
        // Reed can exhaust a normal party. The unlocked nurse is a real return
        // destination before the enforcer, reached with ordinary walking.
        recover_at_records(&mut c, r, n);
    }
    cross(&mut c, r, n, "cargo_stair", true);
    walk(&mut c, r, (4, 18));
    travel(
        &mut c,
        GameButton::Right,
        "MnMinneapolisDispatchOffice",
        (5, 4),
    );
    if normal {
        // The added guards consume carried medicine. Restock through the city
        // shop with the money actually earned in this course before the boss.
        let (office_outside, office_inside) = ports::city_port(r, "MnMinneapolisDispatchOffice");
        let (mart_outside, mart_inside) = ports::city_port(r, "MnMinneapolisMart");
        walk(&mut c, r, (10, 14));
        travel(&mut c, GameButton::Down, "MnMinneapolis", office_outside);
        let item = &r.data().items["SUPER_POTION"];
        let state = c.shell.shell.session().state();
        let quantity = u32::from(5_u16.saturating_sub(state.bag.quantity(item)))
            .min(state.money / u32::from(item.price)) as u16;
        if quantity > 0 {
            super::authored_route_fixture::indoor_walk(&mut c, r, mart_outside);
            travel(&mut c, GameButton::Up, "MnMinneapolisMart", mart_inside);
            super::authored_route_fixture::indoor_walk(&mut c, r, (3, 3));
            talk(&mut c, GameButton::Left);
            super::rochester_earned::checkout(&mut c, r, "SUPER_POTION", quantity);
            super::authored_route_fixture::indoor_walk(&mut c, r, (6, 6));
            travel(&mut c, GameButton::Down, "MnMinneapolis", mart_outside);
        }
        super::authored_route_fixture::indoor_walk(&mut c, r, office_outside);
        travel(
            &mut c,
            GameButton::Up,
            "MnMinneapolisDispatchOffice",
            office_inside,
        );
    }
    walk(&mut c, r, (9, 9));
    talk(&mut c, GameButton::Left);
    assert!(super::rochester_earned::try_battle(
        &mut c,
        r,
        "MN_ICE_ENFORCER",
        "EVENT_MN_ICE_ENFORCER_DEFEATED"
    ));
    finish(&mut c);
    let warning=r.data().maps["MnMinneapolisDispatchOffice"].script_text_bodies["MnMPICEWonText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(warning.contains("ELLIS stays locked")&&warning.contains("east wall")
        &&warning.contains("told REED I'd let ELLIS out")&&warning.contains("false orders")
        &&warning.contains("warn the shore"),"Voss's actual battle result reveals his betrayal and points to the next genuine cell interaction");
    assert!(!event(&c,RESCUED),"enforcer's defeat never silently frees Ellis");
    walk(&mut c, r, (11, 6));
    talk(&mut c, GameButton::Right);
    choice(&mut c, true);
    if r.data().maps["MnMinneapolisDispatchOffice"]
        .scripts
        .contains_key("MnAssistCell")
    {
        page(&mut c, "MnAssistCellAskText");
        choice(&mut c, false);
    }
    finish(&mut c);
    assert!(event(&c, RESCUED));
    // Headwaters gives the sketch at the end of Ellis's walk. Earlier
    // editions leave it for the player to read at the desk.
    let hands_over_sketch = r.data().maps["MnMinneapolisDispatchOffice"].scripts["MnMPCellLatch"]
        .as_array()
        .expect("cell release")
        .iter()
        .any(|row| row["command"] == "setevent" && row["args"][0] == "EVENT_MN_DISPATCH_NOTE");
    assert_eq!(event(&c, "EVENT_MN_DISPATCH_NOTE"), hands_over_sketch);
    c = save(&mut c, root, r, "hq-ellis-released");
    c
}

fn recover_at_records(
    c: &mut VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
    n: &Value,
) {
    cross(c, r, n, "records_stair", false);
    walk(c, r, (24, 17));
    talk(c, GameButton::Right);
    choice(c, true);
    finish(c);
    assert!(
        c.snapshot()
            .expect("native nurse recovery")
            .party
            .slots
            .iter()
            .all(|slot| slot.pokemon.hp == slot.pokemon.max_hp)
    );
    cross(c, r, n, "records_stair", true);
}
