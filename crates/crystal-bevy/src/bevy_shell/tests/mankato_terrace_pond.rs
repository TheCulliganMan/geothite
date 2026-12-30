//! Explicit local partners/rod/badge fixtures; all subsequent play uses native input.
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::models::LearnedMove;
use crystal_core::northstar::winter_water;
use crystal_core::systems::time::{GameDate, TimeState};
use crystal_core::world::movement::MovementMode;
use crystal_runtime::{CrystalRuntime, RuntimeRtcSample};

use super::super::{VisibleFishingPhase, VisibleShellController, mark_runtime_snapshot_dirty};
use super::authored_route_fixture::indoor_walk;
use super::interior_life::fixture;
use super::winona::{at, finish, load, press, travel};

const CITY: &str = "MnMankato";

fn frontage(r: &CrystalRuntime, room: &str) -> (i16, i16) {
    super::native_city_ports::city_port(r, CITY, room).0
}

fn pond_clock(c: &mut VisibleShellController, date: GameDate, hour: u8) {
    let rtc = RuntimeRtcSample {
        date,
        hour,
        minute: 0,
        second: 1,
    };
    c.shell.test_controller_rtc_sample = Some(rtc);
    c.shell
        .shell
        .update_clock_from_datetime(date, hour, 0, 1)
        .expect("fixed pond RTC");
    mark_runtime_snapshot_dirty(&mut c.shell);
}

fn setup() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, r) = load();
    assert_eq!(frontage(&r, "MnMankatoPokecenter1F"), (21, 12));
    assert_eq!(frontage(&r, "MnMankatoMart"), (33, 22));
    assert_eq!(frontage(&r, "MnMankatoGym"), (10, 12));
    let mut c = fixture(&root, &r, CITY, (40, 18));
    let mut partner = r
        .data()
        .create_pokemon("CINDORE", 25, Default::default())
        .expect("original local pond companion");
    partner.item = Some("SMOKE_BALL".into());
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    assert!(
        state
            .bag
            .add_item(&r.data().items["OLD_ROD"], 1)
            .expect("declared local rod")
    );
    state.registered_key_item = Some("OLD_ROD".into());
    pond_clock(&mut c, GameDate::new(2026, 7, 1), 12);
    // Local setup ends here. No later state, position, party, flag or RNG writes.
    (root, r, c)
}

fn checkpoint(c: &mut VisibleShellController, name: &str) -> PathBuf {
    let folder = PathBuf::from(
        std::env::var_os("CRYSTAL_TERRACE_POND_REVIEW_DIR")
            .expect("fresh ignored terrace/pond output"),
    );
    std::fs::create_dir_all(&folder).expect("native pond review saves");
    let path = folder.join(format!("{name}.crystalsave"));
    assert!(!path.exists(), "retain every played checkpoint");
    c.save(&path).expect("save actual pond progress");
    path
}

fn continued(c: &mut VisibleShellController, root: &AssetRoot, r: &CrystalRuntime, name: &str) {
    let before = c.snapshot().expect("before pond Continue");
    let state = c.shell.shell.session().state().clone();
    let rtc = c.shell.test_controller_rtc_sample.expect("fixed pond RTC");
    *c = VisibleShellController::load_save(root.clone(), r.clone(), checkpoint(c, name), None)
        .expect("native terrace/pond Continue");
    c.set_runtime_journal_enabled(false);
    pond_clock(c, rtc.date, rtc.hour);
    let after = c.snapshot().expect("continued pond state");
    assert_eq!(before.overworld.map_name, after.overworld.map_name);
    assert_eq!(before.overworld.tile, after.overworld.tile);
    assert_eq!(before.overworld.mode, after.overworld.mode);
    assert_eq!(before.party, after.party);
    assert_eq!(before.bag, after.bag);
    assert_eq!(state.flags, c.shell.shell.session().state().flags);
    assert_eq!(state.badges, c.shell.shell.session().state().badges);
    assert_eq!(state.money, c.shell.shell.session().state().money);
}

