//! Earn the Minneapolis chapter with the actual earlier campaign party.
use std::path::PathBuf;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture::indoor_walk;
use super::super::minneapolis::release_and_read;
use super::super::native_city_ports::city_port;
use super::super::rochester::flee;
use super::super::rochester_earned::{checkout, try_battle};
use super::super::winona::{at as location, continue_in_place, finish, load, press, travel};
use super::northstar_campaign::{learn_tm, prairie};
use super::river_cities::try_road_with;
use super::{VisibleShellController, event};

const WON: &str = "EVENT_MN_ICE_ENFORCER_DEFEATED";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const NOTE: &str = "EVENT_MN_DISPATCH_NOTE";

fn arrival() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_ICE_SAVE") else {
        return prairie();
    };
    // Only a real exported Minneapolis arrival or clinic recovery is accepted.
    // With no override the entire course starts at Winona New Game.
    let (root, r) = load();
    let mut c =
        VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
            .expect("actual earned arrival with the same pack identity");
    c.set_runtime_journal_enabled(false);
    match c
        .snapshot()
        .expect("actual Minneapolis checkpoint")
        .overworld
        .map_name
        .as_str()
    {
        "MnMinneapolis" => {}
        "MnMinneapolisPokecenter1F" => {}
        road if road.starts_with("MnR03") => return_to_city(&mut c, &r),
        _ => panic!("expected an earned Minneapolis arrival or native blackout recovery"),
    }
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, false, false, false, false, false, false]
    );
    for flag in [
        "EVENT_MN_GYM_1_DEFEATED",
        "EVENT_MN_GYM_2_DEFEATED",
        "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
    ] {
        assert!(event(&c, flag));
    }
    for flag in [WON, RESCUED, NOTE] {
        assert!(!event(&c, flag));
    }
    (root, r, c)
}

pub(in crate::bevy_shell::tests) fn care(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let (door, _) = city_port(r, "MnMinneapolis", "MnMinneapolisPokecenter1F");
    if c.snapshot().expect("city care").overworld.map_name == "MnMinneapolis" {
        indoor_walk(c, r, door);
        super::super::winona::enter_room(c, GameButton::Up, "MnMinneapolisPokecenter1F");
    }
    super::super::rochester_earned::heal_party(c, r);
    assert!(
        c.snapshot()
            .expect("free care")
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
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .last_spawn_map_constant
            .as_deref(),
        Some("MN_MINNEAPOLIS_POKECENTER_1F")
    );
    super::super::rochester_earned::leave_service_room(c, r, "MnMinneapolis");
}

pub(super) fn supplies(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let item = &r.data().items["SUPER_POTION"];
    let state = c.shell.shell.session().state();
    let quantity = (state.money / u32::from(item.price))
        .min(u32::from(3_u16.saturating_sub(state.bag.quantity(item)))) as u16;
    if quantity == 0 {
        return;
    }
    let (door, _) = city_port(r, "MnMinneapolis", "MnMinneapolisMart");
    indoor_walk(c, r, door);
    super::super::winona::enter_room(c, GameButton::Up, "MnMinneapolisMart");
    indoor_walk(c, r, (3, 3));
    press(c, GameButton::Left);
    press(c, GameButton::A);
    checkout(c, r, "SUPER_POTION", quantity);
    super::super::rochester_earned::leave_service_room(c, r, "MnMinneapolis");
}

