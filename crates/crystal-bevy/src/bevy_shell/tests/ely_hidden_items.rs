//! Search every installed Minnesota BGEVENT_ITEM from its adjacent public approach.
use std::collections::{BTreeSet, VecDeque};

use crystal_assets::{AssetRoot, MapModule};
use crystal_core::input::GameButton;
use crystal_core::map::BackgroundEvent;
use crystal_core::models::item::{ITEM_POCKET_BALL, ITEM_POCKET_ITEM, ITEM_POCKET_TM_HM};
use crystal_core::models::{
    BALL_POCKET_CAPACITY, Dv, ITEM_POCKET_CAPACITY, LearnedMove, MAX_ITEM_STACK,
};
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use crystal_core::world::collision::PlayerTraversalState;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use crystal_runtime::CrystalRuntime;

use super::super::super::{
    BevyShellConfig, BevyShellStart, VisibleFieldItemPresentation, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::super::badge_trails::load;
use super::super::interior_life::collision;
use super::super::minnesota_field_use::clear_whirlpool;
use super::super::r10_gallery::{continue_save, press, settle};
use super::super::winona::travel;

const EDDY: &str = "MN_LEECH_EDDY_CACHE";
const LAKE: &str = "MnLeechLake";
const ELY_SHORE: &str = "MnElyShorePass";
const ELY_GRANITE_SCRIPT: &str = "MnElyShoreGraniteCache";
const ELY_GRANITE_RECEIPT: &str = "EVENT_MN_ELY_SHORE_GRANITE_CACHE";

fn approach_eddy(c: &mut VisibleShellController) {
    travel(c, GameButton::Right, LAKE, (59, 20));
    let world = c.shell.shell.session().overworld();
    assert_eq!(
        world.player.facing,
        Direction::Right,
        "successful eastward paddle faces the eddy"
    );
    let target = c
        .shell
        .shell
        .runtime()
        .data()
        .field_block_target_metatile_in_front(world)
        .expect("eddy metatile in front");
    assert_eq!(target, (30, 10));
    let index = world
        .map
        .metatile_index(target.0 as i16, target.1 as i16)
        .expect("eddy block");
    assert_eq!(
        world.map.metatile_ids[index], 0x07,
        "the undispersed current must face the paddler"
    );
    clear_whirlpool(c);
    travel(c, GameButton::Right, LAKE, (60, 20));
    assert_eq!(
        c.shell.shell.session().overworld().player.mode,
        MovementMode::Surf
    );
}

// Continue reloads temporary field-move blocks. Save off the current and disperse it again.
fn continue_at_site(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    c: &mut VisibleShellController,
    eddy: bool,
) -> VisibleShellController {
    if eddy {
        travel(c, GameButton::Left, LAKE, (59, 20));
        travel(c, GameButton::Left, LAKE, (58, 20));
    }
    let mut loaded = continue_save(root.clone(), runtime.clone(), c);
    if eddy {
        approach_eddy(&mut loaded);
    }
    loaded
}

// Validate the dry approach from the actual west ladder without placing a
// character over a warp, another actor, or a water tile.
fn assert_reachable_seep_bank(runtime: &CrystalRuntime, room: &MapModule) {
    assert!(room.events.warps.iter().any(|w| {
        w.index == 1 && (w.x, w.y) == (3, 17)
            && w.target_map == "MnR20C00R00" && w.target_warp_id == 2
    }));
    assert_eq!(collision(runtime, room, (3, 17)), Some("LADDER"));
    let start = (4_i16, 17_i16);
    let goal = (22_i16, 10_i16);
    let dry_free = |p: (i16, i16)| {
        collision(runtime, room, p) == Some("FLOOR")
            && !room.objects.iter().any(|o| (o.x as i16, o.y as i16) == p)
            && !room.events.warps.iter().any(|w| (w.x as i16, w.y as i16) == p)
            && !room.events.coord_events.iter().any(|e| (e.x as i16, e.y as i16) == p)
    };
    assert!(dry_free(start) && dry_free(goal));
    let mut seen = BTreeSet::from([start]);
    let mut pending = VecDeque::from([start]);
    while let Some((x, y)) = pending.pop_front() {
        for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if dry_free(p) && seen.insert(p) {
                pending.push_back(p);
            }
        }
    }
    assert!(seen.contains(&goal), "actual ladder has a dry path to the seep bank");
}