#[test]
#[ignore = "requires the hosted MN_BADGE_TRAILS_PACK"]
fn valley_doors_residents_and_both_mats() {
    use super::interior_life::{collision, talk, target_name, walk};
    use super::native_city_ports::city_port;

    let (root, runtime) = super::badge_trails::load();
    let town = &runtime.data().maps[CITY];
    assert_eq!(town.events.warps.len(), 28);
    // The four original Valley residents keep their positions in the roster.
    // Later visitors can wander, so check their own conversations separately.
    let neighbors = &town.objects[7..11];
    assert_eq!(
        neighbors.iter().map(|a| a.script.as_str()).collect::<Vec<_>>(),
        ["MN_MK_WHISTLER", "MN_MK_CLASSMATE", "MN_MK_NEWSIE", "MN_MK_GROWER"]
    );
    // A new local fixture on each ingress keeps this independent of the
    // campaign, trainer flags and any player save. No movement uses field moves.
    let mut c = fixture(&root, &runtime, CITY, (47, 18));
    for (i, pair) in town.events.warps.chunks_exact(2).enumerate() {
        let name = target_name(&runtime, &pair[0].target_map);
        let room = &runtime.data().maps[&name];
        let (outside, inside) = city_port(&runtime, CITY, &name);
        assert_eq!(outside, (pair[0].x as i16, pair[0].y as i16 + 1));
        assert_eq!(pair[1].target_map, "MN_MANKATO");
        assert_eq!((pair[1].x as i16, pair[1].y as i16), outside);
        for (side, carpet) in room.events.warps[..2].iter().enumerate() {
            assert_eq!(carpet.target_map, "MN_MANKATO");
            assert_eq!(carpet.target_warp_id, pair[1].index as i16);
            let mat = (carpet.x as i16, carpet.y as i16);
            assert_eq!(collision(&runtime, room, mat), Some("WARP_CARPET_DOWN"));
            walk(&mut c, &runtime, outside);
            travel(&mut c, GameButton::Up, &name, inside);
            if i >= 4 && side == 0 {
                let person = &room.objects[0];
                assert!(person.script.starts_with("MN_MK_"));
                assert_eq!(person.object_type, "OBJECTTYPE_SCRIPT");
                let (x, y) = (person.x as i16, person.y as i16);
                let stand = [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)]
                    .into_iter()
                    .find(|&p| collision(&runtime, room, p) == Some("FLOOR"))
                    .expect("reachable resident");
                walk(&mut c, &runtime, stand);
                assert!(talk(&mut c, (x, y)).contains(&format!("{}Text", person.script)));
            }
            walk(&mut c, &runtime, mat);
            at(&mut c, CITY, outside);
        }
    }
    let mut c = fixture(&root, &runtime, CITY, (24, 0));
    for person in neighbors {
        assert_eq!(person.object_type, "OBJECTTYPE_SCRIPT");
        let tile = (person.x as i16, person.y as i16);
        walk(&mut c, &runtime, (tile.0 - 1, tile.1));
        assert!(talk(&mut c, tile).contains(&format!("{}Text", person.script)));
    }
    for sign in &town.events.bg_events {
        if !matches!(
            sign.script.as_str(),
            "MnMKGymSign" | "MnMKClinicSign" | "MnMKMartSign" | "MnMKGardenSign"
        ) {
            continue;
        }
        let stand = (sign.x as i16 + 1, sign.y as i16);
        walk(&mut c, &runtime, stand);
        press(&mut c, GameButton::Left);
        at(&mut c, CITY, stand);
        press(&mut c, GameButton::A);
        let text = c
            .snapshot()
            .expect("sign")
            .ui
            .text
            .expect("native sign page");
        assert_eq!(
            text.label,
            town.scripts[&sign.script][0]["args"][0]
                .as_str()
                .expect("label")
        );
        finish(&mut c);
    }
    walk(&mut c, &runtime, (47, 19));
}

