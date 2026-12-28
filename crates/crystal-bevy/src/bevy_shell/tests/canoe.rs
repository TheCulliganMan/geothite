//! Explicit position/inventory/badge fixtures; all travel and shop dialogue
//! after setup use the production controller. These do not earn regional access.
use std::path::PathBuf;
use std::sync::OnceLock;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::bag::KEY_ITEM_POCKET_CAPACITY;
use crystal_core::systems::field_moves::{CANOE_ACTIVE_MEMORY, CANOE_ITEM};
use crystal_core::world::movement::MovementMode;
use crystal_runtime::CrystalRuntime;

use super::super::VisibleShellController;
use super::interior_life::{collision, fixture, talk, travel, walk};
use super::minnesota_hm_progression::talk as talk_to_owner;
use super::native_city_ports::city_port;
use super::r10_gallery::{continue_save, press};

pub(super) fn load() -> (AssetRoot, CrystalRuntime) {
    static LOADED: OnceLock<(AssetRoot, CrystalRuntime)> = OnceLock::new();
    LOADED
        .get_or_init(|| {
            let path = PathBuf::from(
                std::env::var_os("CRYSTAL_CANOE_TEST_PACK").expect("published canoe pack"),
            );
            let root = AssetRoot::new(path.parent().expect("pack parent"));
            let runtime = CrystalRuntime::from_loaded_compiled_pack(
                &root,
                read_loaded_verified_compiled_game_pack(path).expect("verified canoe pack"),
            )
            .expect("canoe runtime");
            (root, runtime)
        })
        .clone()
}

// The east-facing Route 3 bank stays open in both the original canoe edition
// and the later editions with buoys along the northern shore.
const ROUTE_3_BANK: (i16, i16) = (17, 32);
const ROUTE_3_LAUNCH_WATER: (i16, i16) = (18, 32);
const ROUTE_3_CAST_WATER: (i16, i16) = (18, 33);

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK with continuous movement"]
fn canoe_continuous_keyboard_launch_power_stroke_and_portage() {
    use bevy::prelude::{ButtonInput, KeyCode};
    use crystal_voxel_view::{VoxelCameraControls, VoxelViewSettings};

    use super::super::BevyRuntimeShell;

    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, "MnR03C00R00", ROUTE_3_BANK);
    let state = c.shell.shell.session_mut().state_mut();
    assert!(
        state
            .bag
            .add_item(&runtime.data().items[CANOE_ITEM], 1)
            .expect("canoe fixture")
    );
    state
        .flags
        .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)
        .expect("isolate paddling from encounters");
    let mut app = super::menu_render_test_app(c.shell);
    app.insert_resource(VoxelViewSettings {
        enabled: true,
        camera: VoxelCameraControls::with_pose(1., 0., 45., false),
        ..Default::default()
    });
    app.update();
    for (key, power, ticks, destination) in [
        (KeyCode::ArrowRight, false, 8, ROUTE_3_LAUNCH_WATER),
        (KeyCode::ArrowDown, true, 4, ROUTE_3_CAST_WATER),
        (KeyCode::ArrowUp, false, 8, ROUTE_3_LAUNCH_WATER),
        (KeyCode::ArrowLeft, false, 8, ROUTE_3_BANK),
    ] {
        let mut keys = ButtonInput::default();
        keys.press(key);
        if power {
            keys.press(KeyCode::KeyX);
        }
        app.insert_resource(keys);
        for _ in 0..ticks {
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        }
        let shell = app.world().resource::<BevyRuntimeShell>();
        let session = shell.shell.session();
        let world = session.overworld();
        let player = world.player;
        assert_eq!(shell.last_error, None, "held {key:?}");
        assert!(shell.natural_movement.enabled);
        assert_eq!((player.tile.x, player.tile.y), destination, "held {key:?}");
        assert_eq!(
            runtime
                .data()
                .is_canoe_mounted(session.state(), &world.map.name, player.mode),
            destination != ROUTE_3_BANK
        );
    }
}

