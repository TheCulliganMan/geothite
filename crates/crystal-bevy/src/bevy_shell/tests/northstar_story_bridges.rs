//! The courier's witness gives a spoken quest; its old paper gives no result.
use crystal_core::input::GameButton;
use crystal_core::models::Dv;

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::northstar_ice_lair::{actions, choice, event, page, save, talk};
use super::winona::{finish, load};

const QUEST: &str = "EVENT_MN_DEEP_BORE_MANIFEST_READ";

#[test]
#[ignore = "requires the spoken-bridge chapter and isolated saves"]
fn depot_worker_witnesses_courier_then_offers_retryable_acknowledged_quest() {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: "MnStPaulUnionDepot".into(),
            tile_x: 19,
            tile_y: 16,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("explicit prior-access fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    let state = c.shell.shell.session_mut().state_mut();
    assert!(
        state.storage.party.add_pokemon(
            r.data()
                .create_pokemon("BOREALYNX", 36, Dv::default())
                .expect("regional geometry partner")
        )
    );
    state.sync_party_from_storage();
    state.badges.johto = [true, true, true, false, false, false, false, false];
    for flag in &crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..3] {
        state
            .flags
            .set_engine_flag(flag, true)
            .expect("prior badge fixture");
    }
    state
        .flags
        .set_event_flag("EVENT_MN_DISPATCH_NOTE", true)
        .expect("prior ELLIS conversation");
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(64).expect("fixture ready");
    // No state writes after this boundary. The actual battle and acknowledged
    // human conversation must independently produce their own native results.
    talk(&mut c, GameButton::Left);
    page(&mut c, "MnNSTPMinaInterruptText");
    finish(&mut c);
    assert!(!event(&c, QUEST));
    talk(&mut c, GameButton::Right);
    page(&mut c, "MnNSTPMinaInterruptText");
    let scene = c.snapshot().expect("worker confronts courier");
    for id in ["MN_NSTP_MINA", "MN_ST_PAUL_DEPOT_COURIER"] {
        assert!(
            scene
                .visible_objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some(id))
        );
    }
    assert!(super::rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_LODE_COURIER",
        "EVENT_MN_COURIER_DEFEATED"
    ));
    finish(&mut c);
    assert!(
        !event(&c, QUEST),
        "victory cannot also accept MINA's request"
    );
    c = save(&mut c, &root, &r, "courier-witnessed");
    super::winona::at(&mut c, "MnStPaulUnionDepot", (19, 16));
    talk(&mut c, GameButton::Left);
    if r.data().maps["MnStPaulUnionDepot"]
        .scripts
        .contains_key("MnFlowMinaOfferDate")
    {
        let waiting = c.snapshot().expect("Reed has walked in");
        let reed = waiting.visible_object_runtime_tiles["MN_ARC_SP_REED"];
        assert_eq!((reed.x, reed.y), (22, 17));
        choice(&mut c, true);
        assert!(super::rochester_earned::try_battle(
            &mut c,
            &r,
            "MN_REED_STPAUL",
            "EVENT_MN_REED_STPAUL_DEFEATED"
        ));
        let offer = c.snapshot().expect("Mina resumes after Reed's exit");
        assert!(
            !offer
                .visible_objects
                .iter()
                .any(|object| { object.object_identifier.as_deref() == Some("MN_ARC_SP_REED") })
        );
    }
    page(&mut c, "MnNSTPMinaReadyText");
    let offer=r.data().maps["MnStPaulUnionDepot"].scripts["MnNSTPMinaReadyText"].as_array().expect("actual offer text")
        .iter().filter_map(|v|v["args"][0].as_str()).map(|v|v.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(offer.contains("SERA")&&offer.contains("ST CLOUD STATION")&&!offer.contains("BRAINERD"),"offer must agree with the actual next witness: {offer}");
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, QUEST));
    c = save(&mut c, &root, &r, "mina-quest-declined");
    talk(&mut c, GameButton::Left);
    choice(&mut c, true);
    assert!(r.data().maps["MnStPaulUnionDepot"].scripts.contains_key("MnN2SouthMinaBoardAct"),"native local timetable scene installed");
    {
        page(&mut c,"MnN2SouthMinaBoardText");
        let board_text = r.data().maps["MnStPaulUnionDepot"].script_text_bodies["MnN2SouthMinaBoardText"]
            .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
        assert!(board_text.contains("FINN was on the lift when it jammed") && board_text.contains("SERA saw it"),
            "actual timetable stage must identify the missing worker and witness: {board_text}");
        let board=c.snapshot().expect("Mina compares real station timetable");
        assert_eq!(board.visible_object_runtime_tiles["MN_NSTP_MINA"],crystal_core::world::map::TilePosition::new(19,15));
        assert_eq!(board.visible_object_facings["MN_NSTP_MINA"],crystal_core::world::map::Direction::Right);
        assert!(!event(&c, QUEST));
        if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
            let dir=std::path::PathBuf::from(folder);std::fs::create_dir_all(&dir).expect("proof folder");
            c.save(dir.join("18-mina-timetable.crystalsave")).expect("exact native story page");
            c=super::minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR","18-mina-timetable").expect("native framebuffer");
        }
        // Native page advancement, not a forged acceptance receipt.
        page(&mut c,"MnNSTPMinaQuestText");
        assert_eq!(c.snapshot().expect("Mina returned to player").visible_object_runtime_tiles["MN_NSTP_MINA"],crystal_core::world::map::TilePosition::new(18,16));
        assert_eq!(c.snapshot().expect("Mina returned to player").visible_object_facings["MN_NSTP_MINA"],crystal_core::world::map::Direction::Right);
    }
    page(&mut c, "MnNSTPMinaQuestText");
    let account = r.data().maps["MnStPaulUnionDepot"].script_text_bodies["MnNSTPMinaQuestText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(account.contains("SERA saw FINN's lift jam") && account.contains("I heard REED, then nothing"),
        "actual dated account must preserve both witness and interrupted call: {account}");
    assert!(!event(&c, QUEST));
    if r.data().maps["MnStPaulUnionDepot"]
        .scripts
        .contains_key("MnBlueRollAsk")
    {
        actions::ROLL.show(&mut c);
        assert!(event(&c, QUEST));
        actions::ROLL.pick(&mut c, "NAMES");
        page(&mut c, "MnBlueNamesText");
    }
    finish(&mut c);
    assert!(event(&c, QUEST));
    c = save(&mut c, &root, &r, "mina-quest-acknowledged");
    talk(&mut c, GameButton::Left);
    assert!(!event(&c,"EVENT_MN_REED_WORKER_RELEASED"),"no actual Sera contact yet");
    super::winona::cinematic_read(&mut c,"MnSurveyMinaSeraText",&["SERA","ST CLOUD","station","ROUTE 4","MINNEAPOLIS","ROUTE 5","north","road as you enter town","north road west of the station"]);
    assert!(event(&c, QUEST));
    assert!(!event(&c,"EVENT_MN_REED_WORKER_RELEASED"));
}