#[test]
#[ignore = "requires the hosted MN_BADGE_TRAILS_PACK"]
fn valley_each_declared_door_and_both_exit_mats_accept_one_directional_input() {
    use crystal_core::world::map::Direction;
    use super::interior_life::{collision, fixture_at_tile, target_name};
    use super::native_city_ports::city_port;

    let (root, runtime) = super::badge_trails::load();
    let town = &runtime.data().maps[CITY];
    assert_eq!(town.events.warps.len(), 28);
    let add_partner = |c: &mut VisibleShellController| {
        let state = c.shell.shell.session_mut().state_mut();
        let partner = runtime.data()
            .create_pokemon("CINDORE", 25, Default::default())
            .expect("local party fixture");
        assert!(state.storage.party.add_pokemon(partner));
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
    };

    for pair in town.events.warps.chunks_exact(2) {
        let name = target_name(&runtime, &pair[0].target_map);
        let room = &runtime.data().maps[&name];
        let (outside, inside) = city_port(&runtime, CITY, &name);
        assert_eq!((pair[0].x as i16, pair[0].y as i16 + 1), outside);
        assert_eq!(collision(&runtime, town, (outside.0, outside.1 - 1)), Some("DOOR"));
        let facings = if name == "MnMankatoStudentHouse" {
            assert_eq!(outside, (19, 6));
            assert_eq!(inside, (2, 6));
            vec![Direction::Down, Direction::Left, Direction::Right]
        } else {
            vec![Direction::Down]
        };
        for facing in facings {
            let mut c = fixture(&root, &runtime, CITY, outside);
            add_partner(&mut c);
            c.shell.shell.session_mut().overworld_mut().set_player_facing(facing);
            mark_runtime_snapshot_dirty(&mut c.shell);
            let before = c.snapshot().expect("single-tap fixture");
            assert_eq!(before.overworld.facing, facing);
            assert_eq!(before.overworld.tile.x, outside.0);
            assert_eq!(before.overworld.tile.y, outside.1);
            let trigger = crystal_core::world::session::WarpTrigger {
                map_name: CITY.into(),
                tile: crystal_core::world::map::TilePosition::new(outside.0, outside.1 - 1),
                permission: crystal_core::world::collision::permissions::DOOR,
                warp: pair[0].clone(),
            };
            let transition = runtime.data().resolve_warp_transition(&trigger).expect("indexed door");
            let arrival = runtime.data().player_warp_arrival(
                c.shell.shell.session().state(), &transition,
            ).expect("native arrival");
            // Student House deliberately lands on the paired mat; the raw
            // warp3 floor anchor still serves scripts and return links.
            if name == "MnMankatoStudentHouse" {
                assert_eq!((arrival.tile.x, arrival.tile.y), (2, 7));
            }
            // One discrete production press, then released frames only.
            press(&mut c, GameButton::Up);
            at(&mut c, &name, (arrival.tile.x, arrival.tile.y));
            assert_eq!(c.snapshot().expect("arrived with partner").party, before.party);
        }
        for carpet in &room.events.warps[..2] {
            let mat = (carpet.x as i16, carpet.y as i16);
            assert_eq!(collision(&runtime, room, mat), Some("WARP_CARPET_DOWN"));
            assert_eq!(carpet.target_warp_id, pair[1].index as i16);
            let mut c = fixture_at_tile(&root, &runtime, &name, mat);
            add_partner(&mut c);
            c.shell.shell.session_mut().overworld_mut().set_player_facing(Direction::Left);
            mark_runtime_snapshot_dirty(&mut c.shell);
            let before = c.snapshot().expect("exit carpet fixture");
            assert_eq!(before.overworld.facing, Direction::Left);
            assert_eq!((before.overworld.tile.x, before.overworld.tile.y), mat);
            press(&mut c, GameButton::Down);
            at(&mut c, CITY, outside);
            assert_eq!(c.snapshot().expect("returned with partner").party, before.party);
        }
    }
}
#[test]
#[ignore = "requires the hosted MN_BADGE_TRAILS_PACK"]
fn valley_prior_positions_resume_on_their_own_sidewalk() {
    use crystal_core::state::OverworldMemory;
    use crystal_core::world::map::TilePosition;

    let (root, runtime) = super::badge_trails::load();
    let c = fixture(&root, &runtime, CITY, (47, 18));
    let initial = c.shell.shell.session().state();
    for ((x, y), expected) in [
        ((31, 10), (32, 12)),
        ((28, 19), (29, 22)),
        ((23, 25), (21, 28)),
        ((29, 28), (29, 32)),
        ((11, 7), (10, 7)),
        ((11, 14), (11, 14)),
        ((21, 12), (21, 12)),
        ((47, 18), (47, 18)),
    ] {
        let mut old = initial.clone();
        let OverworldMemory::Active { tile, .. } = &mut old.overworld else {
            panic!("active Mankato fixture");
        };
        *tile = TilePosition::new(x, y);
        let mut want = old.clone();
        let OverworldMemory::Active { tile, .. } = &mut want.overworld else {
            panic!("active Mankato fixture");
        };
        *tile = TilePosition::new(expected.0, expected.1);
        runtime.data().restore_mankato_valley_landing(&mut old);
        assert_eq!(old, want);
    }
}

