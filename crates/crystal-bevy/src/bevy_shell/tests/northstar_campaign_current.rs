//! Current Badge and R04 reached by the party earned in the Winona/ICE course.
use std::path::PathBuf;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture::indoor_walk;
use super::super::native_city_ports::{city_port, east_road_port};
use super::super::northstar_earned_gyms;
use super::super::rochester_earned::try_battle;
use super::super::winona::{at as location, continue_in_place, load, travel};
use super::gym_four_approach::try_crossing;
use super::northstar_campaign_ice::{care, ice, supplies, train};
use super::{VisibleShellController, event, finish, interact};

fn arrival() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_CURRENT_SAVE") else {
        return ice();
    };
    let (root, r) = load();
    let mut c =
        VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
            .expect("actual earned dispatcher-home checkpoint with matching pack identity");
    c.set_runtime_journal_enabled(false);
    location(&mut c, "MnMinneapolisDispatcherHouse", (6, 5));
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, false, false, false, false, false, false]
    );
    for flag in [
        "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
        "EVENT_MN_GYM_1_DEFEATED",
        "EVENT_MN_GYM_2_DEFEATED",
        "EVENT_MN_ICE_ENFORCER_DEFEATED",
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
    ] {
        assert!(event(&c, flag), "earned prerequisite {flag}");
    }
    if !event(&c, "EVENT_MN_DISPATCH_NOTE") {
        assert!(super::super::northstar_dispatch_course::has_physical_copy(
            &r
        ));
        assert!(event(&c, "EVENT_MN_ICE_HOLDING_POWER_OFF"));
        super::super::northstar_dispatch_course::read_copy_and_return_home(&mut c, &root, &r);
        indoor_walk(&mut c, &r, (6, 5));
    }
    assert!(event(&c, "EVENT_MN_DISPATCH_NOTE"));
    assert!(!event(&c, "EVENT_MN_COURIER_DEFEATED"));
    assert!(!event(&c, "EVENT_MN_DEEP_BORE_MANIFEST_READ"));
    (root, r, c)
}

#[test]
#[ignore = "earned campaign; optional CRYSTAL_NORTHSTAR_CURRENT_SAVE is the actual dispatcher-home save"]
fn northstar_campaign_earned_current_badge_and_walks_to_st_paul() {
    super::northstar_campaign_review::require_unboosted();
    let _ = current();
}

pub(super) fn current() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    if let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_CURRENT_EXIT_SAVE") {
        let (root, r) = load();
        let mut c =
            VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
                .expect("genuine same-pack Current Badge victory checkpoint");
        c.set_runtime_journal_enabled(false);
        let map = c
            .snapshot()
            .expect("actual Current exit")
            .overworld
            .map_name;
        if map == "MnMinneapolisCornerHome" {
            assert!(earned_city_services(&c, &r));
            super::super::rochester_earned::leave_service_room(&mut c, &r, "MnMinneapolis");
        } else {
            assert_eq!(map, "MnMinneapolis");
        }
        for flag in [
            "EVENT_MN_GYM_1_DEFEATED",
            "EVENT_MN_GYM_2_DEFEATED",
            "EVENT_MN_GYM_3_DEFEATED",
            "EVENT_MN_ICE_CAPTIVE_RESCUED",
            "EVENT_MN_DISPATCH_NOTE",
        ] {
            assert!(event(&c, flag), "earned Current exit prerequisite {flag}");
        }
        return depart(root, r, c);
    }
    let (root, r, mut c) = arrival();
    let (home_door, _) = city_port(&r, "MnMinneapolis", "MnMinneapolisDispatcherHouse");
    indoor_walk(&mut c, &r, (5, 6));
    travel(&mut c, GameButton::Down, "MnMinneapolis", home_door);
    for id in ["MN_GYM_3_TRAINER_1", "MN_GYM_3_TRAINER_2", "MN_GYM_3"] {
        let flag = format!("EVENT_{id}_DEFEATED");
        for attempt in 0..4 {
            care(&mut c, &r);
            supplies(&mut c, &r);
            let (door, _) = city_port(&r, "MnMinneapolis", "MnMinneapolisGym");
            indoor_walk(&mut c, &r, door);
            northstar_earned_gyms::enter(&mut c, 3);
            for (trainer, side) in [(1, "WEST"), (2, "EAST")] {
                let powered = format!("EVENT_MN_GYM_3_V2_{side}_FEED_ON");
                if event(&c, &format!("EVENT_MN_GYM_3_TRAINER_{trainer}_DEFEATED"))
                    && !event(&c, &powered)
                {
                    let script = format!("MnMinneapolisGym{side}_FEEDERRouting");
                    let switch = r.data().maps["MnMinneapolisGym"]
                        .events
                        .bg_events
                        .iter()
                        .find(|bg| bg.script == script)
                        .expect("installed feeder switch");
                    interact(&mut c, &r, (switch.x, switch.y));
                    finish(&mut c);
                    assert!(event(&c, &powered));
                }
            }
            interact(&mut c, &r, northstar_earned_gyms::opponent(&r, 3, id));
            if try_battle(&mut c, &r, id, &flag) {
                northstar_earned_gyms::leave(&mut c, &r, 3, "MnMinneapolis", door);
                continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-win"));
                break;
            }
            location(
                &mut c,
                "MnMinneapolisPokecenter1F",
                city_port(&r, "MnMinneapolis", "MnMinneapolisPokecenter1F").1,
            );
            assert!(!c.shell.shell.session().state().badges.johto[2]);
            continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-loss-{attempt}"));
            if attempt < 3 {
                train(&mut c, &r, &root, 22 + attempt);
            }
        }
        assert!(event(&c, &flag));
    }
    depart(root, r, c)
}

