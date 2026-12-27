//! Prior badges/party are explicit setup; all chapter progress uses native input.
use super::super::brainerd_city::ranger_approach;
use std::collections::BTreeMap;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::models::{Dv, LearnedMove};
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind};
use serde_json::{Value, json};

use super::super::authored_route_fixture::{RouteGrid, RouteSpec, origin, position};
use super::super::rochester::flee;
use super::super::winona::{at, continued, travel};
use super::{
    VisibleShellController, battle, city_enter_from_north, controller, event, finish, interact,
    load, mark_runtime_snapshot_dirty, point, press, solve_puzzle, walk_to,
};

const REPORT: &str = "EVENT_MN_BRAINERD_REPORT";
const SURF: &str = "EVENT_MN_SURF_GIFT_RECEIVED";
fn prior(count: usize) -> [bool; 8] {
    std::array::from_fn(|i| i < count)
}
fn fixture(
    map: &str,
    tile: [u16; 2],
    badges: [bool; 8],
    empty: bool,
) -> (AssetRoot, CrystalRuntime, Value, VisibleShellController) {
    let (root, r, design) = load();
    let mut initial = design["gyms"][4].clone();
    initial["id"] = map.into();
    initial["arrival_core"] = json!(tile);
    let mut c = controller(&root, &r, &initial, false);
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto = badges;
    for (i, flag) in BADGE_ENGINE_FLAGS[..8].iter().enumerate() {
        state
            .flags
            .set_engine_flag(flag, badges[i])
            .expect("explicit prior badges");
    }
    state.storage.party.pokemon.fill(None);
    if !empty {
        let mut p = r
            .data()
            .create_pokemon("BOREALYNX", 45, Dv::default())
            .expect("active Minnesota fixture partner");
        p.moves = ["PSYCHIC_M", "FLAMETHROWER", "SURF", "THUNDERBOLT"]
            .into_iter()
            .map(|name| LearnedMove {
                name: name.into(),
                current_pp: r.data().moves[name].pp,
                pp_ups: 0,
            })
            .collect();
        assert!(state.storage.party.add_pokemon(p));
    }
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.set_runtime_journal_enabled(false);
    (root, r, design, c)
}
fn road(c: &mut VisibleShellController, r: &CrystalRuntime, n: u8, target: (i16, i16)) {
    assert!(try_road_with(c, r, n, target, |c| {
        if matches!(
            c.snapshot()
                .expect("road encounter")
                .battle
                .expect("battle")
                .kind,
            RuntimeBattleKind::Wild { .. }
        ) {
            flee(c);
        } else {
            battle(c, false);
            finish(c);
        }
    }));
}

