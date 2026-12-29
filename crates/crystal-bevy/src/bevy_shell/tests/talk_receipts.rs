//! Exercise the external Minnesota pack through actual talk input.
use super::super::mark_runtime_snapshot_dirty;
use super::{
    brainerd_guide::capture,
    interior_life::{fixture_at_tile, load},
    northstar_ice_lair::page,
    winona::press,
};
use crystal_core::input::GameButton;
use crystal_core::state::OverworldMemory;
use crystal_core::world::collision::{PlayerTraversalState, can_enter_tile};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_runtime::CrystalRuntime;
use std::{collections::BTreeMap, path::PathBuf};

// Use the installed post. The pack's original coordinates can be superseded
// by a runtime road layout on the same pack and edition.
fn trainer_post(runtime: &CrystalRuntime, id: &str) -> ((i16, i16), Direction) {
    let data = runtime.data();
    let name = "MnR02C00R00";
    let room = &data.maps[name];
    let trainer = room
        .objects
        .iter()
        .find(|o| o.script == id)
        .expect("road trainer");
    let target = TilePosition::new(trainer.x as i16, trainer.y as i16);
    let map = data.overworld_map(name).expect("road map");
    let tiles = data
        .tileset_collision(&room.attributes.tileset_name)
        .expect("road tiles");
    for facing in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        let (dx, dy) = facing.delta();
        let tile = TilePosition::new(target.x - dx, target.y - dy);
        if can_enter_tile(&map, &tiles, tile, facing, PlayerTraversalState::Walk)
            && !room
                .objects
                .iter()
                .any(|o| (o.x as i16, o.y as i16) == (tile.x, tile.y))
        {
            return ((tile.x, tile.y), facing);
        }
    }
    panic!("no free walking tile beside {name}/{id}");
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Northstar Echoes"]
fn revised_talk_in_current_pack() {
    let (root, r, _) = load();
    let dir = std::env::var_os("TALK_DIR").map(PathBuf::from);
    type Dialogue = BTreeMap<String, BTreeMap<String, (String, Vec<Vec<String>>)>>;
    let mut story: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))
            .expect("Northstar story");
    let changes: Dialogue =
        serde_json::from_value(story["regional_talk"].take()).expect("regional dialogue");
    let (approach, toward) = trainer_post(&r, "MN_R02_T03");
    let defeated = &r.data().maps["MnR02C00R00"].trainer_scripts["MN_R02_T03"].event_flag;
    for (at, facing, flag, label, name) in [
        (
            approach,
            toward,
            defeated.as_str(),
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
        if name == "amy.png" {
            let post = w
                .object_runtime_tile_by_id("MN_R02_T03")
                .expect("installed post");
            assert_eq!(w.player.tile.moved(facing), post);
            assert_ne!(post, TilePosition::new(47, 37), "obsolete post");
        }
        w.set_player_facing(facing);
        s.overworld = OverworldMemory::from_snapshot(&w.snapshot());
        s.flags.set_event_flag(flag, true).unwrap();
        mark_runtime_snapshot_dirty(&mut c.shell);
        press(&mut c, GameButton::A);
        page(&mut c, label);
        if name == "amy.png" {
            let pages = &changes["MnR02C00R00"][label].1;
            for (i, lines) in pages.iter().enumerate() {
                if i > 0 {
                    press(&mut c, GameButton::A);
                    c.wait_frames(128).expect("next return page");
                }
                let text = c
                    .snapshot()
                    .expect("return page")
                    .ui
                    .text
                    .expect("dialogue");
                assert_eq!(text.label, label);
                assert_eq!(
                    text.asm_text.expect("visible return text"),
                    lines.join("\n")
                );
                c = capture(c, dir.as_deref(), &format!("{}{name}", "next-".repeat(i)));
            }
        } else {
            let _ = capture(c, dir.as_deref(), name);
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
    let basin = r.modpack().id().split('+').any(|id| id == "northstar-mille-lacs-basin-v1");
    let mut checked = 0;
    for (map, entries) in changes {
        for (label, (_, pages)) in entries {
            // On the Basin release several native conversations continue
            // in staged scenes that use the same labels as the earlier pack.
            let pages = if basin {
                story["character_dialogue"][&map].get(&label)
                    .or_else(|| story["scene_dialogue"].get(&label))
                    .or_else(|| story["ice_broadcast"].get(&label))
                    .map(|source| serde_json::from_value(source.clone()).expect("Basin pages"))
                    .unwrap_or(pages)
            } else {
                pages
            };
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
                    let prefix = actual
                        .last_mut()
                        .expect("partner name follows a text prefix");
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