fn return_to_city(c: &mut VisibleShellController, r: &CrystalRuntime) {
    if c.snapshot()
        .expect("road return")
        .overworld
        .map_name
        .starts_with("MnR03")
        && try_road_with(c, r, (20, 0), flee)
    {
        super::northstar_campaign::enter_minneapolis(c, r);
    } else {
        location(
            c,
            "MnMinneapolisPokecenter1F",
            city_port(r, "MnMinneapolis", "MnMinneapolisPokecenter1F").1,
        );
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
        .filter(|(name, _)| name.starts_with("MnR03C00R"))
        .find_map(|(name, m)| m.objects.iter().find(|o| o.script == id).map(|o| (name, o)))
        .expect("actual installed Route 3 trainer");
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
                    "native Route 3 {id} authored={authored:?} live={target:?} eligible={} loaded={} flag={} hours=({}, {})",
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
                prefix: "MnR03",
                columns: 1,
                rows: 2,
                tileset: "mn_headwaters",
                start,
                doors: std::collections::BTreeMap::from([((8, 37), "MnR03Cave1F")]),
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
            if !try_road_with(c, r, tile, flee) || event(c, flag) {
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
                "native Route 3 {id} live={target:?} stand={tile:?} actual_position={:?} interaction={:?}",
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
        ("MN_R03_T01", "EVENT_MN_R03_TRAINER_01"),
        ("MN_R03_T02", "EVENT_MN_R03_TRAINER_02"),
        ("MN_R03_T03", "EVENT_MN_R03_TRAINER_03"),
        ("MN_R03_T04", "EVENT_MN_R03_TRAINER_04"),
    ] {
        for attempt in 0..4 {
            if event(c, flag) {
                break;
            }
            care(c, r);
            indoor_walk(c, r, (40, 62));
            travel(c, GameButton::Down, "MnR03C00R00", (20, 0));
            approach_route_trainer(c, r, id, flag);
            return_to_city(c, r);
            continue_in_place(c, root, r, &format!("campaign-{id}-{attempt}"));
        }
        assert!(event(c, flag));
    }
}

pub(super) fn train(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    root: &AssetRoot,
    level: u8,
) {
    for outing in 0..96 {
        if c.snapshot().expect("earned level").party.slots[0]
            .pokemon
            .level
            >= level
        {
            return;
        }
        care(c, r);
        indoor_walk(c, r, (40, 62));
        travel(c, GameButton::Down, "MnR03C00R00", (20, 0));
        let mut fights = 0;
        for step in 0..64 {
            let target = if step % 2 == 0 { (16, 8) } else { (21, 8) };
            let arrived = try_road_with(c, r, target, |c| {
                let s = c.snapshot().expect("wild training");
                let b = s.battle.as_ref().expect("actual encounter");
                let lead = &s.party.slots[0].pokemon;
                if fights < 6
                    && lead.level < level
                    && lead.hp * 2 >= lead.max_hp
                    && lead.status.is_none()
                    && b.enemy_pokemon.level
                        <= s.party
                            .slots
                            .iter()
                            .map(|p| p.pokemon.level)
                            .max()
                            .expect("carried training partner")
                            + 1
                {
                    let _ = try_battle(c, r, "WILD", "");
                    fights += 1;
                } else {
                    flee(c);
                }
            });
            let s = c.snapshot().expect("ordinary training outcome");
            let lead = &s.party.slots[0].pokemon;
            // One healthy partner can safely challenge more than one wild
            // encounter on a single outing. Retain real HP/PP/status effects;
            // return for native clinic care on injury or six battles, not
            // after each harmless one-hit encounter.
            if !arrived
                || fights >= 6
                || lead.level >= level
                || lead.hp * 2 < lead.max_hp
                || lead.status.is_some()
                || lead
                    .moves
                    .iter()
                    .map(|known| known.current_pp as usize)
                    .sum::<usize>()
                    < 8
            {
                break;
            }
        }
        return_to_city(c, r);
        continue_in_place(
            c,
            root,
            r,
            &format!("campaign-ice-training-{level}-{outing}"),
        );
    }
    assert!(
        c.snapshot().expect("bounded native training").party.slots[0]
            .pokemon
            .level
            >= level
    );
}

#[test]
#[ignore = "live-RNG New Game campaign; optional CRYSTAL_NORTHSTAR_ICE_SAVE is an actual earned Minneapolis arrival"]
fn northstar_campaign_earned_party_defeats_ice_and_releases_dispatcher() {
    super::northstar_campaign_review::require_unboosted();
    let _ = ice();
}

pub(super) fn ice() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    if let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_ELLIS_RELEASED_SAVE") {
        let (root, r) = load();
        let mut c =
            VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
                .expect("genuine same-pack earned Ellis release checkpoint");
        c.set_runtime_journal_enabled(false);
        assert_eq!(
            c.snapshot().expect("real cell release").overworld.map_name,
            "MnMinneapolisDispatchOffice"
        );
        assert_eq!(
            c.shell.shell.session().state().badges.johto,
            [true, true, false, false, false, false, false, false]
        );
        for flag in [
            WON,
            RESCUED,
            "EVENT_MN_REED_RELAY_DEFEATED",
            "EVENT_MN_N2_JO_SEARCH_STARTED",
            "EVENT_MN_N2_CONVOY_TAIL_DEFEATED",
        ] {
            assert!(
                event(&c, flag),
                "actual earned Ellis release prerequisite {flag}"
            );
        }
        assert!(!event(&c, "EVENT_MN_N2_ELLIS_REUNION"));
        c = super::northstar_arc_campaign::ellis_home(c, &root, &r);
        assert!(event(&c, NOTE) && event(&c, "EVENT_MN_N2_ELLIS_REUNION"));
        return (root, r, c);
    }
    if let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_RELAY_SAVE") {
        let (root, r) = load();
        let mut c =
            VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
                .expect("genuine same-pack earned relay checkpoint");
        c.set_runtime_journal_enabled(false);
        assert_eq!(
            c.shell.shell.session().state().badges.johto,
            [true, true, false, false, false, false, false, false]
        );
        for flag in [
            "EVENT_MN_GYM_1_DEFEATED",
            "EVENT_MN_GYM_2_DEFEATED",
            "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
            "EVENT_MN_REED_RELAY_DEFEATED",
        ] {
            assert!(event(&c, flag), "earned relay prerequisite {flag}");
        }
        // No party, item, position, flags or RNG rewrites after Continue.
        c = super::super::northstar_ice_headquarters::resume_from_relay(c, &root, &r);
        c = super::northstar_arc_campaign::ellis_home(c, &root, &r);
        return (root, r, c);
    }
    let (root, r, mut c) = arrival();
    super::northstar_campaign_review::boost(&mut c, &r);
    care(&mut c, &r);
    let forgotten = if c.snapshot().expect("earned move choice").party.slots[0]
        .pokemon
        .moves
        .iter()
        .any(|m| m.name == "LEER")
    {
        "LEER"
    } else {
        "QUICK_ATTACK"
    };
    if c.snapshot()
        .expect("legal earned TM compatibility")
        .party
        .slots[0]
        .pokemon
        .species
        .tmhm_learnset
        .iter()
        .any(|m| m == "MUD_SLAP")
    {
        learn_tm(&mut c, &r, "TM_MUD_SLAP", "MUD_SLAP", forgotten);
    }
    assert!(
        c.snapshot().expect("preserved first gym move").party.slots[0]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == "HEADBUTT")
    );
    let story = r
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_JO_SEARCH_STARTED");
    if !story || !event(&c, "EVENT_MN_N2_JO_SEARCH_STARTED") {
        let (home_door, _) = city_port(&r, "MnMinneapolis", "MnMinneapolisDispatcherHouse");
        indoor_walk(&mut c, &r, home_door);
        super::super::winona::enter_room(&mut c, GameButton::Up, "MnMinneapolisDispatcherHouse");
        if story && event(&c, "EVENT_MN_N2_JO_MET") {
            super::super::winona::cinematic_read(
                &mut c,
                "MnN2SouthJoPromiseText",
                &["RAIL DISPATCH", "ELLIS", "GYM"],
            );
            assert!(event(&c, "EVENT_MN_N2_JO_SEARCH_STARTED"));
        } else {
            let jo = r.data().maps["MnMinneapolisDispatcherHouse"]
                .objects
                .iter()
                .find(|o| o.script == "MN_MP_DISPATCHER_PARTNER")
                .expect("actual Jo at home");
            super::interact(&mut c, &r, (jo.x, jo.y));
            finish(&mut c);
        }
        super::super::rochester_earned::leave_service_room(&mut c, &r, "MnMinneapolis");
        continue_in_place(&mut c, &root, &r, "campaign-earned-jo-home");
    }
    road_trainers(&mut c, &r, &root);
    train(&mut c, &r, &root, 18);
    if r.data().maps.contains_key("MnBoundaryIntake") {
        super::northstar_arc_campaign::recruit_party(&mut c, &r, &root);
        super::northstar_arc_campaign::prepare_cut_carrier(&mut c, &r, &root);
        train(&mut c, &r, &root, 23);
        care(&mut c, &r);
        supplies(&mut c, &r);
        let (door, _) = city_port(&r, "MnMinneapolis", "MnMinneapolisDispatchOffice");
        indoor_walk(&mut c, &r, door);
        super::super::winona::enter_room(&mut c, GameButton::Up, "MnMinneapolisDispatchOffice");
        c = super::super::northstar_ice_headquarters::play_chapter(c, &root, &r, true, true);
        c = super::northstar_arc_campaign::ellis_home(c, &root, &r);
        return (root, r, c);
    }
    for attempt in 0..4 {
        care(&mut c, &r);
        supplies(&mut c, &r);
        let (door, _) = city_port(&r, "MnMinneapolis", "MnMinneapolisDispatchOffice");
        indoor_walk(&mut c, &r, door);
        super::super::winona::enter_room(&mut c, GameButton::Up, "MnMinneapolisDispatchOffice");
        indoor_walk(&mut c, &r, (9, 9));
        let money = c.shell.shell.session().state().money;
        press(&mut c, GameButton::Left);
        press(&mut c, GameButton::A);
        if try_battle(&mut c, &r, "MN_ICE_ENFORCER", WON) {
            assert!(c.shell.shell.session().state().money > money);
            break;
        }
        location(
            &mut c,
            "MnMinneapolisPokecenter1F",
            city_port(&r, "MnMinneapolis", "MnMinneapolisPokecenter1F").1,
        );
        for flag in [WON, RESCUED, NOTE] {
            assert!(!event(&c, flag));
        }
        continue_in_place(&mut c, &root, &r, &format!("campaign-ice-loss-{attempt}"));
        if attempt < 3 {
            let level = c.snapshot().expect("earned preparation level").party.slots[0]
                .pokemon
                .level;
            train(&mut c, &r, &root, level.saturating_add(1).max(19 + attempt));
        }
    }
    assert!(event(&c, WON));
    assert!(
        c.snapshot()
            .expect("earned Mud-Slap used in the fight")
            .party
            .slots[0]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == "MUD_SLAP" && m.current_pp < r.data().moves["MUD_SLAP"].pp)
    );
    assert!(!event(&c, RESCUED) && !event(&c, NOTE));
    c = release_and_read(&root, &r, c);
    for flag in [WON, RESCUED, NOTE] {
        assert!(event(&c, flag));
    }
    continue_in_place(&mut c, &root, &r, "campaign-earned-ice-dispatcher-home");
    // The chapter cannot supply the next badge or later investigation results.
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, false, false, false, false, false, false]
    );
    assert!(!event(&c, "EVENT_MN_COURIER_DEFEATED"));
    (root, r, c)
}
