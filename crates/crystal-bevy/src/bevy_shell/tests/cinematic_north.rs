//! Player-input chapter checkpoints against the fully materialized release pack.
//! Chapter fixtures grant only previously earned prerequisites; they do not grant
//! any scene result. The production scene scheduler, dialogue and crossings do.
use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController, arm_visible_current_scene_script,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::northstar_ice_lair::{event, page, walk};
use super::winona::{continue_in_place, finish, load, travel};
use crystal_assets::AssetRoot;
use crystal_core::{
    input::GameButton::{Down, Left, Right, Up},
    models::Dv,
};
use crystal_runtime::CrystalRuntime;

fn fixture(
    map: &str,
    tile: (i16, i16),
    events: &[&str],
    badge: Option<(usize, &str)>,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, runtime) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        runtime.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: runtime.title_new_game_spawn_identifier().expect("HOME"),
            map_name: map.into(),
            tile_x: tile.0,
            tile_y: tile.1,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("northern chapter setup");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS"))
        .expect("fixture name");
    let state = c.shell.shell.session_mut().state_mut();
    for flag in events {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("earned prerequisite");
    }
    if let Some((index, flag)) = badge {
        state.badges.johto[index] = true;
        state
            .flags
            .set_engine_flag(flag, true)
            .expect("earned badge");
    }
    let p = runtime
        .data()
        .create_pokemon("KINDLIT", 45, Dv::default())
        .expect("partner");
    assert!(state.storage.party.add_pokemon(p));
    state.sync_party_from_storage();
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    (root, runtime, c)
}
fn arrival(c: &mut VisibleShellController) {
    arm_visible_current_scene_script(&mut c.shell, "northern_story_entry").expect("native arrival");
    c.wait_frames(512).expect("actor approaches");
}
fn capture(c: &mut VisibleShellController, label: &str) {
    if let Some(folder) = std::env::var_os("CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR") {
        let folder = std::path::PathBuf::from(folder);
        std::fs::create_dir_all(&folder).expect("isolated visual receipts");
        c.save(folder.join(format!("cinematic-north-{label}.crystalsave")))
            .expect("actual native scene capture");
    }
}
const REQUEST: &str = "EVENT_MN_N2_ITASCA_REQUEST";
const WITNESS: &str = "EVENT_MN_N2_ITASCA_WITNESSED";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const METER: &str = "EVENT_MN_MINE_INSTRUMENT_RECOVERED";

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK; six-badge arrival checkpoint"]
fn northern_bemidji_request_points_to_actual_west_gate_and_waiting_keeper() {
    const LABEL: &str = "MnN2NorthMnBemidjiRequestText";
    let (_, r, mut c) = fixture("MnBemidji", (24, 45), &[], Some((5, "ENGINE_MINERALBADGE")));
    let maps = &r.data().maps;
    let city = &maps["MnBemidji"];
    assert!(city.attributes.connections.iter().any(|e| e.direction == "west" && e.target_map == "MnR14C01R00"));
    assert!(maps["MnR14C01R00"].attributes.connections.iter().any(|e| e.direction == "west" && e.target_map == "MnR14C00R00"));
    let has_warp = |map: &str, x, y, target: &str| {
        maps[map].events.warps.iter().any(|w| (w.x,w.y)==(x,y)
            && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==target))
    };
    for lane in 0..2 {
        assert!(has_warp("MnR14C00R00",4,42+lane,"MnItascaGatehouse"));
        assert!(has_warp("MnItascaGatehouse",0,4+lane,"MnLakeItasca"));
        assert!(has_warp("MnLakeItasca",43,24+lane,"MnItascaGatehouse"));
        assert!(has_warp("MnItascaGatehouse",9,4+lane,"MnR14C00R00"));
    }
    // This is the real mandatory arrival program, not a test-generated message.
    arrival(&mut c);
    let view=c.snapshot().expect("Mina's unavoidable arrival");
    assert_eq!(view.ui.text.as_ref().map(|t|t.label.as_str()),Some(LABEL));
    assert!(view.visible_object_runtime_tiles.contains_key("MnN2NorthMnBemidjiMina"));
    assert!(!event(&c,REQUEST));
    super::winona::cinematic_read(&mut c,LABEL,&["WEST road out of BEMIDJI","ROUTE 14 west",
        "ITASCA GATEHOUSE","meet you at the park gate","river log back to me"]);
    assert!(event(&c,REQUEST));
    assert!(!event(&c,WITNESS) && !event(&c,REPORT));
    assert!(!event(&c,"EVENT_MN_HEADWATERS_READING"));
    assert!(!c.shell.shell.session().state().badges.johto[6]);
    arrival(&mut c);
    assert!(!c.snapshot().expect("no repeat request").ui.text_window_open);
}

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK and isolated checkpoint folder"]
fn northern_itascawitness_both_gate_lanes_and_continue() {
    for tile in [(42, 24), (42, 25)] {
        let (root, runtime, mut c) = fixture(
            "MnItascaGatehouse",
            (2,tile.1-20),
            &[REQUEST],
            Some((5, "ENGINE_MINERALBADGE")),
        );
        travel(&mut c,Left,"MnLakeItasca",tile);
        page(&mut c, "MnN2NorthMnLakeItascaArrivalText");
        capture(&mut c, &format!("keeper-lane-{}", tile.1));
        let snapshot = c.snapshot().expect("keeper scene");
        let keeper=snapshot.visible_object_runtime_tiles["MN_ITASCA_OBSERVER"];
        assert!(keeper.x.abs_diff(tile.0)<=4 && keeper.y.abs_diff(tile.1)<=3,
            "the actual permanent observer must meet the player locally");
        assert!(!snapshot.visible_object_runtime_tiles.contains_key("MnN2NorthMnLakeItascaKeeper"),
            "no simultaneous clone of the keeper");
        if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
            let dir=std::path::PathBuf::from(folder);std::fs::create_dir_all(&dir).expect("proof folder");
            let name=format!("19-itasca-keeper-{}",tile.1);
            c.save(dir.join(format!("{name}.crystalsave"))).expect("exact keeper checkpoint");
            c=super::minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR",&name).expect("native 2D frame");
        }
        assert!(!event(&c, WITNESS));
        finish(&mut c);
        assert!(event(&c, WITNESS));
        assert!(event(&c, "EVENT_MN_HEADWATERS_READING"));
        assert!(!event(&c, REPORT));
        assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id("MN_ITASCA_OBSERVER").expect("real keeper returned"),
            crystal_core::world::map::TilePosition::new(15,33));
        assert_eq!(c.snapshot().expect("keeper returned").visible_object_facings["MN_ITASCA_OBSERVER"],crystal_core::world::map::Direction::Right);
        continue_in_place(&mut c, &root, &runtime, "itascawitness");
        arrival(&mut c);
        assert!(!c.snapshot().expect("repeat").ui.text_window_open);
        assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id("MN_ITASCA_OBSERVER").expect("Continue real keeper"),
            crystal_core::world::map::TilePosition::new(15,33));
    }
}
#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK"]
fn northern_grand_rapids_meter_is_read_on_real_depot_entry() {
    let (_, r, mut c) = fixture(
        "MnGrandRapids",
        (21, 24),
        &[METER, "EVENT_MN_DEPOT_FOREMAN_DEFEATED"],
        Some((6, "ENGINE_GLACIERBADGE")),
    );
    arrival(&mut c);
    page(&mut c, "MnN2NorthMnGrandRapidsArrivalText");
    capture(&mut c, "rapids-intercept");
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_DEPOT_CLEARED"));
    walk(&mut c, &r, (45, 24));
    travel(&mut c, Right, "MnGrandRapids", (46, 24));
    page(&mut c, "MnGrandRapidsEastCheckEvidenceText");
    assert!(!event(&c, "EVENT_MN_DEPOT_CLEARED"));
    finish(&mut c);
    super::winona::at(&mut c, "MnGrandRapids", (45, 24));
    walk(&mut c, &r, (21, 24));
    travel(&mut c, Up, "MnGrandRapidsSurveyDepot", (12, 19));
    page(&mut c, "MnN2NorthMnGrandRapidsSurveyDepotMeterEscortText");
    let world = c.shell.shell.session().overworld();
    let tech = world
        .objects
        .iter()
        .find(|o| o.script == "MN_DEPOT_RECIPIENT")
        .expect("real depot technician");
    assert!(world.is_object_visible(tech));
    assert_eq!(
        world.object_runtime_tile_by_id("MN_DEPOT_RECIPIENT").unwrap(),
        crystal_core::world::map::TilePosition::new(11, 17)
    );
    capture(&mut c, "meter-escort");
    assert!(!event(&c, "EVENT_MN_DEPOT_CLEARED"));
    page(&mut c, "MnN2NorthMnGrandRapidsSurveyDepotArrivalText");
    super::winona::at(&mut c, "MnGrandRapidsSurveyDepot", (12, 10));
    let world = c.shell.shell.session().overworld();
    let tech = world
        .objects
        .iter()
        .find(|o| o.script == "MN_DEPOT_RECIPIENT")
        .expect("real reading technician");
    assert!(world.is_object_visible(tech));
    assert_eq!(
        world.object_runtime_tile_by_id("MN_DEPOT_RECIPIENT").unwrap(),
        crystal_core::world::map::TilePosition::new(15, 7)
    );
    capture(&mut c, "meter-reading");
    assert!(!event(&c, "EVENT_MN_DEPOT_CLEARED"));
    assert!(!event(&c, "EVENT_MN_N2_DULUTH_WITNESS_CALL"));
    let duluth=&r.data().maps["MnDuluth"];
    assert!(duluth.attributes.connections.iter().any(|e|e.direction=="west" && e.target_map=="MnR10C01R00"));
    for (pos,target) in [((72,41),"MnDuluthHarborWorkshop"),((69,31),"MnDuluthPokecenter1F")] {
        assert!(duluth.events.warps.iter().any(|w|(w.x,w.y)==pos
            && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==target)));
    }
    super::winona::cinematic_read(&mut c,"MnN2NorthMnGrandRapidsSurveyDepotArrivalText",
        &["keep FINN's meter", "two pump starts", "before ICE began its survey",
            "WINONA and ROCHESTER fell that same minute", "freight invoice", "NORTH BELL",
            "ROUTE 10 east to DULUTH", "HARBOR WORKSHOP", "south of the main POKEMON CENTER",
            "pump numbers"]);
    assert!(event(&c, "EVENT_MN_DEPOT_CLEARED"));
    assert!(c.shell.shell.session().state().bag.key_items.get("FINN_METER").is_none());
    assert!(event(&c, "EVENT_MN_N2_DULUTH_WITNESS_CALL"));
    assert_eq!(
        c.shell
            .shell
            .session()
            .overworld()
            .object_runtime_tile_by_id("MN_DEPOT_RECIPIENT")
            .unwrap(),
        crystal_core::world::map::TilePosition::new(11, 9)
    );
    let (root, _) = load();
    continue_in_place(&mut c, &root, &r, "real-meter-return");
    assert!(event(&c, "EVENT_MN_DEPOT_CLEARED"));
    assert_eq!(
        c.shell
            .shell
            .session()
            .overworld()
            .object_runtime_tile_by_id("MN_DEPOT_RECIPIENT")
            .unwrap(),
        crystal_core::world::map::TilePosition::new(11, 9)
    );
    walk(&mut c, &r, (12, 18));
    travel(&mut c, Down, "MnGrandRapids", (21, 24));
    walk(&mut c, &r, (45, 24));
    travel(&mut c, Right, "MnR10C00R00", (0, 10));
    assert!(event(&c, "EVENT_MN_DEPOT_CLEARED"));
    let (_, _, mut old) = fixture("MnGrandRapids", (47, 24), &[], None);
    arrival(&mut old);
    travel(&mut old, Left, "MnGrandRapids", (45, 24));
    assert!(!event(&old, "EVENT_MN_DEPOT_CLEARED"));
}
/// The public Route 9 approach can be explored before the mine objective.
/// The real east road refusal must explain the missing meter (including after
/// shutdown), not send a player who lacks it to an unusable depot desk.
#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK; local road/quest checkpoints only"]
fn northern_rapids_east_guard_routes_missing_meter_back_to_actual_mine() {
    const MAP:&str="MnGrandRapids";
    const ROUTE:&str="MnR09C01R00";
    const STOPPED:&str="EVENT_MN_DRILL_STOPPED";
    const DEPOT:&str="EVENT_MN_DEPOT_CLEARED";
    const OFFICER:&str="MnN2NorthMnGrandRapidsEastOfficer";
    for stopped in [false,true] {
        let (label,words)=if stopped {
            ("MnGrandRapidsEastNeedFinnText",&["drill is quiet","Finn's meter is still missing",
                "WEST road onto ROUTE 9","Cross the railway","SURVEY MINE","north cliff",
                "TIMBER CREEK bridge","Go down to Finn","Ask him for his meter"][..])
        } else {
            ("MnGrandRapidsEastNeedMineText",&["We need Finn's meter","WEST road onto ROUTE 9",
                "Cross the railway","TIMBER CREEK bridge","SURVEY MINE","north cliff",
                "Nell is inside","Stop the drill","rescue Finn"][..])
        };
        for y in [24,25] {
            let mut earned=vec![REPORT,WITNESS,REQUEST,"EVENT_MN_HEADWATERS_READING",
                "EVENT_MN_GYM_7_DEFEATED","EVENT_MN_N2_RAIL_WARNING"];
            if stopped {
                earned.extend(["EVENT_MN_DEPOT_FOREMAN_DEFEATED","EVENT_MN_REED_MINE_DEFEATED",STOPPED]);
            }
            let (_,r,mut c)=fixture(ROUTE,(62,y),&earned,Some((6,"ENGINE_GLACIERBADGE")));
            let state=c.shell.shell.session_mut().state_mut();
            for (i,flag) in crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..6].iter().enumerate() {
                state.badges.johto[i]=true;
                state.flags.set_engine_flag(flag,true).expect("prior earned badge");
            }
            mark_runtime_snapshot_dirty(&mut c.shell);
            let maps=&r.data().maps;
            let has_connection=|map:&str,direction:&str,next:&str|maps[map].attributes.connections.iter()
                .any(|e|e.direction==direction&&e.target_map==next);
            assert!(has_connection(ROUTE,"east",MAP)&&has_connection(MAP,"west",ROUTE));
            assert!(has_connection(ROUTE,"west","MnR09C00R00"),"the return road reaches the actual mine section");
            let mine=&maps["MnR09C00R00"];
            for (x,y) in [(40,41),(40,42)] {
                assert!(mine.events.warps.iter().any(|w|(w.x,w.y)==(x,y)
                    && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m=="MnR09Cave1F")));
            }
            assert!(mine.events.bg_events.iter().any(|e|(e.x,e.y)==(20,44)&&e.script=="MN_R09_SIGN_02"));
            assert!(mine.events.bg_events.iter().any(|e|(e.x,e.y)==(38,42)&&e.script=="MN_R09_SIGN_03"));
            assert!(maps[MAP].events.coord_events.iter().any(|e|(e.x,e.y)==(46,y as u16)
                && e.script_name=="MnN2NorthMnGrandRapidsEastGate"));
            // Prove the ordinary, no-meter Route 9 crossing into town, not
            // a synthetic already-carried item or an injected east refusal.
            travel(&mut c,Right,MAP,(0,y));
            c.wait_frames(128).expect("ordinary town arrival");
            assert!(!c.snapshot().expect("no false meter scene").ui.text_window_open);
            assert!(!event(&c,"EVENT_MN_N2_RAPIDS_ARRIVAL")&&!event(&c,METER)&&!event(&c,DEPOT));
            walk(&mut c,&r,(45,y));
            let before=c.shell.shell.session().state().clone();
            travel(&mut c,Right,MAP,(46,y));
            super::winona::cinematic_read(&mut c,label,words);
            super::winona::at(&mut c,MAP,(45,y));
            let after=c.shell.shell.session().state();
            assert_eq!(after.flags,before.flags,"refusal cannot issue quest receipts");
            assert_eq!(after.badges,before.badges);
            assert_eq!(after.bag,before.bag);
            assert_eq!(event(&c,STOPPED),stopped);
            assert!(!event(&c,METER)&&!event(&c,DEPOT));
            if y==24 {
                // The real off-lane officer must agree with the road and
                // must not retreat the player on a simple conversation.
                super::northstar_drill_lair::actual_talk(&mut c,&r,OFFICER);
                let at=c.snapshot().expect("officer conversation").overworld.tile;
                super::winona::cinematic_read(&mut c,label,words);
                assert_eq!(c.snapshot().expect("no forced movement on talk").overworld.tile,at);
            }
            walk(&mut c,&r,(1,y));
            travel(&mut c,Left,ROUTE,(63,y));
            assert!(!event(&c,METER)&&!event(&c,DEPOT),"actual westward return remains open to the unfinished mine");
        }
    }
    // Earlier explorers receive the actual remaining permit prerequisite,
    // without adding a badge check or changing the existing road blockade.
    for (badge,earned,label,words) in [
        (None, &[][..], "MnGrandRapidsEastNeedLakeText", &["LAKE BADGE","BRAINERD","challenge SIVREN"][..]),
        (Some((5,"ENGINE_MINERALBADGE")), &[][..], "MnGrandRapidsEastNeedWitnessText", &["BEMIDJI","MINA","ITASCA keeper's log"][..]),
        (Some((5,"ENGINE_MINERALBADGE")), &[REPORT][..], "MnGrandRapidsEastNeedPineText", &["report is signed","PINE BADGE","BEMIDJI","Challenge ORLIS"][..]),
    ] {
        let (_,_,mut c)=fixture(MAP,(45,24),earned,badge);
        arrival(&mut c);
        let before=c.shell.shell.session().state().flags.clone();
        travel(&mut c,Right,MAP,(46,24));
        super::winona::cinematic_read(&mut c,label,words);
        super::winona::at(&mut c,MAP,(45,24));
        assert_eq!(c.shell.shell.session().state().flags,before);
        assert_eq!(event(&c,REPORT),earned.contains(&REPORT));
        assert!(!event(&c,METER)&&!event(&c,DEPOT));
    }
}

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK"]
fn northern_early_itascavisits_do_not_claim_the_keeper_testimony() {
    let (_, _, mut c) = fixture("MnLakeItasca", (42, 24), &[], None);
    arrival(&mut c);
    assert!(!c.snapshot().expect("early visit").ui.text_window_open);
    assert!(!event(&c, WITNESS));
    assert!(!event(&c, REPORT));
}

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK and isolated checkpoints"]
fn northern_signed_report_requires_public_witness_but_not_optional_notebook() {
    let earned = [
        "EVENT_MN_HEADWATERS_READING",
        WITNESS,
        REQUEST,
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_REED_STPAUL_DEFEATED",
        "EVENT_MN_DEEP_BORE_MANIFEST_READ",
        "EVENT_MN_REED_WORKER_RELEASED",
    ];
    let (root, r, mut c) = fixture(
        "MnBemidji",
        (0, 25),
        &earned,
        Some((5, "ENGINE_MINERALBADGE")),
    );
    arrival(&mut c);
    page(&mut c, "MnN2NorthMnBemidjiSignedText");
    capture(&mut c, "public-signature");
    assert!(!event(&c, REPORT));
    let comparison = r.data().maps["MnBemidji"].script_text_bodies["MnN2NorthMnBemidjiSignedText"]
        .commands.iter().filter_map(|row| row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in [
        "water fall before dawn",
        "pump at dawn",
        "began at noon",
        "same ink blot",
        "other statements before I sign",
        "ORLIS",
    ] {
        assert!(comparison.contains(phrase), "actual staged witness comparison: {comparison}");
    }
    page(&mut c, "MnN2NorthMnBemidjiOrlisPermitText");
    assert!(!event(&c, REPORT));
    let view = c.snapshot().expect("leader explains actual mine permit");
    for actor in ["MnN2NorthMnBemidjiMina", "MnN2NorthMnBemidjiActorOrlis"] {
        assert!(view.visible_object_runtime_tiles.contains_key(actor), "{actor} in the native scene");
    }
    capture(&mut c, "orlis-explains-mine-entry");
    finish(&mut c);
    assert!(event(&c, REPORT));
    assert!(!event(&c, "EVENT_MN_PRAIRIE_NOTEBOOK"));
    assert!(!c.shell.shell.session().state().badges.johto[6]);
    assert!(
        !c.snapshot()
            .expect("staged speakers dismissed")
            .visible_object_runtime_tiles
            .keys()
            .any(|id| id.starts_with("MnN2North") && (id.contains("Mina") || id.contains("Orlis")))
    );
    continue_in_place(&mut c, &root, &r, "signed-report-without-notebook");
    let (door, _) = super::native_city_ports::city_port(&r, "MnBemidji", "MnBemidjiPokecenter1F");
    walk(&mut c, &r, door);
    super::winona::enter_room(&mut c, Up, "MnBemidjiPokecenter1F");
    super::rochester_earned::heal_party(&mut c, &r);
    super::rochester_earned::leave_service_room(&mut c, &r, "MnBemidji");
    assert!(event(&c, REPORT));
    assert!(
        !c.snapshot()
            .expect("no actor leak into clinic or city")
            .visible_object_runtime_tiles
            .keys()
            .any(|id| id.starts_with("MnN2North") && (id.contains("Mina") || id.contains("Orlis")))
    );
    arrival(&mut c);
    assert!(!c.snapshot().expect("no repeat").ui.text_window_open);
}

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK; both physical Route 9 entrance lanes"]
fn northern_rail_keeper_points_to_real_timber_creek_survey_mine_before_tracks() {
    const RAIL:&str = "EVENT_MN_N2_RAIL_WARNING";
    const ROUTE:&str = "MnR09C00R01";
    const LABEL:&str = "MnN2NorthMnR09C00R01ArrivalText";
    for lane in 0..2 {
        let (_, r, mut c) = fixture(
            "MnBemidji", (43, 24 + lane), &[REPORT, "EVENT_MN_HEADWATERS_READING",
                "EVENT_MN_GYM_7_DEFEATED"], Some((6, "ENGINE_GLACIERBADGE")),
        );
        // The player earned the first seven badges and the signed report.
        // Do not set the railway warning, cave challenge, meter or rescue.
        let state=c.shell.shell.session_mut().state_mut();
        for (i, f) in crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..6].iter().enumerate() {
            state.badges.johto[i]=true;
            state.flags.set_engine_flag(f,true).expect("prior badge");
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        // Verify the actual authored landmarks and both ordinary gates, not
        // fabricated coordinates or directions from a planning-only note.
        let mine = &r.data().maps["MnR09C00R00"];
        for (x,y) in [(40,41),(40,42)] {
            assert!(mine.events.warps.iter().any(|w| (w.x,w.y)==(x,y)
                && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m| m=="MnR09Cave1F")));
        }
        assert!(mine.events.bg_events.iter().any(|e|(e.x,e.y)==(20,44)));
        assert!(mine.events.bg_events.iter().any(|e|(e.x,e.y)==(38,42)));
        assert!(r.data().maps["MnR09C01R00"].events.bg_events.iter().any(|e|(e.x,e.y)==(32,40)));
        assert!(!event(&c,RAIL));
        travel(&mut c,Right,ROUTE,(0,2+lane));
        // Only the ordinary eastward entrance was pressed. No A or optional
        // sign interaction may be needed to reach the scripted warning.
        c.wait_frames(512).expect("actual rail keeper arrives");
        let s=c.snapshot().expect("unavoidable route warning");
        assert_eq!(s.ui.text.as_ref().map(|t|t.label.as_str()),Some(LABEL));
        assert!(!event(&c,RAIL),"warning receipt follows the actual dialogue");
        assert!(s.visible_object_runtime_tiles.contains_key("MnN2NorthMnR09C00R01RailKeeper"));
        capture(&mut c,&format!("rail-keeper-mine-lane-{lane}"));
        super::winona::cinematic_read(&mut c,LABEL,&["west of the tracks","TIMBER CREEK bridge",
            "SURVEY MINE","north cliff","Nell is inside"]);
        assert!(event(&c,RAIL));
        for flag in ["EVENT_MN_N2_NELL_WARNING","EVENT_MN_DEPOT_FOREMAN_DEFEATED",
            "EVENT_MN_DRILL_STOPPED",METER,"EVENT_MN_DEPOT_CLEARED"] {
            assert!(!event(&c,flag),"warning must not grant {flag}");
        }
        assert_eq!(c.shell.shell.session().state().badges.johto,[true,true,true,true,true,true,true,false]);
        travel(&mut c,Left,"MnBemidji",(47,24+lane));
        travel(&mut c,Right,ROUTE,(0,2+lane));
        c.wait_frames(128).expect("ordinary revisit");
        let s=c.snapshot().expect("no duplicate warning");
        assert!(!s.ui.text_window_open && !s.visible_object_runtime_tiles.contains_key(
            "MnN2NorthMnR09C00R01RailKeeper"));
        assert!(event(&c,RAIL));
    }
}

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK and isolated checkpoints"]
fn northern_mine_foreman_defeat_retains_warning_but_not_rescue_or_meter() {
    let (root, r, mut c) = fixture(
        "MnR09Cave1F",
        (9, 4),
        &[REPORT],
        Some((6, "ENGINE_GLACIERBADGE")),
    );
    // Explicit losing fixture beside the actual foreman, avoiding an unrelated
    // wild encounter before the intended 1-HP defeat. Beyond setup, use native inputs.
    let state = c.shell.shell.session_mut().state_mut();
    let party = state
        .storage
        .party
        .pokemon
        .iter_mut()
        .flatten()
        .next()
        .expect("party");
    *party = r
        .data()
        .create_pokemon("KINDLIT", 1, Dv::default())
        .expect("weak partner");
    party.hp = 1;
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    arrival(&mut c);
    page(&mut c, "MnN2NorthMnR09Cave1FArrivalText");
    assert!(!event(&c,"EVENT_MN_N2_NELL_WARNING"));
    let warning = r.data().maps["MnR09Cave1F"].script_text_bodies["MnN2NorthMnR09Cave1FArrivalText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in ["crew is trapped below", "drill gauge spiked", "foreman won't stop the tests", "Beat the foreman",
        "stairs to the drill", "before another test", "bring FINN back alive"] {
        assert!(warning.contains(phrase), "actual Nell urgency at mine entry: {warning}");
    }
    capture(&mut c, "nell-warning");
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_NELL_WARNING"));
    super::northstar_drill_lair::actual_talk(&mut c, &r, "MN_R09_DEPOT_FOREMAN");
    assert!(!super::rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_LODE_FOREMAN",
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED"
    ));
    for flag in [
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
        "EVENT_MN_DRILL_STOPPED",
        METER,
        "EVENT_MN_DEPOT_CLEARED",
    ] {
        assert!(!event(&c, flag), "{flag} cannot be earned by defeat");
    }
    assert!(event(&c, "EVENT_MN_N2_NELL_WARNING"));
    continue_in_place(&mut c, &root, &r, "mine-defeat-no-false-receipt");
}

