use std::collections::{BTreeMap, BTreeSet};

use crystal_core::input::GameButton;
use crystal_core::map::{CoordEvent, WarpEvent};
use crystal_core::random::ReplayDivider;
use crystal_core::state::GameState;
use crystal_core::world::collision::{self, permissions};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{self, WarpTrigger};

use crate::GameDataSet;

fn fixture() -> GameDataSet {
    let mut street = super::test_map_module("MnStreet", "MN_STREET", None);
    let mut room = super::test_map_module("MnRoom", "MN_ROOM", None);
    street.events.warps = vec![
        WarpEvent {
            index: 1,
            x: 0,
            y: 0,
            target_map_constant: "MN_ROOM".into(),
            target_map: "MN_ROOM".into(),
            target_warp_id: 2,
        },
        WarpEvent {
            index: 2,
            x: 0,
            y: 1,
            target_map_constant: "MN_STREET".into(),
            target_map: "MN_STREET".into(),
            target_warp_id: 2,
        },
    ];
    room.attributes.height = 2;
    room.attributes.map_events_label = Some("MnRoom_MapEvents".into());
    room.blocks = vec![0, 2];
    room.events.warps = vec![
        WarpEvent {
            index: 1,
            y: 3,
            ..street.events.warps[1].clone()
        },
        WarpEvent {
            index: 2,
            y: 1,
            ..street.events.warps[0].clone()
        },
    ];
    let mut tileset = super::test_tileset_definition();
    tileset.collision.get_mut("1").expect("street")[0] = "DOOR".into();
    tileset.collision.get_mut("2").expect("mat")[2] = "WARP_CARPET_DOWN".into();
    let hazard = tileset.collision.get_mut("3").expect("hazard");
    hazard[0] = "PIT".into();
    hazard[2] = "WARP_CARPET_DOWN".into();
    let mut indoor = super::test_runtime_map_metadata("MN_ROOM", "MnRoom");
    indoor.environment = "INDOOR".into();
    GameDataSet {
        map_attributes: BTreeMap::from([("MnRoom".into(), room.attributes.clone())]),
        maps: super::map_payload(vec![street, room]),
        runtime_map_metadata: BTreeMap::from([
            (
                "MN_STREET".into(),
                super::test_runtime_map_metadata("MN_STREET", "MnStreet"),
            ),
            ("MN_ROOM".into(), indoor),
        ]),
        map_scripts: BTreeMap::from([(
            "MnRoom_MapEvents".into(),
            serde_json::json!([
                {"command":"def_warp_events","args":[]},
                {"command":"warp_event","args":["0","3","MN_STREET","2"]},
                {"command":"warp_event","args":["0","1","MN_ROOM","2"]},
                {"command":"def_coord_events","args":[]},
                {"command":"def_bg_events","args":[]},
                {"command":"def_object_events","args":[]}
            ]),
        )]),
        tilesets: BTreeMap::from([("johto".into(), tileset)]),
        pokegear_landmarks: super::map_name_sign_landmarks_for_tests(["MnStreet", "MnRoom"]),
        ..GameDataSet::default()
    }
}

#[test]
fn door_step_lands_inside_the_mat_without_changing_script_warps() {
    let data = fixture();
    let mut outside = data
        .overworld_session("MnStreet", TilePosition::new(0, 1), 0)
        .expect("street");
    outside.player.facing = Direction::Up;
    let frame = data
        .apply_overworld_input(
            &mut GameState::default(),
            &mut outside,
            [GameButton::Up],
            &BTreeSet::new(),
            &mut ReplayDivider::new([]),
        )
        .expect("walk through door");
    let step = frame.warp.expect("door warp");
    assert_eq!(step.destination.tile, TilePosition::new(0, 2));
    assert_eq!(frame.snapshot.tile, step.destination.tile);
    assert_eq!(outside.player.tile, step.destination.tile);
    assert!(
        outside
            .check_warp_checked()
            .expect("check landing")
            .is_none()
    );
    let script = data
        .resolve_warp_transition_with_state(&mut GameState::default(), &step.trigger)
        .expect("script warp");
    assert_eq!(script.destination.tile, TilePosition::new(0, 1));
    assert_eq!(step.destination.warp, script.destination.warp);
}

