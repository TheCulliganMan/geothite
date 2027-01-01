//! Localized optional adventure checkpoints, not a campaign traversal.
use super::super::brainerd_guide::{capture, capture_at};
use super::north_shore_story::choice;
use super::{
    VisibleShellController, choose, controller, event, finish, interact, load,
    mark_runtime_snapshot_dirty,
};
use crystal_assets::{AssetRoot, world_quests_south as q};
use crystal_core::models::ITEM_POCKET_CAPACITY;
use crystal_core::models::item::{ITEM_POCKET_ITEM, is_mail_item_id};
use crystal_core::northstar::field_props::FieldProp;
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use crystal_runtime::CrystalRuntime;
use serde_json::{Value, json};
use std::path::PathBuf;

fn checkpoint(
    root: &AssetRoot,
    r: &CrystalRuntime,
    design: &Value,
    map: &str,
    script: &str,
    badges: usize,
    flags: &[&str],
) -> (VisibleShellController, (u16, u16)) {
    let m = &r.data().maps[map];
    let target = m
        .objects
        .iter()
        .find(|o| o.script == script)
        .map(|o| (o.x, o.y))
        .or_else(|| {
            m.events
                .bg_events
                .iter()
                .find(|o| o.script == script)
                .map(|o| (o.x, o.y))
        })
        .expect("visible quest anchor");
    let tile = [(0, 1), (-1, 0), (1, 0), (0, -1)]
        .into_iter()
        .find_map(|(dx, dy)| {
            let x = (target.0 as i32 + dx) as u16;
            let y = (target.1 as i32 + dy) as u16;
            if x >= m.attributes.width * 2
                || y >= m.attributes.height * 2
                || m.objects.iter().any(|o| (o.x, o.y) == (x, y))
                || m.events.warps.iter().any(|o| (o.x, o.y) == (x, y))
                || m.events.coord_events.iter().any(|o| (o.x, o.y) == (x, y))
            {
                return None;
            }
            let block =
                m.blocks[usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2)];
            (r.data().tilesets[&m.attributes.tileset_name].collision[&format!("{block:02x}")]
                [usize::from(2 * (y % 2) + x % 2)]
                == "FLOOR")
                .then_some([x, y])
        })
        .expect("visible adjacent quest floor");
    let mut placement = design["gyms"][0].clone();
    placement["id"] = map.into();
    placement["arrival_core"] = json!(tile);
    let mut c = controller(root, r, &placement, false);
    let s = c.shell.shell.session_mut().state_mut();
    s.badges.johto = std::array::from_fn(|i| i < badges);
    for (i, f) in BADGE_ENGINE_FLAGS[..8].iter().enumerate() {
        s.flags.set_engine_flag(f, i < badges).unwrap();
    }
    s.flags
        .set_event_flag("EVENT_MN_STARTER_RECEIVED", true)
        .unwrap();
    for f in flags {
        s.flags.set_event_flag(f, true).unwrap();
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    (c, target)
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; static objects only"]
fn minnesota_scripted_props_have_distinct_art() {
    let (root, runtime, design) = load();
    let maps = &runtime.data().maps;
    for (map, script, prop) in [
        ("MnR01C00R00", "MnSouthKiteBundle", FieldProp::Kite),
        ("MnR09Cave1F", "MN_R09_SURVEY_CACHE", FieldProp::MeterCase),
        ("MnWinonaFieldStation", "MN_NSE_EGG_CASE", FieldProp::EggCase),
        ("MnDriftlessLampGallery", "MN_LAMP_GALLERY_CACHE", FieldProp::Candy),
        ("MnBoundaryWaters", "MnWatchNet", FieldProp::Net),
        ("MnLayeredFen", "MnWatchNorthMarker", FieldProp::NorthCord),
        ("MnLayeredFen", "MnWatchEastMarker", FieldProp::EastCord),
    ] {
        let object = maps[map].objects.iter().find(|o| o.script == script).expect(script);
        assert_eq!(FieldProp::from_sprite(&object.sprite), Some(prop), "{map}/{script}");
        assert_eq!(FieldProp::from_source(prop.source()), Some(prop));
        assert!(!object.sprite_has_facings, "{map}/{script}");
    }
    for (map, room) in maps.iter().filter(|(name, _)| name.starts_with("Mn")) {
        for object in &room.objects {
            if object.sprite == "SPRITE_POKE_BALL" && object.object_type == "OBJECTTYPE_SCRIPT" {
                assert!(
                    map == "MnWinonaFieldStation"
                        && matches!(object.script.as_str(), "MN_W_CHIKORITA" | "MN_W_CYNDAQUIL" | "MN_W_TOTODILE"),
                    "scripted object {map}/{} needs its own art", object.script
                );
            }
        }
    }
    if let Some(directory) = std::env::var_os("NORTHSTAR_SOUTH_QUEST_FRAMES").map(PathBuf::from) {
        let watch = ["EVENT_MN_LEAGUE_CHAMPION", "EVENT_MN_WATCH_BRIEF", "EVENT_MN_WATCH_DOCK",
            "EVENT_MN_WATCH_NET", "EVENT_MN_WATCH_FISH", "EVENT_MN_WATCH_FEN"];
        for (map, script, flags, file) in [
            ("MnR09Cave1F", "MN_R09_SURVEY_CACHE", &watch[..0], "survey-case.png"),
            ("MnBoundaryWaters", "MnWatchNet", &watch[..3], "survey-net.png"),
            ("MnLayeredFen", "MnWatchEastMarker", &watch[..], "marker-cords.png"),
        ] {
            let (mut c, _) = checkpoint(&root, &runtime, &design, map, script, 0, flags);
            c.shell.shell.apply_current_map_setup_callbacks("MAPSETUP_WARP")
                .expect("refresh the map's object visibility");
            mark_runtime_snapshot_dirty(&mut c.shell);
            let _ = capture_at(c, Some(&directory), file, 1);
        }
    }
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; localized only"]
fn southern_lost_kite_native_checkpoints() {
    let (root, r, design) = load();
    let frames = std::env::var_os("NORTHSTAR_SOUTH_QUEST_FRAMES").map(PathBuf::from);
    let kid = r.data().maps["MnWinona"]
        .objects
        .iter()
        .find(|o| o.script == "MN_W_KITE_KID")
        .expect("native kite quest host");
    assert_eq!(
        (kid.hram_x, kid.hram_y),
        (-1, -1),
        "quest host must be visible at every native time of day"
    );
    assert_eq!((kid.x,kid.y),(16,23));
    let town=&r.data().maps["MnWinona"];
    for (point,target) in [
        ((19,13),"MN_WINONA_NET_HOUSE"),
        ((17,7),"MN_WINONA_POKECENTER_1F"),
        ((18,19),"MN_WINONA_FIELD_STATION"),
    ] {
        assert!(town.events.warps.iter().any(|w|(w.x,w.y)==point && w.target_map_constant==target));
    }
    let route=&r.data().maps["MnR01C00R00"];
    for (point,script) in [((17,35),"MnSouthKiteBundle"),((23,35),"MN_R01_CREEK_CHILD")] {
        assert!(route.objects.iter().any(|o|(o.x,o.y)==point && o.script==script));
    }
    assert!(route.objects.iter().any(|o| o.script == "MnSouthKiteBundle"
        && o.sprite == "SPRITE_MN_BLUE_KITE" && !o.sprite_has_facings));
    let (mut c, p) = checkpoint(&root, &r, &design, "MnWinona", "MN_W_KITE_KID", 0, &[]);
    interact(&mut c, &r, p);
    c = capture_at(c, frames.as_deref(), "01-kite-offer.png", 1);
    choice(&mut c, true);
    super::super::winona::cinematic_read(&mut c,"MnSouthKiteKidStartText",
        &["net mender", "NET HOUSE southeast of the POKEMON CENTER"]);
    assert!(event(&c, q::KITE));
    assert!(!event(&c, q::KITE_FOUND));
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnWinonaNetHouse",
        "MN_W_NET_MENDER",
        0,
        &[q::KITE],
    );
    interact(&mut c, &r, p);
    super::super::winona::cinematic_read(&mut c,"MnSouthKiteMenderText",
        &["blue kite on the dock", "ROUTE 1", "south at the bluff", "west of the creek"]);
    assert!(event(&c, q::KITE_CLUE));
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnR01C00R00",
        "MnSouthKiteBundle",
        0,
        &[q::KITE, q::KITE_CLUE],
    );
    c = capture_at(c, frames.as_deref(), "kite-on-dock.png", 1);
    interact(&mut c, &r, p);
    c = capture_at(c, frames.as_deref(), "02-kite-dock.png", 1);
    super::super::winona::cinematic_read(&mut c,"MnSouthKiteFoundText",
        &["picked up the BLUE KITE", "KEY ITEMS"]);
    assert!(event(&c, q::KITE_FOUND));
    assert_eq!(c.shell.shell.session().state().bag.key_items.get("BLUE_KITE"), Some(&1));
    if let Some(directory) = frames.as_deref() {
        use crystal_core::input::GameButton::{A, Down, Right, Start};

        // Keep this capture in the pickup session. The next checkpoint
        // intentionally simulates a pre-inventory save with only the flags.
        super::press(&mut c, Start);
        let entries = super::super::super::visible_start_menu_entries(&c.shell).expect("Start");
        let pack = entries.iter().position(|row| row.trim_start_matches('>').trim() == "PACK")
            .expect("Pack entry");
        for _ in 0..entries.len() {
            if c.shell.start_menu_cursor.as_ref().expect("Start cursor").option_index == pack {
                break;
            }
            super::press(&mut c, Down);
        }
        for button in [A, Right, Right] {
            super::press(&mut c, button);
        }
        let _ = capture_at(c, Some(directory), "kite-key-items.png", 1);
    }
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnWinona",
        "MN_W_KITE_KID",
        0,
        &[q::KITE, q::KITE_CLUE, q::KITE_FOUND],
    );
    // This checkpoint predates physical quest items and only has the flags.
    let state = c.shell.shell.session_mut().state_mut();
    assert!(r.data().restore_quest_items(state).expect("restore missing kite"));
    assert!(!r.data().restore_quest_items(state).expect("second Continue"));
    assert_eq!(state.bag.key_items.get("BLUE_KITE"), Some(&1));
    let original = std::mem::take(&mut state.bag.items);
    for other in r.data().items.values()
        .filter(|item| item.pocket == ITEM_POCKET_ITEM && item.script_name != "QUICK_CLAW"
            && !is_mail_item_id(&item.script_name))
        .take(ITEM_POCKET_CAPACITY)
    {
        assert!(state.bag.add_item(other, 1).expect("fill ordinary pocket"));
    }
    let full = state.bag.clone();
    mark_runtime_snapshot_dirty(&mut c.shell);
    interact(&mut c, &r, p);
    finish(&mut c);
    assert!(!event(&c, q::KITE_DONE));
    assert_eq!(c.shell.shell.session().state().bag, full);
    c.shell.shell.session_mut().state_mut().bag.items = original;
    mark_runtime_snapshot_dirty(&mut c.shell);
    interact(&mut c, &r, p);
    finish(&mut c);
    assert!(event(&c, q::KITE_DONE));
    assert!(c.shell.shell.session().state().bag.key_items.get("BLUE_KITE").is_none());
    let item = &r.data().items["QUICK_CLAW"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
    interact(&mut c, &r, p);
    finish(&mut c);
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; local native field clues"]
fn southern_seed_field_boards_and_return_match_real_farmland() {
    let (root,r,design)=load();
    let route=&r.data().maps["MnR02C00R00"];
    for (point,label) in [((15,15),"MN_R02_FARM_BOARD"),((51,19),"MN_R02_BANK_BOARD")] {
        assert!(route.events.bg_events.iter().any(|e|(e.x,e.y)==point && e.script==label));
    }
    assert!(route.objects.iter().any(|o|(o.x,o.y)==(37,23) && o.script=="MN_R02_DRAIN_KEEPER"));
    let town=&r.data().maps["MnMankato"];
    for (point,target) in [
        ((15,27),"MnMankatoPrairieLab"),((21,27),"MnMankatoSeedHouse")
    ] {
        let constant=r.data().maps[target].attributes.map_constant.as_deref().expect("town destination constant");
        assert!(town.events.warps.iter().any(|w|(w.x,w.y)==point && w.target_map_constant==constant));
    }
    let (mut c,p)=checkpoint(&root,&r,&design,"MnMankatoSeedHouse","MN_MK_SEEDER",2,&[q::SEED]);
    interact(&mut c,&r,p);
    super::super::winona::cinematic_read(&mut c,"MnSouthSeedNeedReadText",
        &["southeast of the farmhouse","west bank","Cross the bridge","northeast","north of the tool shed","east end of the bridge"]);
    assert!(!event(&c,q::SEED_LOW) && !event(&c,q::SEED_HIGH) && !event(&c,q::SEED_FIXED));
    for (flag,label,text,prior) in [
        (q::SEED_LOW,"MN_R02_FARM_BOARD","MnSouthSeedFarmNoteText",&[q::SEED][..]),
        (q::SEED_HIGH,"MN_R02_BANK_BOARD","MnSouthSeedBankNoteText",&[q::SEED,q::SEED_LOW][..]),
    ] {
        let (mut c,p)=checkpoint(&root,&r,&design,"MnR02C00R00",label,2,prior);
        interact(&mut c,&r,p);
        super::super::winona::cinematic_read(&mut c,text,&["FIELD NOTE"]);
        assert!(event(&c,flag) && !event(&c,q::SEED_FIXED));
    }
    let (mut c,p)=checkpoint(&root,&r,&design,"MnR02C00R00","MN_R02_DRAIN_KEEPER",2,
        &[q::SEED,q::SEED_LOW,q::SEED_HIGH,q::SEED_FIXED]);
    interact(&mut c,&r,p);
    super::super::winona::cinematic_read(&mut c,"MnSouthDrainAfterText",
        &["west to MANKATO","east of the prairie greenhouse"]);
    assert!(!event(&c,q::SEED_DONE));
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; localized only"]
fn southern_drain_and_demo_native_decisions() {
    let (root, r, design) = load();
    let frames = std::env::var_os("NORTHSTAR_SOUTH_QUEST_FRAMES").map(PathBuf::from);
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnR02C00R00",
        "MN_R02_DRAIN_KEEPER",
        2,
        &[q::SEED, q::SEED_LOW, q::SEED_HIGH],
    );
    interact(&mut c, &r, p);
    choose(&mut c, 1);
    finish(&mut c);
    assert!(!event(&c, q::SEED_FIXED));
    interact(&mut c, &r, p);
    c = capture(c, frames.as_deref(), "03-drain-decision.png");
    choose(&mut c, 0);
    finish(&mut c);
    assert!(event(&c, q::SEED_FIXED));
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnMankatoSeedHouse",
        "MN_MK_SEEDER",
        2,
        &[q::SEED, q::SEED_LOW, q::SEED_HIGH, q::SEED_FIXED],
    );
    interact(&mut c, &r, p);
    finish(&mut c);
    assert!(event(&c, q::SEED_DONE));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["SOFT_SAND"]),
        1
    );
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnMinneapolisPulseLab",
        "MnMinneapolisPulseLabTalk2",
        3,
        &[q::PULSE, q::PULSE_NOTE, q::PULSE_TRACE, q::PULSE_QA],
    );
    interact(&mut c, &r, p);
    choose(&mut c, 1);
    finish(&mut c);
    assert!(!event(&c, q::PULSE_DONE));
    interact(&mut c, &r, p);
    c = capture(c, frames.as_deref(), "04-demo-decision.png");
    choose(&mut c, 0);
    finish(&mut c);
    assert!(event(&c, q::PULSE_DONE));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["MAGNET"]),
        1
    );
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; local native quest contacts"]
fn southern_monitor_witness_and_factory_cues_name_real_cross_river_destinations() {
    let (root,r,design)=load();
    let town=&r.data().maps["MnMinneapolis"];
    for (point,target) in [
        ((25,49),"MN_MINNEAPOLIS_PULSE_LAB"),
        ((73,53),"MN_MINNEAPOLIS_COMMUNITY_KITCHEN"),
        ((7,51),"MN_MINNEAPOLIS_DEVICE_WORKS"),
        ((64,33),"MN_MINNEAPOLIS_GYM"),
    ] {
        assert!(town.events.warps.iter().any(|w|(w.x,w.y)==point && w.target_map_constant==target),
            "actual local quest doorway {target}");
    }
    for (flags,label,expected) in [
        (&[q::PULSE][..],"MnSouthPulseNeedKitchenText",&["south bridge","far southeast","south of the GYM"][..]),
        (&[q::PULSE,q::PULSE_NOTE][..],"MnSouthPulseNeedTraceText",&["DEVICE WORKS is west of this lab","trace label station","parts inspector"][..]),
    ] {
        let (mut c,p)=checkpoint(&root,&r,&design,"MnMinneapolisPulseLab","MnMinneapolisPulseLabTalk2",3,flags);
        interact(&mut c,&r,p);
        super::super::winona::cinematic_read(&mut c,label,expected);
        assert!(!event(&c,q::PULSE_TRACE) && !event(&c,q::PULSE_QA) && !event(&c,q::PULSE_DONE));
    }
    let (mut c,p)=checkpoint(&root,&r,&design,"MnMinneapolisCommunityKitchen","MN_MP_KITCHEN_DINER",3,&[q::PULSE]);
    interact(&mut c,&r,p);
    super::super::winona::cinematic_read(&mut c,"MnSouthPulseWitnessText",
        &["L7","L2","south bridge","west bank","DEVICE WORKS","west of PULSE LAB","trace station"]);
    assert!(event(&c,q::PULSE_NOTE) && !event(&c,q::PULSE_TRACE) && !event(&c,q::PULSE_QA));
    let (mut c,p)=checkpoint(&root,&r,&design,"MnMinneapolisDeviceWorks","MnMinneapolisDeviceWorksTalk2",3,
        &[q::PULSE,q::PULSE_NOTE,q::PULSE_TRACE]);
    interact(&mut c,&r,p);
    super::super::winona::cinematic_read(&mut c,"MnSouthPulseInspectorText",
        &["factory record confirms L2","PULSE LAB is east","same bank","case designer"]);
    assert!(event(&c,q::PULSE_QA) && !event(&c,q::PULSE_DONE));
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; local native quest reminders"]
fn southern_june_halls_are_inside_st_paul_not_the_ticketed_fairgrounds() {
    let (root,r,design)=load();
    let town=&r.data().maps["MnStPaul"];
    for (point,target) in [
        ((22,27),"MN_SPX_FAIR_BREEDER_BARN"),
        ((25,19),"MN_SPX_FAIR_CRAFT_HOUSE"),
        ((18,9),"MN_SPX_FAIR_AGRICULTURE_HALL"),
        ((6,23),"MN_SPX_FAIR_EXHIBITION_HALL"),
    ] {
        assert!(town.events.warps.iter().any(|w|(w.x,w.y)==point && w.target_map_constant==target),
            "actual St Paul fair-district door {target}");
    }
    let (mut c,p)=checkpoint(&root,&r,&design,"MnStPaulFairBreederBarn","MN_SPX_FAIRBREEDERBARN_HOST",4,&[]);
    interact(&mut c,&r,p);
    choice(&mut c,true);
    super::super::winona::cinematic_read(&mut c,"MnSouthShowKeeperStartText",
        &["here in ST PAUL","needn't enter GATE 5","CRAFT HOUSE northeast","AGRICULTURE HALL east of UNION DEPOT"]);
    assert!(event(&c,q::SHOW) && !event(&c,q::SHOW_RIBBON) && !event(&c,q::SHOW_TIP));
    for (flags,label,expected) in [
        (&[q::SHOW][..],"MnSouthShowNeedCraftText",&["Stay in ST PAUL","northeast of this barn","before GATE 5"][..]),
        (&[q::SHOW,q::SHOW_RIBBON][..],"MnSouthShowNeedTipText",&["north of this barn","east of UNION DEPOT"][..]),
        (&[q::SHOW,q::SHOW_RIBBON,q::SHOW_TIP,q::SHOW_BATTLE,q::SHOW_READY][..],
            "MnSouthShowAfterReadyText",&["EXHIBITION HALL is west","in ST PAUL"][..]),
    ] {
        let (mut c,p)=checkpoint(&root,&r,&design,"MnStPaulFairBreederBarn","MN_SPX_FAIRBREEDERBARN_HOST",4,flags);
        interact(&mut c,&r,p);
        super::super::winona::cinematic_read(&mut c,label,expected);
        for flag in [q::SHOW_RIBBON,q::SHOW_TIP,q::SHOW_BATTLE,q::SHOW_READY,q::SHOW_DONE] {
            assert_eq!(event(&c,flag),flags.contains(&flag));
        }
    }
}

#[test]
#[ignore = "current external Minnesota pack via CRYSTAL_GYM_TEST_PACK; localized only"]
fn southern_june_original_battle_and_show_receipt() {
    let (root, r, design) = load();
    let frames = std::env::var_os("NORTHSTAR_SOUTH_QUEST_FRAMES").map(PathBuf::from);
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnStPaulFairBreederBarn",
        "MN_SPX_TRAINER_2",
        4,
        &[q::SHOW, q::SHOW_RIBBON, q::SHOW_TIP],
    );
    interact(&mut c, &r, p);
    super::battle(&mut c, false);
    finish(&mut c);
    assert!(event(&c, q::SHOW_BATTLE));
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnStPaulFairBreederBarn",
        "MN_SPX_FAIRBREEDERBARN_HOST",
        4,
        &[q::SHOW, q::SHOW_RIBBON, q::SHOW_TIP, q::SHOW_BATTLE],
    );
    interact(&mut c, &r, p);
    finish(&mut c);
    assert!(event(&c, q::SHOW_READY));
    let (mut c, p) = checkpoint(
        &root,
        &r,
        &design,
        "MnStPaulFairExhibitionHall",
        "MN_SP_INTERIOR_FIRST_EXHIBITOR",
        4,
        &[
            q::SHOW,
            q::SHOW_RIBBON,
            q::SHOW_TIP,
            q::SHOW_BATTLE,
            q::SHOW_READY,
        ],
    );
    interact(&mut c, &r, p);
    c = capture(c, frames.as_deref(), "05-fair-show.png");
    finish(&mut c);
    assert!(event(&c, q::SHOW_DONE));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["PINK_BOW"]),
        1
    );
}
