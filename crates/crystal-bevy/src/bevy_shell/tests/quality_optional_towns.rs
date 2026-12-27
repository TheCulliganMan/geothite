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
            None,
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
        finish(&mut c);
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
        add(&mut c, mon, 34);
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
    add(&mut c, "FERALIGATR", 75);
    add(&mut c, "MITWIST", 44);
    talk(&mut c, Up);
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
    walk(&mut c, &r, (tile.0, tile.1 + 1));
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
    let mut c = fixture(&root, &r, map, (5, 5));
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