#[test]
#[ignore = "isolated St Cloud cinematic checkpoint from revised pack"]
fn northern_sera_points_to_wind_badge_before_brainerd_expedition() -> anyhow::Result<()> {
    const LABEL:&str="MnN2NorthMnStCloudArrivalText";
    let (_,r,mut c)=fixture("MnStCloud",(24,35),&["EVENT_MN_REED_STPAUL_DEFEATED"],None);
    let maps=&r.data().maps;
    let connects=|map:&str,dir:&str,target:&str|maps[map].attributes.connections.iter().any(|e|e.direction==dir&&e.target_map==target);
    assert!(connects("MnStPaul","west","MnR04C00R00"));
    assert!(connects("MnMinneapolis","north","MnR05C00R02"));
    assert!(connects("MnStCloud","north","MnR06C00R01")&&connects("MnR06C00R01","north","MnR06C00R00")&&connects("MnR06C00R00","north","MnBrainerd"));
    assert!(maps["MnStCloud"].events.warps.iter().any(|w|(w.x,w.y)==(8,27)
        && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m=="MnStCloudGym")));
    let source_text=|map:&str,label:&str|maps[map].scripts[label].as_array().unwrap().iter()
        .flat_map(|r|r["args"].as_array().into_iter().flatten()).filter_map(|a|a.as_str())
        .map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    let mina=source_text("MnStPaulUnionDepot","MnNSTPMinaQuestText");
    assert!(mina.contains("ROUTE 4 west through MINNEAPOLIS")&&mina.contains("ROUTE 5 north to ST CLOUD")
        && mina.contains("SERA will meet you on the road as you enter town")
        && mina.contains("STATION on the northeast side"));
    assert!(maps["MnStCloud"].events.warps.iter().any(|w|(w.x,w.y)==(37,5)
        && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m=="MnStCloudStation")));
    assert!(connects("MnStCloud","south","MnR05C00R00"));
    let words=["which shaft FINN is in","ICE is taking a drill north","Follow the missing water","needs someone with the WIND BADGE","If you haven't got it","SAVEN","southwest ST CLOUD GYM","HM FLY","ROUTE 6 north to BRAINERD"];
    let solo=source_text("MnStCloud","MnCharacterSeraNarrowWarning");
    for word in words {assert!(solo.contains(word),"narrow route lost required cue: {word}");}
    // The mandatory real arrival speaks before either receipt and supplies
    // the missing Wind Badge prerequisite without closing public roads.
    arrival(&mut c);
    let s=c.snapshot()?;
    assert_eq!(s.ui.text.as_ref().map(|t|t.label.as_str()),Some(LABEL));
    assert!(!event(&c,"EVENT_MN_REED_WORKER_RELEASED"));
    super::winona::cinematic_read(&mut c,LABEL,&words);
    assert!(event(&c,"EVENT_MN_REED_WORKER_RELEASED")&&event(&c,"EVENT_MN_SERA_RADIO_SENT"));
    assert!(!c.shell.shell.session().state().badges.johto[4]);
    assert!(!event(&c,"EVENT_MN_BRAINERD_REPORT")&&!event(&c,"EVENT_MN_N2_BRAINERD_CRISIS"));
    arrival(&mut c);
    assert!(!c.snapshot()?.ui.text_window_open,"no repeated required cue");
    Ok(())
}

