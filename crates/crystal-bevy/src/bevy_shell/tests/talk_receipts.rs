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
    type Dialogue = BTreeMap<String, BTreeMap<String, (String, Vec<Vec<String>>)>>;
    let changes: Dialogue =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/talk.json")).unwrap();
    let mut story: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))
            .expect("Northstar story");
    let regional: Dialogue =
        serde_json::from_value(story["regional_talk"].take()).expect("regional dialogue");
    let mut checked = 0;
    for (map, entries) in changes.into_iter().chain(regional) {
        for (label, (_, pages)) in entries {
            let body = &r.data().maps[&map].script_text_bodies[&label];
            let mut actual = Vec::<String>::new();
            for command in &body.commands {
                let Some(arg) = command.args.first() else {
                    continue;
                };
                if command.command == "text_ram" {
                    let variable = if label.starts_with("MnAssistLadder") {
                        "VAR_MN_PARTNER_LADDER"
                    } else {
                        "VAR_MN_PARTNER_ROPE"
                    };
                    assert_eq!(arg, variable, "{map}/{label}");
                    let prefix = actual.last_mut().expect("partner name follows a text prefix");
                    if prefix.as_str() == "@" {
                        prefix.clear();
                    }
                    prefix.push_str("{name}");
                } else {
                    actual.push(arg.trim_matches('"').to_owned());
                }
            }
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