fn canoe_angler(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    items: &[&str],
    registered: Option<&str>,
) -> VisibleShellController {
    use crystal_core::models::Dv;

    const MAP: &str = "MnR03C00R00";
    let mut c = fixture(root, runtime, MAP, ROUTE_3_BANK);
    let state = c.shell.shell.session_mut().state_mut();
    let partner = runtime
        .data()
        .create_pokemon("KINDLIT", 20, Dv::default())
        .expect("Minnesota fishing partner");
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    for &item in items {
        assert!(
            state
                .bag
                .add_item(&runtime.data().items[item], 1)
                .expect("field fixture item")
        );
    }
    state.registered_key_item = registered.map(str::to_owned);
    // Isolate the rod encounter from unrelated encounters on the launch step.
    state
        .flags
        .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)
        .expect("disable step encounters for this fixture");
    press(&mut c, GameButton::Right);
    press(&mut c, GameButton::Right);
    press(&mut c, GameButton::Down);
    super::winona::at(&mut c, MAP, ROUTE_3_LAUNCH_WATER);
    c
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_fishing_controller_a_prefers_registered_then_best_carried_rod() {
    use super::super::canoe_cast::selected_rod;

    let (root, runtime) = load();
    for (registered, expected) in [(Some("OLD_ROD"), "OLD_ROD"), (None, "SUPER_ROD")] {
        let mut c = canoe_angler(
            &root,
            &runtime,
            &[CANOE_ITEM, "GOOD_ROD", "OLD_ROD", "SUPER_ROD"],
            registered,
        );
        let afloat = c.snapshot().expect("afloat");
        assert_eq!(
            afloat.item_description(CANOE_ITEM),
            Some("Hold B for speed.\nA casts your rod.")
        );
        press(&mut c, GameButton::Left);
        press(&mut c, GameButton::A);
        assert!(c.shell.visible_fishing_animation.is_none(), "facing land");
        assert!(c.shell.field_notice.is_none());
        press(&mut c, GameButton::Down);
        assert_eq!(selected_rod(&c.shell).expect("local rod"), Some(expected));
        press(&mut c, GameButton::A);
        assert!(c.shell.visible_fishing_animation.is_some(), "facing water");
        let state = c.shell.shell.session().state();
        assert_eq!(state.registered_key_item.as_deref(), registered);
        assert!(state.bag.has_item(&runtime.data().items[expected]));
        press(&mut c, GameButton::Down);
        super::winona::at(&mut c, "MnR03C00R00", ROUTE_3_LAUNCH_WATER);
    }

    let mut no_rod = canoe_angler(&root, &runtime, &[CANOE_ITEM], None);
    assert_eq!(selected_rod(&no_rod.shell).expect("no rod"), None);
    press(&mut no_rod, GameButton::A);
    assert!(no_rod.shell.visible_fishing_animation.is_none());
    assert!(no_rod.shell.field_notice.is_none());
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_fishing_controller_registered_rod_catch_and_continue_afloat() {
    use crystal_runtime::RuntimeBattleKind;

    const MAP: &str = "MnR03C00R00";
    let (root, runtime) = load();
    let mut c = canoe_angler(
        &root,
        &runtime,
        &[CANOE_ITEM, "GOOD_ROD", "MASTER_BALL"],
        Some("GOOD_ROD"),
    );
    let position = c.snapshot().expect("afloat").overworld.tile;

    for attempt in 0..64 {
        press(&mut c, GameButton::Select);
        assert!(
            c.shell.visible_fishing_animation.is_some(),
            "rod must cast from the canoe"
        );
        if attempt == 0 {
            c = capture(c, "canoe-rod-cast.png");
        }
        press(&mut c, GameButton::Down);
        assert_eq!(
            c.snapshot().expect("cast owns movement").overworld.tile,
            position
        );
        for _ in 0..128 {
            let s = c.snapshot().expect("native fishing result");
            if let Some(battle) = s.battle {
                assert!(matches!(battle.kind, RuntimeBattleKind::Wild { .. }));
                assert_eq!(s.overworld.mode, MovementMode::Surf);
                assert_eq!(s.overworld.tile, position);
                let species = battle.enemy_pokemon.species.id;
                assert!(super::rochester_earned::try_recruit_with_ball(
                    &mut c,
                    &runtime,
                    "MASTER_BALL"
                ));
                let mut c = continue_save(root, runtime.clone(), &mut c);
                let state = c.shell.shell.session().state();
                assert!(state.pokedex.has_caught(&species));
                assert!(state.bag.has_item(&runtime.data().items["GOOD_ROD"]));
                let saved = c.snapshot().expect("Continue afloat");
                assert_eq!(saved.overworld.mode, MovementMode::Surf);
                assert_eq!(
                    saved
                        .script_events
                        .memory
                        .get(CANOE_ACTIVE_MEMORY)
                        .map(String::as_str),
                    Some("1")
                );
                press(&mut c, GameButton::Down);
                super::winona::at(&mut c, MAP, ROUTE_3_CAST_WATER);
                return;
            }
            if c.shell.visible_fishing_animation.is_none()
                && c.shell.field_notice.is_none()
                && !c.has_pending_script_work()
            {
                break;
            }
            press(&mut c, GameButton::A);
        }
    }
    panic!("registered Good Rod never hooked a PokÃ©mon from the canoe");
}

fn quantity(c: &VisibleShellController, runtime: &CrystalRuntime) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&runtime.data().items[CANOE_ITEM])
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_controller_regional_travel_advice() {
    let (root, runtime) = load();
    let mut outfitter = fixture(&root, &runtime, "MnBrainerdOutfitter", (9, 5));
    let advice = talk(&mut outfitter, (9, 4));
    assert!(advice.contains("CANOE"), "{advice}");
    assert!(!advice.contains("SURF"), "{advice}");

    let mut fisher = fixture(&root, &runtime, "MnGrandMaraisFisherHouse", (5, 4));
    let advice = talk(&mut fisher, (5, 3));
    assert!(advice.contains("CANOE"), "{advice}");
    assert!(advice.contains("current"), "{advice}");
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_controller_shop_badge_gift_dialogue_repeat_and_continue() {
    const CITY: &str = "MnStPaul";
    const SHOP: &str = "MnStPaulAnglerHouse";
    let (root, runtime) = load();
    let (doorstep, arrival) = city_port(&runtime, CITY, SHOP);
    let data = runtime.data();
    let city = &data.maps[CITY];
    let shop = &data.maps[SHOP];
    let gym = &data.maps["MnStPaulGym"];
    // Northstar's current authored Capitol award must lead to the actual
    // southwest canoe-shop door, not a nondescript angler house.
    if gym.scripts.contains_key("MnN2SouthBrannicMission") {
        let constant = shop.attributes.map_constant.as_deref().expect("canoe shop map");
        let entrance = city.events.warps.iter().find(|w| w.target_map_constant == constant)
            .expect("native canoe shop facade");
        assert_eq!((entrance.x, entrance.y), (11, 63));
        let cue = gym.script_text_bodies["MnStPaulGymLeaderGiftText"].commands.iter()
            .filter(|op| ["text", "line", "para"].contains(&op.command.as_str()))
            .flat_map(|op| op.args.iter().map(|arg| arg.trim_matches('"')))
            .collect::<Vec<_>>().join(" ");
        for phrase in ["CAPITOL BADGE", "HM SURF", "free CANOE", "bridge on the west side",
            "south bank west", "southwest boardwalk", "CANOE SHOP sign"] {
            assert!(cue.contains(phrase), "missing {phrase}: {cue}");
        }
    }
    let sign = runtime.data().maps[CITY]
        .events
        .bg_events
        .iter()
        .find(|event| event.script == "MnCanoeShopSign")
        .expect("exterior canoe shop sign");
    let sign = (sign.x as i16, sign.y as i16);
    let mut c = fixture(&root, &runtime, CITY, doorstep);
    walk(&mut c, &runtime, (sign.0, sign.1 + 1));
    let sign_text = talk(&mut c, sign);
    assert!(sign_text.contains("ST PAUL CANOE SHOP"), "{sign_text}");
    walk(&mut c, &runtime, doorstep);
    super::winona::travel(&mut c, GameButton::Up, SHOP, arrival);
    walk(&mut c, &runtime, (5, 4));
    let before = talk_to_owner(&mut c, (5, 3));
    assert!(before.contains("CAPITOL"));
    assert_eq!(quantity(&c, &runtime), 0);
    // Local earned-badge fixture. The actual delivery still runs native scripts.
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto[3] = true;
    state
        .flags
        .set_engine_flag("ENGINE_FOGBADGE", true)
        .expect("Capitol Badge fixture");
    let text = talk_to_owner(&mut c, (5, 3));
    assert!(text.contains("portage"), "{text}");
    assert_eq!(quantity(&c, &runtime), 1);
    let surf = &runtime.data().items["HM_SURF"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(surf), 1);
    talk_to_owner(&mut c, (5, 3));
    assert_eq!(quantity(&c, &runtime), 1);
    let mut c = capture(c, "shop-native-v01.png");
    let mut loaded = continue_save(root, runtime.clone(), &mut c);
    talk_to_owner(&mut loaded, (5, 3));
    assert_eq!(quantity(&loaded, &runtime), 1);
    assert_eq!(loaded.shell.shell.session().state().bag.quantity(surf), 1);
    walk(&mut loaded, &runtime, (11, 6));
    let display_text = talk(&mut loaded, (11, 5));
    assert!(display_text.contains("cedar"), "{display_text}");
    let mut loaded = capture(loaded, "shop-display-native-v01.png");
    travel(&mut loaded, &runtime, CITY);
    let returned = loaded.snapshot().expect("returned to the shop doorstep");
    assert_eq!(
        (returned.overworld.tile.x, returned.overworld.tile.y),
        doorstep
    );
    assert_eq!(quantity(&loaded, &runtime), 1);
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_controller_gift_fills_final_key_pocket_slot() {
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, "MnStPaulAnglerHouse", (5, 4));
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto[3] = true;
    state
        .flags
        .set_engine_flag("ENGINE_FOGBADGE", true)
        .expect("Capitol Badge fixture");
    let items = runtime
        .data()
        .items
        .values()
        .filter(|item| item.pocket == "KEY_ITEM" && item.script_name != CANOE_ITEM);
    for item in items.take(KEY_ITEM_POCKET_CAPACITY - 1) {
        assert!(state.bag.add_item(item, 1).expect("fill key pocket"));
    }
    assert_eq!(state.bag.key_items.len(), KEY_ITEM_POCKET_CAPACITY - 1);
    let gift = talk_to_owner(&mut c, (5, 3));
    assert!(gift.contains("portage"), "{gift}");
    assert_eq!(
        c.shell.shell.session().state().bag.key_items.len(),
        KEY_ITEM_POCKET_CAPACITY,
    );
    let repeat = talk_to_owner(&mut c, (5, 3));
    assert!(repeat.contains("Carry your CANOE"), "{repeat}");
    assert_eq!(quantity(&c, &runtime), 1);
}

#[test]
#[ignore = "requires Headwaters in MN_BADGE_TRAILS_PACK"]
fn canoe_controller_boundary_channels_and_river_landings() {
    use super::authored_route_fixture::neighbors;
    use super::winona;
    use GameButton::{Down, Left, Right, Up};

    let (root, runtime) = super::badge_trails::load();
    let at_bank = |map: &str, bank| {
        let mut c = super::overworld_explorer::field_fixture(&root, &runtime, map, bank)
            .expect("admit the expedition before approaching its landing");
        if quantity(&c, &runtime) == 0 {
            assert!(
                c.shell
                    .shell
                    .session_mut()
                    .state_mut()
                    .bag
                    .add_item(&runtime.data().items[CANOE_ITEM], 1)
                    .expect("owned canoe")
            );
        }
        let state = c.shell.shell.session_mut().state_mut();
        state
            .flags
            .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)
            .expect("isolate the landing from encounters");
        c
    };
    // Local walking squares. Follow the channel past both Granite blocks,
    // turn around at Palisade and pass below the real Narrows bridge.
    let paddle = |map: &str, start, end, legs: &[(GameButton, usize)]| {
        let mut c = at_bank(map, start);
        let mut at = start;
        for &(key, count) in legs {
            for _ in 0..count {
                let (next, _) = neighbors(at)
                    .into_iter()
                    .find(|&(_, direction)| direction == key)
                    .expect("paddle direction");
                let terrain = match (map, next) {
                    (_, p) if p == end => "FLOOR",
                    ("MnR15C00R00", (42, 25 | 30)) => "BRIDGE_NS_RAIL",
                    ("MnR15C00R00", (42, 26..=29)) => "BRIDGE_NS_DECK",
                    _ => "WATER",
                };
                assert_eq!(
                    collision(&runtime, &runtime.data().maps[map], next),
                    Some(terrain),
                    "{map} {next:?}"
                );
                winona::travel(&mut c, key, map, next);
                c = match (map, next) {
                    ("MnBoundarySafariC00R01", (36, 20)) => capture_banks(c, "palisade-launch"),
                    ("MnBoundarySafariC01R00", (35, 34)) => {
                        let loaded = continue_save(root.clone(), runtime.clone(), &mut c);
                        capture_banks(loaded, "granite-channel")
                    }
                    ("MnR03C00R00", ROUTE_3_LAUNCH_WATER) => capture(c, "route3-bank.png"),
                    ("MnR15C00R00", (42, 31)) => capture(c, "narrows-underpass.png"),
                    _ => c,
                };
                let session = c.shell.shell.session();
                let mode = session.overworld().player.mode;
                let mounted = runtime.data().is_canoe_mounted(session.state(), map, mode);
                assert_eq!(mounted, next != end, "{map} {next:?}");
                let expected = if mounted {
                    MovementMode::Surf
                } else {
                    MovementMode::Normal
                };
                assert_eq!(mode, expected);
                at = next;
            }
        }
        assert_eq!(at, end);
        assert_eq!(quantity(&c, &runtime), 1);
    };
    paddle(
        "MnBoundarySafariC00R01",
        (36, 19),
        (37, 19),
        &[(Down, 3), (Right, 1), (Up, 3)],
    );
    paddle(
        "MnBoundarySafariC01R00",
        (33, 32),
        (36, 35),
        &[(Right, 2), (Down, 3), (Right, 1)],
    );
    paddle(
        "MnR03C00R00",
        ROUTE_3_BANK,
        (17, 33),
        &[(Right, 2), (Down, 1), (Left, 2)],
    );
    paddle("MnR15C00R00", (42, 23), (48, 32), &[(Down, 9), (Right, 6)]);

    // The same bridge still carries walkers across both abutments.
    let mut c = at_bank("MnR15C00R00", (37, 27));
    for x in 38..=46 {
        winona::travel(&mut c, Right, "MnR15C00R00", (x, 27));
        if x == 42 {
            c = capture(c, "narrows-deck.png");
        }
        assert_eq!(
            c.shell.shell.session().overworld().player.mode,
            MovementMode::Normal
        );
    }
}