pub(super) fn try_road_with(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    n: u8,
    target: (i16, i16),
    encounter: impl FnMut(&mut VisibleShellController),
) -> bool {
    drive_road(c, r, n, target, false, encounter)
}
pub(super) fn try_road_safely(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    n: u8,
    target: (i16, i16),
    encounter: impl FnMut(&mut VisibleShellController),
) -> bool {
    drive_road(c, r, n, target, true, encounter)
}
fn save_earned_road(c: &mut VisibleShellController, n: u8, stage: &str) {
    if std::env::var_os("CRYSTAL_NORTHSTAR_CAMPAIGN_ROUTE_CHECKPOINTS").is_none() {
        return;
    }
    if let Some(folder) = std::env::var_os("CRYSTAL_WINONA_SAVE_DIR") {
        let path = std::path::PathBuf::from(folder)
            .join(format!("r{n}-{stage}-{}.crystalsave", std::process::id()));
        c.save(&path)
            .unwrap_or_else(|e| panic!("actual native route checkpoint {path:?}: {e}"));
    }
}
fn drive_road(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    n: u8,
    target: (i16, i16),
    avoid_optional: bool,
    mut encounter: impl FnMut(&mut VisibleShellController),
) -> bool {
    let start = position(c);
    let (prefix, columns, rows, doors) = if n == 5 {
        (
            "MnR05",
            1,
            3,
            BTreeMap::from([((16, 77), "MnR05RockCut"), ((30, 27), "MnR05RockCut")]),
        )
    } else if n == 6 {
        (
            "MnR06",
            1,
            2,
            BTreeMap::from([((9, 61), "MnR06NeedleCabin")]),
        )
    } else if n == 7 {
        ("MnR07", 1, 2, BTreeMap::new())
    } else if n == 8 {
        ("MnR08", 2, 2, BTreeMap::new())
    } else if n == 9 {
        (
            "MnR09",
            2,
            2,
            BTreeMap::from([((40, 41), "MnR09Cave1F"), ((40, 42), "MnR09Cave1F")]),
        )
    } else if n == 10 {
        (
            "MnR10",
            2,
            1,
            BTreeMap::from([((36, 17), "MnR10Cave1F"), ((36, 18), "MnR10Cave1F")]),
        )
    } else if (11..=13).contains(&n) {
        let (prefix, columns, rows) = match n {
            11 => ("MnR11", 2, 4),
            12 if !r.data().maps.contains_key("MnR12C01R01") => ("MnR12", 1, 2),
            12 => ("MnR12", 2, 3),
            _ => ("MnR13", 1, 3),
        };
        let mut doors = BTreeMap::new();
        for row in 0..rows {
            for column in 0..columns {
                let m = &r.data().maps[&format!("{prefix}C{column:02}R{row:02}")];
                for w in &m.events.warps {
                    doors.insert(
                        (column * 64 + w.x as i16, row * 48 + w.y as i16),
                        "authored room",
                    );
                }
            }
        }
        (prefix, columns, rows, doors)
    } else {
        assert_eq!(n, 14);
        ("MnR14", 2, 2, BTreeMap::new())
    };
    let spec = || RouteSpec {
        prefix,
        columns,
        rows,
        tileset: match n {
            9 => "mn_iron_range",
            10 if r.data().maps["MnR10C00R00"].attributes.tileset_name == "mn_r10_rockstairs" => {
                "mn_r10_rockstairs"
            }
            10 => "johto",
            11 => "mn_north_shore",
            12 if !r.data().maps.contains_key("MnR12C01R01") => "mn_winter_gunflint",
            12 => "mn_gunflint",
            13 if r.data().maps["MnR13C00R00"].attributes.tileset_name
                == "mn_winter_north_shore" =>
            {
                "mn_winter_north_shore"
            }
            13 => "johto",
            _ => "mn_headwaters",
        },
        start,
        doors: doors.clone(),
    };
    let mut grid = if avoid_optional {
        let safe = RouteGrid::new_with_grass(r, spec());
        if safe.try_path(start, target).is_some() {
            println!("Using actual grass-safe approach around optional trainer sightlines");
            safe
        } else {
            RouteGrid::new_for_battles(r, spec())
        }
    } else {
        RouteGrid::new_for_battles(r, spec())
    };
    let original_blocked = grid.blocked.clone();
    let mut blocked_attempts = 0;
    let mut refused = std::collections::HashSet::new();
    let mut reached = std::collections::HashMap::<(i16, i16), usize>::new();
    for step in 0..2048 {
        let old = position(c);
        if old == target {
            return true;
        }
        if step % 128 == 0 {
            println!("native route {prefix} step {step} at {old:?} toward {target:?}");
        }
        *reached.entry(old).or_default() += 1;
        // Native hops can land beyond the planned adjacent tile. Encounters
        // also settle movement before returning control. Observe that landing
        // before choosing another direction, as an actual player must.
        grid.blocked.clone_from(&original_blocked);
        let snapshot = c.snapshot().expect("live road actors");
        let map_origin = origin(&snapshot.overworld.map_name);
        for object in &snapshot.visible_objects {
            let id = object
                .object_identifier
                .as_deref()
                .expect("visible road actor id");
            let tile = c
                .shell
                .shell
                .session()
                .overworld()
                .object_runtime_tile_by_id(id)
                .expect("live road actor position");
            if !(11..=13).contains(&n) {
                grid.blocked
                    .insert((map_origin.0 + tile.x, map_origin.1 + tile.y));
            }
        }
        let Some(path) = grid.try_path_excluding(old, target, &refused) else {
            blocked_attempts += 1;
            if blocked_attempts >= 32 {
                save_earned_road(c, n, "route-blocked");
                panic!("{prefix} route remains blocked at {old:?}");
            }
            c.wait_frames(24).expect("wait for a road actor");
            continue;
        };
        let button = *path.first().expect("remaining road step");
        for _ in 0..8 {
            press(c, button);
            if let Some(battle) = c.snapshot().expect("road encounter").battle {
                match battle.kind {
                    RuntimeBattleKind::Wild { .. } => encounter(c),
                    RuntimeBattleKind::Trainer {
                        trainer_id,
                        event_flag,
                        ..
                    } => {
                        if !super::super::rochester_earned::try_battle(
                            c,
                            r,
                            &trainer_id,
                            &event_flag,
                        ) {
                            save_earned_road(c, n, &format!("{trainer_id}-loss"));
                            return false;
                        }
                        save_earned_road(c, n, &format!("{trainer_id}-won"));
                    }
                    other => panic!("unexpected {prefix} encounter {other:?}"),
                }
            }
            let outcome = c.snapshot().expect("road field notice");
            if outcome.battle.is_none() && outcome.ui.text.is_some() {
                if let Some(intro) = &c.shell.pending_trainer_intro {
                    let script = r.data().maps[&intro.origin_map_name].scripts
                        [&intro.source_script]
                        .as_array()
                        .expect("native trainer program");
                    let trainer = script
                        .iter()
                        .find(|row| row["command"] == "trainer")
                        .expect("trainer command");
                    let id = trainer["args"][1].as_str().expect("trainer id").to_owned();
                    let flag = trainer["args"][2]
                        .as_str()
                        .expect("trainer flag")
                        .to_owned();
                    if !super::super::rochester_earned::try_battle(c, r, &id, &flag) {
                        save_earned_road(c, n, &format!("{id}-loss"));
                        return false;
                    }
                    save_earned_road(c, n, &format!("{id}-won"));
                } else {
                    // Poison and other field notices own input until acknowledged.
                    finish(c);
                }
            }
            if !c
                .snapshot()
                .expect("road outcome")
                .overworld
                .map_name
                .starts_with(prefix)
            {
                return false;
            }
            if position(c) != old {
                break;
            }
        }
        if position(c) == old {
            blocked_attempts += 1;
            if blocked_attempts < 32 {
                if refused.insert((old, button)) {
                    println!(
                        "Observed refused native road edge {old:?} {button:?}; replanning around it"
                    );
                }
                c.wait_frames(24).expect("wait for a road actor");
                continue;
            }
            if let Some(directory) = std::env::var_os("CRYSTAL_WINONA_SAVE_DIR") {
                c.save(std::path::PathBuf::from(directory).join(format!(
                    "lake-road-blocked-r{n}-{}-{}-{}.crystalsave",
                    std::process::id(),
                    old.0,
                    old.1
                )))
                .expect("retain the actual blocked road state");
            }
            panic!(
                "native {prefix} road step {button:?} from {old:?} did not move; target={target:?}, ui={:?}, pending={}, trainer={:?}, player={:?}",
                c.snapshot().expect("actual blocked road state").ui,
                c.has_pending_script_work(),
                c.shell
                    .pending_trainer_intro
                    .as_ref()
                    .map(|intro| &intro.source_script),
                c.shell.shell.session().overworld().player,
            );
        } else {
            blocked_attempts = 0;
            let actual = position(c);
            if reached.get(&actual).copied().unwrap_or(0) >= 3
                && reached.get(&old).copied().unwrap_or(0) >= 3
            {
                if refused.insert((old, button)) {
                    println!(
                        "Observed native repeated edge {old:?} {button:?} -> {actual:?}; replanning"
                    );
                }
            }
        }
    }
    save_earned_road(c, n, "bounded-actual");
    panic!(
        "bounded native {prefix} road did not reach {target:?}; actual {:?}",
        position(c)
    );
}

