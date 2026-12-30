use std::collections::{BTreeMap, BTreeSet};

use crystal_core::input::GameButton;
use crystal_core::map::{CoordEvent, WarpEvent};
use crystal_core::random::ReplayDivider;
use crystal_core::state::GameState;
use crystal_core::world::collision::{self, permissions};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{self, OverworldSession, WarpTrigger};

use crate::GameDataSet;

fn fixture(anchor_y: u16) -> GameDataSet {
    let mut street = super::test_map_module("MnStreet", "MN_STREET", None);
    let mut room = super::test_map_module("MnRoom", "MN_ROOM", None);
    street.attributes.map_events_label = Some("MnStreet_MapEvents".into());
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
            y: anchor_y,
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
        map_attributes: BTreeMap::from([
            ("MnStreet".into(), street.attributes.clone()),
            ("MnRoom".into(), room.attributes.clone()),
        ]),
        maps: super::map_payload(vec![street, room]),
        runtime_map_metadata: BTreeMap::from([
            (
                "MN_STREET".into(),
                super::test_runtime_map_metadata("MN_STREET", "MnStreet"),
            ),
            ("MN_ROOM".into(), indoor),
        ]),
        map_scripts: BTreeMap::from([
            (
                "MnStreet_MapEvents".into(),
                serde_json::json!([
                    {"command":"def_warp_events","args":[]},
                    {"command":"warp_event","args":["0","0","MN_ROOM","2"]},
                    {"command":"warp_event","args":["0","1","MN_STREET","2"]},
                    {"command":"def_coord_events","args":[]},
                    {"command":"def_bg_events","args":[]},
                    {"command":"def_object_events","args":[]}
                ]),
            ),
            (
                "MnRoom_MapEvents".into(),
                serde_json::json!([
                    {"command":"def_warp_events","args":[]},
                    {"command":"warp_event","args":["0","3","MN_STREET","2"]},
                    {"command":"warp_event","args":["0",anchor_y.to_string(),"MN_ROOM","2"]},
                    {"command":"def_coord_events","args":[]},
                    {"command":"def_bg_events","args":[]},
                    {"command":"def_object_events","args":[]}
                ]),
            ),
        ]),
        tilesets: BTreeMap::from([("johto".into(), tileset)]),
        pokegear_landmarks: super::map_name_sign_landmarks_for_tests(["MnStreet", "MnRoom"]),
        ..GameDataSet::default()
    }
}

#[test]
fn door_step_lands_on_the_mat_facing_in_without_changing_script_warps() -> anyhow::Result<()> {
    for anchor_y in [1, 2] {
        let data = fixture(anchor_y);
        let mut state = GameState::default();
        let street = TilePosition::new(0, 1);
        let mat = TilePosition::new(0, 3);
        let mut session = data.overworld_session("MnStreet", street, 0)?;
        session.player.facing = Direction::Up;
        let input = |state: &mut GameState, session: &mut OverworldSession, button| {
            data.apply_overworld_input(
                state,
                session,
                [button],
                &BTreeSet::new(),
                &mut ReplayDivider::new([]),
            )
        };
        let frame = input(&mut state, &mut session, GameButton::Up)?;
        let step = frame.warp.expect("door warp");
        assert_eq!(step.destination.tile, mat);
        assert_eq!(frame.snapshot.tile, mat);
        assert_eq!(frame.snapshot.facing, Direction::Up);
        assert_eq!(session.snapshot(), frame.snapshot);
        assert!(session.check_warp_checked()?.is_none());
        let (name, tile, facing, _) = state.overworld.snapshot_identity().expect("saved location");
        assert_eq!((name, tile, facing), ("MnRoom", mat, Direction::Up));

        let script =
            data.resolve_warp_transition_with_state(&mut GameState::default(), &step.trigger)?;
        assert_eq!(
            script.destination.tile,
            TilePosition::new(0, i16::try_from(anchor_y)?)
        );
        assert_eq!(step.destination.warp, script.destination.warp);

        // The inward-facing arrival still remembers its exact mat and script
        // anchor. One deliberate outward input now uses the normal exit warp.
        let exit = input(&mut state, &mut session, GameButton::Down)?;
        let actual = exit.warp.as_ref().expect("one outward carpet input");
        assert_eq!(actual.trigger.map_name, "MnRoom");
        assert_eq!(actual.trigger.tile, mat);
        assert_eq!(actual.trigger.permission, permissions::WARP_CARPET_DOWN);
        assert_eq!(actual.destination.map_name, "MnStreet");
        assert_eq!(actual.destination.tile, street);
        assert_eq!(exit.snapshot.map_name, "MnStreet");
        assert_eq!(exit.snapshot.tile, street);
        assert_eq!(exit.snapshot.facing, Direction::Down);
    }
    Ok(())
}