fn fixture(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    room: &MapModule,
    event: &BackgroundEvent,
) -> VisibleShellController {
    use Direction::{Down, Left, Right, Up};
    let target = TilePosition::new(event.x as i16, event.y as i16);
    let (at, facing, role) = [
        "FLOOR",
        "TALL_GRASS",
        "LONG_GRASS",
        "BRIDGE_EW_DECK",
        "BRIDGE_NS_DECK",
        "WATER",
        "BRIDGE_EW_WATER",
        "BRIDGE_NS_WATER",
        "WHIRLPOOL",
    ]
    .into_iter()
    .find_map(|role| {
        [(Up, Down), (Down, Up), (Left, Right), (Right, Left)]
            .into_iter()
            .find_map(|(side, facing)| {
                let at = target.moved(side);
                let empty = !room.objects.iter().any(|object| {
                    (i16::try_from(object.x).ok(), i16::try_from(object.y).ok())
                        == (Some(at.x), Some(at.y))
                });
                (empty && collision(runtime, room, (at.x, at.y)) == Some(role))
                    .then_some((at, facing, role))
            })
    })
    .unwrap_or_else(|| panic!("no search position beside {}", event.script));

    let launch = if role == "WHIRLPOOL" {
        assert_eq!(
            (&*room.id, event.script.as_str(), at),
            (LAKE, EDDY, TilePosition::new(60, 20))
        );
        let launch = TilePosition::new(58, 20);
        assert_eq!(
            collision(runtime, room, (launch.x, launch.y)),
            Some("WATER")
        );
        launch
    } else if role == "WATER" {
        // New-game initialization always validates the spawn on foot. Start on the
        // surveyed dry bank before installing the fixture's checked Surf position.
        let bank = match event.script.as_str() {
            "MN_R12_GROTTO_REVIVE" => TilePosition::new(28, 11),
            "MN_CAVE_R20_SEEP_CACHE" => {
                assert_eq!(room.id, "MnR20Cave1F");
                assert_eq!((room.attributes.width, room.attributes.height), (25, 11));
                assert_eq!((target, at, facing), (
                    TilePosition::new(24, 10), TilePosition::new(23, 10), Right,
                ));
                assert_eq!(collision(runtime, room, (24, 10)), Some("WALL"));
                for blocked in [(24, 9), (24, 11), (25, 10)] {
                    assert_eq!(collision(runtime, room, blocked), Some("WALL"));
                }
                assert_eq!(collision(runtime, room, (23, 10)), Some("WATER"));
                assert_reachable_seep_bank(runtime, room);
                assert!(runtime.data().overworld_session_for_traversal(
                    &room.id, at, 0, PlayerTraversalState::Walk,
                ).is_err(), "seep cache approach is Surf-only");
                TilePosition::new(22, 10)
            },
            other => panic!("unsurveyed Surf position for {other}"),
        };
        assert_eq!(collision(runtime, room, (bank.x, bank.y)), Some("FLOOR"));
        bank
    } else {
        at
    };
    let mut c = VisibleShellController {
        shell: initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: runtime
                    .title_new_game_spawn_identifier()
                    .expect("home spawn"),
                map_name: room.id.clone(),
                tile_x: launch.x,
                tile_y: launch.y,
            },
            BevyShellConfig {
                smoke_player_name: Some("CHRIS".into()),
                ..Default::default()
            },
        )
        .expect("explicit search position"),
    };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    c.set_runtime_journal_enabled(false);
    let session = c.shell.shell.session_mut();
    if role == "WATER" {
        let afloat = runtime
            .data()
            .overworld_session_for_traversal(&room.id, at, 0, PlayerTraversalState::Surf)
            .expect("native occupancy accepts the surveyed Surf approach");
        if event.script == "MN_CAVE_R20_SEEP_CACHE" {
            // Compare the assembled room with the actual checked Surf world,
            // using the same three metatiles that govern the approach.
            for p in [(22_i16, 10_i16), (23, 10), (24, 10)] {
                let index = afloat.map.metatile_index(p.0 / 2, p.1 / 2)
                    .expect("effective seep metatile");
                let authored = usize::try_from(p.1 / 2).unwrap()
                    * usize::from(room.attributes.width) + usize::try_from(p.0 / 2).unwrap();
                assert_eq!(afloat.map.metatile_ids[index], room.blocks[authored]);
            }
        }
        session.overworld_mut().player.tile = afloat.player.tile;
    }
    session.overworld_mut().set_player_facing(facing);
    if role.ends_with("WATER") || role == "WHIRLPOOL" {
        session.overworld_mut().player.mode = MovementMode::Surf;
    }
    if role == "WHIRLPOOL" {
        let mut partner = runtime
            .data()
            .create_pokemon("REEDRAFT", 40, Dv::default())
            .expect("active Minnesota water partner");
        for name in ["SURF", "WHIRLPOOL"] {
            assert!(partner.species.tmhm_learnset.iter().any(|m| m == name));
        }
        partner.moves = ["SURF", "WHIRLPOOL"]
            .into_iter()
            .map(|name| LearnedMove {
                name: name.into(),
                current_pp: runtime.data().moves[name].pp,
                pp_ups: 0,
            })
            .collect();
        let state = session.state_mut();
        state.storage.party.pokemon[0] = Some(partner);
        state.sync_party_from_storage();
        for (index, flag) in BADGE_ENGINE_FLAGS.iter().take(7).enumerate() {
            state.badges.johto[index] = true;
            state
                .flags
                .set_engine_flag(flag, true)
                .expect("prior field badge");
        }
        state
            .flags
            .set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F", true)
            .expect("isolate reward while paddling");
        mark_runtime_snapshot_dirty(&mut c.shell);
        approach_eddy(&mut c);
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c
}