#[test]
#[ignore = "requires an actual same-pack R06 blocked checkpoint"]
fn r06_earned_blocked_checkpoint_resumes_the_native_road() {
    let (root, runtime) = super::super::winona::load();
    let save = std::env::var_os("CRYSTAL_R06_BLOCKED_SAVE").expect("real R06 checkpoint");
    let mut c = VisibleShellController::load_save(
        root,
        runtime.clone(),
        std::path::PathBuf::from(save),
        None,
    )
    .expect("same-pack blocked checkpoint");
    c.set_runtime_journal_enabled(false);
    eprintln!(
        "R06 resumed: {:?}, pending={}, trainer={:?}, player={:?}",
        c.snapshot().expect("resume").overworld,
        c.has_pending_script_work(),
        c.shell
            .pending_trainer_intro
            .as_ref()
            .map(|intro| &intro.source_script),
        c.shell.shell.session().overworld().player
    );
    let snapshot = c.snapshot().expect("live R06 actors");
    eprintln!(
        "R06 visible actor positions: {:?}",
        snapshot.visible_object_runtime_tiles
    );
    let map = &c.shell.shell.session().overworld().map;
    for (x, y) in [(49_i16, 43_i16), (50, 43), (50, 42), (51, 43), (50, 44)] {
        let block = map.metatile_ids[(y as usize / 2) * map.width as usize + x as usize / 2];
        let name = &runtime.data().maps["MnR06C00R00"].attributes.tileset_name;
        eprintln!(
            "R06 ({x},{y}): block {block:02x} collision {}",
            runtime.data().tilesets[name].collision[&format!("{block:02x}")]
                [y as usize % 2 * 2 + x as usize % 2]
        );
    }
    assert!(try_road_with(&mut c, &runtime, 6, (37, 40), |c| {
        super::super::earned_rod_visits::encounter(c, &runtime)
    }));
}
fn unchanged_story(c: &VisibleShellController) {
    for name in [
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_DEEP_BORE_MANIFEST_READ",
        "EVENT_MN_HEADWATERS_REPORT",
        "EVENT_MN_DEPOT_CLEARED",
    ] {
        assert!(!event(c, name), "road cannot grant {name}");
    }
}
fn refusal(c: &mut VisibleShellController, map: &str, x: u16, text: &str) {
    for _ in 0..8 {
        if c.snapshot().expect("checkpoint").ui.text.is_some() {
            break;
        }
        press(c, GameButton::Up);
    }
    assert!(
        c.snapshot()
            .expect("specific missing badge")
            .ui
            .text
            .and_then(|t| t.asm_text)
            .is_some_and(|s| s.contains(text))
    );
    press(c, GameButton::Up);
    at(c, map, (x as i16, 3));
    finish(c);
    at(c, map, (x as i16, 4));
    unchanged_story(c);
}

