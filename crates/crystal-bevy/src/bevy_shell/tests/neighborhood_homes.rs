//! Local door-to-door checks of the two early towns, using only seeded
//! positions. No playthrough, player files, trainer battles or field moves.
use std::path::{Path, PathBuf};

#[path = "neighborhood_hours.rs"]
mod hours;

use bevy::prelude::{Assets, Image, Mut};
use crystal_core::input::GameButton;
use crystal_core::save;
use crystal_core::state::OverworldMemory;
use crystal_core::systems::map_context;
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::OverworldSession;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

use super::super::{BevyRuntimeShell, VisibleShellController};
use super::interior_life::{collision, fixture, talk, target_name, walk};
use super::native_city_ports::city_port;
use super::winona::{at, travel};
use super::{
    badge_trails, menu_render_test_app, overworld_explorer, pokemon_overworld_context_canvas_scaled,
};

const VIEWS: [&str; 8] = [
    "winona",
    "rochester",
    "room-mnwinonanethouse",
    "room-mnwinonaquilthouse",
    "room-mnwinonabirdhouse",
    "room-mnrochesterteahouse",
    "room-mnrochestercamerahouse",
    "room-mnrochesterbikehouse",
];

fn output() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("NORTHSTAR_HOMES_DIR").expect("review directory"));
    std::fs::create_dir_all(&dir).expect("review directory");
    dir
}

#[test]
#[ignore = "needs MN_BADGE_TRAILS_PACK and NORTHSTAR_HOMES_DIR"]
fn guide() -> anyhow::Result<()> {
    let (root, r) = badge_trails::load();
    let dir = output();
    overworld_explorer::review_views(&root, &r, &dir, &VIEWS)?;
    let review: Value =
        serde_json::from_slice(&std::fs::read(dir.join("guide/review-catalog.json"))?)?;
    let views = review["views"].as_array().expect("catalog views");
    for (map, slug, skip) in [("MnWinona", "winona", 10), ("MnRochester", "rochester", 12)] {
        let town = &r.data().maps[map];
        let public = views.iter().find(|v| v["id"] == slug).expect("Guide town");
        for pair in town.events.warps[skip..].chunks_exact(2) {
            let door = &pair[0];
            let name = target_name(&r, &door.target_map);
            let id = format!("room-{}", name.to_ascii_lowercase());
            let room = &r.data().maps[&name];
            let inside = views.iter().find(|v| v["id"] == id).expect("Guide home");
            assert!(
                public["exits"]
                    .as_array()
                    .expect("town links")
                    .iter()
                    .any(|e| e["to"] == id && e["x"] == door.x && e["y"] == door.y)
            );
            for mat in &room.events.warps[..2] {
                assert!(
                    inside["exits"]
                        .as_array()
                        .expect("home links")
                        .iter()
                        .any(|e| e["to"] == slug && e["x"] == mat.x && e["y"] == mat.y)
                );
            }
            println!("Guide {slug} ({},{}) -> {id} -> both mats", door.x, door.y);
        }
    }
    Ok(())
}

fn arrival(c: VisibleShellController, dir: &Path, name: &str) -> VisibleShellController {
    let mut app = menu_render_test_app(c.shell);
    app.update();
    app.update();
    assert_eq!(app.world().resource::<BevyRuntimeShell>().last_error, None);
    let lcd = app
        .world_mut()
        .resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 4)
        });
    assert_eq!(lcd.dimensions(), (160, 144));
    lcd.save(dir.join(format!("{name}.png")))
        .expect("native arrival");
    image::imageops::resize(&lcd, 640, 576, image::imageops::FilterType::Nearest)
        .save(dir.join(format!("{name}-4x.png")))
        .expect("player view");
    VisibleShellController {
        shell: app.world_mut().remove_resource().expect("resume fixture"),
    }
}

fn street_walk(c: &mut VisibleShellController, r: &CrystalRuntime, target: (i16, i16)) {
    let map = c.snapshot().expect("street").overworld.map_name;
    for _ in 0..256 {
        let now = c.snapshot().expect("native walking").overworld;
        assert_eq!(now.map_name, map);
        if (now.tile.x, now.tile.y) == target {
            return;
        }
        if let Some(step) =
            super::northstar_ice_lair::path(c, r, target).and_then(|steps| steps.first().copied())
        {
            super::winona::press(c, step);
        } else {
            c.wait_frames(16).expect("pass another walker");
        }
    }
    panic!("{map} cannot reach {target:?}");
}