#[derive(Debug, PartialEq)]
enum Search {
    Full,
    Collected,
    Spent,
}

fn search(c: &mut VisibleShellController, event: &BackgroundEvent, expected: Search) {
    let current = c
        .shell
        .shell
        .current_overworld_interaction_checked()
        .expect("A-button target");
    if expected == Search::Spent {
        assert!(
            current.is_none(),
            "collected site still answers A: {}",
            event.script
        );
    } else {
        let hit = current.unwrap_or_else(|| {
            panic!(
                "no A-button target at {} ({}, {})",
                event.script, event.x, event.y
            )
        });
        assert_eq!(hit.script, event.script);
        assert_eq!(
            hit.target_tile,
            TilePosition::new(event.x as i16, event.y as i16)
        );
    }
    press(c, GameButton::A);
    let outcome = match c
        .shell
        .visible_field_item_notice
        .as_ref()
        .map(|notice| &notice.presentation)
    {
        Some(VisibleFieldItemPresentation::HiddenItem { sound_id: None }) => Search::Full,
        Some(VisibleFieldItemPresentation::HiddenItem { sound_id: Some(_) }) => Search::Collected,
        None => Search::Spent,
        other => panic!("wrong pickup presentation for {}: {other:?}", event.script),
    };
    assert_eq!(
        outcome,
        expected,
        "pickup feedback for {}; status={:?}, field={:?}, events={:?}, tile={:?}, facing={:?}, mode={:?}",
        event.script,
        c.shell.last_action_status,
        c.shell.field_notice,
        c.shell.last_audio_events,
        c.shell.shell.session().overworld().player.tile,
        c.shell.shell.session().overworld().player.facing,
        c.shell.shell.session().overworld().player.mode
    );
    settle(c, &event.script);
}

