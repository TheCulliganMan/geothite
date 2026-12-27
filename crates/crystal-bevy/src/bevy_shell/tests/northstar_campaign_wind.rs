//! Earn Wind and the lake-country arrival with the continued Winona party.
use std::path::PathBuf;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture::indoor_walk;
use super::super::native_city_ports::city_port;
use super::super::northstar_earned_gyms;
use super::super::rochester::flee;
use super::super::rochester_earned::try_battle;
use super::super::winona::{at as location, continue_in_place, finish, load, press, travel};
use super::lake_country_story::{try_road_safely, try_road_with};
use super::northstar_campaign_courier::capitol;
use super::{VisibleShellController, event, interact};

#[path = "northstar_campaign_wind_supplies.rs"]
mod supplies;
#[path = "northstar_campaign_wind_training.rs"]
mod training;

const CITY: &str = "MnStCloud";
const CLINIC: &str = "MnStCloudPokecenter1F";

fn arrival() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_WIND_SAVE") else {
        return capitol();
    };
    let (root, r) = load();
    let mut c =
        VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
            .expect("actual earned Capitol/manifest return with matching pack identity");
    c.set_runtime_journal_enabled(false);
    let snapshot = c.snapshot().expect("actual campaign checkpoint");
    match snapshot.overworld.map_name.as_str() {
        "MnMinneapolis" | "MnMinneapolisPokecenter1F" => {}
        CITY => {
            let tile = snapshot.overworld.tile;
            if (tile.x, tile.y) == (8, 28) {
                assert!(event(&c, "EVENT_MN_GYM_5_TRAINER_1_DEFEATED"));
            }
        }
        name if name.starts_with("MnR05") => {}
        CLINIC => location(&mut c, CLINIC, city_port(&r, CITY, CLINIC).1),
        _ => panic!("expected an actual four-badge return or earned R05 checkpoint"),
    }
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, false, false, false, false]
    );
    for flag in [
        "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
        "EVENT_MN_GYM_4_DEFEATED",
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_DEEP_BORE_MANIFEST_READ",
    ] {
        assert!(event(&c, flag), "earned prerequisite {flag}");
    }
    later_story(&c);
    (root, r, c)
}

fn later_story(c: &VisibleShellController) {
    for flag in [
        "EVENT_MN_BRAINERD_REPORT",
        "EVENT_MN_SURF_GIFT_RECEIVED",
        "EVENT_MN_HEADWATERS_REPORT",
        "EVENT_MN_DEPOT_CLEARED",
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
        "EVENT_MN_SURVEY_RESTORED",
    ] {
        if flag == "EVENT_MN_BRAINERD_REPORT"
            && c.shell
                .shell
                .runtime()
                .data()
                .story_event_script_constants
                .global
                .contains_key("EVENT_MN_N2_BRAINERD_CRISIS")
        {
            assert_eq!(event(c, flag), event(c, "EVENT_MN_N2_BRAINERD_CRISIS"));
        } else {
            assert!(!event(c, flag), "travel cannot supply {flag}");
        }
    }
}

pub(super) fn care(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let (door, arrival) = city_port(r, CITY, CLINIC);
    if c.snapshot().expect("care approach").overworld.map_name == CITY {
        indoor_walk(c, r, door);
        travel(c, GameButton::Up, CLINIC, arrival);
    }
    location(c, CLINIC, arrival);
    let money = c.shell.shell.session().state().money;
    super::super::rochester_earned::heal_party(c, r);
    assert!(
        c.snapshot()
            .expect("free native care")
            .party
            .slots
            .iter()
            .all(|s| {
                s.pokemon.hp == s.pokemon.max_hp
                    && s.pokemon.status.is_none()
                    && s.pokemon
                        .moves
                        .iter()
                        .all(|m| m.current_pp == r.data().moves[&m.name].pp)
            })
    );
    assert_eq!(c.shell.shell.session().state().money, money);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .last_spawn_map_constant
            .as_deref(),
        Some("MN_ST_CLOUD_POKECENTER_1F")
    );
    indoor_walk(c, r, (arrival.0, arrival.1 + 1));
    travel(c, GameButton::Down, CITY, door);
}