#[test]
#[ignore = "requires materialized northern character scenes from revised pack"]
fn northern_character_replies_require_an_actual_local_visible_companion() {
    let (_, r) = load();
    for (map, body, support, reply) in [
        ("MnStCloud", "MnN2NorthMnStCloudArrivalBody", "MnN2NorthMnStCloudActorReed", "MnCharacterReedSeraReply"),
        ("MnBrainerd", "MnN2NorthMnBrainerdCrisisBody", "MnN2NorthMnBrainerdActorJosie", "MnCharacterJosieLakeReply"),
    ] {
        let scripts = &r.data().maps[map].scripts;
        let together = format!("{body}Together");
        let jump = |target: &str| serde_json::json!({"command":"sjump", "args":[target]});
        let appear = serde_json::json!({"command":"appear", "args":[support]});
        let speak = serde_json::json!({"command":"writetext", "args":[reply]});
        assert!(scripts[&together].as_array().unwrap().contains(&speak));
        assert!(!scripts[body].as_array().unwrap().contains(&speak));
        let mut paired = 0;
        for (stage, script) in scripts {
            let Some(rows) = script.as_array() else { continue };
            if rows.last() == Some(&jump(&together)) {
                assert!(rows.contains(&appear), "{stage} must actually show {support}");
                paired += 1;
            }
            if rows.last() == Some(&jump(body)) {
                assert!(!rows.contains(&appear), "{stage} should use the paired body");
            }
        }
        assert!(paired > 0, "{map} still has actual paired cinematics");
        // Both bodies retain the original ordered event receipt commands.
        let receipts = |name: &str| scripts[name].as_array().unwrap().iter()
            .filter(|row| row["command"] == "setevent")
            .cloned().collect::<Vec<_>>();
        assert_eq!(receipts(body), receipts(&together));
        assert!(!receipts(body).is_empty());
    }
}