#[test]
#[ignore = "requires an Ely Challenge archive in MN_BADGE_TRAILS_PACK"]
fn ely_hidden_items_survive_full_pockets_and_continue() {
    let (root, runtime) = load();
    let data = runtime.data();
    let mut rooms = BTreeSet::new();
    let mut claims = BTreeSet::new();
    let mut balls = 0;
    let mut ely_granite_tm = 0;
    let mut maps: Vec<_> = data
        .maps
        .values()
        .filter(|r| r.id.starts_with("Mn"))
        .collect();
    maps.sort_by_key(|room| match room.id.as_str() {
        "MnR12Cave1F" => 0,
        "MnR20Cave1F" => 1,
        LAKE => 2,
        _ => 3,
    });
    for room in maps {
        for event in room
            .events
            .bg_events
            .iter()
            .filter(|e| e.event_type == "BGEVENT_ITEM")
        {
            let pickup = room
                .script_field_pickups
                .iter()
                .find(|row| row.command == "hiddenitem" && row.source_script == event.script)
                .expect("hidden item payload");
            let item = &data.items[pickup.item_id.as_deref().expect("reward")];
            let flag = pickup.event_flag.as_deref().expect("receipt");
            // Keep the published 59-site baseline exact; the new offshoot
            // inventory has its own bounded mechanical checkpoint below.
            if flag.starts_with("EVENT_MN_OFFSHOOT_") {
                continue;
            }
            // The historical inventory is item/ball pockets only. This exact
            // authored Ely machine has a separate native TM-capacity and
            // Continue test below; no other machine or flag is exempted.
            if flag == ELY_GRANITE_RECEIPT {
                assert_eq!(room.id, ELY_SHORE);
                assert_eq!(event.script, ELY_GRANITE_SCRIPT);
                assert_eq!(item.script_name, "TM_ICY_WIND");
                assert_eq!(item.pocket, ITEM_POCKET_TM_HM);
                assert_eq!(pickup.quantity, 1);
                ely_granite_tm += 1;
                continue;
            }
            assert!(claims.insert(flag), "shared receipt {flag}");
            rooms.insert(&room.id);
            assert_eq!(pickup.quantity, 1);
            let (filler, capacity) = match item.pocket.as_str() {
                ITEM_POCKET_ITEM => ("AWAKENING", ITEM_POCKET_CAPACITY),
                ITEM_POCKET_BALL => {
                    balls += 1;
                    ("FAST_BALL", BALL_POCKET_CAPACITY)
                }
                p => panic!("unsupported hidden reward pocket {p}"),
            };
            let filler = &data.items[filler];
            assert_eq!(item.pocket, filler.pocket);
            assert_ne!(item.script_name, filler.script_name);
            let mut c = fixture(&root, &runtime, room, event);
            let state = c.shell.shell.session_mut().state_mut();
            assert!(
                !state
                    .flags
                    .is_event_flag_set(flag)
                    .expect("unclaimed receipt")
            );
            for _ in 0..capacity {
                assert!(
                    state
                        .bag
                        .add_item(filler, MAX_ITEM_STACK)
                        .expect("fill pocket")
                );
            }
            let mut expected = state.bag.clone();
            mark_runtime_snapshot_dirty(&mut c.shell);
            search(&mut c, event, Search::Full);
            let state = c.shell.shell.session().state();
            assert_eq!(
                state.bag, expected,
                "full pocket consumed or granted {}",
                event.script
            );
            assert!(!state.flags.is_event_flag_set(flag).expect("failed claim"));
            let mut c = continue_at_site(&root, &runtime, &mut c, event.script == EDDY);
            let state = c.shell.shell.session_mut().state_mut();
            assert!(
                state
                    .bag
                    .remove_item(filler, MAX_ITEM_STACK)
                    .expect("free one slot")
            );
            assert!(
                expected
                    .remove_item(filler, MAX_ITEM_STACK)
                    .expect("expected free slot")
            );
            assert!(expected.add_item(item, 1).expect("expected reward"));
            mark_runtime_snapshot_dirty(&mut c.shell);
            search(&mut c, event, Search::Collected);
            let state = c.shell.shell.session().state();
            assert_eq!(state.bag, expected, "wrong reward at {}", event.script);
            assert!(
                state
                    .flags
                    .is_event_flag_set(flag)
                    .expect("successful receipt")
            );
            let mut c = continue_at_site(&root, &runtime, &mut c, event.script == EDDY);
            search(&mut c, event, Search::Spent);
            let state = c.shell.shell.session().state();
            assert_eq!(state.bag, expected, "duplicate reward at {}", event.script);
            assert!(
                state
                    .flags
                    .is_event_flag_set(flag)
                    .expect("persisted receipt")
            );
            eprintln!(
                "hidden reward verified: {} ({},{}) {} {}",
                room.id, event.x, event.y, item.script_name, flag
            );
        }
    }
    assert_eq!((claims.len(), rooms.len(), balls), (59, 49, 11));
    assert_eq!(ely_granite_tm, 1, "exact Ely machine is separately exercised");
}

