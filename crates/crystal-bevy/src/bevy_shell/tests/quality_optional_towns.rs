//! Local optional destinations; small native fixture slices, never a full run.
use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{collision, fixture, walk};
use super::minneapolis::capture;
use super::northstar_ice_lair::{event, talk};
use super::r10_gallery::continue_save;
use super::winona::{finish, press};
use anyhow::Result;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::{
    input::GameButton::{self, A, B, Down, Left, Right, Up},
    models::Dv,
};
use crystal_runtime::CrystalRuntime;
use std::path::PathBuf;

fn load() -> Result<(AssetRoot, CrystalRuntime)> {
    let path = PathBuf::from(std::env::var("CRYSTAL_CINEMATIC_STORY_PACK")?);
    let root = AssetRoot::new(path.parent().expect("pack folder"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    Ok((root, runtime))
}
fn add(c: &mut VisibleShellController, species: &str, level: u8) {
    c.shell
        .shell
        .add_party_pokemon(
            species,
            level,
            None,
            None,
            "CHRIS",
            1,
            Dv::from_non_hp(13, 13, 13, 13),
        )
        .unwrap();
    mark_runtime_snapshot_dirty(&mut c.shell);
}
fn quantity(c: &VisibleShellController, item: &str) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&c.shell.shell.runtime().data().items[item])
}
fn menu(c: &mut VisibleShellController) {
    for _ in 0..100 {
        if c.snapshot()
            .unwrap()
            .ui
            .menu
            .as_ref()
            .is_some_and(|m| m.window_open)
        {
            return;
        }
        press(c, A);
    }
    panic!("optional town service did not produce menu");
}
fn service_host(c: &mut VisibleShellController, direction: GameButton) {
    talk(c, direction);
    menu(c);
}
#[test]
#[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
fn optional_town_native_fields_rewards_and_continue() -> Result<()> {
    let (root, r) = load()?;
    for (map, actor_pos, dir, mon, item, flag, required) in [
        (
            "MnMoorhead",
            (21, 10),
            Up,
            "LASSERP",
            "MIRACLE_SEED",
            "EVENT_MN_QT_MOOR_PRAIRIE",
            None,
        ),
        (
            "MnDetroitLakesCanoeCabin",
            (6, 5),
            Up,
            "HATCHRUSH",
            "QUICK_CLAW",
            "EVENT_MN_QT_DETROIT_SHORE",
            None,
        ),
        (
            "MnMilleLacs",
            (17, 16),
            Up,
            "DARTDUCK",
            "SHARP_BEAK",
            "EVENT_MN_QT_MILLE_BIRDS",
            Some("EVENT_MN_QT_MILLE_ROOST_VISITED"),
        ),
        (
            "MnLeechLakeFisherHouse",
            (6, 3),
            Up,
            "YODELOON",
            "SCOPE_LENS",
            "EVENT_MN_QT_LEECH_PINE",
            Some("EVENT_MN_EXTRA_LEECH_ISLAND_NATURALIST"),
        ),
    ] {
        // Derive a public approach, preferring the tile south of the NPC.
        let offsets = [
            ((0, 1), dir),
            ((0, -1), Down),
            ((1, 0), Left),
            ((-1, 0), Right),
        ];
        let (stand, face) =
            offsets
                .iter()
                .find_map(|((dx, dy), orientation)| {
                    let p = (actor_pos.0 + dx, actor_pos.1 + dy);
                    (collision(&r, &r.data().maps[map], p) == Some("FLOOR")
                        && !r.data().maps[map].objects.iter().any(|a| {
                            (i16::try_from(a.x).unwrap(), i16::try_from(a.y).unwrap()) == p
                        })
                        && !r.data().maps[map].events.warps.iter().any(|a| {
                            (i16::try_from(a.x).unwrap(), i16::try_from(a.y).unwrap()) == p
                        }))
                    .then_some((p, *orientation))
                })
                .unwrap();
        let mut c = fixture(&root, &r, map, stand);
        let before = quantity(&c, item);
        talk(&mut c, face);
        if map=="MnLeechLakeFisherHouse" {
            let lake=&r.data().maps["MnLeechLake"];
            assert!(lake.objects.iter().any(|o|o.script=="MN_EXTRA_LEECH_ISLAND_NATURALIST" && (o.x,o.y)==(53,30)));
            let island=r.data().wild_encounters["MnLeechLake"].zones.iter()
                .find(|z|z.id=="MN_LEECH_PINE_ISLAND").expect("native island encounter zone");
            let grass=&island.grass;
            for pool in [&grass.morning,&grass.day,&grass.night] {
                assert!(pool.iter().any(|m|m.species=="YODELOON"));
            }
            super::winona::cinematic_read(&mut c,"MnQtLEECH_PINEInfoText",
                &["YODELOON nests in pine island grass","west gap","KNOX is east of the rocky ledge","Win his battle"]);
            add(&mut c,mon,34);
            talk(&mut c,face);
            super::winona::cinematic_read(&mut c,"MnQtLEECH_PINEInfoText",&["Win his battle"]);
            assert_eq!(quantity(&c,item),before);
        } else {
            finish(&mut c);
        }
        assert!(!event(&c, flag), "{map} gives no reward without partner");
        if let Some(receipt) = required {
            // Isolate completed trainer condition; a separate test below wins
            // the Falls match through ordinary battle commands.
            c.shell
                .shell
                .session_mut()
                .state_mut()
                .flags
                .set_event_flag(receipt, true)?;
        }
        if map!="MnLeechLakeFisherHouse" { add(&mut c, mon, 34); }
        talk(&mut c, face);
        c = capture(c, "NORTHSTAR_TOWN_QA_DIR", &format!("{map}-reward"))?;
        finish(&mut c);
        assert!(event(&c, flag), "{map} field reward");
        assert_eq!(quantity(&c, item), before + 1);
        let mut continued = continue_save(root.clone(), r.clone(), &mut c);
        service_host(&mut continued, face);
        continued = capture(
            continued,
            "NORTHSTAR_TOWN_QA_DIR",
            &format!("{map}-repeat-service"),
        )?;
        press(&mut continued, B);
        finish(&mut continued);
        assert_eq!(quantity(&continued, item), before + 1);
        assert!(event(&continued, flag));
    }
    // Real native collision and distinct time tables, not a Guide-only pin.
    for (map, at, day, night) in [
        ("MnMoorhead", (20, 2), "LASSERP", "CROWSCARE"),
        ("MnInternationalFalls", (10, 12), "MITWIST", "MISPAIR"),
        ("MnDetroitLakes", (34, 30), "HATCHRUSH", "HATCHRUSH"),
    ] {
        assert_eq!(collision(&r, &r.data().maps[map], at), Some("TALL_GRASS"));
        let entry = &r.data().wild_encounters[map];
        let grass = entry.grass.as_ref().unwrap();
        assert!(grass.day.iter().any(|m| m.species == day));
        assert!(grass.night.iter().any(|m| m.species == night));
        assert!(entry.grass_rates.as_ref().unwrap().values().all(|v| *v > 0));
    }
    let island = r.data().wild_encounters["MnMilleLacs"]
        .zones
        .iter()
        .find(|z| z.id == "MN_QT_MILLE_ROOST")
        .unwrap();
    assert_eq!(
        collision(&r, &r.data().maps["MnMilleLacs"], (34, 30)),
        Some("TALL_GRASS")
    );
    assert!(island.contains(34, 30) && !island.contains(33, 30));
    assert!(island.grass.night.iter().any(|m| m.species == "MOTHOSAIC"));
    Ok(())
}
#[test]
#[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
fn optional_falls_native_skier_and_weather_service() -> Result<()> {
    let (root, r) = load()?;
    let town = "MnInternationalFalls";
    let mut c = fixture(&root, &r, town, (17, 13));
    // Same representative seven-badge regional party as the established
    // focused windbreak fixture; no badge eight or main-story receipt granted.
    for mon in ["VOYAGEAR", "CINDORE", "FORTIGARD", "MUDMENDER"] {
        add(&mut c, mon, 60);
    }
    add(&mut c, "MITWIST", 44);
    let state = c.shell.shell.session_mut().state_mut();
    for (i, name) in crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..8]
        .iter()
        .enumerate()
    {
        state.badges.johto[i] = i < 7;
        state.flags.set_engine_flag(name, i < 7)?;
    }
    assert!(state.bag.add_item(&r.data().items["HYPER_POTION"], 10).map_err(anyhow::Error::msg)?);
    state.repel_steps_remaining = 250;
    state.active_repel_item = Some("MAX_REPEL".into());
    mark_runtime_snapshot_dirty(&mut c.shell);

    talk(&mut c, Up);
    // Current released Marit launches directly; historical offers may present a choice.
    if c.snapshot()?.battle.is_none() && c.snapshot()?.ui.pending_yes_no.is_some() {
        super::northstar_ice_lair::choice(&mut c, true);
    }
    assert!(super::rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_EXTRA_FALLS_SKIER",
        "EVENT_MN_EXTRA_FALLS_SKIER"
    ));
    assert!(event(&c, "EVENT_MN_EXTRA_FALLS_SKIER"));
    let weather = "MnInternationalFallsWeatherStation";
    let exterior = &r.data().maps[town];
    let constant = r.data().maps[weather]
        .attributes
        .map_constant
        .as_ref()
        .unwrap();
    let door = exterior
        .events
        .warps
        .iter()
        .find(|w| &w.target_map_constant == constant)
        .unwrap();
    let tile = (door.x as i16, door.y as i16);
    // The legacy stationary-actor graph takes a shortcut through the
    // northbound patrol of the night skier at x24. A real visitor can
    // use the public north lane and cross the civic plaza below the guide.
    // Replan against live moving actors at each native step, not their posts.
    for point in [(23, 10), (26, 11), (26, 15), (34, 15), (tile.0, tile.1 + 1)] {
        super::northstar_ice_lair::walk(&mut c, &r, point);
    }
    press(&mut c, Up);
    assert_eq!(c.snapshot()?.overworld.map_name, weather);
    walk(&mut c, &r, (7, 6));
    talk(&mut c, Up);
    c = capture(c, "NORTHSTAR_TOWN_QA_DIR", "falls-real-skier-survey")?;
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_QT_FALLS_FIELD"));
    assert_eq!(quantity(&c, "NEVERMELTICE"), 1);
    assert!(!event(&c, "EVENT_MN_LEAGUE_CHAMPION"));
    let mut loaded = continue_save(root, r, &mut c);
    service_host(&mut loaded, Up);
    press(&mut loaded, B);
    finish(&mut loaded);
    assert_eq!(quantity(&loaded, "NEVERMELTICE"), 1);
    Ok(())
}
#[test]
#[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
fn optional_rapids_native_mill_controls() -> Result<()> {
    let (root, r) = load()?;
    let map = "MnGrandRapidsMillwrightHall";
    let mut c = fixture(&root, &r, "MnGrandRapids", (27,12));
    super::winona::enter_room(&mut c,Up,map);
    c = capture(c,"NORTHSTAR_TOWN_QA_DIR","rapids-millwright-workshop")?;
    for (at,face,label,words) in [
        ((2,4),Up,"MnGrandRapidsMillwrightHallRead0Text", &["Grease it first."][..]),
        ((4,4),Up,"MnGrandRapidsMillwrightHallRead1Text", &["Raise the gate."][..]),
        ((2,5),Down,"MnGrandRapidsMillwrightHallRead2Text", &["500."][..]),
    ] {
        walk(&mut c,&r,at);
        talk(&mut c,face);
        super::winona::cinematic_read(&mut c,label,words);
        assert!(!event(&c,"EVENT_MN_QT_MILL_TUNED"));
    }
    walk(&mut c,&r,(5,5));
    talk(&mut c, Up);
    menu(&mut c);
    press(&mut c, Down);
    press(&mut c, A);
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_QT_MILL_TUNED"));
    talk(&mut c, Up);
    menu(&mut c);
    press(&mut c, A);
    menu(&mut c);
    c = capture(c, "NORTHSTAR_TOWN_QA_DIR", "rapids-wheel-sluice-choice")?;
    press(&mut c, A);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_QT_MILL_TUNED"));
    let mut c = continue_save(root, r, &mut c);
    talk(&mut c, Up);
    super::winona::finish_dialogue(&mut c, true);
    assert!(c.snapshot()?.ui.pending_yes_no.is_some());
    super::northstar_ice_lair::choice(&mut c, false);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_QT_MILL_TUNED"));
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
fn optional_mille_lacs_real_island_visit_and_return() -> Result<()> {
    use crystal_core::models::LearnedMove;
    use crystal_core::northstar::winter_water::Phase;
    use crystal_core::world::movement::MovementMode;
    let (root, r) = load()?;
    let map = "MnMilleLacs";
    let visit = "EVENT_MN_QT_MILLE_ROOST_VISITED";
    let reward = "EVENT_MN_QT_MILLE_BIRDS";
    let mut c = fixture(&root, &r, map, (17, 17));
    // Explicit disposable access fixture; all travel below uses production input.
    let mut surf = r.data().create_pokemon("GILLPUP", 80, Dv::default())?;
    surf.moves = vec![LearnedMove {
        name: "SURF".into(),
        current_pp: r.data().moves["SURF"].pp,
        pp_ups: 0,
    }];
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(surf));
    state.sync_party_from_storage();
    state.badges.johto[3] = true;
    state.flags.set_engine_flag("ENGINE_FOGBADGE", true)?;
    state.repel_steps_remaining = 200;
    state.active_repel_item = Some("MAX_REPEL".into());
    mark_runtime_snapshot_dirty(&mut c.shell);
    add(&mut c, "DARTDUCK", 30);
    talk(&mut c, Up);
    finish(&mut c);
    assert!(
        !event(&c, reward) && !event(&c, visit),
        "party alone must not earn fieldwork"
    );
    // The birder's pen is bounded by two grass patches. Use the actual
    // walkable grass corridor instead of the interior-only floor pathfinder.
    let route = [
        (16, 17),
        (15, 17),
        (14, 17),
        (13, 17),
        (13, 18),
        (13, 19),
        (13, 20),
        (14, 20),
        (15, 20),
        (16, 20),
        (16, 21),
        (16, 22),
        (16, 23),
        (16, 24),
        (16, 25),
        (16, 26),
        (16, 27),
        (16, 28),
        (16, 29),
        (16, 30),
    ];
    let origin = (17, 17);
    let mut prior = origin;
    for point in route {
        shore_step(&mut c, map, prior, point);
        prior = point;
    }
    let frozen = c.shell.shell.session().overworld().map.seasonal_water == Phase::Frozen;
    if !frozen {
        super::minneapolis_falls::mount(&mut c, Right, map, (17, 30));
    }
    for _ in 0..40 {
        if event(&c, visit) {
            break;
        }
        press(&mut c, Right);
        if c.snapshot()?.ui.text_window_open {
            c = capture(c, "NORTHSTAR_TOWN_QA_DIR", "mille-island-real-arrival")?;
            finish(&mut c);
        }
    }
    assert!(event(&c, visit));
    assert_eq!(c.snapshot()?.overworld.mode, MovementMode::Normal);
    assert!(!event(&c, "EVENT_MN_LAKE_DERBY"));
    // Return the way we came: no second launch when frozen, no hidden gate.
    let island_x = c.snapshot()?.overworld.tile.x;
    for _ in 34..island_x {
        press(&mut c, Left);
    }
    if !frozen {
        super::minneapolis_falls::mount(&mut c, Left, map, (33, 30));
    }
    for _ in 0..40 {
        if c.snapshot()?.overworld.tile.x <= 16 {
            break;
        }
        press(&mut c, Left);
        finish(&mut c);
    }
    assert_eq!(c.snapshot()?.overworld.mode, MovementMode::Normal);
    assert!(c.snapshot()?.overworld.tile.x <= 16);
    // Reach the same shoreline tile, then walk the reciprocal grass corridor.
    let x = c.snapshot()?.overworld.tile.x;
    for _ in x..16 {
        press(&mut c, Right);
        finish(&mut c);
    }
    let mut prior = (16, 30);
    for point in route
        .iter()
        .rev()
        .skip(1)
        .copied()
        .chain(std::iter::once(origin))
    {
        shore_step(&mut c, map, prior, point);
        prior = point;
    }
    talk(&mut c, Up);
    finish(&mut c);
    assert!(event(&c, reward));
    assert_eq!(quantity(&c, "SHARP_BEAK"), 1);
    let loaded = continue_save(root, r, &mut c);
    assert!(event(&loaded, visit) && event(&loaded, reward));
    Ok(())
}

fn shore_step(c: &mut VisibleShellController, map: &str, from: (i16, i16), to: (i16, i16)) {
    let btn = match (to.0 - from.0, to.1 - from.1) {
        (1, 0) => Right,
        (-1, 0) => Left,
        (0, 1) => Down,
        (0, -1) => Up,
        _ => panic!("nonadjacent shore walk"),
    };
    super::minneapolis_falls::step(c, btn, map, to, "real grass corridor");
}