fn supplies(c: &mut VisibleShellController, r: &CrystalRuntime) {
    supplies::buy(c, r);
}

pub(super) fn enter_road(c: &mut VisibleShellController, r: &CrystalRuntime) {
    indoor_walk(c, r, (24, 34));
    travel(c, GameButton::Down, "MnR05C00R00", (24, 0));
}

pub(super) fn return_to_city(c: &mut VisibleShellController, r: &CrystalRuntime) {
    if c.snapshot()
        .expect("road return")
        .overworld
        .map_name
        .starts_with("MnR05")
    {
        assert!(try_road_with(c, r, 5, (24, 0), flee));
        travel(c, GameButton::Up, CITY, (24, 35));
        travel(c, GameButton::Up, CITY, (24, 34));
    } else {
        location(c, CLINIC, city_port(r, CITY, CLINIC).1);
    }
}

fn approach_route_trainer(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    flag: &str,
) {
    use super::super::authored_route_fixture::{RouteGrid, RouteSpec, origin, position};
    let (map, actor) = r
        .data()
        .maps
        .iter()
        .filter(|(name, _)| name.starts_with("MnR05C00R"))
        .find_map(|(name, m)| m.objects.iter().find(|o| o.script == id).map(|o| (name, o)))
        .expect("actual installed Route 5 trainer");
    let (ox, oy) = origin(map);
    let authored = (ox + actor.x as i16, oy + actor.y as i16);
    let mut target = authored;
    for _ in 0..8 {
        {
            let w = c.shell.shell.session().overworld();
            if &w.map.name == map {
                let (index, actor) = w
                    .objects
                    .iter()
                    .enumerate()
                    .find(|(_, o)| o.script == id)
                    .expect("actual loaded route trainer");
                let live = w
                    .object_runtime_tile_checked(index, actor)
                    .expect("native trainer tile");
                target = (ox + live.x, oy + live.y);
                println!(
                    "native Route 5 {id} authored={authored:?} live={target:?} eligible={} loaded={} flag={} hours=({}, {})",
                    w.is_object_visible(actor),
                    w.object_has_loaded_struct(index),
                    actor.event_flag,
                    actor.hram_x,
                    actor.hram_y
                );
            }
        }
        let start = position(c);
        let grid = RouteGrid::new_for_battles(
            r,
            RouteSpec {
                prefix: "MnR05",
                columns: 1,
                rows: 3,
                tileset: "mn_headwaters",
                start,
                doors: std::collections::BTreeMap::from([
                    ((16, 77), "MnR05RockCut"),
                    ((30, 27), "MnR05RockCut"),
                ]),
            },
        );
        let mut approaches = [
            ((target.0 - 1, target.1), GameButton::Right),
            ((target.0 + 1, target.1), GameButton::Left),
            ((target.0, target.1 - 1), GameButton::Down),
            ((target.0, target.1 + 1), GameButton::Up),
        ]
        .into_iter()
        .filter_map(|(tile, facing)| {
            grid.try_path(start, tile)
                .map(|path| (path.len(), tile, facing))
        })
        .collect::<Vec<_>>();
        approaches.sort_by_key(|entry| entry.0);
        assert!(
            !approaches.is_empty(),
            "{id}: no native static approach to {target:?}"
        );
        for (_, tile, facing) in approaches {
            if !try_road_with(c, r, 5, tile, flee) || event(c, flag) {
                return;
            }
            // The exact target's native sight challenge may already own input.
            if c.shell.pending_trainer_intro.as_ref().is_some_and(|t| t.source_script == id)
            || c.shell.pending_trainer_sight.as_ref().is_some_and(|t| t.interaction.script == id)
            || c.snapshot().expect("actual trainer sight").battle.as_ref().is_some_and(|b| matches!(&b.kind, crystal_runtime::RuntimeBattleKind::Trainer { trainer_id, .. } if trainer_id == id))
        {
            let _ = try_battle(c, r, id, flag);
            return;
        }
            let now = {
                let w = c.shell.shell.session().overworld();
                let (index, live) = w
                    .objects
                    .iter()
                    .enumerate()
                    .find(|(_, o)| o.script == id)
                    .expect("trainer on actual loaded chunk");
                let live_tile = w
                    .object_runtime_tile_checked(index, live)
                    .expect("actual native tile");
                (ox + live_tile.x, oy + live_tile.y)
            };
            if now != target {
                println!("{id} moved from {target:?} to {now:?}; replanning");
                target = now;
                break;
            }
            press(c, facing);
            let actual = c
                .shell
                .shell
                .current_overworld_interaction_checked()
                .expect("native route trainer approach");
            println!(
                "native Route 5 {id} live={target:?} stand={tile:?} actual_position={:?} interaction={:?}",
                position(c),
                actual.as_ref().map(|event| event.script.as_str())
            );
            if actual.is_some_and(|event| event.script == id) {
                press(c, GameButton::A);
                let _ = try_battle(c, r, id, flag);
                return;
            }
        }
    }
    if let Some(dir) = std::env::var_os("CRYSTAL_WINONA_SAVE_DIR") {
        let _ = c.save(PathBuf::from(dir).join(format!("route-trainer-{id}-stalled.crystalsave")));
    }
    panic!("{id}: no actual native trainer interaction at any reachable adjacent tile");
}
fn road_trainers(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot) {
    for (id, flag) in [
        ("MN_R05_T01", "EVENT_MN_R05_TRAINER_01"),
        ("MN_R05_T02", "EVENT_MN_R05_TRAINER_02"),
        ("MN_R05_T03", "EVENT_MN_R05_TRAINER_03"),
        ("MN_R05_T04", "EVENT_MN_R05_TRAINER_04"),
        ("MN_R05_T05", "EVENT_MN_R05_TRAINER_05"),
    ] {
        for attempt in 0..4 {
            if event(c, flag) {
                break;
            }
            care(c, r);
            supplies(c, r);
            enter_road(c, r);
            approach_route_trainer(c, r, id, flag);
            return_to_city(c, r);
            continue_in_place(c, root, r, &format!("campaign-{id}-{attempt}"));
        }
        assert!(event(c, flag), "actual route victory {id}");
    }
}
fn route_supply(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot) {
    let flag = "EVENT_MN_R05_ITEM_01";
    if event(c, flag) {
        return;
    }
    for attempt in 0..4 {
        care(c, r);
        enter_road(c, r);
        if try_road_with(c, r, 5, (8, 89), flee) {
            let item = &r.data().items["SUPER_POTION"];
            let before = c.shell.shell.session().state().bag.quantity(item);
            press(c, GameButton::Right);
            press(c, GameButton::A);
            finish(c);
            assert!(event(c, flag));
            assert_eq!(
                c.shell.shell.session().state().bag.quantity(item),
                before + 1
            );
        }
        return_to_city(c, r);
        continue_in_place(
            c,
            root,
            r,
            &format!("campaign-earned-wind-route-supply-{attempt}"),
        );
        if event(c, flag) {
            return;
        }
    }
    assert!(event(c, flag));
}

