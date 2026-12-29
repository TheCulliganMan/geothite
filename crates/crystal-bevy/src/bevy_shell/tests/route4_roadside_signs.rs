//! Actual native installed Rose Walk: restore both public walking lanes,
//! read the unchanged sign scripts from their new grass shoulders.
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::{
    input::GameButton::{A, Left, Up},
    world::{
        collision::{permissions, sample_collision, sample_raw_collision},
        map::TilePosition,
    },
};
use crystal_runtime::CrystalRuntime;
use serde_json::json;
use sha2::{Digest, Sha256};

use super::super::{
    interior_life::fixture,
    winona::{at, press, travel},
};

const MAP: &str = "MnR04C00R00";
const SITE: [(&str, (i16, i16), (i16, i16), (i16, i16)); 2] = [
    ("MN_R04_GARDEN_SIGN", (12, 8), (11, 12), (12, 12)),
    ("MN_R04_BRIDGE_SIGN", (36, 14), (35, 14), (36, 14)),
];
const SIGN: [u8; 16] = [2, 2, 0x45, 0x46, 2, 2, 0x55, 0x56, 2, 2, 2, 2, 2, 2, 2, 2];

// The original Guide marker was the old board coordinate, not an immutable
// landmark. Keep the bridge landmark itself and publish the actual two reads.
pub(super) fn project_guide_signs(
    manifest: &mut serde_json::Value,
    runtime: &CrystalRuntime,
) -> Result<()> {
    let Some(room) = runtime.data().maps.get(MAP) else {
        return Ok(());
    };
    if room.blocks.get(6 * 28 + 5) != Some(&0x73) || room.blocks.get(7 * 28 + 17) != Some(&0x73) {
        return Ok(());
    }
    let Some(view) = manifest["maps"]
        .as_array_mut()
        .context("Guide views")?
        .iter_mut()
        .find(|v| v["id"] == "route-4")
    else {
        return Ok(());
    };
    let section = view["sections"]
        .as_array()
        .context("Route 4 Guide sections")?
        .iter()
        .find(|s| s["map"] == MAP)
        .context("Route 4 Guide section")?;
    let (left, top) = (
        section["x"].as_u64().context("section x")?,
        section["y"].as_u64().context("section y")?,
    );
    let pins = view["landmarks"]
        .as_array_mut()
        .context("Route 4 Guide landmarks")?;
    for (name, script) in [("Rose Walk", SITE[0].0), ("Bridge sign", SITE[1].0)] {
        let event = room
            .events
            .bg_events
            .iter()
            .find(|e| e.script == script && e.event_type == "BGEVENT_READ")
            .context("installed Route 4 roadside sign")?;
        let pin = json!({"name":name,"x":left+u64::from(event.x),"y":top+u64::from(event.y)});
        if let Some(old) = pins.iter_mut().find(|v| v["name"] == name) {
            *old = pin;
        } else {
            pins.push(pin);
        }
    }
    Ok(())
}
#[test]
#[ignore = "requires current written Northstar A968 Rose Walk preimage in CRYSTAL_WINONA_TEST_PACK"]
fn route4_side_signs_restore_two_native_lanes_read_exact_scripts_and_keep_guide_geometry()
-> Result<()> {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_WINONA_TEST_PACK").context("current pack")?)
        .canonicalize()?;
    let root = AssetRoot::new(path.parent().context("pack parent")?);
    let loaded = read_loaded_verified_compiled_game_pack(path)?;
    let raw = &loaded.pack().data().maps[MAP];
    let raw_bytes: Vec<_> = raw
        .blocks
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<std::result::Result<_, _>>()?;
    assert_eq!(
        format!("{:x}", Sha256::digest(&raw_bytes)),
        "67c7ff21a8b7bc0a802a1686347bcdf042ce34e08ce67413ca9799fb0195255d"
    );
    let original_layout = loaded
        .pack()
        .runtime_files()
        .get("data/tilesets/mn_river_park_metatiles.bin")
        .context("original bank")?
        .clone();
    let original_actors = raw
        .objects
        .iter()
        .map(|o| o.script.clone())
        .collect::<Vec<_>>();
    let original_warps = raw.events.warps.clone();
    let original_connections = raw.attributes.connections.clone();
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    let room = &runtime.data().maps[MAP];
    let live = runtime.data().overworld_map(MAP)?;
    assert_eq!((live.width, live.height), (28, 18));
    assert_eq!(live.metatile_ids, room.blocks);
    assert_eq!(room.events.warps, original_warps);
    assert_eq!(room.attributes.connections, original_connections);
    assert!(
        original_actors
            .iter()
            .all(|id| room.objects.iter().any(|a| &a.script == id))
    );
    assert!((3..=6).all(|i| {
        room.objects
            .iter()
            .filter(|a| a.script == format!("MN_R04_T{i:02}"))
            .count()
            == 1
    }));
    let bank = &runtime.data().tilesets["mn_river_park"];
    assert_eq!(bank.collision["73"], ["FLOOR", "WALL", "FLOOR", "FLOOR"]);
    assert_eq!(bank.collision["01"], ["FLOOR"; 4]);
    assert_eq!(bank.collision["02"], ["FLOOR"; 4]);
    let layout = runtime
        .runtime_file("data/tilesets/mn_river_park_metatiles.bin")
        .context("effective native art")?;
    assert_eq!(&layout[..original_layout.len()], original_layout.as_slice());
    assert_eq!(&layout[0x73 * 16..], &SIGN);
    let collision_file: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_slice(
        runtime
            .runtime_file("data/tilesets/mn_river_park.json")
            .context("effective native collision file")?,
    )?;
    assert_eq!(collision_file, bank.collision);
    // The Guide exporter uses this exact live map and complete effective event
    // program fingerprint, not the original compiled map block payload.
    let mut guide = json!({"maps":[{"id":"route-4","sections":[{"map":MAP,"width":56,"height":36,"x":0,"y":0}],"landmarks":[{"name":"Rose Walk","x":12,"y":8},{"name":"Park Pond Bridge","x":28,"y":18},{"name":"Picnic area","x":42,"y":24}]}]});
    project_guide_signs(&mut guide, &runtime)?;
    project_guide_signs(&mut guide, &runtime)?;
    let pins = guide["maps"][0]["landmarks"]
        .as_array()
        .context("effective sign pins")?;
    assert_eq!(pins.len(), 4);
    assert!(pins.contains(&json!({"name":"Rose Walk","x":11,"y":12})));
    assert!(pins.contains(&json!({"name":"Bridge sign","x":35,"y":14})));
    assert!(pins.contains(&json!({"name":"Park Pond Bridge","x":28,"y":18})));
    assert!(pins.contains(&json!({"name":"Picnic area","x":42,"y":24})));
    assert_eq!(
        super::guide_catalog::fingerprint(&runtime, &guide)?.len(),
        64
    );
    let tiles = runtime.data().tileset_collision("mn_river_park")?;
    // Reverse only the four approved effective map cells; prove the native
    // dry walking graph retains every previously reachable public surface.
    let mut previous = live.clone();
    for (_, old, new, _) in SITE {
        let i = |(x, y): (i16, i16)| (y as usize / 2) * 28 + x as usize / 2;
        previous.metatile_ids[i(old)] = 0x15;
        previous.metatile_ids[i(new)] = 2;
    }
    use std::collections::{BTreeMap, BTreeSet, VecDeque};
    let floor = |m: &crystal_core::world::map::OverworldMapData| -> BTreeSet<(i16, i16)> {
        (0..56)
            .flat_map(|x| (0..36).map(move |y| (x, y)))
            .filter(|&(x, y)| {
                sample_raw_collision(m, &tiles, TilePosition::new(x, y))
                    .is_some_and(|s| s.permission == permissions::FLOOR)
            })
            .collect()
    };
    let before_floor = floor(&previous);
    let after_floor = floor(&live);
    let lost = SITE.iter().map(|s| s.2).collect::<BTreeSet<_>>();
    let gained = SITE.iter().map(|s| s.1).collect::<BTreeSet<_>>();
    assert_eq!(
        before_floor
            .difference(&after_floor)
            .copied()
            .collect::<BTreeSet<_>>(),
        lost
    );
    assert_eq!(
        after_floor
            .difference(&before_floor)
            .copied()
            .collect::<BTreeSet<_>>(),
        gained
    );
    let flood = |set: &BTreeSet<(i16, i16)>, start| {
        let mut visited = BTreeMap::from([(start, 0usize)]);
        let mut queue = VecDeque::from([start]);
        while let Some((x, y)) = queue.pop_front() {
            let distance = visited[&(x, y)];
            for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if set.contains(&p) && !visited.contains_key(&p) {
                    visited.insert(p, distance + 1);
                    queue.push_back(p);
                }
            }
        }
        visited
    };
    for start in [(0, 18), (55, 18), (12, 12), (12, 9), (36, 15)] {
        let a = flood(&before_floor, start);
        let b = flood(&after_floor, start);
        assert!(
            a.keys()
                .filter(|p| !lost.contains(*p))
                .all(|p| b.contains_key(p)),
            "roadside sign cannot disconnect any other dry surface"
        );
        assert_eq!(
            a.get(&(55, 18)),
            b.get(&(55, 18)),
            "same dry route length from {start:?}"
        );
    }
    for (script, old, new, read) in SITE {
        let point = |(x, y)| TilePosition::new(x, y);
        let permission = |p| {
            sample_raw_collision(&live, &tiles, point(p))
                .expect("Route 4 collision")
                .permission
        };
        for y in old.1 - 1..=old.1 + 1 {
            for x in old.0..=old.0 + 1 {
                assert_eq!(
                    permission((x, y)),
                    permissions::FLOOR,
                    "public lane ({x},{y})"
                );
            }
        }
        assert_eq!(permission(new), permissions::WALL);
        for p in [
            (new.0 - 1, new.1),
            (new.0 - 1, new.1 + 1),
            (new.0, new.1 + 1),
            read,
        ] {
            assert_eq!(permission(p), permissions::FLOOR, "off-lane backing {p:?}");
        }
        let event = room
            .events
            .bg_events
            .iter()
            .filter(|e| e.script == script)
            .collect::<Vec<_>>();
        assert_eq!(event.len(), 1);
        assert_eq!((event[0].x as i16, event[0].y as i16), new);
        assert_eq!(event[0].event_type, "BGEVENT_READ");
        assert_eq!(
            room.map_event_section_commands
                .iter()
                .filter(|e| e.command == "bg_event"
                    && e.args
                        == [
                            new.0.to_string(),
                            new.1.to_string(),
                            "BGEVENT_READ".into(),
                            script.into()
                        ])
                .count(),
            1
        );
        assert!(
            room.script_text_bodies
                .contains_key(&format!("{script}Text"))
        );
        let mut walker = fixture(&root, &runtime, MAP, (old.0, old.1 + 1));
        travel(&mut walker, Up, MAP, old);
        let mut reader = fixture(&root, &runtime, MAP, read);
        press(&mut reader, Left);
        at(&mut reader, MAP, read);
        let interaction = reader
            .shell
            .shell
            .current_overworld_interaction_checked()?
            .context("actual roadside read")?;
        assert_eq!(interaction.script, script);
        assert_eq!(interaction.target_tile, point(new));
        press(&mut reader, A);
        let snapshot = reader.snapshot()?;
        assert!(snapshot.ui.text_window_open);
        assert_eq!(
            snapshot.ui.text.as_ref().context("native page")?.label,
            format!("{script}Text")
        );
        let session = reader.shell.shell.session().overworld();
        assert_eq!(
            sample_collision(&session.map, &session.tileset, point(new))
                .unwrap()
                .permission,
            permissions::WALL
        );
    }
    #[cfg(feature = "voxel-view")]
    native_sign_frames(&root, &runtime)?;
    Ok(())
}