/// The two people beside the pump must direct an unbriefed visitor to the
/// real missing evidence, not suggest Mina or Ellis grants the copy by talk.
#[test]
#[ignore = "isolated native Union Depot missing-evidence checkpoint"]
fn depot_missing_sketch_clues_name_the_physical_dispatch_desk() {
    let (root,r)=load();
    let map="MnStPaulUnionDepot";
    let mut c=super::interior_life::fixture(&root,&r,map,(19,16));
    let state=c.shell.shell.session_mut().state_mut();
    state.badges.johto=[true,true,true,false,false,false,false,false];
    for flag in &crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..3] {
        state.flags.set_engine_flag(flag,true).expect("prior earned badges");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(48).expect("actual native depot ready");
    let before=c.snapshot().expect("unbriefed depot visitor");
    for (direction,label) in [(GameButton::Left,"MnNSTPMinaInterruptText"),(GameButton::Right,"MnSPCourierNoteText")] {
        talk(&mut c,direction);
        super::winona::cinematic_read(&mut c,label,&["desk", "RAIL DISPATCH", "west bank", "MINNEAPOLIS"]);
        for flag in ["EVENT_MN_DISPATCH_NOTE","EVENT_MN_COURIER_DEFEATED","EVENT_MN_REED_STPAUL_DEFEATED",QUEST] {
            assert!(!event(&c,flag),"a direction cannot award {flag}");
        }
        assert!(c.snapshot().expect("only directions spoken").battle.is_none());
    }
    assert_eq!(c.snapshot().expect("no free reward").bag,before.bag);
}