#[test]
fn direct_mat_entry_keeps_the_tile_and_turns_inward() -> anyhow::Result<()> {
    let mut data = fixture(2);
    data.maps.get_mut("MnStreet").expect("street").events.warps[0].target_warp_id = 1;
    data.maps.get_mut("MnRoom").expect("room").events.warps[0].target_warp_id = 1;
    for label in ["MnRoom_MapEvents", "MnStreet_MapEvents"] {
        data.map_scripts.get_mut(label).expect("map events")[1]["args"][3] = serde_json::json!("1");
    }
    let mut session = data.overworld_session("MnStreet", TilePosition::new(0, 1), 0)?;
    session.player.facing = Direction::Up;
    let frame = data.apply_overworld_input(
        &mut GameState::default(),
        &mut session,
        [GameButton::Up],
        &BTreeSet::new(),
        &mut ReplayDivider::new([]),
    )?;
    assert_eq!(frame.snapshot.tile, TilePosition::new(0, 3));
    assert_eq!(frame.snapshot.facing, Direction::Up);
    assert!(session.check_warp_checked()?.is_none());
    Ok(())
}

#[test]
fn side_gate_faces_inward_after_an_outbound_carpet_step() -> anyhow::Result<()> {
    let mut data = fixture(2);
    let tileset = data.tilesets.get_mut("johto").expect("tileset");
    tileset.collision.get_mut("1").expect("street")[0] = "WARP_CARPET_UP".into();
    let mat = tileset.collision.get_mut("2").expect("mat");
    mat[1] = "WARP_CARPET_RIGHT".into();
    mat[2] = "FLOOR".into();
    let room = data.maps.get_mut("MnRoom").expect("room");
    room.events.warps[0].x = 1;
    room.events.warps[0].y = 2;
    let events = data
        .map_scripts
        .get_mut("MnRoom_MapEvents")
        .expect("room events");
    events[1]["args"] = serde_json::json!(["1", "2", "MN_STREET", "2"]);
    data.runtime_map_metadata
        .get_mut("MN_ROOM")
        .expect("room metadata")
        .environment = "GATE".into();
    let mut session = data.overworld_session("MnStreet", TilePosition::new(0, 0), 0)?;
    session.player.facing = Direction::Up;
    let frame = data.apply_overworld_input(
        &mut GameState::default(),
        &mut session,
        [GameButton::Up],
        &BTreeSet::new(),
        &mut ReplayDivider::new([]),
    )?;
    assert_eq!(frame.snapshot.tile, TilePosition::new(1, 2));
    assert_eq!(frame.snapshot.facing, Direction::Left);
    assert!(session.check_warp_checked()?.is_none());
    Ok(())
}

#[test]
fn unrelated_or_unsafe_landings_stay_authored() {
    let mut data = fixture(1);
    let mut trigger = WarpTrigger {
        map_name: "MnStreet".into(),
        tile: TilePosition::new(0, 0),
        permission: permissions::LADDER,
        warp: data.maps["MnStreet"].events.warps[0].clone(),
    };
    let check = |data: &GameDataSet, trigger: &WarpTrigger, state: &mut GameState| {
        let step = data
            .resolve_warp_transition(trigger)
            .expect("resolve entrance");
        let player = data.player_warp_arrival(state, &step).expect("arrival");
        assert_eq!(player.tile, TilePosition::new(0, 1));
        assert_eq!(player.facing, Direction::Down);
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
    let mut rooms = BTreeSet::new();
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
            let step = data.resolve_warp_transition(&trigger)?;
            let name = &step.destination.map_name;
            if !matches!(data.map_environment(name)?, "INDOOR" | "GATE") {
                continue;
            }
            let player = data.player_warp_arrival(&GameState::default(), &step)?;
            let mut room = data.overworld_session(name, player.tile, 0)?;
            room.player = player;
            assert!(room.check_warp_checked()?.is_none(), "{name}");
            let sample = collision::sample_collision(&room.map, &room.tileset, player.tile)
                .expect("landing collision");
            let outward = collision::directional_warp_facing(sample.permission)
                .unwrap_or_else(|| panic!("{name} did not land on a mat at {:?}", player.tile));
            let (dx, dy) = outward.delta();
            assert_eq!(player.facing.delta(), (-dx, -dy), "{name}");
            room.player.facing = outward;
            let exit = room.check_warp_checked()?.expect("active mat");
            let back = data.resolve_warp_transition(&exit)?.destination;
            assert_eq!(back.map_name, street.id, "{name}");
            assert!(back.tile == tile || back.tile == tile.moved(Direction::Down), "{name}");
            rooms.insert(name.clone());
            checked += 1;
        }
    }
    assert_eq!(checked, 193);
    assert!(rooms.contains("MnRochesterPokecenter1F"));
    assert!(rooms.contains("MnWinonaMart"));
    Ok(())
}
