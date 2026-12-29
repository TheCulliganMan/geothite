//! Real installed Route Four receipt: written and effective Rose Walk maps
//! intentionally differ. No synthesized terrain or progression.
use super::super::{
    BevyRuntimeShell, NativeRtcSource, mark_runtime_snapshot_dirty, publish_visual_world_frame,
    render_playfield,
};
use super::interior_life::fixture;
use bevy::prelude::{Assets, IVec2, Image, IntoScheduleConfigs, Update};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::systems::time::GameDate;
use crystal_core::world::{
    collision::{permissions, sample_collision, sample_raw_collision},
    map::TilePosition,
};
use crystal_render_api::VisualWorldFrame;
use crystal_runtime::{CrystalRuntime, RuntimeRtcSample};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::PathBuf};
const MAP: &str = "MnR04C00R00";
const OWNER: &str = "northstar/formal-north-pool";

#[test]
#[ignore = "requires current written Northstar pack (A968 Rose Walk preimage) in CRYSTAL_WINONA_TEST_PACK"]
fn rose_walk_effective_north_pool_keeps_native_collision_and_authored_mesh_claims() {
    let path = PathBuf::from(
        std::env::var_os("CRYSTAL_WINONA_TEST_PACK").expect("written Northstar pack"),
    )
    .canonicalize()
    .unwrap();
    let root = AssetRoot::new(path.parent().unwrap());
    let loaded = read_loaded_verified_compiled_game_pack(path).expect("verified written pack");
    println!(
        "Rose Walk review pack SHA {:x}",
        Sha256::digest(loaded.bytes())
    );
    let raw = &loaded.pack().data().maps[MAP];
    assert_eq!((raw.attributes.width, raw.attributes.height), (28, 18));
    assert_eq!(raw.attributes.tileset_name, "mn_river_park");
    let bytes = raw
        .blocks
        .iter()
        .map(|&b| u8::try_from(b).unwrap())
        .collect::<Vec<_>>();
    // Exact A968 raw map preimage, independent of unrelated pack changes.
    assert_eq!(
        format!("{:x}", Sha256::digest(bytes)),
        "67c7ff21a8b7bc0a802a1686347bcdf042ce34e08ce67413ca9799fb0195255d"
    );
    assert!(
        loaded
            .pack()
            .report()
            .manifests
            .iter()
            .any(|m| m == "northstar-echoes-v1")
    );
    for z in 4..=7 {
        assert_eq!(raw.blocks[z * 28 + 12], 0x41);
        assert_eq!(raw.blocks[z * 28 + 16], 0x42);
    }
    assert!((3..=6).all(|n| !raw.trainer_scripts.contains_key(&format!("MN_R04_T{n:02}"))));
    let runtime =
        CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("materialized runtime");
    let map = &runtime.data().maps[MAP];
    let expected = [
        [0x08, 0x44, 0x44, 0x44, 0x09],
        [7; 5],
        [1, 7, 7, 7, 1],
        [7; 5],
        [7; 5],
        [0x40, 0x46, 0x46, 0x46, 0x40],
    ];
    for (z, row) in expected.iter().enumerate() {
        assert_eq!(
            &map.blocks[(z + 3) * 28 + 12..(z + 3) * 28 + 17],
            row,
            "effective north pool row {}",
            z + 3
        );
    }
    for n in 3..=6 {
        let id = format!("MN_R04_T{n:02}");
        assert!(map.trainer_scripts.contains_key(&id));
        assert_eq!(map.objects.iter().filter(|o| o.script == id).count(), 1);
    }
    let bank = &runtime.data().tilesets[&map.attributes.tileset_name].collision;
    for (block, role) in [
        ("07", "WATER_21"),
        ("01", "FLOOR"),
        ("41", "WALL"),
        ("42", "WALL"),
        ("08", "WALL"),
        ("09", "WALL"),
        ("44", "WALL"),
        ("46", "WALL"),
    ] {
        assert_eq!(
            bank[block].iter().map(String::as_str).collect::<Vec<_>>(),
            [role; 4]
        );
    }
    assert_eq!(
        bank["40"].iter().map(String::as_str).collect::<Vec<_>>(),
        ["WALL", "WALL", "FLOOR", "FLOOR"]
    );
    let layout = runtime
        .runtime_file("data/tilesets/mn_river_park_metatiles.bin")
        .expect("actual glyph layout");
    assert_eq!(&layout[7 * 16..8 * 16], &[0x14; 16]);
    assert_eq!(
        &layout[16..32],
        &[0, 22, 0, 22, 6, 0, 6, 0, 0, 22, 0, 22, 6, 0, 6, 0]
    );
    let rtc = RuntimeRtcSample {
        date: GameDate::new(2026, 7, 1),
        hour: 12,
        minute: 0,
        second: 0,
    };
    let (mut owned, mut public, mut wet, mut pier) = (
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
    );
    // Two actual dry piers and bridge. Only stationary fixture views, no steps.
    for at in [(24, 10), (32, 10), (28, 19)] {
        let mut c = fixture(&root, &runtime, MAP, at);
        c.shell
            .shell
            .update_clock_from_datetime(rtc.date, rtc.hour, rtc.minute, rtc.second)
            .unwrap();
        mark_runtime_snapshot_dirty(&mut c.shell);
        let mut app = super::menu_render_test_app(c.shell);
        app.insert_resource(NativeRtcSource::fixed(rtc))
            .init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let world = app.world();
        let f = world.resource::<VisualWorldFrame>();
        assert!(f.active && f.map_id.as_ref() == MAP);
        assert_eq!(f.snow_ground, Some(false));
        let shell = world.resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        let before = shell.shell.snapshot().unwrap().state_checksum;
        let session = shell.shell.session().overworld();
        assert_eq!(session.map.name, MAP);
        // Entire actual runtime movement-quarter matrix, never visual color.
        for y in 6..18 {
            for x in 24..34 {
                let p = TilePosition::new(x, y);
                let b = expected[(y / 2 - 3) as usize][(x / 2 - 12) as usize];
                let role = &bank[&format!("{b:02x}")][((y % 2) * 2 + x % 2) as usize];
                let permission = match role.as_str() {
                    "WATER_21" => permissions::WATER_21,
                    "FLOOR" => permissions::FLOOR,
                    "WALL" => permissions::WALL,
                    other => panic!("unexpected north pool role {other}"),
                };
                assert_eq!(
                    sample_raw_collision(&session.map, &session.tileset, p)
                        .unwrap()
                        .permission,
                    permission,
                    "raw {x},{y}"
                );
                assert_eq!(
                    sample_collision(&session.map, &session.tileset, p)
                        .unwrap()
                        .permission,
                    permission,
                    "clear {x},{y}"
                );
            }
        }
        let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
            f,
            world.resource::<Assets<Image>>(),
        )
        .expect("actual native terrain mesh");
        let mut plane = None::<f32>;
        let mut pier_heights = Vec::new();
        for (i, t) in f.tiles.iter().enumerate() {
            if f.source_map_at(t.column, t.row) != MAP || f.scenery_map_at(t.column, t.row) != MAP {
                continue;
            }
            let p = f.source_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32);
            let [x, z] = p.to_array();
            if !(48..68).contains(&x) || !(12..36).contains(&z) {
                continue;
            }
            let b = expected[(z / 4 - 3) as usize][(x / 4 - 12) as usize];
            let s = &t.source;
            assert_eq!(
                [s.subtile_column, s.subtile_row],
                p.to_array().map(|v| v.rem_euclid(4) as u8)
            );
            if b == 7 {
                assert!(matches!(
                    s.tileset_id.as_ref(),
                    "mn_river_park" | "park" | "mn_live_water" | "johto"
                ));
                assert_eq!(s.tile_index, 0x14);
                assert_eq!(
                    s.metatile_id,
                    if s.tileset_id.as_ref() == "johto" {
                        0x35
                    } else {
                        7
                    }
                );
                let h = mesh.footing_heights[i];
                assert!(h.is_finite());
                if let Some(level) = plane {
                    assert!(
                        (level - h).abs() < 0.001,
                        "actual continuous water plane {p:?}"
                    );
                } else {
                    plane = Some(h);
                }
                wet.insert((x, z));
            } else if b == 1 {
                assert_eq!(s.metatile_id, 1);
                assert_eq!(
                    s.tile_index,
                    u16::from(layout[16 + (z % 4 * 4 + x % 4) as usize])
                );
                pier_heights.push(mesh.footing_heights[i]);
                pier.insert((x, z));
            }
            if b == 0x40 && z >= 34 {
                assert_ne!(mesh.authored_cells[i], Some(OWNER), "public FLOOR at {p:?}");
                public.insert((x, z));
            } else {
                assert_eq!(
                    mesh.authored_cells[i],
                    Some(OWNER),
                    "actual source claim {p:?}: {s:?}"
                );
                owned.insert((x, z));
            }
        }
        if let Some(level) = plane {
            assert!(
                pier_heights.iter().all(|h| h.is_finite() && *h > level),
                "pier support above actual water plane"
            );
        }
        assert_eq!(
            before,
            shell.shell.snapshot().unwrap().state_checksum,
            "terrain audit cannot mutate game state"
        );
        println!(
            "Rose Walk {at:?} coverage: owned={} public={} wet={} pier={}",
            owned.len(),
            public.len(),
            wet.len(),
            pier.len()
        );
        if [owned.len(), public.len(), wet.len(), pier.len()] == [464, 16, 288, 32] {
            break;
        }
    }
    assert_eq!(
        [owned.len(), public.len(), wet.len(), pier.len()],
        [464, 16, 288, 32],
        "actual unique frame coverage"
    );
}