#[test]
#[ignore = "requires lake-country successor via CRYSTAL_GYM_TEST_PACK"]
fn lake_country_controller_two_city_badges_each_required_in_both_lanes() {
    let mut capitol_only = prior(4);
    capitol_only[2] = false;
    for badges in [prior(2), prior(3), capitol_only] {
        for x in [32, 33] {
            let (root, r, _, mut c) = fixture("MnMinneapolis", [x, 4], badges, true);
            refusal(
                &mut c,
                "MnMinneapolis",
                x,
                if badges[2] { "CAPITOL" } else { "AVRIN" },
            );
            c = continued(c, &root, &r, "lake-local-gate-refusal");
            refusal(
                &mut c,
                "MnMinneapolis",
                x,
                if badges[2] { "CAPITOL" } else { "AVRIN" },
            );
        }
    }
    for (x, outx) in [(32, 22), (33, 23)] {
        let (root, r, _, mut c) = fixture("MnMinneapolis", [x, 4], prior(4), true);
        if x == 32 {
            c = continued(c, &root, &r, "lake-local-road-ready");
        }
        travel(&mut c, GameButton::Up, "MnR05C00R02", (outx, 15));
        unchanged_story(&c);
    }
}

#[test]
#[ignore = "requires lake-country successor via CRYSTAL_GYM_TEST_PACK"]
fn lake_country_controller_free_inbound_return_and_wind_only_departure() {
    for (map, city, route_x, city_x, y, clinic, door, arrival) in [
        (
            "MnR05C00R02",
            "MnMinneapolis",
            22,
            32,
            15,
            "MnMinneapolisPokecenter1F",
            (45, 12),
            (10, 13),
        ),
        (
            "MnR06C00R01",
            "MnStCloud",
            16,
            24,
            39,
            "MnStCloudPokecenter1F",
            (6, 10),
            (10, 13),
        ),
    ] {
        for lane in [0, 1] {
            let (root, r, _, mut c) =
                fixture(map, [(route_x + lane) as u16, y as u16], prior(0), true);
            travel(&mut c, GameButton::Down, city, (city_x + lane, 0));
            c = continued(c, &root, &r, "lake-local-free-inbound");
            travel(&mut c, GameButton::Down, city, (city_x + lane, 4));
            walk_to(&mut c, &r, (door.0 as u16, door.1 as u16));
            travel(&mut c, GameButton::Up, clinic, arrival);
            assert_eq!(c.shell.shell.session().state().badges.johto, [false; 8]);
            unchanged_story(&c);
        }
    }
    for x in [24, 25] {
        let (_, _, _, mut c) = fixture("MnStCloud", [x, 4], prior(4), true);
        refusal(&mut c, "MnStCloud", x, "SAVEN");
        let (root, r, _, mut c) = fixture("MnStCloud", [x, 4], prior(5), true);
        if x == 24 {
            c = continued(c, &root, &r, "lake-local-wind-road-ready");
        }
        travel(&mut c, GameButton::Up, "MnR06C00R01", (x as i16 - 8, 39));
        unchanged_story(&c);
    }
}