/// Local disposable checkpoint at the preserved granite cache, not a campaign.
/// Both the failed full TM-stack search and successful award use real A input.
#[test]
#[ignore = "requires the regional pack with the authored Ely Shore granite TM"]
fn ely_shore_granite_tm_native_search_capacity_continue_and_duplicate_guard() -> anyhow::Result<()> {
    let (root, runtime) = load();
    let data = runtime.data();
    let room = &data.maps[ELY_SHORE];
    assert_eq!((room.attributes.width, room.attributes.height), (39, 38));
    let events = room.events.bg_events.iter().filter(|e| {
        e.event_type == "BGEVENT_ITEM" && e.script == ELY_GRANITE_SCRIPT
    }).collect::<Vec<_>>();
    assert_eq!(events.len(), 1);
    let event = events[0];
    assert_eq!((event.x, event.y), (6, 66));
    let claims = room.script_field_pickups.iter().filter(|p| {
        p.command == "hiddenitem" && p.source_script == ELY_GRANITE_SCRIPT
    }).collect::<Vec<_>>();
    assert_eq!(claims.len(), 1);
    let pickup = claims[0];
    assert_eq!(pickup.event_flag.as_deref(), Some(ELY_GRANITE_RECEIPT));
    assert_eq!(pickup.item_id.as_deref(), Some("TM_ICY_WIND"));
    assert_eq!(pickup.quantity, 1);
    let item = &data.items["TM_ICY_WIND"];
    assert_eq!(item.pocket, ITEM_POCKET_TM_HM);
    assert!(item.tmhm_index.is_some());
    assert_eq!(item.tmhm_move.as_deref(), Some("ICY_WIND"));
    assert_eq!(collision(&runtime, room, (6, 66)), Some("WALL"));
    assert!(matches!(collision(&runtime, room, (6, 65)), Some("FLOOR" | "TALL_GRASS")));

    for full in [false, true] {
        let mut c = fixture(&root, &runtime, room, event);
        let start = c.shell.shell.session().overworld().player.tile;
        assert_eq!(start, TilePosition::new(6, 65));
        assert_eq!(c.shell.shell.session().overworld().player.facing, Direction::Down);
        assert_eq!(c.shell.shell.session().overworld().player.mode, MovementMode::Normal);
        let state = c.shell.shell.session().state();
        assert!(!state.flags.is_event_flag_set(ELY_GRANITE_RECEIPT)?);
        assert_eq!(state.bag.quantity(item), 0);
        let found = data.find_itemfinder_hidden_item(state, &room.id, start)?
            .expect("discoverable exact Ely granite cache");
        assert_eq!(found.event_flag, ELY_GRANITE_RECEIPT);
        assert_eq!(found.item_id, item.script_name);

        if full {
            let state = c.shell.shell.session_mut().state_mut();
            assert!(state.bag.add_item(item, MAX_ITEM_STACK).expect("fill exact TM stack"));
            mark_runtime_snapshot_dirty(&mut c.shell);
            let before = c.shell.shell.session().state().bag.clone();
            search(&mut c, event, Search::Full);
            let state = c.shell.shell.session().state();
            assert_eq!(state.bag, before);
            assert!(!state.flags.is_event_flag_set(ELY_GRANITE_RECEIPT)?);
            c = continue_at_site(&root, &runtime, &mut c, false);
            assert_eq!(c.shell.shell.session().overworld().player.tile, start);
            let state = c.shell.shell.session_mut().state_mut();
            assert!(!state.flags.is_event_flag_set(ELY_GRANITE_RECEIPT)?);
            assert_eq!(state.bag, before);
            assert!(state.bag.remove_item(item, 1).expect("free one TM slot"));
            mark_runtime_snapshot_dirty(&mut c.shell);
        }

        let before = c.shell.shell.session().state().bag.clone();
        let mut expected = before.clone();
        assert!(expected.add_item(item, 1).expect("expected native TM"));
        search(&mut c, event, Search::Collected);
        let state = c.shell.shell.session().state();
        assert_eq!(state.bag, expected);
        assert_eq!(state.bag.quantity(item), before.quantity(item) + 1);
        assert!(state.flags.is_event_flag_set(ELY_GRANITE_RECEIPT)?);
        c = continue_at_site(&root, &runtime, &mut c, false);
        assert_eq!(c.shell.shell.session().overworld().player.tile, start);
        assert_eq!(c.snapshot()?.overworld.map_name, ELY_SHORE);
        search(&mut c, event, Search::Spent);
        let state = c.shell.shell.session().state();
        assert_eq!(state.bag, expected);
        assert!(state.flags.is_event_flag_set(ELY_GRANITE_RECEIPT)?);
        assert!(data.find_itemfinder_hidden_item(state, &room.id, start)?.is_none());
    }
    eprintln!("Ely granite native reward verified: (6,65) faces (6,66), TM_ICY_WIND and {ELY_GRANITE_RECEIPT}");
    Ok(())
}