#[test]
#[ignore = "requires Headwaters in MN_BADGE_TRAILS_PACK"]
fn canoe_controller_confluence_buoys() {
    use super::winona;
    use GameButton::{Down, Left, Right, Up};

    const MAP: &str = "MnMississippiConfluenceC01R00";
    let (root, runtime) = super::badge_trails::load();
    let map = &runtime.data().maps[MAP];
    assert_eq!(collision(&runtime, map, (33, 14)), Some("FLOOR"));
    let mut c = fixture(&root, &runtime, MAP, (33, 14));
    let state = c.shell.shell.session_mut().state_mut();
    assert!(
        state
            .bag
            .add_item(&runtime.data().items[CANOE_ITEM], 1)
            .expect("owned canoe")
    );
    state
        .flags
        .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)
        .expect("isolate paddling from encounters");

    // Each end of the buoy line shares a metatile with a navigable square.
    for (key, next) in [
        (Up, (33, 13)),
        (Up, (33, 12)),
        (Right, (34, 12)),
        (Up, (34, 11)),
        (Right, (35, 11)),
        (Right, (36, 11)),
        (Right, (37, 11)),
        (Down, (37, 12)),
        (Up, (37, 11)),
        (Left, (36, 11)),
        (Left, (35, 11)),
        (Left, (34, 11)),
        (Left, (33, 11)),
        (Left, (32, 11)),
        (Down, (32, 12)),
        (Down, (32, 13)),
    ] {
        assert_eq!(collision(&runtime, map, next), Some("WATER"));
        winona::travel(&mut c, key, MAP, next);
        let blockage = match (key, next) {
            (Right, (34, 12)) => Some((Right, (35, 12), "confluence-left")),
            (Right, (36, 11)) => Some((Down, (36, 12), "confluence-channel")),
            (Down, (37, 12)) => Some((Down, (37, 13), "confluence-right")),
            _ => None,
        };
        if let Some((direction, buoy, image)) = blockage {
            assert_eq!(collision(&runtime, map, buoy), Some("BUOY"));
            press(&mut c, direction);
            press(&mut c, direction);
            winona::at(&mut c, MAP, next);
            c = capture_banks(c, image);
        }
        let session = c.shell.shell.session();
        assert!(runtime.data().is_canoe_mounted(
            session.state(),
            MAP,
            session.overworld().player.mode
        ));
    }
    assert_eq!(collision(&runtime, map, (32, 14)), Some("FLOOR"));
    winona::travel(&mut c, Down, MAP, (32, 14));
    assert_eq!(c.shell.shell.session().overworld().player.mode, MovementMode::Normal);
    assert_eq!(quantity(&c, &runtime), 1);
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_controller_automatic_launch_portage_and_water_continue() {
    let (root, runtime) = load();
    let map = &runtime.data().maps["MnStPaul"];
    let shore = (2..i16::try_from(map.attributes.height * 2).expect("height") - 2)
        .flat_map(|y| {
            (2..i16::try_from(map.attributes.width * 2).expect("width") - 2).map(move |x| (x, y))
        })
        .find(|&(x, y)| {
            collision(&runtime, map, (x, y)) == Some("FLOOR")
                && collision(&runtime, map, (x + 1, y)) == Some("WATER")
                && collision(&runtime, map, (x + 2, y)) == Some("WATER")
                && map.objects.iter().all(|o| {
                    (i32::from(o.x) - i32::from(x)).abs() + (i32::from(o.y) - i32::from(y)).abs()
                        > 8
                })
                && map
                    .events
                    .coord_events
                    .iter()
                    .all(|e| e.x != (x + 1) as u16 || e.y != y as u16)
        })
        .expect("real St Paul open east-facing shoreline");
    let mut c = fixture(&root, &runtime, "MnStPaul", shore);
    press(&mut c, GameButton::Right);
    press(&mut c, GameButton::Right);
    assert_eq!(c.snapshot().expect("no canoe").overworld.tile.x, shore.0);
    let item = &runtime.data().items[CANOE_ITEM];
    assert!(
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .bag
            .add_item(item, 1)
            .expect("owned canoe fixture")
    );
    let party = c.snapshot().expect("before paddling").party;
    press(&mut c, GameButton::Right);
    let launched = c.snapshot().expect("launched");
    assert_eq!(
        (launched.overworld.tile.x, launched.overworld.tile.y),
        (shore.0 + 1, shore.1)
    );
    assert_eq!(launched.overworld.mode, MovementMode::Surf);
    assert_eq!(
        launched
            .script_events
            .memory
            .get(CANOE_ACTIVE_MEMORY)
            .map(String::as_str),
        Some("1")
    );
    assert_eq!(launched.party, party);
    let mut c = capture(c, "canoe-native-v01.png");
    let mut c = continue_save(root, runtime.clone(), &mut c);
    assert_eq!(
        c.snapshot()
            .expect("continued canoe")
            .script_events
            .memory
            .get(CANOE_ACTIVE_MEMORY)
            .map(String::as_str),
        Some("1")
    );
    press(&mut c, GameButton::Right);
    let paddled = c.snapshot().expect("paddled after Continue");
    assert_eq!(
        (paddled.overworld.tile.x, paddled.overworld.tile.y),
        (shore.0 + 2, shore.1)
    );
    assert_eq!(paddled.overworld.mode, MovementMode::Surf);
    press(&mut c, GameButton::Left);
    press(&mut c, GameButton::Left);
    press(&mut c, GameButton::Left);
    let landed = c.snapshot().expect("portage landing");
    assert_eq!((landed.overworld.tile.x, landed.overworld.tile.y), shore);
    assert_eq!(landed.overworld.mode, MovementMode::Normal);
    assert!(
        !landed
            .script_events
            .memory
            .contains_key(CANOE_ACTIVE_MEMORY)
    );
    assert_eq!(quantity(&c, &runtime), 1);
}