#[test]
#[ignore = "requires lake-country successor via CRYSTAL_GYM_TEST_PACK"]
fn lake_country_controller_all_unbound_caps_stop_real_movement() {
    for (map, tile, button) in [
        ("MnR06C00R00", [40, 2], GameButton::Up),
        ("MnR06C00R00", [44, 2], GameButton::Up),
        ("MnR06C00R01", [12, 35], GameButton::Down),
        ("MnR06C00R01", [14, 37], GameButton::Down),
        ("MnR06C00R01", [18, 37], GameButton::Down),
        ("MnR06C00R01", [20, 35], GameButton::Down),
        ("MnBrainerd", [32, 2], GameButton::Up),
        ("MnBrainerd", [2, 24], GameButton::Left),
        ("MnBrainerd", [61, 24], GameButton::Right),
    ] {
        let (_, r, _, mut c) = fixture(map, tile, prior(5), true);
        let m = &r.data().maps[map];
        let b = m.blocks
            [usize::from(tile[1] / 2) * usize::from(m.attributes.width) + usize::from(tile[0] / 2)];
        assert_eq!(
            r.data().tilesets[&m.attributes.tileset_name].collision[&format!("{b:02x}")]
                [usize::from(tile[1] % 2 * 2 + tile[0] % 2)],
            "FLOOR",
            "legal cap approach"
        );
        for _ in 0..4 {
            press(&mut c, button);
        }
        at(&mut c, map, (tile[0] as i16, tile[1] as i16));
    }
}

#[test]
#[ignore = "empty-party geometry fixture; requires lake-country successor"]
fn lake_country_controller_postponed_courier_reaches_st_cloud_and_returns() {
    let (root, r, _, mut c) = fixture("MnMinneapolis", [32, 4], prior(4), true);
    travel(&mut c, GameButton::Up, "MnR05C00R02", (22, 15));
    road(&mut c, &r, 5, (24, 0));
    travel(&mut c, GameButton::Up, "MnStCloud", (24, 35));
    travel(&mut c, GameButton::Up, "MnStCloud", (24, 34));
    c = continued(c, &root, &r, "lake-local-st-cloud-ready");
    walk_to(&mut c, &r, (24, 4));
    refusal(&mut c, "MnStCloud", 24, "SAVEN");
    walk_to(&mut c, &r, (24, 34));
    travel(&mut c, GameButton::Down, "MnR05C00R00", (24, 0));
    road(&mut c, &r, 5, (22, 111));
    travel(&mut c, GameButton::Down, "MnMinneapolis", (32, 0));
    travel(&mut c, GameButton::Down, "MnMinneapolis", (32, 4));
    unchanged_story(&c);
    assert_eq!(c.shell.shell.session().state().badges.johto, prior(4));
    let _ = continued(c, &root, &r, "lake-local-postponed-return");
}

fn heal(c: &mut VisibleShellController, r: &CrystalRuntime, city: &str, door: (u16, u16)) {
    let clinic = if city == "MnStCloud" {
        "MnStCloudPokecenter1F"
    } else {
        "MnBrainerdPokecenter1F"
    };
    city_enter_from_north(c, r, door, clinic, (10, 13));
    walk_to(c, r, (7, 5));
    press(c, GameButton::Up);
    press(c, GameButton::A);
    finish(c);
    assert!(
        c.snapshot()
            .expect("native care")
            .party
            .slots
            .iter()
            .all(|s| s.pokemon.hp == s.pokemon.max_hp
                && s.pokemon
                    .moves
                    .iter()
                    .all(|m| m.current_pp == r.data().moves[&m.name].pp))
    );
    walk_to(c, r, (10, 14));
    travel(c, GameButton::Down, city, (door.0 as i16, door.1 as i16));
}
fn leave(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    gym: &Value,
    city: &str,
    door: (u16, u16),
) {
    let exit = point(&gym["exit_tiles_core"][0]);
    walk_to(c, r, (exit.0, exit.1 - 1));
    travel(c, GameButton::Down, city, (door.0 as i16, door.1 as i16));
}
fn earn(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    gym: &Value,
    city: &str,
    door: (u16, u16),
    clinic: (u16, u16),
) {
    let name = gym["id"].as_str().expect("gym");
    city_enter_from_north(c, r, door, name, point(&gym["arrival_core"]));
    solve_puzzle(c, r, gym);
    leave(c, r, gym, city, door);
    heal(c, r, city, clinic);
    city_enter_from_north(c, r, door, name, point(&gym["arrival_core"]));
    interact(c, r, point(&gym["leader_at"]));
    battle(c, false);
    finish(c);
    assert!(event(
        c,
        &format!(
            "EVENT_MN_GYM_{}_DEFEATED",
            gym["slot"].as_u64().expect("slot")
        )
    ));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items[gym["reward"].as_str().expect("native TM")]),
        1
    );
    leave(c, r, gym, city, door);
}