/// All newly authored offshoot rewards are native field pickups, not text-only
/// decoration. Exercise one item and one TM from each half, never a campaign.
#[test]
#[ignore = "requires the Northstar regional pack and new offshoot reward materializers"]
fn northstar_offshoot_hidden_items_and_tms_are_discoverable_and_durable() -> anyhow::Result<()> {
    let (root, runtime) = load();
    let data = runtime.data();
    let mut flags = BTreeSet::new();
    let mut tm_ids = BTreeSet::new();
    let mut fixtures = std::collections::BTreeMap::new();
    let mut hidden = 0usize;
    let mut visible = 0usize;
    for room in data.maps.values().filter(|r| r.id.starts_with("Mn")) {
        for pickup in &room.script_field_pickups {
            if !matches!(pickup.command.as_str(), "hiddenitem" | "itemball") {
                continue;
            }
            let flag = pickup
                .event_flag
                .as_deref()
                .filter(|f| f.starts_with("EVENT_MN_OFFSHOOT_"))
                .or_else(|| {
                    room.objects
                        .iter()
                        .find(|a| {
                            a.script == pickup.source_script
                                && a.event_flag.starts_with("EVENT_MN_OFFSHOOT_")
                        })
                        .map(|a| a.event_flag.as_str())
                });
            let Some(flag) = flag.filter(|f| f.starts_with("EVENT_MN_OFFSHOOT_")) else {
                continue;
            };
            let region = if flag.starts_with("EVENT_MN_OFFSHOOT_SOUTH_") {
                "south"
            } else if flag.starts_with("EVENT_MN_OFFSHOOT_NORTH_") {
                "north"
            } else {
                panic!("unscoped offshoot receipt {flag}")
            };
            assert!(flags.insert(flag), "duplicate offshoot receipt {flag}");
            assert_eq!(pickup.quantity, 1);
            let item = &data.items[pickup.item_id.as_deref().expect("real item")];
            let machine = item.pocket == ITEM_POCKET_TM_HM;
            if machine {
                assert!(item.script_name.starts_with("TM_"), "not a progression HM");
                assert!(
                    tm_ids.insert(item.script_name.as_str()),
                    "duplicate new TM {}",
                    item.script_name
                );
                assert!(item.tmhm_index.is_some());
                let movement = item.tmhm_move.as_deref().expect("indexed TM move");
                assert!(data.moves.contains_key(movement));
                assert!(
                    data.pokemon
                        .values()
                        .any(|p| p.tmhm_learnset.iter().any(|m| m == movement)),
                    "unlearnable TM {movement}"
                );
            }
            let (x, y) = if pickup.command == "hiddenitem" {
                let event = room
                    .events
                    .bg_events
                    .iter()
                    .find(|e| e.event_type == "BGEVENT_ITEM" && e.script == pickup.source_script)
                    .expect("native hidden background item");
                hidden += 1;
                fixtures
                    .entry((region, machine))
                    .or_insert((room, event, pickup));
                (event.x, event.y)
            } else {
                let actor = room
                    .objects
                    .iter()
                    .find(|a| {
                        a.object_type == "OBJECTTYPE_ITEMBALL"
                            && a.script == pickup.source_script
                            && a.event_flag == flag
                    })
                    .expect("native visible itemball");
                visible += 1;
                (actor.x, actor.y)
            };
            assert!(x < room.attributes.width * 2 && y < room.attributes.height * 2);
            assert_eq!(
                room.events
                    .warps
                    .iter()
                    .filter(|e| (e.x, e.y) == (x, y))
                    .count(),
                0
            );
            assert_eq!(
                room.events
                    .coord_events
                    .iter()
                    .filter(|e| (e.x, e.y) == (x, y))
                    .count(),
                0
            );
            assert!(
                [(0i16, -1i16), (0, 1), (-1, 0), (1, 0)]
                    .into_iter()
                    .any(|(dx, dy)| {
                        let at = (x as i16 + dx, y as i16 + dy);
                        matches!(
                            collision(&runtime, room, at),
                            Some(
                                "FLOOR"
                                    | "TALL_GRASS"
                                    | "LONG_GRASS"
                                    | "BRIDGE_EW_DECK"
                                    | "BRIDGE_NS_DECK"
                            )
                        ) && !room.objects.iter().any(|a| (a.x as i16, a.y as i16) == at)
                    }),
                "no on-foot search approach {flag}"
            );
            eprintln!(
                "offshoot {} ({},{}) {} {} {}",
                room.id, x, y, item.script_name, pickup.command, flag
            );
        }
    }
    assert!(flags.len() >= 16, "expected broad regional distribution");
    assert!(tm_ids.len() >= 6, "expected meaningful machine rewards");
    assert!(hidden >= 8, "expected genuine buried pickups");
    assert_eq!(
        fixtures.len(),
        4,
        "both halves need real hidden items and TMs"
    );
    for ((region, machine), (room, event, pickup)) in fixtures {
        let item = &data.items[pickup.item_id.as_deref().unwrap()];
        let flag = pickup.event_flag.as_deref().unwrap();
        let mut c = fixture(&root, &runtime, room, event);
        let player = c.shell.shell.session().overworld().player.tile;
        {
            let state = c.shell.shell.session_mut().state_mut();
            // Isolate this site: the native finder returns first in screen
            // order, not nearest. Prior nearby caches are marked claimed only
            // in this synthetic local checkpoint to prove the new site's cue.
            for p in room
                .script_field_pickups
                .iter()
                .filter(|p| p.command == "hiddenitem")
            {
                if let Some(other) = p.event_flag.as_deref().filter(|other| *other != flag) {
                    state
                        .flags
                        .set_event_flag(other, true)
                        .expect("synthetic prior claim");
                }
            }
            let found = data
                .find_itemfinder_hidden_item(state, &room.id, player)?
                .expect("Itemfinder locates new hidden cache");
            assert_eq!(found.event_flag, flag);
            assert_eq!(found.item_id, item.script_name);
            let (filler, slots) = match item.pocket.as_str() {
                ITEM_POCKET_TM_HM => (item, 1),
                ITEM_POCKET_ITEM => (&data.items["AWAKENING"], ITEM_POCKET_CAPACITY),
                ITEM_POCKET_BALL => (&data.items["FAST_BALL"], BALL_POCKET_CAPACITY),
                p => panic!("unexpected offshoot pocket {p}"),
            };
            for _ in 0..slots {
                assert!(
                    state
                        .bag
                        .add_item(filler, MAX_ITEM_STACK)
                        .expect("fill pocket")
                );
            }
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        let before = c.shell.shell.session().state().bag.clone();
        search(&mut c, event, Search::Full);
        assert_eq!(c.shell.shell.session().state().bag, before);
        assert!(
            !c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set(flag)
                .expect("event receipt")
        );
        let mut c = continue_at_site(&root, &runtime, &mut c, false);
        let mut expected = c.shell.shell.session().state().bag.clone();
        {
            let state = c.shell.shell.session_mut().state_mut();
            let (filler, amount) = match item.pocket.as_str() {
                ITEM_POCKET_TM_HM => (item, 1),
                ITEM_POCKET_ITEM => (&data.items["AWAKENING"], MAX_ITEM_STACK),
                ITEM_POCKET_BALL => (&data.items["FAST_BALL"], MAX_ITEM_STACK),
                _ => unreachable!(),
            };
            assert!(state.bag.remove_item(filler, amount).expect("free space"));
            assert!(
                expected
                    .remove_item(filler, amount)
                    .expect("expected space")
            );
            assert!(expected.add_item(item, 1).expect("expected item"));
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        search(&mut c, event, Search::Collected);
        assert_eq!(c.shell.shell.session().state().bag, expected);
        assert!(
            c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set(flag)
                .expect("event receipt")
        );
        let mut c = continue_at_site(&root, &runtime, &mut c, false);
        search(&mut c, event, Search::Spent);
        let state = c.shell.shell.session().state();
        assert_eq!(state.bag, expected);
        assert!(state.flags.is_event_flag_set(flag).expect("event receipt"));
        assert!(
            data.find_itemfinder_hidden_item(state, &room.id, player)?
                .is_none()
        );
        eprintln!(
            "offshoot native checkpoint {region} TM={machine} {}",
            item.script_name
        );
    }
    eprintln!(
        "new offshoot native rewards: {} hidden / {} visible; {} TMs",
        hidden,
        visible,
        tm_ids.len()
    );
    Ok(())
}

#[test]
#[ignore = "requires the regional pack with the new offshoot rewards"]
fn northstar_offshoot_visible_tm_ball_and_legacy_landing() -> anyhow::Result<()> {
    let (root, runtime) = load();
    let data = runtime.data();
    let room = &data.maps["MnR05C00R01"];
    let script = "MN_OFFSHOOT_SOUTH_R05_CLIFF_FLOWERS";
    let actor = room
        .objects
        .iter()
        .find(|o| o.script == script)
        .expect("new cliff TM ball");
    let flag = &actor.event_flag;
    let item = &data.items["TM_DETECT"];
    let target = TilePosition::new(actor.x as i16, actor.y as i16);
    // A previous save standing on the newly placed ball must remain playable.
    let mut prior = crystal_core::state::GameState::reset_wram_for_new_game();
    prior.overworld = crystal_core::state::OverworldMemory::Active {
        map_name: room.id.clone(),
        tile: target,
        facing: Direction::Down,
        mode: MovementMode::Normal,
    };
    // Initialize flags using a real regional checkpoint before old-save repair.
    let mock = BackgroundEvent {
        x: actor.x,
        y: actor.y,
        event_type: "BGEVENT_ITEM".into(),
        script: script.into(),
    };
    let mut c = fixture(&root, &runtime, room, &mock);
    prior.flags = c.shell.shell.session().state().flags.clone();
    data.restore_route_hidden_items_south_landing(&mut prior)?;
    let (_, landing, _, _) = prior
        .overworld
        .snapshot_identity()
        .expect("recovered route");
    assert_ne!(landing, target);
    assert_eq!(
        collision(&runtime, room, (landing.x, landing.y)),
        Some("FLOOR")
    );
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .expect("real A ball")
            .script,
        script
    );
    let before = c.shell.shell.session().state().bag.quantity(item);
    c = super::super::minneapolis::capture(
        c,
        "NORTHSTAR_OFFSHOOT_ART",
        "route-5-tm-offshoot-before",
    )?;
    press(&mut c, GameButton::A);
    assert!(matches!(
        c.shell
            .visible_field_item_notice
            .as_ref()
            .map(|n| &n.presentation),
        Some(VisibleFieldItemPresentation::ItemBall)
    ));
    c = super::super::minneapolis::capture(c, "NORTHSTAR_OFFSHOOT_ART", "route-5-detect-found")?;
    settle(&mut c, script);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set(flag)
            .expect("found TM flag")
    );
    let mut c = continue_at_site(&root, &runtime, &mut c, false);
    assert!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .is_none()
    );
    press(&mut c, GameButton::A);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    Ok(())
}