/// The original west walk reaches the north wall of the canoe shop. The
/// new public passage runs around the west side, not through that facade.
fn walk_west_pond_bypass(c: &mut VisibleShellController, r: &CrystalRuntime) {
    for x in [30, 31] {
        indoor_walk(c, r, (x, 26));
        travel(c, GameButton::Down, CITY, (x, 27));
        press(c, GameButton::Down);
        at(c, CITY, (x, 27));
    }
    for x in [26, 27] {
        indoor_walk(c, r, (x, 28));
        for y in 29..=33 {
            travel(c, GameButton::Down, CITY, (x, y));
        }
    }
    for y in [32, 33] {
        indoor_walk(c, r, (26, y));
        for x in 27..=31 {
            travel(c, GameButton::Right, CITY, (x, y));
        }
    }
}

#[test]
#[ignore = "requires the hosted MN Winona pack; local pond loop only"]
fn mankato_west_pond_bypass_restores_two_native_lanes_without_moving_boat_house() {
    use super::interior_life::collision;

    let mut forecast = TimeState::default();
    let snowy = (1..=28).find_map(|day| {
        let date = GameDate::new(2026, 1, day);
        forecast.update_server_datetime(date, 20, 0, 1);
        winter_water::snow_cover(&forecast).then_some(date)
    }).expect("real snowy winter night");
    for (date, hour, snow) in [(GameDate::new(2026, 7, 1), 12, false), (snowy, 20, true)] {
        let (_root, r, mut c) = setup();
        pond_clock(&mut c, date, hour);
        let session = c.shell.shell.session();
        assert_eq!(winter_water::snow_cover(&session.state().time), snow);
        assert_eq!(session.overworld().map.seasonal_water.frozen(), snow);
        let town = &r.data().maps[CITY];
        assert_eq!(town.blocks[15 * 24 + 13], 0x01);
        assert_eq!(town.blocks[16 * 24 + 13], 0x01);
        assert_eq!(town.blocks[14 * 24 + 13], 0x04, "retain existing flowers");
        for y in 30..=33 {
            for x in [26, 27] {
                assert_eq!(collision(&r, town, (x, y)), Some("FLOOR"));
                let world = c.shell.shell.session().overworld();
                assert_eq!(
                    crystal_core::world::collision::sample_collision(
                        &world.map, &world.tileset, crystal_core::world::map::TilePosition::new(x, y),
                    ).unwrap().permission,
                    crystal_core::world::collision::permissions::FLOOR,
                    "dry bypass remains ordinary floor in both seasons"
                );
                assert_eq!(crystal_render_api::mankato::boardwalk_block(x.into(), y.into()), Some(1));
            }
        }
        for y in 28..=31 {
            for x in 28..=31 {
                let kind = if (x, y) == (29, 31) { "DOOR" } else { "WALL" };
                assert_eq!(collision(&r, town, (x, y)), Some(kind));
            }
        }
        let boat = &town.events.warps[26..28];
        assert_eq!((boat[0].index, boat[0].x, boat[0].y), (27, 29, 31));
        assert_eq!(boat[0].target_map, "MN_MANKATO_BOAT_HOUSE");
        assert_eq!((boat[1].index, boat[1].x, boat[1].y), (28, 29, 32));
        assert_eq!(boat[1].target_map, "MN_MANKATO");
        assert_eq!(boat[1].target_warp_id, 28);
        for ((x, y), (water_x, water_y)) in [((31, 26), (32, 26)), ((42, 26), (41, 26))] {
            assert_eq!(collision(&r, town, (x, y)), Some("FLOOR"));
            assert_eq!(collision(&r, town, (water_x, water_y)), Some("WATER"));
        }
        indoor_walk(&mut c, &r, (31, 26));
        let before = c.snapshot().expect("dry west bank");
        let flags = c.shell.shell.session().state().flags.clone();
        let badges = c.shell.shell.session().state().badges.clone();
        assert_eq!(badges.johto, [false; 8]);
        walk_west_pond_bypass(&mut c, &r);
        at(&mut c, CITY, (31, 33));
        let after = c.snapshot().expect("south boardwalk");
        assert_eq!(before.party, after.party);
        assert_eq!(before.bag, after.bag);
        assert_eq!(after.overworld.mode, MovementMode::Normal);
        assert_eq!(c.shell.shell.session().state().flags, flags);
        assert_eq!(c.shell.shell.session().state().badges, badges);
    }
}
#[test]
#[ignore = "requires terrace/pond pack and fresh CRYSTAL_TERRACE_POND_REVIEW_DIR"]
fn terrace_pond_controller_clear_promenades_open_banks_casting_and_continue() {
    let (root, r, mut c) = setup();
    for (x, y, width, height) in [(6, 12, 20, 2), (30, 32, 14, 2), (36, 21, 6, 2)] {
        for yy in y..y + height {
            indoor_walk(&mut c, &r, (x, yy));
            for xx in x + 1..x + width {
                travel(&mut c, GameButton::Right, CITY, (xx, yy));
            }
        }
    }
    walk_west_pond_bypass(&mut c, &r);
    for x in [42, 43] {
        indoor_walk(&mut c, &r, (x, 22));
        for y in 23..=33 {
            travel(&mut c, GameButton::Down, CITY, (x, y));
        }
    }
    // The selected current map has a timber bank rather than the historic
    // rails. Probe the actual open-water lip, not one tile farther back.
    assert_eq!(c.shell.shell.session().overworld().map.seasonal_water, winter_water::Phase::Open);
    for (stand, water, blocked) in [
        ((38, 23), (38, 24), GameButton::Down),
        ((36, 30), (36, 29), GameButton::Up),
    ] {
        assert_eq!(super::interior_life::collision(&r, &r.data().maps[CITY], water), Some("WATER"));
        indoor_walk(&mut c, &r, stand);
        press(&mut c, blocked);
        at(&mut c, CITY, stand);
        // The first input may only turn; the repeated matching input must
        // genuinely fail to cross the water without Surf.
        press(&mut c, blocked);
        at(&mut c, CITY, stand);
        assert_eq!(c.snapshot().expect("dry water edge").overworld.mode, MovementMode::Normal);
        checkpoint(&mut c, &format!("pond-edge-{}-{}", stand.0, stand.1));
    }
    for (bank, facing) in [((31, 26), GameButton::Right), ((42, 26), GameButton::Left)] {
        indoor_walk(&mut c, &r, bank);
        assert_eq!(c.shell.shell.session().state().badges.johto, [false; 8]);
        let before = c.snapshot().expect("ordinary dry pond bank");
        assert_eq!(before.overworld.mode, MovementMode::Normal);
        assert!(before.party.slots.iter().all(|slot| {
            slot.pokemon
                .moves
                .iter()
                .all(|m| !matches!(m.name.as_str(), "SURF" | "CUT" | "WATERFALL"))
        }));
        press(&mut c, facing);
        at(&mut c, CITY, bank);
        assert_eq!(
            c.snapshot()
                .expect("missing Surf remains dry")
                .overworld
                .mode,
            MovementMode::Normal
        );
        let mut bite = false;
        for _ in 0..64 {
            press(&mut c, GameButton::Select);
            assert!(
                c.shell.visible_fishing_animation.is_some(),
                "native registered rod animation"
            );
            for _ in 0..512 {
                c.wait_frames(1).expect("native casting clock");
                if c.shell
                    .visible_fishing_animation
                    .as_ref()
                    .is_some_and(|a| a.phase == VisibleFishingPhase::AwaitText)
                {
                    break;
                }
            }
            for _ in 0..128 {
                let s = c.snapshot().expect("native rod result");
                if s.battle.is_some()
                    || (c.shell.visible_fishing_animation.is_none()
                        && c.shell.field_notice.is_none()
                        && !c.has_pending_script_work())
                {
                    break;
                }
                press(&mut c, GameButton::A);
            }
            if let Some(battle) = c.snapshot().expect("native pond fish").battle {
                assert!(matches!(
                    battle.enemy_pokemon.species.id.as_str(),
                    "SCUTLET" | "CHORIP"
                ));
                checkpoint(&mut c, &format!("actual-fish-{}-{}", bank.0, bank.1));
                super::rochester::flee(&mut c);
                bite = true;
                break;
            }
            finish(&mut c);
        }
        assert!(bite, "ordinary native pond casting must produce a bite");
        at(&mut c, CITY, bank);
        assert_eq!(c.snapshot().expect("after native RUN").party, before.party);
        assert_eq!(c.shell.shell.session().state().badges.johto, [false; 8]);
        continued(
            &mut c,
            &root,
            &r,
            &format!("bank-{}-{}-continue", bank.0, bank.1),
        );
    }
    indoor_walk(&mut c, &r, (40, 18));
    press(&mut c, GameButton::Start);
    assert!(
        c.snapshot()
            .expect("Start after pond return")
            .ui
            .menu
            .is_some()
    );
}