#[test]
fn unrelated_or_unsafe_landings_stay_authored() {
    let mut data = fixture();
    let mut trigger = WarpTrigger {
        map_name: "MnStreet".into(),
        tile: TilePosition::new(0, 0),
        permission: permissions::LADDER,
        warp: data.maps["MnStreet"].events.warps[0].clone(),
    };
    let check = |data: &GameDataSet, trigger: &WarpTrigger, state: &mut GameState| {
        let step = data
            .resolve_step_warp_transition(state, trigger)
            .expect("resolve entrance");
        assert_eq!(step.destination.tile, TilePosition::new(0, 1));
    };
    check(&data, &trigger, &mut GameState::default());
    trigger.permission = permissions::DOOR;
    let mut state = GameState::default();
    state
        .map_block_overrides
        .insert("MnRoom".into(), BTreeMap::from([((0, 1), 3)]));
    check(&data, &trigger, &mut state);
    data.maps.get_mut("MnRoom").expect("room").blocks[1] = 3;
    check(&data, &trigger, &mut GameState::default());
    let room = data.maps.get_mut("MnRoom").expect("room");
    room.blocks[1] = 2;
    room.objects.push(super::test_object("BLOCKER", "-1", 0, 2));
    check(&data, &trigger, &mut GameState::default());
    let room = data.maps.get_mut("MnRoom").expect("room");
    room.objects.clear();
    room.events.coord_events.push(CoordEvent {
        x: 0,
        y: 2,
        scene_id: String::new(),
        script_name: "EntranceScene".into(),
    });
    check(&data, &trigger, &mut GameState::default());
    let room = data.maps.get_mut("MnRoom").expect("room");
    room.events.coord_events.clear();
    room.events.warps[0].target_warp_id = 1;
    check(&data, &trigger, &mut GameState::default());
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK pointing to the Minnesota Curtain pack"]
fn curtain_exterior_doors_land_at_their_mats() -> anyhow::Result<()> {
    let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("Minnesota pack path");
    let pack = crate::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let mut checked = 0;
    let mut corrected = BTreeSet::new();
    for street in data.maps.values().filter(|map| map.id.starts_with("Mn")) {
        if !matches!(data.map_environment(&street.id)?, "TOWN" | "ROUTE") {
            continue;
        }
        let map = data.overworld_map(&street.id)?;
        let tileset = data.tileset_collision(&street.attributes.tileset_name)?;
        for door in &street.events.warps {
            let tile = session::warp_tile_position_checked(door).expect("door position");
            let sample = collision::sample_collision(&map, &tileset, tile).expect("door collision");
            if sample.permission != permissions::DOOR {
                continue;
            }
            let trigger = WarpTrigger {
                map_name: street.id.clone(),
                tile,
                permission: sample.permission,
                warp: door.clone(),
            };
            let original = data.resolve_warp_transition(&trigger)?.destination;
            if !matches!(data.map_environment(&original.map_name)?, "INDOOR" | "GATE") {
                continue;
            }
            let entry = data
                .resolve_step_warp_transition(&mut GameState::default(), &trigger)?
                .destination;
            checked += 1;
            assert_eq!(entry.warp, original.warp);
            let room = data.map_module(&entry.map_name)?;
            let rows = room.attributes.height * 2;
            if room.attributes.environment.as_deref() == Some("INDOOR")
                && original.warp.y + 3 == rows
            {
                assert_eq!(
                    entry.tile,
                    original.tile.moved(Direction::Down),
                    "{}",
                    room.id
                );
                let inside = data.overworld_session(&room.id, entry.tile, 0)?;
                assert!(inside.check_warp_checked()?.is_none(), "{}", room.id);
                let mat = entry.tile.moved(Direction::Down);
                let mut exit = data.overworld_session(&room.id, mat, 0)?;
                exit.player.facing = Direction::Down;
                let return_trigger = exit.check_warp_checked()?.expect("active mat");
                let back = data.resolve_warp_transition(&return_trigger)?.destination;
                assert_eq!(back.map_name, street.id);
                assert_eq!(back.tile, tile.moved(Direction::Down));
                corrected.insert(room.id.as_str());
            } else {
                assert_eq!(entry, original, "{}", room.id);
            }
        }
    }
    assert_eq!(checked, 193);
    assert_eq!(corrected.len(), 36);
    assert!(corrected.contains("MnRochesterPokecenter1F"));
    Ok(())
}