#[test]
#[ignore = "one level45/four-prior-badge setup; requires lake-country successor"]
fn lake_country_controller_earns_wind_lake_and_ranger_then_walks_home() {
    let (root, r, design, mut c) = fixture("MnMinneapolis", [32, 4], prior(4), false);
    travel(&mut c, GameButton::Up, "MnR05C00R02", (22, 15));
    road(&mut c, &r, 5, (24, 0));
    travel(&mut c, GameButton::Up, "MnStCloud", (24, 35));
    travel(&mut c, GameButton::Up, "MnStCloud", (24, 34));
    heal(&mut c, &r, "MnStCloud", (6, 10));
    earn(
        &mut c,
        &r,
        &design["gyms"][4],
        "MnStCloud",
        (8, 28),
        (6, 10),
    );
    c = continued(c, &root, &r, "lake-local-earned-wind");
    walk_to(&mut c, &r, (24, 4));
    travel(&mut c, GameButton::Up, "MnR06C00R01", (16, 39));
    road(&mut c, &r, 6, (42, 0));
    travel(&mut c, GameButton::Up, "MnBrainerd", (32, 47));
    travel(&mut c, GameButton::Up, "MnBrainerd", (32, 46));
    let (ranger_x, ranger_y) = ranger_approach(&r);
    let ranger_target = (
        u16::try_from(ranger_x).expect("ranger approach has a nonnegative x"),
        u16::try_from(ranger_y).expect("ranger approach has a nonnegative y"),
    );
    walk_to(&mut c, &r, ranger_target);
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    finish(&mut c);
    assert!(!event(&c, REPORT) && !event(&c, SURF));
    heal(&mut c, &r, "MnBrainerd", (9, 22));
    earn(
        &mut c,
        &r,
        &design["gyms"][5],
        "MnBrainerd",
        (12, 36),
        (9, 22),
    );
    c = continued(c, &root, &r, "lake-local-earned-lake");
    walk_to(&mut c, &r, ranger_target);
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    for text in ["The fish moved on", "Ask the fishers"] {
        assert!(!event(&c, REPORT) && !event(&c, SURF));
        assert!(
            c.snapshot()
                .expect("ranger report")
                .ui
                .text
                .and_then(|t| t.asm_text)
                .is_some_and(|s| s.contains(text))
        );
        press(&mut c, GameButton::Down);
        at(&mut c, "MnBrainerd", ranger_approach(&r));
        press(&mut c, GameButton::A);
    }
    finish(&mut c);
    assert!(event(&c, REPORT) && event(&c, SURF));
    let item = &r.data().items["HM_SURF"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
    c = continued(c, &root, &r, "lake-local-ranger-surf");
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    finish(&mut c);
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), 1);
    walk_to(&mut c, &r, (32, 46));
    travel(&mut c, GameButton::Down, "MnR06C00R00", (42, 0));
    road(&mut c, &r, 6, (16, 87));
    travel(&mut c, GameButton::Down, "MnStCloud", (24, 0));
    travel(&mut c, GameButton::Down, "MnStCloud", (24, 4));
    walk_to(&mut c, &r, (24, 34));
    travel(&mut c, GameButton::Down, "MnR05C00R00", (24, 0));
    road(&mut c, &r, 5, (22, 111));
    travel(&mut c, GameButton::Down, "MnMinneapolis", (32, 0));
    travel(&mut c, GameButton::Down, "MnMinneapolis", (32, 4));
    assert_eq!(c.shell.shell.session().state().badges.johto, prior(6));
    unchanged_story(&c);
    let _ = continued(c, &root, &r, "lake-local-earned-home");
}