fn paddle(c: &mut VisibleShellController, water: &BTreeSet<(i16, i16)>, target: (i16, i16)) {
    let tile = c.snapshot().expect("actual pond position").overworld.tile;
    let start = (tile.x, tile.y);
    let mut previous = BTreeMap::new();
    let mut found = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == target {
            break;
        }
        for (at, button) in [
            ((x - 1, y), GameButton::Left),
            ((x + 1, y), GameButton::Right),
            ((x, y - 1), GameButton::Up),
            ((x, y + 1), GameButton::Down),
        ] {
            if water.contains(&at) && found.insert(at) {
                previous.insert(at, ((x, y), button));
                queue.push_back(at);
            }
        }
    }
    assert!(found.contains(&target), "connected native pond water");
    let mut at = target;
    let mut route = Vec::new();
    while at != start {
        let (before, button) = previous[&at];
        route.push((button, at));
        at = before;
    }
    for (button, at) in route.into_iter().rev() {
        travel(c, button, CITY, at);
        assert_eq!(
            c.snapshot().expect("native paddle mode").overworld.mode,
            MovementMode::Surf
        );
    }
}

fn surf_pond_fixture(root: &AssetRoot, r: &CrystalRuntime, bank: (i16, i16)) -> VisibleShellController {
    let mut c = fixture(root, r, CITY, bank);
    let mut partner = r
        .data()
        .create_pokemon("VOYAGEAR", 25, Default::default())
        .expect("original Minnesota Surf learner");
    assert!(partner.species.tmhm_learnset.iter().any(|m| m == "SURF"));
    partner.moves.retain(|m| m.name != "SURF");
    partner.moves.truncate(3);
    partner.moves.push(LearnedMove {
        name: "SURF".into(),
        current_pp: r.data().moves["SURF"].pp,
        pp_ups: 0,
    });
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    state.badges.johto[3] = true;
    state
        .flags
        .set_engine_flag("ENGINE_FOGBADGE", true)
        .expect("declared local Surf permission");
    pond_clock(&mut c, GameDate::new(2026, 7, 1), 12);
    assert_eq!(c.shell.shell.session().overworld().map.seasonal_water, winter_water::Phase::Open);
    // Initial local partner/permission ends here; all later travel uses input.
    c
}

