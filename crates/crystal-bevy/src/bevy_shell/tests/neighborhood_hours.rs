//! Native before/after camera anchors for the smaller towns. Keep numeric
//! slots and local sprite scripts comparable to both prior Guide manifests.
use std::path::PathBuf;

use crystal_core::save;
use crystal_core::systems::map_context;
use crystal_core::systems::time::GameDate;
use crystal_core::world::session::OverworldSession;
use serde_json::Value;

use super::super::winona::at;
use super::VisibleShellController;
use super::{arrival, badge_trails, fixture, output, overworld_explorer, talk};

const STREETS: [(&str, &str, (i16, i16)); 8] = [
    ("MnWinona", "winona", (10, 10)),
    ("MnRochester", "rochester", (8, 10)),
    ("MnBemidji", "bemidji", (8, 26)),
    ("MnMankato", "mankato", (14, 10)),
    ("MnLeechLake", "leech-lake", (31, 19)),
    ("MnGrandRapids", "grand-rapids", (15, 22)),
    ("MnMoorhead", "moorhead", (18, 17)),
    ("MnInternationalFalls", "international-falls", (20, 13)),
];

const VISITS: [(&str, &str, (i16, i16), (i16, i16), &str); 4] = [
    (
        "MnWinonaStation",
        "room-mnwinonastation",
        (8, 14),
        (7, 14),
        "MN_W_COMMUTER",
    ),
    (
        "MnWinonaMart",
        "room-mnwinonamart",
        (5, 3),
        (5, 2),
        "MN_W_MART_FAN",
    ),
    (
        "MnRochesterFossilLab",
        "room-mnrochesterfossillab",
        (3, 6),
        (2, 6),
        "MN_RC_FOSSIL_KID",
    ),
    (
        "MnMankatoPress",
        "room-mnmankatopress",
        (10, 5),
        (10, 4),
        "MN_NEIGHBOR_MANKATO_INK",
    ),
];

pub(super) fn enter_at_hour(c: &mut VisibleShellController, hour: u8) {
    c.shell
        .shell
        .update_clock_from_datetime(GameDate::new(2000, 1, 1), hour, 0, 0)
        .expect("set town clock");
    overworld_explorer::refresh_street_roster(c);
}

#[test]
#[ignore = "needs MN_BADGE_TRAILS_PACK and NORTHSTAR_HOMES_DIR"]
fn neighborhood_cameras() -> anyhow::Result<()> {
    let (root, r) = badge_trails::load();
    let dir = output();
    let mut slugs = Vec::new();
    for (map, slug, stand) in STREETS {
        let mut c = fixture(&root, &r, map, stand);
        enter_at_hour(&mut c, 12);
        let _ = arrival(c, &dir, slug);
        slugs.push(slug);
    }
    for (map, slug, stand, target, script) in VISITS {
        let mut c = fixture(&root, &r, map, stand);
        enter_at_hour(&mut c, 12);
        let mut c = arrival(c, &dir, slug);
        assert!(talk(&mut c, target).contains(script), "{map} visitor");
        at(&mut c, map, stand);
        println!("{map} {script} spoke at {target:?}");
        slugs.push(slug);
    }
    overworld_explorer::review_views(&root, &r, &dir, &slugs)?;
    Ok(())
}

#[test]
#[ignore = "needs the hosted pack and both prior native Guide manifests"]
fn neighborhood_checkpoints() -> anyhow::Result<()> {
    let (root, r) = badge_trails::load();
    let dir = output();
    for release in ["2304", "2305"] {
        let manifest: Value = serde_json::from_slice(&std::fs::read(PathBuf::from(
            std::env::var_os(format!("NORTHSTAR_GUIDE_{release}")).expect("prior Guide"),
        ))?)?;
        let maps = manifest["maps"].as_array().expect("maps");
        for (map, slug, stand) in STREETS
            .into_iter()
            .chain(VISITS.map(|(map, slug, stand, _, _)| (map, slug, stand)))
        {
            let v = maps.iter().find(|v| v["id"] == slug).expect("prior map");
            let source = v["actors"]["day"]["sources"]
                .as_object()
                .expect("source events");
            let mut c = fixture(&root, &r, map, stand);
            let room = &r.data().maps[map];
            let mut prior = room.objects[..source.len()].to_vec();
            for (i, person) in prior.iter_mut().enumerate() {
                let o = &source[&format!("{map}:object:{}", i + 1)];
                assert_eq!(o["script"], person.script);
                assert_eq!(o["local"], serde_json::json!([person.x, person.y]));
                assert_eq!(o["movement"], person.spritemovedata);
                person.hram_y = o["schedule"][1].as_i64().expect("time mask") as i16;
            }
            for hour in [7, 12, 22] {
                enter_at_hour(&mut c, hour);
                let mut state = c.shell.shell.session().state().clone();
                let expected = c.shell.shell.session().overworld();
                let mut old = OverworldSession::with_events_and_objects(
                    expected.map.clone(),
                    expected.map_events.clone(),
                    prior.clone(),
                    expected.tileset.clone(),
                    expected.player.tile,
                );
                old.set_time(hour, state.time.time_of_day);
                old.sync_event_flag_memory(&state.flags);
                map_context::sync_state_object_overrides(&mut state, &old).expect("prior roster");
                let path = dir.join(format!(
                    "temp-{release}-{map}-{}.crystalsave",
                    std::process::id()
                ));
                assert!(!path.exists());
                save::write_save_game_for_modpack(
                    &path,
                    state.clone(),
                    r.modpack(),
                    &r.pack_identity().content_hash,
                )
                .expect("disposable save");
                let result = r.load_save(&path);
                std::fs::remove_file(&path)?;
                let loaded = result?;
                assert_eq!(loaded.flags, state.flags);
                assert_eq!(loaded.badges, state.badges);
                let restored = r.resume_overworld_session(&root, loaded)?;
                let world = restored.overworld();
                assert_eq!(world.player.tile, expected.player.tile);
                for (i, a) in room.objects.iter().enumerate() {
                    if a.hram_x == -1
                        && a.hram_y != -1
                        && (a.script.starts_with("MN_NEIGHBOR_")
                            || a.script.starts_with("MN_W_")
                            || a.script.starts_with("MN_RC_"))
                    {
                        assert_eq!(
                            world.object_has_loaded_struct(i),
                            expected.object_has_loaded_struct(i),
                            "{map} {} {hour}",
                            a.script
                        );
                    }
                    if let Some(id) = a.object_identifier.as_deref()
                        && let Some(slot) = old.object_struct_slot(id)
                        && expected.is_object_visible(a)
                    {
                        assert_eq!(world.object_struct_slot(id), Some(slot), "{map} {id} slot");
                    }
                }
                println!(
                    "{release} {map} {hour}h retained {} earlier object IDs, player {stand:?}",
                    prior.len()
                );
            }
        }
    }
    Ok(())
}