#[test]
#[ignore = "earned campaign; optional CRYSTAL_NORTHSTAR_WIND_SAVE is the actual four-badge return"]
fn northstar_campaign_earned_wind_and_brainerd_arrival() {
    super::northstar_campaign_review::require_unboosted();
    let _ = wind();
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_WIND_SAVE from an actual earned St Cloud checkpoint"]
fn northstar_campaign_earned_r05_recruitment() {
    super::northstar_campaign_review::require_unboosted();
    assert!(std::env::var_os("CRYSTAL_NORTHSTAR_WIND_SAVE").is_some());
    let (root, r, mut c) = arrival();
    assert!(matches!(
        c.snapshot()
            .expect("earned recruitment departure")
            .overworld
            .map_name
            .as_str(),
        CITY | CLINIC
    ));
    assert_eq!(
        c.snapshot().expect("earned partners").party.slots.len(),
        if r.data().maps.contains_key("MnBoundaryIntake") {
            4
        } else {
            2
        }
    );
    let prior_trainers = [
        "EVENT_MN_R05_TRAINER_01",
        "EVENT_MN_R05_TRAINER_02",
        "EVENT_MN_R05_TRAINER_03",
        "EVENT_MN_R05_TRAINER_04",
        "EVENT_MN_R05_TRAINER_05",
        "EVENT_MN_GYM_5_TRAINER_1_DEFEATED",
        "EVENT_MN_GYM_5_TRAINER_2_DEFEATED",
        "EVENT_MN_GYM_5_DEFEATED",
    ]
    .map(|flag| (flag, event(&c, flag)));
    care(&mut c, &r);
    training::recruit(&mut c, &r, &root);
    assert_eq!(
        c.snapshot()
            .expect("native third capture")
            .party
            .slots
            .len(),
        3
    );
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, false, false, false, false]
    );
    for (flag, before) in prior_trainers {
        assert_eq!(event(&c, flag), before, "recruitment cannot supply {flag}");
    }
    later_story(&c);
    continue_in_place(&mut c, &root, &r, "campaign-earned-wind-local-partner");
}