#[test]
#[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
fn canoe_controller_paddling_triggers_wild_battle_and_capture() {
    use crystal_core::models::Dv;
    use crystal_runtime::RuntimeBattleKind;

    const MAP: &str = "MnR03C00R00";
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, MAP, ROUTE_3_BANK);
    let state = c.shell.shell.session_mut().state_mut();
    state.player_gender = 1;
    let partner = runtime
        .data()
        .create_pokemon("KINDLIT", 20, Dv::default())
        .expect("Minnesota partner");
    assert!(partner.moves.iter().all(|m| m.name != "SURF"));
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    for item in [CANOE_ITEM, "MASTER_BALL"] {
        assert!(
            state
                .bag
                .add_item(&runtime.data().items[item], 1)
                .expect("field fixture item")
        );
    }
    state
        .flags
        .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", false)
        .expect("ordinary wild encounters enabled");
    press(&mut c, GameButton::Right);
    press(&mut c, GameButton::Right);
    super::winona::at(&mut c, MAP, ROUTE_3_LAUNCH_WATER);
    if c.snapshot().expect("launch").battle.is_none() {
        c = capture(c, "kris-red-canoe.png");
    }
    for step in 0..1024 {
        let s = c.snapshot().expect("paddling");
        assert_eq!(s.overworld.mode, MovementMode::Surf);
        assert_eq!(
            s.script_events
                .memory
                .get(CANOE_ACTIVE_MEMORY)
                .map(String::as_str),
            Some("1")
        );
        if let Some(battle) = s.battle {
            assert!(
                matches!(&battle.kind, RuntimeBattleKind::Wild { map_name, .. } if map_name == MAP)
            );
            let species = battle.enemy_pokemon.species.id;
            let table = runtime.data().wild_encounters[MAP]
                .water
                .as_ref()
                .expect("native Surf encounter table");
            assert!(
                table
                    .morning
                    .iter()
                    .chain(&table.day)
                    .chain(&table.night)
                    .any(|slot| slot.species == species)
            );
            assert!(super::rochester_earned::try_recruit_with_ball(
                &mut c,
                &runtime,
                "MASTER_BALL"
            ));
            let mut c = continue_save(root, runtime, &mut c);
            assert!(c.shell.shell.session().state().pokedex.has_caught(&species));
            let snapshot = c.snapshot().expect("returned afloat");
            assert_eq!(snapshot.overworld.mode, MovementMode::Surf);
            let before = snapshot.overworld.tile;
            let direction = if before.y == ROUTE_3_LAUNCH_WATER.1 {
                GameButton::Down
            } else {
                GameButton::Up
            };
            press(&mut c, direction);
            press(&mut c, direction);
            assert_ne!(
                c.snapshot().expect("paddling after capture").overworld.tile,
                before
            );
            return;
        }
        let direction = match (s.overworld.tile.x, s.overworld.tile.y) {
            ROUTE_3_LAUNCH_WATER => GameButton::Down,
            ROUTE_3_CAST_WATER => GameButton::Up,
            tile => panic!("left native water loop at {tile:?}"),
        };
        press(&mut c, direction);
        c.wait_frames(17 + step % 11).expect("ordinary idle frames");
    }
    panic!("canoe movement never triggered an ordinary water encounter");
}