fn mount_pond(c: &mut VisibleShellController, input: GameButton, tile: (i16, i16)) {
    press(c, input);
    for _ in 0..128 {
        if c.snapshot().expect("native Surf prompt").overworld.mode == MovementMode::Surf {
            break;
        }
        press(c, GameButton::A);
    }
    c.wait_frames(60).expect("native mounting presentation");
    at(c, CITY, tile);
    assert_eq!(
        c.snapshot().expect("mounted pond").overworld.mode,
        MovementMode::Surf
    );
}

fn dismount_pond(c: &mut VisibleShellController, input: GameButton, bank: (i16, i16)) {
    travel(c, input, CITY, bank);
    c.wait_frames(60).expect("native dismount presentation");
    at(c, CITY, bank);
    assert_eq!(c.snapshot().expect("dry bank return").overworld.mode, MovementMode::Normal);
}

#[test]
#[ignore = "requires terrace/pond pack and fresh CRYSTAL_TERRACE_POND_REVIEW_DIR"]
fn terrace_pond_controller_all_water_native_surf_rails_continue_and_dismount() {
    use GameButton::{Down, Left, Right, Up};
    use super::interior_life::collision;
    let (root, r) = load();
    let map = &r.data().maps[CITY];
    let water = (0..36)
        .flat_map(|y| (0..48).map(move |x| (x, y)))
        .filter(|&at| super::interior_life::collision(&r, map, at) == Some("WATER"))
        .collect::<BTreeSet<_>>();
    // Authenticate both original water components, not merely the sum.
    // The lower terrace still has exactly its historic 52 movement cells;
    // the campus pool is an independent 6x4 body reached from its own bank.
    let lower: BTreeSet<(i16,i16)> = (24..=29).flat_map(|y| {
        let (first,last) = match y { 24|25 => (34,41), 26|27 => (32,41), _ => (32,39) };
        (first..=last).map(move |x| (x,y))
    }).collect();
    let upper: BTreeSet<(i16,i16)> = (8..=11).flat_map(|y| (36..=41).map(move |x| (x,y))).collect();
    assert_eq!(lower.len(), 52);
    assert_eq!(upper.len(), 24);
    assert_eq!(water, lower.union(&upper).copied().collect::<BTreeSet<_>>());

    // Exact remaining solid shores (house, original wall and other lots),
    // independent from the two intentionally open timber promenade edges.
    let blocked_lower = [((32,28),Left),((32,29),Left),((39,28),Right),((39,29),Right),((40,27),Down),((41,27),Down)];
    let blocked_upper = [((36,8),Left),((36,9),Left),((36,10),Left),((36,11),Left),((40,8),Up),((40,11),Down),((41,8),Right),((41,8),Up),((41,9),Right),((41,10),Right),((41,11),Right),((41,11),Down)];
    let blocked_from = |(x,y), dir| match dir {
        Left => (x-1,y), Right => (x+1,y), Up => (x,y-1), Down => (x,y+1), _ => unreachable!(),
    };
    for (component, blocked, bank, entry, mount, name) in [
        (&lower, blocked_lower.as_slice(), (31,26), (32,26), Right, "lower-52"),
        (&upper, blocked_upper.as_slice(), (36,12), (36,11), Up, "upper-24"),
    ] {
        assert_eq!(collision(&r,map,bank), Some("FLOOR"));
        assert_eq!(collision(&r,map,entry), Some("WATER"));
        let mut c = surf_pond_fixture(&root, &r, bank);
        mount_pond(&mut c, mount, entry);
        for &target in component {
            paddle(&mut c, component, target);
        }
        checkpoint(&mut c, &format!("all-{name}-water-tiles-played"));
        // Check every non-floor/non-water neighbor from real native input.
        let mut actual_blocked = BTreeSet::new();
        for &tile in component {
            for dir in [Left, Right, Up, Down] {
                let outside = blocked_from(tile,dir);
                if !component.contains(&outside) && collision(&r,map,outside) != Some("FLOOR") {
                    assert_eq!(collision(&r,map,outside),Some("WALL"));
                    actual_blocked.insert((tile,outside));
                }
            }
        }
        assert_eq!(actual_blocked, blocked.iter().map(|&(tile,dir)| (tile,blocked_from(tile,dir))).collect::<BTreeSet<_>>());
        for &(tile, button) in blocked {
            paddle(&mut c, component, tile);
            press(&mut c, button);
            at(&mut c, CITY, tile);
            press(&mut c, button);
            at(&mut c, CITY, tile);
            assert_eq!(c.snapshot().expect("solid bank rejects Surf").overworld.mode, MovementMode::Surf);
        }
        continued(&mut c, &root, &r, &format!("{name}-surf-continue"));
        // The historic rail positions are now actual open timber banks.
        // Authenticate the real dry-side collision and native dismount/remount.
        let open_banks = if name == "lower-52" {
            [((38,24), (38,23), Up, Down), ((36,29), (36,30), Down, Up)]
        } else {
            [((36,8), (36,7), Up, Down), ((36,11), (36,12), Down, Up)]
        };
        for (wet,dry,out,back) in open_banks {
            assert_eq!(collision(&r,map,dry),Some("FLOOR"));
            paddle(&mut c,component,wet);
            dismount_pond(&mut c,out,dry);
            mount_pond(&mut c,back,wet);
        }
        paddle(&mut c,component,entry);
        dismount_pond(&mut c, if mount == Right { Left } else { Down }, bank);
        checkpoint(&mut c, &format!("{name}-native-surf-bank-return"));
    }
}