#[test]
#[ignore = "targeted staged character checkpoint fixtures, not a full campaign"]
fn character_continuity_witnesses_speak_and_post_title_rematch_stays_optional() -> anyhow::Result<()>
{
    use super::northstar_ice_lair::{choice, talk};
    // These are explicitly seeded preceding badges, not earned fresh saves.
    // The two newly acted dialogue beats and their old receipts are real.
    let (root, r, mut c) = fixture(
        "MnStCloud",
        (24, 35),
        &["EVENT_MN_REED_STPAUL_DEFEATED"],
        None,
    );
    arrival(&mut c);
    page(&mut c, "MnN2NorthMnStCloudArrivalText");
    assert!(!event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
    page(&mut c, "MnCharacterReedSeraReply");
    assert!(!event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
    assert!(
        c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MnN2NorthMnStCloudActorReed")
    );
    c = super::minneapolis::capture(c, "NORTHSTAR_CHARACTER_ART", "character-01-reed-and-sera")?;
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
    assert!(event(&c, "EVENT_MN_SERA_RADIO_SENT"));
    continue_in_place(&mut c, &root, &r, "character-sera-scene");
    arrival(&mut c);
    assert!(!c.snapshot()?.ui.text_window_open);
    let (_, r, mut c) = fixture("MnBrainerd", (32, 47), &[], Some((4, "ENGINE_STORMBADGE")));
    arrival(&mut c);
    page(&mut c, "MnN2NorthMnBrainerdCrisisText");
    assert!(!event(&c, "EVENT_MN_N2_BRAINERD_CRISIS"));
    let testimony = r.data().maps["MnBrainerd"].script_text_bodies["MnN2NorthMnBrainerdCrisisText"]
        .commands.iter().filter_map(|row| row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in ["floated here last night", "fish are trapped", "planned maintenance", "logged the date for MINA", "SIVREN", "east pier", "HM SURF"] {
        assert!(testimony.contains(phrase), "actual staged ranger testimony: {testimony}");
    }
    assert!(!event(&c, "EVENT_MN_N2_BRAINERD_CRISIS"));
    page(&mut c, "MnCharacterJosieLakeReply");
    assert!(
        c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MnN2NorthMnBrainerdActorJosie")
    );
    c = super::minneapolis::capture(c, "NORTHSTAR_CHARACTER_ART", "character-02-josie-ranger")?;
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_BRAINERD_CRISIS"));
    assert!(event(&c, "EVENT_MN_BRAINERD_REPORT"));
    let (_, r, mut c) = fixture(
        "MnStCloud",
        (37, 6),
        &["EVENT_MN_SURVEY_RESTORED", "EVENT_MN_LEAGUE_CHAMPION"],
        None,
    );
    // Seed prior results outside the room, then enter through its ordinary
    // door so the actor-visibility callbacks see the Champion's actual flags.
    travel(&mut c, Up, "MnStCloudStation", (11, 17));
    walk(&mut c, &r, (15, 17));
    assert!(
        c.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MN_ARC_AFTERMATH_REED")
    );
    talk(&mut c, Up);
    page(&mut c, "MnRefineReedOfferText");
    c = super::minneapolis::capture(c, "NORTHSTAR_CHARACTER_ART", "character-03-reed-crew-bid")?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_REED_CHAMPION_DEFEATED"));
    // An older Champion rematch-complete fixture must get the new epilogue
    // without a forced battle or new flag. No battle result was injected into
    // the previous fixture; this is separate legacy compatibility proof.
    let (_, r, mut old) = fixture(
        "MnStCloud",
        (37, 6),
        &[
            "EVENT_MN_SURVEY_RESTORED",
            "EVENT_MN_LEAGUE_CHAMPION",
            "EVENT_MN_REED_CHAMPION_DEFEATED",
        ],
        None,
    );
    travel(&mut old, Up, "MnStCloudStation", (11, 17));
    walk(&mut old, &r, (15, 17));
    assert!(
        old.snapshot()?
            .visible_object_runtime_tiles
            .contains_key("MN_ARC_AFTERMATH_REED")
    );
    talk(&mut old, Up);
    page(&mut old, "MnRefineReedAfterText");
    old = super::minneapolis::capture(old, "NORTHSTAR_CHARACTER_ART", "character-04-reed-after")?;
    super::winona::cinematic_read(&mut old, "MnRefineReedAfterText", &[
        "cut the stop bell cord", "FINN was below", "HALE knows it", "still hires me",
        "You cost me the chief's pay", "I'll take the night shift"]);
    assert!(old.snapshot()?.battle.is_none());
    Ok(())
}

#[test]
#[ignore = "targeted native clinic arrival, no campaign playthrough"]
fn cinematic_ivy_ward_actual_loobit_and_report_before_tamarack() -> anyhow::Result<()> {
    const CLINIC: &str = "MnRochesterPokecenter1F";
    const IVY: &str = "MN_ROCHESTER_RECIPIENT";
    const BIRD: &str = "MN_ARC_GILLPUP";
    let (root, r, mut c) = fixture(
        "MnRochester", (15, 8),
        &["EVENT_MN_STARTER_RECEIVED", "EVENT_MN_R01_PARCEL_RECEIVED"], None,
    );
    super::winona::enter_room(&mut c, Up, CLINIC);
    page(&mut c, "MnRCDeliveryText");
    assert!(!event(&c, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"));
    page(&mut c, "MnN2SouthIvyReportText");
    let report = r.data().maps[CLINIC].script_text_bodies["MnN2SouthIvyReportText"]
        .commands.iter().filter_map(|row| row.args.first())
        .map(|line| line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(report.contains("found this LOOBIT"));
    assert!(report.contains("where the river used to be"));
    assert!(report.contains("Take my report to TAMARACK"));
    assert!(!report.contains("VAREL"));
    assert!(!report.contains("GILLPUP"), "the visible ward actor is the current Loobit");
    let live = c.snapshot()?;
    for (actor, expected) in [(IVY, (2, 5)), (BIRD, (1, 5))] {
        let tile = live.visible_object_runtime_tiles.get(actor).expect("real ward actor");
        assert_eq!((tile.x, tile.y), expected, "{actor} approached before the report");
    }
    assert_eq!(live.visible_object_facings[IVY], crystal_core::world::map::Direction::Left);
    assert_eq!(live.visible_object_facings[BIRD], crystal_core::world::map::Direction::Right);
    assert!(!event(&c, "EVENT_MN_N2_IVY_REPORT_SENT"));
    assert!(!event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
    c = super::minneapolis::capture(c, "NORTHSTAR_CHARACTER_ART", "ivy-ward-loobit-report")?;
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"));
    assert!(event(&c, "EVENT_MN_N2_IVY_REPORT_SENT"));
    assert!(!event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
    for (actor, expected) in [(IVY, (2, 3)), (BIRD, (1, 6))] {
        let tile = c.shell.shell.session().overworld().object_runtime_tile_by_id(actor).expect("ward restored");
        assert_eq!((tile.x, tile.y), expected);
    }
    continue_in_place(&mut c, &root, &r, "ivy-ward-report");
    arrival(&mut c);
    assert!(!c.snapshot()?.ui.text_window_open);
    assert!(event(&c, "EVENT_MN_N2_IVY_REPORT_SENT"));
    Ok(())
}

#[test]
#[ignore = "targeted native Saint Paul messenger entrances and legacy checkpoints"]
fn cinematic_st_paul_runner_visible_at_actual_road_and_return_ports() -> anyhow::Result<()> {
    const RUNNER: &str = "MnN2SouthDepotRunner";
    const TIP: &str = "EVENT_MN_N2_MINA_MET";
    let before = ["EVENT_MN_ICE_CAPTIVE_RESCUED", "EVENT_MN_DISPATCH_NOTE", "EVENT_MN_N2_JO_MET"];
    // Route 4 has two actual seam lanes. The Center and Gate Five are
    // independent real return warps far from the original runner on R04.
    for (map, source, key, landing, expected, name) in [
        ("MnR04C00R00", (55,18), Right, (0,48), (2,47), "road-upper"),
        ("MnR04C00R00", (55,19), Right, (0,49), (2,47), "road-lower"),
        ("MnStPaulPokecenter1F", (3,6), Down, (13,42), (11,42), "clinic-return"),
        ("MnStateFairgrounds", (92,69), Down, (28,2), (28,3), "fair-return"),
    ] {
        let (root,r,mut c) = fixture(map,source,&before,Some((2,"ENGINE_PLAINBADGE")));
        travel(&mut c,key,"MnStPaul",landing);
        page(&mut c,"MnN2SouthMinaTipText");
        let snap = c.snapshot()?;
        let actor = snap.visible_object_runtime_tiles.get(RUNNER).expect("actual local messenger");
        assert_eq!((actor.x,actor.y),expected,"runner visible near {name}");
        assert!(!event(&c,TIP));
        assert!(!event(&c,"EVENT_MN_COURIER_DEFEATED"));
        capture(&mut c,&format!("st-paul-runner-{name}"));
        // Read the actual unavoidable story text from each arrival, not a
        // static dialogue catalogue or an inferred quest flag.
        super::winona::cinematic_read(&mut c, "MnN2SouthMinaTipText", &[
            "another pump at UNION DEPOT", "flooded her crew", "Bring your sketch of the split O",
            "northwest ST. PAUL", "won't let that pump leave",
        ]);
        assert!(event(&c,TIP));
        assert!(!event(&c,"EVENT_MN_COURIER_DEFEATED"));
        assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(RUNNER));
        continue_in_place(&mut c,&root,&r,&format!("mina-runner-{name}"));
        arrival(&mut c);
        assert!(!c.snapshot()?.ui.text_window_open);
        assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(RUNNER));
    }
    let mut legacy = before.to_vec();
    legacy.push("EVENT_MN_COURIER_DEFEATED");
    let (_,_,mut c) = fixture("MnR04C00R00",(55,18),&legacy,Some((2,"ENGINE_PLAINBADGE")));
    travel(&mut c,Right,"MnStPaul",(0,48));
    c.wait_frames(120)?;
    assert!(!c.snapshot()?.ui.text_window_open);
    assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(RUNNER));
    assert!(!event(&c,TIP));
    Ok(())
}

#[test]
#[ignore = "targeted lake-town seam scenes, not a campaign"]
fn northern_brainerd_expedition_and_elle_actual_seam_lanes() -> anyhow::Result<()> {
    // Both lanes from the south, and both northbound-return lanes, are
    // independently legitimate city arrivals. Seed the earned Lake badge
    // and earlier crisis only; neither new scene receipt is granted.
    // Runtime coordinates are local to the 64x48 chunk: the southern
    // R01 seam is y=47, whereas its stitched Guide atlas coordinate is 95.
    for (city, road, x, y, key, to_y, label, scene, actors) in [
        ("MnBrainerd", "MnR06C00R00", 42, 0, Up, 47,
            "MnN2NorthMnBrainerdExpeditionText", "EVENT_MN_N2_NORTH_EXPEDITION",
            ["MnN2NorthMnBrainerdRanger", "MnN2NorthMnBrainerdActorSivren"]),
        ("MnBrainerd", "MnR07C00R01", 20, 47, Down, 0,
            "MnN2NorthMnBrainerdExpeditionText", "EVENT_MN_N2_NORTH_EXPEDITION",
            ["MnN2NorthMnBrainerdRanger", "MnN2NorthMnBrainerdActorSivren"]),
        ("MnLeechLake", "MnR07C00R00", 20, 0, Up, 47,
            "MnN2NorthMnLeechLakeArrivalText", "EVENT_MN_N2_LEECH_HANDOFF",
            ["MnN2NorthMnLeechLakeElle", "MnN2NorthMnLeechLakeActorLoobit"]),
        ("MnLeechLake", "MnR08C00R01", 26, 47, Down, 0,
            "MnN2NorthMnLeechLakeArrivalText", "EVENT_MN_N2_LEECH_HANDOFF",
            ["MnN2NorthMnLeechLakeElle", "MnN2NorthMnLeechLakeActorLoobit"]),
    ] {
        for lane in 0..=1 {
            let (root,r,mut c) = fixture(road,(x+lane,y),
                &["EVENT_MN_N2_BRAINERD_CRISIS","EVENT_MN_BRAINERD_REPORT"],
                Some((5,"ENGINE_MINERALBADGE")));
            for index in 0..5 {
                c.shell.shell.award_badge(super::super::RuntimeBadgeRegion::Johto,index)?;
            }
            travel(&mut c,key,city,(32+lane,to_y));
            page(&mut c,label);
            let snap = c.snapshot()?;
            for actor in actors {
                let tile = snap.visible_object_runtime_tiles.get(actor).expect("real local cast");
                assert!((tile.x - snap.overworld.tile.x).abs() <= 4 && (tile.y - snap.overworld.tile.y).abs() <= 4,
                    "{actor} out of local arrival camera: {tile:?}");
                assert_ne!(tile,&snap.overworld.tile,"actor cannot occupy the player");
            }
            assert!(!event(&c,scene));
            assert!(!event(&c,REQUEST));
            let proof = format!("lake-{city}-{to_y}-{lane}");
            capture(&mut c,&proof);
            c = super::minneapolis::capture(c,"NORTHSTAR_CHARACTER_ART",&proof)?;
            if city == "MnBrainerd" {
                // The temporary ranger will disappear, so the real leader
                // visibly answers before the first encounter receipt settles.
                let reply = "MnN2NorthMnBrainerdSivrenShoreText";
                page(&mut c, reply);
                assert!(!event(&c,scene));
                let view = c.snapshot()?;
                for actor in actors {
                    assert!(view.visible_object_runtime_tiles.contains_key(actor),
                        "{actor} must remain on camera for the reply");
                }
                assert!(r.data().maps[city].objects.iter().any(|o|
                    o.script == "MN_BRAINERD_RANGER" && (o.x,o.y) == (49,20)));
                super::winona::cinematic_read(&mut c,reply,
                    &["east pier","OUTFITTER","HM SURF","ROUTE 7","LEECH LAKE","ELLE to meet you on the shore as you enter"]);
            } else {
                super::winona::cinematic_read(&mut c,label,&[
                    "north end of LEECH LAKE","ROUTE 8","MINA will meet you as you enter BEMIDJI","pump at dawn"]);
            }
            finish(&mut c);
            assert!(event(&c,scene));
            assert!(!event(&c,REQUEST));
            for actor in actors { assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(actor)); }
            if lane == 0 {
                continue_in_place(&mut c,&root,&r,&proof);
                arrival(&mut c);
                assert!(!c.snapshot()?.ui.text_window_open);
                assert!(event(&c,scene));
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "isolated Route10 arrival after actual prior depot receipt, not a campaign"]
fn cinematic_duluth_cargo_arrival_explains_why_the_manifest_matters() -> anyhow::Result<()> {
    const CITY:&str = "MnDuluth";
    const ROAD:&str = "MnR10C01R00";
    const BRIEF:&str = "EVENT_MN_N2_NORTH_BELL_BRIEFED";
    const SIGNAL:&str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
    let (_,r) = load();
    let road=&r.data().maps[ROAD];
    let edge=road.attributes.connections.iter().find(|e|e.direction=="east" && e.target_map==CITY)
        .expect("real Route10 Duluth seam");
    let x=i16::try_from(road.attributes.width * 2)? - 1;
    let y=24-i16::try_from(edge.offset * 2)?;
    let (_,r,mut c)=fixture(ROAD,(x,24),&["EVENT_MN_DEPOT_CLEARED"],Some((6,"ENGINE_GLACIERBADGE")));
    travel(&mut c,Right,CITY,(0,y));
    page(&mut c,"MnN2LateDuluthCargoText");
    assert!(!event(&c,BRIEF) && !event(&c,SIGNAL));
    let first=c.snapshot()?;
    assert!(first.visible_object_runtime_tiles.contains_key("MN_N2_LATE_DULUTHCARGO"));
    let clue=r.data().maps[CITY].script_text_bodies["MnN2LateDuluthCargoText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in ["pump serials match", "cargo list", "find the destination", "where ICE is draining water next",
        "NORTH BELL", "original manifest", "southwest docks", "gangway", "HARBOR WORKSHOP"] {
        assert!(clue.contains(phrase), "actual unavoidable Duluth handoff: {clue}");
    }
    page(&mut c,"MnN2LateDockCaptainText");
    assert!(!event(&c,BRIEF) && !event(&c,SIGNAL));
    let second=c.snapshot()?;
    assert!(second.visible_object_runtime_tiles.contains_key("MN_N2_LATE_DOCKCAPTAIN"));
    let captain=r.data().maps[CITY].script_text_bodies["MnN2LateDockCaptainText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(captain.contains("never signed it") && captain.contains("refuses an inspection") && captain.contains("show you to the cargo"));
    finish(&mut c);
    assert!(event(&c,BRIEF));
    for flag in [SIGNAL,"EVENT_MN_N2_NORTH_BELL_CLEARED","EVENT_MN_N2_NORTH_BELL_GUARD_WON",
        "EVENT_MN_SURVEY_RESTORED","EVENT_MN_GYM_8_DEFEATED"] { assert!(!event(&c,flag)); }
    assert!(!c.shell.shell.session().state().badges.johto[7]);
    Ok(())
}

#[test]
#[ignore = "targeted restored harbor payoff before badge eight"]
fn cinematic_restored_harbor_engineer_harbor_badge_then_ely() -> anyhow::Result<()> {
    const HARBOR: &str = "EVENT_MN_N2_HARBOR_RESTORED_SEEN";
    const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
    const SPEAKER: &str = "MN_N2_LATE_HARBORTHANKS";
    let (root,r,mut c) = fixture("MnDuluthHarborWorkshop",(8,10),
        &[RESTORED,"EVENT_MN_DEPOT_CLEARED","EVENT_MN_LIGHTHOUSE_SIGNAL"], Some((6,"ENGINE_GLACIERBADGE")));
    travel(&mut c,Down,"MnDuluth",(72,42));
    page(&mut c,"MnN2LateHarborThanksText");
    let snap = c.snapshot()?;
    let tile = snap.visible_object_runtime_tiles.get(SPEAKER).expect("actual engineer in local scene");
    assert!((tile.x-snap.overworld.tile.x).abs() <= 4 && (tile.y-snap.overworld.tile.y).abs() <= 4);
    assert!(!event(&c,HARBOR));
    assert!(!event(&c,"EVENT_MN_GYM_8_DEFEATED"));
    capture(&mut c,"restored-harbor-engineer");
    c = super::minneapolis::capture(c,"NORTHSTAR_CHARACTER_ART","restored-harbor-engineer")?;
    super::winona::cinematic_read(&mut c,"MnN2LateHarborThanksText", &["MINA","freight papers","meter","radio tape","witnesses","NOREK","HARBOR BADGE","ELY","LEAGUE"]);
    finish(&mut c);
    assert!(event(&c,HARBOR));
    assert!(event(&c,RESTORED));
    assert!(!event(&c,"EVENT_MN_GYM_8_DEFEATED"));
    assert!(!c.shell.shell.session().state().badges.johto[7]);
    assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(SPEAKER));
    continue_in_place(&mut c,&root,&r,"restored-harbor-engineer");
    arrival(&mut c);
    assert!(!c.snapshot()?.ui.text_window_open);
    Ok(())
}

#[test]
#[ignore = "targeted transmitter microphone pose, lamp state and Continue"]
fn cinematic_transmitter_real_tech_watches_lamp_before_clear() -> anyhow::Result<()> {
    use super::northstar_ice_lair::{choice, talk};
    const TOWER: &str = "MnIceTransmitter";
    const TECH: &str = "MN_N2_LATE_TOWERTECH";
    const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";
    let (root,r,mut c) = fixture(TOWER,(9,6), &[
        "EVENT_MN_RADIO_ICE_ALERT", "EVENT_MN_RADIO_ICE_FEED", "EVENT_MN_RADIO_ICE_TRAIN",
        "EVENT_MN_RADIO_ICE_BELL", "EVENT_MN_N2_TRANSMITTER_SEEN",
    ], Some((6,"ENGINE_GLACIERBADGE")));
    assert!(r.data().maps[TOWER].scripts.contains_key("MnN2LateRadioMicAct"));
    let (state,world)=c.shell.shell.session_mut().state_and_overworld_mut();
    r.data().apply_map_setup_callbacks(state,world,TOWER,"MAPSETUP_WARP")?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(48)?;
    let lamp = |c: &VisibleShellController| c.shell.shell.session().overworld().map.metatile_at(4,0);
    let before = lamp(&c);
    assert_ne!(before,Some(35));
    talk(&mut c,Up); choice(&mut c,false); finish(&mut c);
    assert!(!event(&c,CLEAR)); assert_eq!(lamp(&c),before);
    talk(&mut c,Up); choice(&mut c,true);
    page(&mut c,"MnN2LateRadioTechReadyText");
    let ready = c.snapshot()?;
    let pos=ready.visible_object_runtime_tiles.get(TECH).expect("technician watching the red relay");
    assert_eq!((pos.x,pos.y),(7,6));
    assert_eq!(ready.visible_object_facings[TECH],crystal_core::world::map::Direction::Up);
    assert!(!event(&c,CLEAR)); assert_eq!(lamp(&c),before);
    capture(&mut c,"transmitter-tech-red");
    c = super::minneapolis::capture(c,"NORTHSTAR_CHARACTER_ART","transmitter-tech-red")?;
    page(&mut c,"MnRadioLiveText");
    assert!(!event(&c,CLEAR)); assert_eq!(lamp(&c),Some(35));
    page(&mut c,"MnN2LateRadioTechClearText");
    let report = r.data().maps[TOWER].script_text_bodies["MnN2LateRadioTechClearText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in ["MINA is answering us", "false warning is off the air", "passengers to wait", "shore crews can go back"] {
        assert!(report.contains(phrase), "actual relay clearance: {report}");
    }
    let clear = c.snapshot()?;
    let pos=clear.visible_object_runtime_tiles.get(TECH).expect("technician sees the changed relay");
    assert_eq!((pos.x,pos.y),(7,6));
    assert_eq!(clear.visible_object_facings[TECH],crystal_core::world::map::Direction::Right);
    assert!(event(&c,CLEAR)); assert_eq!(lamp(&c),Some(35));
    capture(&mut c,"transmitter-tech-clear");
    c = super::minneapolis::capture(c,"NORTHSTAR_CHARACTER_ART","transmitter-tech-clear")?;
    super::winona::cinematic_read(&mut c,"MnRadioReturnText", &["UNION DEPOT","GRAND MARAIS","GALE", "southwest stair", "MAIL YARD", "LINE ROOM", "northwest lift", "SORTING",
            "pilot outside waits just west of its entrance","Say YES for the ride north"]);
    finish(&mut c);
    assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(TECH));
    continue_in_place(&mut c,&root,&r,"transmitter-tech-clear");
    assert!(event(&c,CLEAR)); assert_eq!(lamp(&c),Some(35));
    assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(TECH));
    talk(&mut c,Up);
    super::winona::cinematic_read(&mut c,"MnRadioQuietMicText",&["UPLINK","southwest stair","MAIL YARD","LINE ROOM","VAULT","SORTING","UNION DEPOT","pilot outside waits just west of its entrance"]);
    assert!(event(&c,CLEAR)); assert_eq!(lamp(&c),Some(35));
    Ok(())
}

#[test]
#[ignore = "targeted native North Bell manifest handover at real harbor receiver"]
fn cinematic_harbor_manifest_engineer_tunes_real_console_before_signal() -> anyhow::Result<()> {
    const ROOM: &str = "MnDuluthHarborWorkshop";
    const ENGINEER: &str = "MN_HARBOR_RECEIVER";
    const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
    let (root,r,mut c) = fixture("MnDuluth", (72,42),
        &["EVENT_MN_DEPOT_CLEARED","EVENT_MN_N2_NORTH_BELL_BRIEFED",
          "EVENT_MN_N2_NORTH_BELL_DECK_SEEN","EVENT_MN_N2_NORTH_BELL_GUARD_WON",
          "EVENT_MN_N2_NORTH_BELL_CLEARED"], None);
    for i in 0..7 { c.shell.shell.award_badge(super::super::RuntimeBadgeRegion::Johto,i)?; }
    travel(&mut c,Up,ROOM,(8,9));
    finish(&mut c);
    super::authored_route_fixture::indoor_walk(&mut c,&r,(10,5));
    super::northstar_ice_lair::talk(&mut c,Right);
    page(&mut c,"MnN2LateReceiverManifestText");
    let manifest = r.data().maps[ROOM].script_text_bodies["MnN2LateReceiverManifestText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(manifest.contains("pump numbers match") && manifest.contains("shore towns may be in danger")
        && manifest.contains("tune the rescue frequency"), "actual engineer's causal warning: {manifest}");
    assert!(!event(&c,SIGNAL));
    page(&mut c,"MnN2LateReceiverSignalText");
    let signal = r.data().maps[ROOM].script_text_bodies["MnN2LateReceiverSignalText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(signal.contains("north shore station is calling for help"), "actual emergency at receiver: {signal}");
    let tile=c.snapshot()?.visible_object_runtime_tiles[ENGINEER];
    assert_eq!((tile.x,tile.y),(12,5),"engineer really steps to the console");
    assert!(!event(&c,SIGNAL));
    capture(&mut c,"harbor-manifest-tuned-console");
    c=super::minneapolis::capture(c,"NORTHSTAR_CHARACTER_ART","harbor-manifest-tuned-console")?;
    page(&mut c,"MN_HARBOR_RECEIVERText");
    let tile=c.snapshot()?.visible_object_runtime_tiles[ENGINEER];
    assert_eq!((tile.x,tile.y),(11,5),"engineer returns to station before the genuine receipt");
    assert!(!event(&c,SIGNAL));
    super::winona::cinematic_read(&mut c,"MN_HARBOR_RECEIVERText",&["FINN's meter","pumps taking water","coastal rescue frequency"]);
    assert!(event(&c,SIGNAL));
    assert!(!event(&c,"EVENT_MN_RADIO_ICE_CLEAR"));
    assert!(!event(&c,"EVENT_MN_SURVEY_RESTORED"));
    continue_in_place(&mut c,&root,&r,"harbor-manifest-signal");
    super::northstar_ice_lair::talk(&mut c,Right);
    finish(&mut c);
    let tile=c.snapshot()?.visible_object_runtime_tiles[ENGINEER];
    assert_eq!((tile.x,tile.y),(11,5));
    assert!(event(&c,SIGNAL));
    Ok(())
}

#[test]
#[ignore = "actual two Route 9 seam arrivals after recovered meter; no earlier dungeon replay"]
fn northern_rapids_guide_points_to_actual_depot_from_both_route_nine_lanes() {
    const MAP:&str="MnGrandRapids";
    const GUIDE:&str="MnN2NorthMnGrandRapidsTech";
    const HEARD:&str="EVENT_MN_N2_RAPIDS_ARRIVAL";
    const CLEARED:&str="EVENT_MN_DEPOT_CLEARED";
    for y in [24,25] {
        let (root,r,mut c)=fixture("MnR09C01R00",(62,y),&[REPORT,"EVENT_MN_DEPOT_FOREMAN_DEFEATED",
            "EVENT_MN_DRILL_STOPPED","EVENT_MN_REED_MINE_DEFEATED","EVENT_MN_N2_RAIL_WARNING",METER],Some((6,"ENGINE_GLACIERBADGE")));
        let map=&r.data().maps[MAP];
        assert!(map.scripts.contains_key("MnN2NorthMnGrandRapidsRapidsStreetGuide"));
        assert!(map.events.warps.iter().any(|w|(w.x,w.y)==(21,23)&&w.target_map_constant=="MN_GRAND_RAPIDS_SURVEY_DEPOT"));
        assert!(map.events.warps.iter().any(|w|(w.x,w.y)==(9,21)&&w.target_map_constant=="MN_GRAND_RAPIDS_POKECENTER_1F"));
        travel(&mut c,Right,MAP,(0,y));
        page(&mut c,"MnN2NorthMnGrandRapidsArrivalText");
        let s=c.snapshot().expect("actual street guide");
        assert_eq!(s.visible_object_runtime_tiles[GUIDE],crystal_core::world::map::TilePosition::new(4,25));
        assert_eq!(s.visible_object_facings[GUIDE],crystal_core::world::map::Direction::Right);
        assert!(!event(&c,HEARD));assert!(!event(&c,CLEARED));
        if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
            let dir=std::path::PathBuf::from(folder);std::fs::create_dir_all(&dir).expect("proof folder");
            let name=format!("27-rapids-depot-guide-{y}");
            c.save(dir.join(format!("{name}.crystalsave"))).expect("actual local direction");
            c=super::minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR",&name).expect("native frame");
        }
        super::winona::cinematic_read(&mut c,"MnN2NorthMnGrandRapidsArrivalText",
            &["SURVEY DEPOT", "clock over the door", "north side", "east of the POKEMON CENTER"]);
        assert!(event(&c,HEARD));assert!(!event(&c,CLEARED));
        continue_in_place(&mut c,&root,&r,"rapids-route-nine-direction");
        assert!(event(&c,HEARD));assert!(!c.snapshot().expect("Continue no replay").ui.text_window_open);
        assert!(!c.snapshot().expect("guest departed").visible_object_runtime_tiles.contains_key(GUIDE));
        if y==24 {
            walk(&mut c,&r,(21,24));travel(&mut c,Up,"MnGrandRapidsSurveyDepot",(12,19));
            page(&mut c,"MnN2NorthMnGrandRapidsSurveyDepotMeterEscortText");
            assert!(!event(&c,CLEARED),"actual destination reached, reading still separate");
            finish(&mut c);assert!(event(&c,CLEARED));
        }
    }
}