pub(super) fn st_paul_arrival(r: &CrystalRuntime) -> (i16, i16) {
    let offset = r.data().maps["MnR04C00R00"]
        .attributes
        .connections
        .iter()
        .find(|link| link.direction == "east" && link.target_map == "MnStPaul")
        .expect("native St Paul road connection")
        .offset;
    (
        1,
        i16::try_from(18 - offset * 2).expect("native St Paul arrival coordinate"),
    )
}

fn earned_city_services(c: &VisibleShellController, r: &CrystalRuntime) -> bool {
    let state = c.shell.shell.session().state();
    ["BICYCLE", "HM_STRENGTH", "COIN_CASE"]
        .iter()
        .all(|item| state.bag.quantity(&r.data().items[*item]) == 1)
        && state.registered_key_item.as_deref() == Some("BICYCLE")
}

fn depart(
    root: AssetRoot,
    r: CrystalRuntime,
    mut c: VisibleShellController,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, false, false, false, false, false]
    );
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_THUNDERPUNCH"]),
        1
    );
    if !earned_city_services(&c, &r) {
        super::northstar_earned_services::minneapolis(&mut c, &r, &root);
    }
    assert!(earned_city_services(&c, &r));
    continue_in_place(
        &mut c,
        &root,
        &r,
        "campaign-earned-minneapolis-services-complete",
    );
    for attempt in 0..4 {
        care(&mut c, &r);
        let (approach, arrival) = east_road_port(&mut c, &r, "MnR04C00R00");
        indoor_walk(&mut c, &r, approach);
        travel(&mut c, GameButton::Right, "MnR04C00R00", arrival);
        if try_crossing(&mut c, &r, (55, 18)) {
            let arrival = st_paul_arrival(&r);
            travel(&mut c, GameButton::Right, "MnStPaul", (0, arrival.1));
            if r.data()
                .story_event_script_constants
                .global
                .contains_key("EVENT_MN_N2_MINA_MET")
                && event(&c, "EVENT_MN_N2_JO_MET")
                && !event(&c, "EVENT_MN_N2_MINA_MET")
            {
                super::super::winona::cinematic_read(
                    &mut c,
                    "MnN2SouthMinaTipText",
                    &["UNION DEPOT", "MINA", "ST. PAUL"],
                );
                assert!(event(&c, "EVENT_MN_N2_MINA_MET"));
            }
            travel(&mut c, GameButton::Right, "MnStPaul", arrival);
            break;
        }
        location(
            &mut c,
            "MnMinneapolisPokecenter1F",
            city_port(&r, "MnMinneapolis", "MnMinneapolisPokecenter1F").1,
        );
        continue_in_place(&mut c, &root, &r, &format!("campaign-r04-loss-{attempt}"));
    }
    location(&mut c, "MnStPaul", st_paul_arrival(&r));
    assert!(!event(&c, "EVENT_MN_COURIER_DEFEATED"));
    assert!(!event(&c, "EVENT_MN_DEEP_BORE_MANIFEST_READ"));
    assert!(!event(&c, "EVENT_MN_GYM_4_DEFEATED"));
    continue_in_place(&mut c, &root, &r, "campaign-earned-st-paul-arrival");
    (root, r, c)
}