pub(super) fn wind() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    if let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_WIND_EXIT_SAVE") {
        let (root, r) = load();
        let mut c =
            VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
                .expect("actual same-pack earned Wind victory");
        c.set_runtime_journal_enabled(false);
        location(&mut c, CITY, (8, 28));
        for flag in [
            "EVENT_MN_GYM_1_DEFEATED",
            "EVENT_MN_GYM_2_DEFEATED",
            "EVENT_MN_GYM_3_DEFEATED",
            "EVENT_MN_GYM_4_DEFEATED",
            "EVENT_MN_GYM_5_DEFEATED",
            "EVENT_MN_DEEP_BORE_MANIFEST_READ",
        ] {
            assert!(event(&c, flag), "earned Wind prerequisite {flag}");
        }
        return after_wind(root, r, c);
    }
    let (root, r, mut c) = arrival();
    super::northstar_campaign_review::boost(&mut c, &r);
    // Reach St. Cloud with the actual carried party. A real defeat means
    // healing at the actual respawn and retrying, never copying a victory.
    for attempt in 0..6 {
        let map = c.snapshot().expect("earned departure").overworld.map_name;
        if map == CITY {
            break;
        }
        if map == CLINIC {
            care(&mut c, &r);
            break;
        }
        if matches!(map.as_str(), "MnMinneapolis" | "MnMinneapolisPokecenter1F") {
            super::northstar_campaign_ice::care(&mut c, &r);
            super::northstar_campaign_ice::supplies(&mut c, &r);
            indoor_walk(&mut c, &r, (40, 4));
            travel(&mut c, GameButton::Up, "MnR05C00R02", (22, 15));
        }
        assert!(
            c.snapshot()
                .expect("actual R05 position")
                .overworld
                .map_name
                .starts_with("MnR05")
        );
        let current = c.snapshot().expect("carried party before route");
        println!(
            "Route5 retry {attempt}: {:?}",
            current
                .party
                .slots
                .iter()
                .map(|p| (
                    &p.pokemon.species.id,
                    p.pokemon.level,
                    p.pokemon.hp,
                    p.pokemon.max_hp
                ))
                .collect::<Vec<_>>()
        );
        if try_road_safely(&mut c, &r, 5, (24, 0), flee) {
            travel(&mut c, GameButton::Up, CITY, (24, 35));
            if r.data()
                .story_event_script_constants
                .global
                .contains_key("EVENT_MN_N2_BRAINERD_CRISIS")
            {
                finish(&mut c);
            }
            travel(&mut c, GameButton::Up, CITY, (24, 34));
            continue_in_place(&mut c, &root, &r, "campaign-earned-st-cloud-arrival");
            break;
        }
        let map = c
            .snapshot()
            .expect("actual defeat/road outcome")
            .overworld
            .map_name;
        println!("Actual route attempt returned to {map}");
        continue_in_place(
            &mut c,
            &root,
            &r,
            &format!("campaign-wind-transit-loss-{attempt}"),
        );
        assert!(matches!(
            map.as_str(),
            "MnMinneapolis" | "MnMinneapolisPokecenter1F"
        ));
    }
    assert_eq!(
        c.snapshot()
            .expect("earned St Cloud entry")
            .overworld
            .map_name,
        CITY
    );
    if r.data().maps.contains_key("MnBoundaryIntake") && !event(&c, "EVENT_MN_REED_WORKER_RELEASED")
    {
        // Approach the visible participants before planning past their lane.
        // Their scene, rather than a geometry shortcut, opens this street.
        indoor_walk(&mut c, &r, (24, 7));
        for _ in 0..3 {
            press(&mut c, GameButton::Up);
            if c.has_pending_script_work() {
                break;
            }
        }
        if r.data()
            .story_event_script_constants
            .global
            .contains_key("EVENT_MN_N2_BRAINERD_CRISIS")
        {
            finish(&mut c);
            assert!(event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
        } else {
            super::super::northstar_ice_lair::choice(&mut c, false);
            finish(&mut c);
            assert!(!event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
            press(&mut c, GameButton::Up);
            press(&mut c, GameButton::Up);
            super::super::northstar_ice_lair::choice(&mut c, true);
            super::super::northstar_ice_lair::page(&mut c, "MnArcSCReleasedText");
            assert!(!event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
            finish(&mut c);
            assert!(event(&c, "EVENT_MN_REED_WORKER_RELEASED"));
            let snapshot = c.snapshot().expect("worker visibly released");
            let sera = snapshot.visible_object_runtime_tiles["MN_ARC_SC_SERA"];
            assert_eq!((sera.x, sera.y), (24, 9));
            assert!(
                !snapshot
                    .visible_objects
                    .iter()
                    .any(|object| object.object_identifier.as_deref() == Some("MN_ARC_SC_REED"))
            );
        }
        continue_in_place(
            &mut c,
            &root,
            &r,
            "campaign-earned-st-cloud-worker-released",
        );
    }
    // Earlier editions used the local street gate. Current editions allow ordinary exploration but the Lake challenge checks Wind.
    if r.data().maps[CITY]
        .events
        .coord_events
        .iter()
        .any(|e| e.script_name.starts_with("MnSCWindCheck"))
    {
        indoor_walk(&mut c, &r, (24, 4));
        for _ in 0..8 {
            if c.snapshot().expect("Wind gate").ui.text_window_open {
                break;
            }
            press(&mut c, GameButton::Up);
        }
        if !c.snapshot().expect("Wind checkpoint").ui.text_window_open {
            press(&mut c, GameButton::A);
        }
        if r.data()
            .story_event_script_constants
            .global
            .contains_key("EVENT_MN_TAMARACK_INTRO")
        {
            super::super::northstar_dialogue::acknowledge(
                &mut c,
                "MS05",
                "MnSCWindCheckBadgesText",
                "EVENT_MN_GYM_5_DEFEATED",
            );
        } else {
            assert!(
                c.snapshot()
                    .expect("specific missing leader")
                    .ui
                    .text
                    .is_some_and(|text| text.label == "MnSCWindCheckBadgesText")
            );
            press(&mut c, GameButton::Up);
            location(&mut c, CITY, (24, 3));
        }
        finish(&mut c);
        location(&mut c, CITY, (24, 4));
    } else {
        assert!(!event(&c, "EVENT_MN_GYM_5_DEFEATED"));
    }
    later_story(&c);
    care(&mut c, &r);
    let cinematic = r
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_BRAINERD_CRISIS");
    if !cinematic {
        road_trainers(&mut c, &r, &root);
    }
    for id in ["MN_GYM_5_TRAINER_1", "MN_GYM_5_TRAINER_2", "MN_GYM_5"] {
        let flag = format!("EVENT_{id}_DEFEATED");
        if event(&c, &flag) {
            continue;
        }
        if id == "MN_GYM_5" {
            training::train(&mut c, &r, &root, 28);
            if !cinematic {
                route_supply(&mut c, &r, &root);
            }
        }
        for attempt in 0..4 {
            care(&mut c, &r);
            if id == "MN_GYM_5" {
                supplies::wake(&mut c, &r);
            }
            supplies(&mut c, &r);
            indoor_walk(&mut c, &r, (8, 28));
            northstar_earned_gyms::enter(&mut c, 5);
            if cinematic && id == "MN_GYM_5_TRAINER_2" && !event(&c, "EVENT_MN_GYM_5_V2_RELAY_EAST")
            {
                super::walk_to(&mut c, &r, (7, 14));
                super::super::gym_walk_relays::choose_fan(&mut c, false);
                finish(&mut c);
                assert!(event(&c, "EVENT_MN_GYM_5_V2_RELAY_EAST"));
            }
            interact(&mut c, &r, northstar_earned_gyms::opponent(&r, 5, id));
            if try_battle(&mut c, &r, id, &flag) {
                if cinematic && id == "MN_GYM_5_TRAINER_2" {
                    super::walk_to(&mut c, &r, (15, 4));
                    super::super::gym_walk_relays::choose_fan(&mut c, true);
                    finish(&mut c);
                    assert!(event(&c, "EVENT_MN_GYM_5_V2_RELAY_WEST"));
                    assert!(event(&c, "EVENT_MN_GYM_5_COURT_OPEN"));
                }
                northstar_earned_gyms::leave(&mut c, &r, 5, CITY, (8, 28));
                continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-win"));
                break;
            }
            location(&mut c, CLINIC, city_port(&r, CITY, CLINIC).1);
            assert!(!c.shell.shell.session().state().badges.johto[4]);
            continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-loss-{attempt}"));
            let level = c.snapshot().expect("prepared party").party.slots[0]
                .pokemon
                .level;
            let state = c.shell.shell.session().state();
            if id == "MN_GYM_5"
                && level >= 31
                && state.bag.quantity(&r.data().items["SUPER_POTION"]) == 0
                && state.bag.quantity(&r.data().items["TM_STEEL_WING"]) == 0
            {
                break;
            }
            if id == "MN_GYM_5" && attempt < 3 {
                training::train(&mut c, &r, &root, 29 + attempt);
            }
        }
        assert!(event(&c, &flag), "earned Wind opponent {id}");
    }
    after_wind(root, r, c)
}

fn after_wind(
    root: AssetRoot,
    r: CrystalRuntime,
    mut c: VisibleShellController,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, true, false, false, false]
    );
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_SWIFT"]),
        1
    );
    care(&mut c, &r);
    let cinematic = r
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_BRAINERD_CRISIS");
    if !cinematic {
        super::northstar_earned_services::st_cloud(&mut c, &r, &root);
    }
    indoor_walk(&mut c, &r, (24, 4));
    travel(&mut c, GameButton::Up, "MnR06C00R01", (16, 39));
    if !cinematic {
        assert!(try_road_with(&mut c, &r, 6, (37, 40), |c| {
            super::super::earned_rod_visits::encounter(c, &r)
        }));
        super::super::earned_rod_visits::claim(
            &mut c,
            &r,
            &root,
            "MnPineCountryFishingGuruHouse",
            "MnR06C00R00",
            "SUPER_ROD",
        );
    }
    assert!(try_road_with(&mut c, &r, 6, (42, 0), flee));
    travel(&mut c, GameButton::Up, "MnBrainerd", (32, 47));
    if r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_BRAINERD_CRISIS")
    {
        finish(&mut c);
        assert!(event(&c, "EVENT_MN_N2_BRAINERD_CRISIS"));
    }
    travel(&mut c, GameButton::Up, "MnBrainerd", (32, 46));
    later_story(&c);
    continue_in_place(&mut c, &root, &r, "campaign-earned-brainerd-arrival");
    (root, r, c)
}