// Compose the production 2D Sprite/Image outputs with the existing overworld audit
// rasterizer. MinimalPlugins opens no window and requires no GPU adapter.
fn capture(c: VisibleShellController, name: &str) -> VisibleShellController {
    capture_at(c, name, None)
}

fn capture_banks(c: VisibleShellController, name: &str) -> VisibleShellController {
    let c = capture_at(c, &format!("{name}-night.png"), Some(22));
    capture_at(c, &format!("{name}.png"), Some(12))
}

fn capture_at(mut c: VisibleShellController, name: &str, hour: Option<u8>) -> VisibleShellController {
    use bevy::prelude::{Assets, Image, Mut};
    use crystal_core::systems::time::GameDate;

    use crate::bevy_shell::{NativeRtcSource, RuntimeRtcSample, mark_runtime_snapshot_dirty};

    let Some(directory) = std::env::var_os("CRYSTAL_CANOE_RENDER_DIR") else {
        return c;
    };
    c.wait_frames(16).expect("capture settlement");
    let snapshot = c.snapshot().expect("capture position");
    println!(
        "{name}: {} at {:?}, facing {:?}",
        snapshot.overworld.map_name, snapshot.overworld.tile, snapshot.overworld.facing
    );
    let date = GameDate::new(2000, 1, 1);
    if let Some(hour) = hour {
        c.shell
            .shell
            .update_clock_from_datetime(date, hour, 0, 0)
            .expect("bank lighting");
        mark_runtime_snapshot_dirty(&mut c.shell);
    }
    let mut app = super::menu_render_test_app(c.shell);
    if let Some(hour) = hour {
        app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
            date,
            hour,
            minute: 0,
            second: 0,
        }));
    }
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(
        world
            .resource::<super::super::BevyRuntimeShell>()
            .last_error
            .is_none()
    );
    let image = world.resource_scope(|world, images: Mut<Assets<Image>>| {
        super::pokemon_overworld_context_canvas(world, &images)
    });
    let directory = PathBuf::from(directory);
    std::fs::create_dir_all(&directory).expect("render directory");
    let path = directory.join(name);
    assert!(!path.exists(), "retain earlier canoe renders");
    image.save(path).expect("native sprite capture");
    VisibleShellController {
        shell: world
            .remove_resource::<super::super::BevyRuntimeShell>()
            .expect("rendered session"),
    }
}