#[cfg(feature = "voxel-view")]
fn native_sign_frames(root: &AssetRoot, runtime: &CrystalRuntime) -> Result<()> {
    use crate::bevy_shell::{
        BevyRuntimeShell, NativeRtcSource, mark_runtime_snapshot_dirty, publish_visual_world_frame,
        render_playfield,
    };
    use bevy::prelude::{Assets, IVec2, Image, IntoScheduleConfigs, Update};
    use crystal_core::{
        northstar::winter_water,
        systems::time::{GameDate, TimeState},
    };
    use crystal_render_api::VisualWorldFrame;
    use crystal_runtime::RuntimeRtcSample;
    let warm = GameDate::new(2026, 7, 1);
    let cold = (1..=28)
        .find_map(|day| {
            let date = GameDate::new(2026, 1, day);
            let mut time = TimeState::default();
            time.update_server_datetime(date, 12, 0, 0);
            winter_water::snow_cover(&time).then_some(date)
        })
        .context("actual winter cover")?;
    for (date, snow) in [(warm, false), (cold, true)] {
        for (script, old, new, read) in SITE {
            let rtc = RuntimeRtcSample {
                date,
                hour: 12,
                minute: 0,
                second: 0,
            };
            let mut c = fixture(root, runtime, MAP, read);
            c.shell.shell.update_clock_from_datetime(date, 12, 0, 0)?;
            mark_runtime_snapshot_dirty(&mut c.shell);
            let mut app = super::super::menu_render_test_app(c.shell);
            app.insert_resource(NativeRtcSource::fixed(rtc))
                .init_resource::<VisualWorldFrame>()
                .add_systems(Update, publish_visual_world_frame.after(render_playfield));
            app.update();
            app.update();
            let world = app.world();
            let frame = world.resource::<VisualWorldFrame>();
            assert!(frame.active && frame.map_id.as_ref() == MAP);
            assert_eq!(frame.snow_ground, Some(snow));
            let shell = world.resource::<BevyRuntimeShell>();
            assert!(shell.last_error.is_none());
            let before = shell.shell.snapshot()?.state_checksum;
            let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
                frame,
                world.resource::<Assets<Image>>(),
            )
            .map_err(|e| anyhow::anyhow!("actual native roadside sign mesh: {e:?}"))?;
            let mut cells = [false; 4];
            let mut former = [false; 4];
            for (i, t) in frame.tiles.iter().enumerate() {
                if frame.source_map_at(t.column, t.row) != MAP
                    || frame.scenery_map_at(t.column, t.row) != MAP
                {
                    continue;
                }
                let p = frame.source_grid_origin_at(t.column, t.row)
                    + IVec2::new(t.column as i32, t.row as i32);
                let [x, y] = p.to_array();
                let locate = |(px, py): (i16, i16)| {
                    let dx = x - i32::from(px) * 2;
                    let dy = y - i32::from(py) * 2;
                    ((0..2).contains(&dx) && (0..2).contains(&dy)).then_some((dy * 2 + dx) as usize)
                };
                if let Some(q) = locate(new) {
                    assert_eq!(t.source.tileset_id.as_ref(), "mn_river_park");
                    assert_eq!(t.source.metatile_id, 0x73);
                    assert_eq!(t.source.tile_index, [0x45, 0x46, 0x55, 0x56][q]);
                    assert_eq!(
                        mesh.authored_cells[i],
                        Some("outdoor-sign/park-frame"),
                        "{script} {snow} {q}"
                    );
                    cells[q] = true;
                }
                if let Some(q) = locate(old) {
                    assert_ne!(
                        mesh.authored_cells[i],
                        Some("outdoor-sign/park-frame"),
                        "ghost sign at former lane"
                    );
                    assert_eq!(t.source.metatile_id, 1);
                    former[q] = true;
                }
            }
            assert!(
                cells.into_iter().all(|x| x) && former.into_iter().all(|x| x),
                "{script}: complete actual native sign and former lane observed"
            );
            assert_eq!(before, shell.shell.snapshot()?.state_checksum);
        }
    }
    Ok(())
}