/// The original west entrance sign routes a player to a physical hidden TM.
/// Two local public checkpoints isolate the clue and reward, no route bypass
/// or campaign receipt is altered in production.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK; native Route 15 sign and one optional hidden TM"]
fn route15_west_bank_sign_leads_to_actual_dam_stone_hidden_tm() -> anyhow::Result<()> {
    let (root, runtime) = load();
    let data = runtime.data();
    let room = &data.maps["MnR15C00R00"];
    let sign = room.events.bg_events.iter().find(|e| e.script == "MN_R15_SIGN_01").expect("real west entrance sign");
    let cache = room.events.bg_events.iter().find(|e| e.script == "MN_OFFSHOOT_NORTH_DAM_STONE").expect("real stone cache");
    assert_eq!((sign.x, sign.y), (3, 21));
    assert_eq!((cache.x, cache.y), (25, 19));
    assert_eq!(collision(&runtime, room, (25, 20)), Some("FLOOR"));
    let item = &data.items["TM_IRON_TAIL"];
    let flag = "EVENT_MN_OFFSHOOT_NORTH_DAM_STONE";
    let mut reader = fixture(&root, &runtime, room, sign);
    assert_eq!(reader.shell.shell.current_overworld_interaction_checked()?.expect("public sign").script, sign.script);
    let start = reader.shell.shell.session().state().bag.quantity(item);
    super::super::winona::press(&mut reader, GameButton::A);
    super::super::winona::cinematic_read(&mut reader, "MN_R15_SIGN_01Text", &["DETROIT LAKES", "BRAINERD", "ICE BEAM", "LAKE CIRCUIT", "Old dam lesson", "West bank: check east end of ledge."]);
    assert_eq!(reader.shell.shell.session().state().bag.quantity(item), start);
    assert!(!reader.shell.shell.session().state().flags.is_event_flag_set(flag).expect("native hidden TM receipt"));
    let mut c = fixture(&root, &runtime, room, cache);
    assert_eq!(c.shell.shell.session().overworld().player.mode, MovementMode::Normal);
    let before = c.shell.shell.session().state().bag.quantity(item);
    search(&mut c, cache, Search::Collected);
    assert!(c.shell.shell.session().state().flags.is_event_flag_set(flag).expect("native hidden TM receipt"));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before + 1);
    let mut c = continue_at_site(&root, &runtime, &mut c, false);
    search(&mut c, cache, Search::Spent);
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before + 1);
    Ok(())
}
