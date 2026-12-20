//! Exercise the external Minnesota pack through actual talk input.
use super::super::mark_runtime_snapshot_dirty;
use super::{
    brainerd_guide::capture,
    interior_life::{fixture_at_tile, load},
    northstar_ice_lair::page,
    winona::press,
};
use crystal_core::{input::GameButton, state::OverworldMemory, world::map::Direction};
use std::{collections::BTreeMap, path::PathBuf};

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Northstar Echoes"]
fn revised_talk_in_current_pack() {
    let (root, r, _) = load();
    let dir = std::env::var_os("TALK_DIR").map(PathBuf::from);
    for (at, facing, flag, label, name) in [
        (
            (47, 36),
            Direction::Down,
            "EVENT_MN_R02_TRAINER_03",
            "MN_R02_T03ReturnText",
            "amy.png",
        ),
        (
            (10, 19),
            Direction::Left,
            "EVENT_MN_STARTER_RECEIVED",
            "MnR02GardenOfferText",
            "garden.png",
        ),
    ] {
        let mut c = fixture_at_tile(&root, &r, "MnR02C00R00", at);
        let (s, w) = c.shell.shell.session_mut().state_and_overworld_mut();
        w.set_player_facing(facing);
        s.overworld = OverworldMemory::from_snapshot(&w.snapshot());
        s.flags.set_event_flag(flag, true).unwrap();
        mark_runtime_snapshot_dirty(&mut c.shell);
        press(&mut c, GameButton::A);
        page(&mut c, label);
        c = capture(c, dir.as_deref(), name);
        if name == "amy.png" {
            press(&mut c, GameButton::A);
            c.wait_frames(128).unwrap();
            let _ = capture(c, dir.as_deref(), &format!("next-{name}"));
        }
    }
    // Walk through the station door with the opening at home complete.
    let mut c = fixture_at_tile(&root, &r, "MnWinona", (18, 20));
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag("EVENT_MN_HOME_INTRO", true)
        .unwrap();
    mark_runtime_snapshot_dirty(&mut c.shell);
    for _ in 0..16 {
        if c.snapshot().unwrap().overworld.map_name == "MnWinonaFieldStation" {
            break;
        }
        press(&mut c, GameButton::Up);
    }
    c.wait_frames(256).unwrap();
    page(&mut c, "MnOverhaulTamarackIntroText");
    for i in 0..5 {
        if i > 0 {
            press(&mut c, GameButton::A);
            c.wait_frames(128).unwrap();
        }
        if i == 4 {
            let _ = capture(c, dir.as_deref(), "tamarack.png");
            break;
        }
    }
    let changes: BTreeMap<String, BTreeMap<String, (String, Vec<Vec<String>>)>> =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/talk.json")).unwrap();
    let mut checked = 0;
    for (map, entries) in changes {
        for (label, (_, pages)) in entries {
            let body = &r.data().maps[&map].script_text_bodies[&label];
            let actual: Vec<_> = body
                .commands
                .iter()
                .filter_map(|c| c.args.first().map(|s| s.trim_matches('"')))
                .collect();
            assert_eq!(
                actual,
                pages.into_iter().flatten().collect::<Vec<_>>(),
                "{map}/{label}"
            );
            checked += 1;
        }
    }
    println!("Checked {checked} revised native text bodies");
}
