//! Explicit resources/defeated-trainer fixtures; all journeys and quests use input.
use std::path::PathBuf;

use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{fixture, load, talk, travel, walk};
use super::r10_gallery::{continue_save, press};

#[path = "international_falls_journey.rs"]
mod journey;

const CITY: &str = "MnInternationalFalls";
const CLINIC: &str = "MnInternationalFallsPokecenter1F";
const REPORT: &str = "EVENT_MN_BORDER_REPORT";
const ARRIVED: &str = "EVENT_MN_FALLS_VOYAGEURS_ARRIVAL";
const GIVEN: &str = "EVENT_MN_BORDER_CIRCUIT_REWARDED";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
fn point(v: &Value) -> (i16, i16) {
    (
        v[0].as_i64().expect("x") as i16,
        v[1].as_i64().expect("y") as i16,
    )
}
fn flag(c: &VisibleShellController, n: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(n)
        .expect("native event")
}
fn qualify(c: &mut VisibleShellController) {
    let state = c.shell.shell.session_mut().state_mut();
    for (i, name) in BADGE_ENGINE_FLAGS[..8].iter().enumerate() {
        state.badges.johto[i] = true;
        state
            .flags
            .set_engine_flag(name, true)
            .expect("badge fixture");
    }
    state
        .flags
        .set_event_flag(SIGNAL, true)
        .expect("signal fixture");
    mark_runtime_snapshot_dirty(&mut c.shell);
}
fn cross(c: &mut VisibleShellController, b: GameButton, map: &str, at: (i16, i16)) {
    for _ in 0..8 {
        press(c, b);
        if c.snapshot().expect("seam").overworld.map_name == map {
            break;
        }
    }
    let s = c.snapshot().expect("native arrival").overworld;
    assert_eq!(s.map_name, map);
    assert_eq!((s.tile.x, s.tile.y), at);
}

const STARTED: &str = "EVENT_MN_FALLS_VOYAGEURS_STARTED";
const RIVER: &str = "MnRainyRiverIcefields";
const WEST: &str = "MnR20C00R00";
const EAST: &str = "MnR20C01R00";
const CAMP: &str = "MnBoundaryWaters";
const RANGER: (i16, i16) = (2, 3);
const DESK: (i16, i16) = (2, 4);

fn answer(c: &mut VisibleShellController, yes: bool) {
    press(c, GameButton::Up);
    press(c, GameButton::A);
    super::northstar_ice_lair::choice(c, yes);
    super::r10_gallery::settle(c, "ranger or ski guide");
}