#[test]
#[ignore = "needs MN_BADGE_TRAILS_PACK and NORTHSTAR_HOMES_DIR"]
fn doors_and_conversations() {
    let (root, r) = badge_trails::load();
    let dir = output();
    for (map, start, warps, people, total) in [
        ("MnWinona", (7, 8), 10, 7, 17),
        ("MnRochester", (39, 18), 12, 4, 19),
    ] {
        let town = &r.data().maps[map];
        assert_eq!(town.events.warps.len(), warps + 6);
        assert_eq!(town.objects.len(), total);
        let mut c = fixture(&root, &r, map, start);
        for pair in town.events.warps[warps..].chunks_exact(2) {
            let name = target_name(&r, &pair[0].target_map);
            let room = &r.data().maps[&name];
            let (outside, inside) = city_port(&r, map, &name);
            assert!(!room.objects.is_empty());
            for (side, mat) in room.events.warps[..2].iter().enumerate() {
                assert_eq!(mat.target_warp_id, pair[1].index as i16);
                street_walk(&mut c, &r, outside);
                travel(&mut c, GameButton::Up, &name, inside);
                if side == 0 {
                    c = arrival(c, &dir, &name);
                    for person in &room.objects {
                        assert_eq!(person.object_type, "OBJECTTYPE_SCRIPT");
                        let (x, y) = (person.x as i16, person.y as i16);
                        let stand = [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)]
                            .into_iter()
                            .find(|&p| collision(&r, room, p) == Some("FLOOR"))
                            .expect("conversation");
                        walk(&mut c, &r, stand);
                        let reply = talk(&mut c, (x, y));
                        assert!(
                            reply.contains(&format!("{}Text", person.script)),
                            "{name} {reply}"
                        );
                        println!("{name} {} talked", person.script);
                    }
                }
                walk(&mut c, &r, (mat.x as i16, mat.y as i16));
                at(&mut c, map, outside);
                println!("{name} {inside:?} mat {} -> {map} {outside:?}", mat.index);
            }
        }
        for person in &town.objects[people..] {
            assert_eq!(person.object_type, "OBJECTTYPE_SCRIPT");
            let tile = (person.x as i16, person.y as i16);
            street_walk(&mut c, &r, (tile.0 - 1, tile.1));
            // Walking samples the real system clock at every controller input.
            // Set up the visit at the chosen hour once we reach the doorstep.
            let hour = match person.hram_y {
                1 => 7,
                4 => 22,
                _ => 12,
            };
            hours::enter_at_hour(&mut c, hour);
            assert!(
                c.shell
                    .shell
                    .session()
                    .overworld()
                    .object_struct_slot(&person.script)
                    .is_some(),
                "{} missing at {hour}h",
                person.script
            );
            let reply = talk(&mut c, tile);
            assert!(
                reply.contains(&format!("{}Text", person.script)),
                "{map} {reply}"
            );
            println!("{map} {hour}h {tile:?} {} talked", person.script);
        }
        for pair in town.events.warps[..warps].chunks_exact(2) {
            let here = (pair[1].x as i16, pair[1].y as i16);
            street_walk(&mut c, &r, here);
            at(&mut c, map, here);
        }
        let end = if map == "MnWinona" { (4, 18) } else { (0, 19) };
        street_walk(&mut c, &r, end);
        at(&mut c, map, end);
    }
}

#[test]
#[ignore = "needs MN_BADGE_TRAILS_PACK"]
fn prior_street_checkpoints() {
    let (root, r) = badge_trails::load();
    for (map, start, actors, warps) in
        [("MnWinona", (7, 8), 7, 10), ("MnRochester", (15, 8), 4, 12)]
    {
        let town = &r.data().maps[map];
        let c = fixture(&root, &r, map, start);
        let mut old = c.shell.shell.session().state().clone();
        for (from, to) in town.events.warps[warps..]
            .chunks_exact(2)
            .map(|p| {
                (
                    (p[0].x as i16, p[0].y as i16 - 1),
                    (p[1].x as i16, p[1].y as i16),
                )
            })
            .chain(
                town.objects[actors..]
                    .iter()
                    .map(|o| ((o.x as i16, o.y as i16), (o.x as i16 - 1, o.y as i16))),
            )
            .chain([(start, start)])
        {
            let prior = c.shell.shell.session().overworld();
            let present = town.objects[actors..]
                .iter()
                .find(|o| (o.x as i16, o.y as i16) == from)
                .map(|o| prior.is_object_visible(o));
            let to = if present == Some(false) { from } else { to };
            let mut roster = OverworldSession::with_events_and_objects(
                prior.map.clone(),
                prior.map_events.clone(),
                prior.objects[..actors].to_vec(),
                prior.tileset.clone(),
                TilePosition::new(from.0, from.1),
            );
            roster.finish_map_object_setup().expect("old neighborhood");
            map_context::sync_state_object_overrides(&mut old, &roster).expect("prior roster");
            let OverworldMemory::Active { tile, .. } = &mut old.overworld else {
                panic!("active town")
            };
            *tile = roster.player.tile;
            let path = std::env::temp_dir().join(format!(
                "northstar-{map}-{}-{}-{}.crystalsave",
                std::process::id(),
                from.0,
                from.1
            ));
            assert!(!path.exists());
            save::write_save_game_for_modpack(
                &path,
                old.clone(),
                r.modpack(),
                &r.pack_identity().content_hash,
            )
            .expect("disposable prior checkpoint");
            let loaded = r.load_save(&path);
            std::fs::remove_file(path).expect("remove checkpoint");
            let state = loaded.expect("resume prior street");
            assert_eq!(state.flags, old.flags);
            assert_eq!(state.badges, old.badges);
            assert_eq!(state.storage, old.storage);
            let resumed = r.resume_overworld_session(&root, state).expect("Continue");
            assert_eq!(
                resumed.overworld().player.tile,
                TilePosition::new(to.0, to.1)
            );
            if let Some(person) = town.objects[actors..]
                .iter()
                .find(|a| (a.x as i16, a.y as i16) == from)
            {
                assert_eq!(
                    resumed
                        .overworld()
                        .object_struct_slot(&person.script)
                        .is_some(),
                    present.expect("street resident"),
                    "{} has the wrong schedule on Continue",
                    person.script
                );
            }
            println!("{map} Continue {from:?} -> {to:?}");
        }
    }
}