fn prior(c: &mut VisibleShellController, event: &str) {
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag(event, true)
        .expect("prior border quest progress");
    mark_runtime_snapshot_dirty(&mut c.shell);
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn international_falls_controller_border_public_roads_and_false_arrivals() {
    let (root, r, _) = load();
    let mut c = fixture(&root, &r, CLINIC, DESK);
    assert!(talk(&mut c, RANGER).contains("MnFallsbadge_linesText"));
    assert!(!flag(&c, REPORT));
    qualify(&mut c);
    answer(&mut c, false);
    assert!(!flag(&c, REPORT));
    answer(&mut c, true);
    assert!(flag(&c, REPORT));
    assert!(!flag(&c, STARTED));
    assert!(!flag(&c, ARRIVED));
    assert!(!flag(&c, GIVEN));

    // Even an unregistered visitor can cross freely in either direction.
    let mut visitor = fixture(&root, &r, RIVER, (60, 45));
    for _ in 0..5 {
        press(&mut visitor, GameButton::Right);
        if visitor.snapshot().expect("public edge").overworld.tile.x == 63 {
            break;
        }
    }
    cross(&mut visitor, GameButton::Right, WEST, (0, 45));
    assert!(!flag(&visitor, STARTED));
    cross(&mut visitor, GameButton::Left, RIVER, (63, 45));

    let mut incoming = fixture(&root, &r, "MnR17C00R00", (36, 0));
    cross(&mut incoming, GameButton::Up, CITY, (20, 27));
    travel(&mut incoming, &r, CLINIC);
    assert_eq!(incoming.snapshot().expect("inbound care").overworld.map_name, CLINIC);

    for lane in 0..=1 {
        let mut c = fixture(&root, &r, CAMP, (0, 24 + lane));
        qualify(&mut c);
        prior(&mut c, REPORT);
        c = continue_save(root.clone(), r.clone(), &mut c);
        assert!(!flag(&c, ARRIVED), "Continue at camp is not a crossing");
        cross(&mut c, GameButton::Left, EAST, (63, 36 + lane));
        assert!(!flag(&c, STARTED));
        cross(&mut c, GameButton::Right, CAMP, (0, 24 + lane));
        assert!(!flag(&c, ARRIVED), "stepping out and back earned credit");

        let mut c = fixture(&root, &r, RIVER, (63, 44 + lane));
        qualify(&mut c);
        prior(&mut c, REPORT);
        cross(&mut c, GameButton::Right, WEST, (0, 44 + lane));
        assert!(flag(&c, STARTED));
        cross(&mut c, GameButton::Left, RIVER, (63, 44 + lane));
        assert!(!flag(&c, STARTED), "turning back must cancel the attempt");
        assert!(!flag(&c, ARRIVED));
    }

    // An interrupted attempt cannot be resumed by approaching from Gunflint.
    let mut c = fixture(&root, &r, "MnR12C00R00", (0, 28));
    qualify(&mut c);
    prior(&mut c, REPORT);
    prior(&mut c, STARTED);
    cross(&mut c, GameButton::Left, CAMP, (63, 24));
    assert!(!flag(&c, ARRIVED));
    assert!(!flag(&c, STARTED));
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn international_falls_controller_border_missing_prerequisites_and_old_saves() {
    let (root, r, _) = load();
    // Public roads remain open. The badge, check-in and lighthouse checks
    // belong to the ranger's recognition of the crossing at the far camp.
    for missing in BADGE_ENGINE_FLAGS[..8].iter().copied().chain([REPORT, SIGNAL]) {
        let mut c = fixture(&root, &r, EAST, (63, 36));
        qualify(&mut c);
        prior(&mut c, REPORT);
        prior(&mut c, STARTED);
        let state = c.shell.shell.session_mut().state_mut();
        if let Some(index) = BADGE_ENGINE_FLAGS[..8].iter().position(|&b| b == missing) {
            state.badges.johto[index] = false;
            state.flags.set_engine_flag(missing, false).expect("missing badge");
        } else {
            state.flags.clear_event_flag(missing).expect("missing report or signal");
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        cross(&mut c, GameButton::Right, CAMP, (0, 24));
        assert!(!flag(&c, STARTED));
        assert!(!flag(&c, ARRIVED), "recorded crossing without {missing}");
    }

    // Earlier saves can have an earned arrival but no departure marker.
    let mut old = fixture(&root, &r, CLINIC, DESK);
    qualify(&mut old);
    prior(&mut old, REPORT);
    prior(&mut old, ARRIVED);
    let mut c = continue_save(root.clone(), r.clone(), &mut old);
    assert!(!flag(&c, STARTED));
    talk(&mut c, RANGER);
    assert!(flag(&c, GIVEN));
    let item = &r.data().items["PP_UP"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
    c = continue_save(root, r.clone(), &mut c);
    talk(&mut c, RANGER);
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
}

fn quiet_route(c: &mut VisibleShellController, r: &CrystalRuntime) {
    // Keep the same empty party used by the native cave geometry fixtures.
    // No random battle or Repel timer can interrupt this crossing.
    assert!(c.snapshot().expect("route setup").party.slots.is_empty());
    for map in r.data().maps.values().filter(|m| m.id.starts_with("MnR20")) {
        for trainer in map.trainer_scripts.values() {
            prior(c, &trainer.event_flag);
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn international_falls_controller_border_cave_and_second_lane_after_continue() {
    let (root, r, _) = load();
    let mut c = fixture(&root, &r, RIVER, (63, 44));
    qualify(&mut c);
    prior(&mut c, REPORT);
    quiet_route(&mut c, &r);
    cross(&mut c, GameButton::Right, WEST, (0, 44));
    assert!(flag(&c, STARTED));
    journey::walk(&mut c, &r, WEST, (62, 32));
    super::winona::travel(&mut c, GameButton::Up, "MnR20Cave1F", (3, 16));
    c = continue_save(root, r.clone(), &mut c);
    assert!(flag(&c, STARTED));
    travel(&mut c, &r, EAST);
    assert!(flag(&c, STARTED));
    journey::walk(&mut c, &r, EAST, (63, 37));
    assert!(!flag(&c, ARRIVED));
    cross(&mut c, GameButton::Right, CAMP, (0, 25));
    assert!(flag(&c, ARRIVED));
    assert!(!flag(&c, STARTED));
    assert!(!flag(&c, GIVEN));
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn international_falls_controller_border_loop_retries_full_pack_after_continue() {
    let (root, r, _) = load();
    let mut c = fixture(&root, &r, CLINIC, DESK);
    qualify(&mut c);
    // This case starts back at the desk after a credited crossing. The
    // separate cave fixture earns the arrival with real movement.
    prior(&mut c, REPORT);
    prior(&mut c, ARRIVED);
    c.shell.shell.session_mut().state_mut().bag.items.clear();
    c.shell
        .shell
        .add_bag_item("POTION", 1)
        .expect("tossable fixture item");
    while c.shell.shell.session().state().bag.items.len()
        < crystal_core::models::bag::ITEM_POCKET_CAPACITY
    {
        c.shell
            .shell
            .add_bag_item("BERRY", 99)
            .expect("full physical pocket fixture");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    talk(&mut c, RANGER);
    assert!(!flag(&c, GIVEN));
    let item = &r.data().items["PP_UP"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 0);
    c = continue_save(root.clone(), r.clone(), &mut c);
    assert!(!flag(&c, GIVEN));
    super::detroit_lakes::toss_potion(&mut c);
    talk(&mut c, RANGER);
    assert!(flag(&c, GIVEN));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
    c = continue_save(root, r.clone(), &mut c);
    talk(&mut c, RANGER);
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
}
#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with InternationalFalls"]
fn international_falls_controller_residents_rooms_carpets_and_real_southern_road() {
    let (root, r, _) = load();
    let plan: Value = serde_json::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../planning/minnesota/towns/MnInternationalFalls.json"),
        )
        .expect("InternationalFalls source"),
    )
    .expect("native source");
    let mut c = fixture(&root, &r, CITY, (20, 25));
    for actor in plan["residents"].as_array().expect("town residents") {
        walk(&mut c, &r, point(&actor["approach"]));
        assert!(!talk(&mut c, point(&actor["tile"])).is_empty());
    }
    for placard in plan["signs"].as_array().expect("public placards") {
        walk(&mut c, &r, point(&placard["approach"]));
        assert!(!talk(&mut c, point(&placard["tile"])).is_empty());
    }
    for door in plan["doors"].as_array().expect("two real facades") {
        let name = door["target"].as_str().expect("room");
        let room = plan["interiors"]
            .as_array()
            .expect("rooms")
            .iter()
            .find(|v| v["id"] == name)
            .expect("paired room");
        walk(&mut c, &r, point(&door["tile"]));
        assert_eq!(c.snapshot().expect("native door").overworld.map_name, name);
        for actor in room["residents"].as_array().expect("residents") {
            if actor["service"] == "pokemart" {
                continue;
            }
            walk(&mut c, &r, point(&actor["approach"]));
            assert!(
                !talk(
                    &mut c,
                    point(actor.get("counter_tile").unwrap_or(&actor["tile"]))
                )
                .is_empty()
            );
        }
        for exit in room["exits"].as_array().expect("paired carpets") {
            walk(&mut c, &r, point(&exit["tile"]));
            let s = c.snapshot().expect("exact town return").overworld;
            assert_eq!(s.map_name, CITY);
            assert_eq!((s.tile.x, s.tile.y), point(&door["return_tile"]));
            walk(&mut c, &r, point(&door["tile"]));
            assert_eq!(
                c.snapshot().expect("passive reentry").overworld.map_name,
                name
            );
        }
        travel(&mut c, &r, CITY);
    }
    qualify(&mut c);
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag(REPORT, true)
        .expect("road fixture");
    mark_runtime_snapshot_dirty(&mut c.shell);
    for lane in [20, 21] {
        walk(&mut c, &r, (lane, 27));
        cross(&mut c, GameButton::Down, "MnR17C00R00", (lane + 16, 0));
        cross(&mut c, GameButton::Up, CITY, (lane, 27));
    }
    walk(&mut c, &r, (26, 14));
    for _ in 0..4 {
        press(&mut c, GameButton::Right);
    }
    let boundary = c
        .snapshot()
        .expect("visible forest closes the false shortcut")
        .overworld;
    assert_eq!(boundary.map_name, CITY);
    assert_eq!((boundary.tile.x, boundary.tile.y), (27, 14));
    let before = c.snapshot().expect("town save").overworld;
    c = continue_save(root, r.clone(), &mut c);
    let after = c.snapshot().expect("continued town").overworld;
    assert_eq!((after.map_name, after.tile), (before.map_name, before.tile));
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with InternationalFalls"]
fn international_falls_controller_free_care_pc_poison_recovery_and_priced_stock() {
    let (root, r, _) = load();
    let mut c = fixture(&root, &r, CLINIC, (3, 8));
    let mut partner = r
        .data()
        .create_pokemon("CINDORE", 20, Dv::default())
        .expect("care fixture");
    partner.hp = 10;
    partner.status = Some("POISON".into());
    for m in &mut partner.moves {
        m.current_pp = 0;
    }
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    state.money = 0;
    mark_runtime_snapshot_dirty(&mut c.shell);
    walk(&mut c, &r, (3, 3));
    talk(&mut c, (3, 2));
    let s = c.snapshot().expect("native free care");
    let p = &s.party.slots[0].pokemon;
    assert_eq!(p.hp, p.max_hp);
    assert!(p.status.is_none());
    assert!(
        p.moves
            .iter()
            .all(|m| m.current_pp == r.data().moves[&m.name].pp)
    );
    assert_eq!(c.shell.shell.session().state().money, 0);
    walk(&mut c, &r, (9, 2));
    press(&mut c, GameButton::Up);
    for _ in 0..96 {
        press(&mut c, GameButton::A);
        if c.shell.pc_hub_cursor.is_some() {
            break;
        }
    }
    assert!(c.shell.pc_hub_cursor.is_some());
    let at = c.snapshot().expect("PC owner").overworld.tile;
    press(&mut c, GameButton::Down);
    assert_eq!(c.snapshot().expect("PC blocks walking").overworld.tile, at);
    for _ in 0..96 {
        if c.shell.pc_hub_cursor.is_none() && !c.has_pending_script_work() {
            break;
        }
        press(&mut c, GameButton::B);
    }
    c = continue_save(root.clone(), r.clone(), &mut c);
    travel(&mut c, &r, CITY);
    let state = c.shell.shell.session_mut().state_mut();
    let battle_result = state.battle_result;
    let p = state.storage.party.pokemon[0].as_mut().expect("partner");
    p.hp = 1;
    p.status = Some("POISON".into());
    state.sync_party_from_storage();
    state.money = 101;
    mark_runtime_snapshot_dirty(&mut c.shell);
    for _ in 0..128 {
        if c.shell.field_notice.is_some()
            || !c.shell.battle_messages.is_empty()
            || c.shell.visible_blackout_phase.is_some()
            || c.snapshot()
                .expect("whiteout input owner")
                .ui
                .text_window_open
        {
            press(&mut c, GameButton::A);
        } else {
            for b in [
                GameButton::Left,
                GameButton::Left,
                GameButton::Right,
                GameButton::Right,
            ] {
                press(&mut c, b);
            }
        }
        if c.snapshot().expect("recovery").overworld.map_name == CLINIC {
            break;
        }
    }
    let s = c.snapshot().expect("registered native recovery");
    assert_eq!(s.overworld.map_name, CLINIC);
    assert_eq!((s.overworld.tile.x, s.overworld.tile.y), (3, 8));
    assert_eq!(s.party.slots[0].pokemon.hp, s.party.slots[0].pokemon.max_hp);
    assert_eq!(c.shell.shell.session().state().money, 50);
    assert_eq!(c.shell.shell.session().state().battle_result, battle_result);
    let mut shop = fixture(&root, &r, "MnInternationalFallsMart", (3, 6));
    shop.shell.shell.session_mut().state_mut().money = 10_000;
    mark_runtime_snapshot_dirty(&mut shop.shell);
    walk(&mut shop, &r, (3, 3));
    press(&mut shop, GameButton::Left);
    press(&mut shop, GameButton::A);
    for _ in 0..64 {
        if shop.shell.shop_top_cursor.is_some()
            && shop.shell.shop_welcome_seen
            && shop.shell.shop_notice.is_none()
        {
            break;
        }
        press(&mut shop, GameButton::A);
    }
    assert_eq!(
        shop.snapshot()
            .expect("stock")
            .pending_shop
            .expect("native shop")
            .inventory,
        r.data().marts.0["MART_MN_INTERNATIONAL_FALLS"]
    );
    let item = &r.data().items["ULTRA_BALL"];
    let before = shop.shell.shell.session().state().bag.quantity(item);
    for _ in 0..3 {
        press(&mut shop, GameButton::A);
    }
    assert_eq!(shop.shell.shell.session().state().money, 10_000);
    press(&mut shop, GameButton::A);
    assert_eq!(
        shop.shell.shell.session().state().money,
        10_000 - u32::from(item.price)
    );
    assert_eq!(
        shop.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
}
