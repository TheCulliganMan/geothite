//! Explicit prior-access fixture, then three real rooms and native drilling.
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::northstar_ice_lair::{choice, event, page, path, save, talk, walk};
use super::winona::{at, finish, load, press, travel};

const MINE: &str = "MnR09Cave1F";
const APPROACH: &str = "MnIronDrillApproach";
const GALLERY: &str = "MnIronPumpGallery";
const CORE: &str = "MnIronDrillCore";
const FOREMAN: &str = "EVENT_MN_DEPOT_FOREMAN_DEFEATED";
const SEEN: &str = "EVENT_MN_DRILL_TEST_WITNESSED";
const FEED: &str = "EVENT_MN_DRILL_FEED_ISOLATED";
const WON: &str = "EVENT_MN_REED_MINE_DEFEATED";
const OFF: &str = "EVENT_MN_DRILL_STOPPED";
const RECOVERED: &str = "EVENT_MN_MINE_INSTRUMENT_RECOVERED";

#[test]
#[ignore = "requires the published regional drilling chapter and isolated saves"]
fn drill_lair_native_maze_witnessed_piston_rival_shutdown_crew_quest_and_continue() {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: MINE.into(),
            tile_x: if cinematic(&r) { 5 } else { 13 },
            tile_y: if cinematic(&r) { 17 } else { 18 },
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("explicit prior-access fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    let state = c.shell.shell.session_mut().state_mut();
    // This course verifies scripts and geometry, not intended-level balance.
    // Use a mixed party so two consecutive four-member teams cannot leave the
    // whole scene dependent on the Fire/Ice lead surviving Rock/Water coverage.
    for (species, level) in [
        ("BOREALYNX", 48),
        ("MUDMENDER", 45),
        ("PORTABEAU", 44),
        ("GOOSNIDE", 44),
    ] {
        assert!(
            state.storage.party.add_pokemon(
                r.data()
                    .create_pokemon(species, level, Dv::from_non_hp(8, 9, 8, 9))
                    .expect("regional geometry partner")
            )
        );
    }
    state.sync_party_from_storage();
    assert!(
        state
            .bag
            .add_item(&r.data().items["SUPER_POTION"], 6)
            .expect("explicit geometry-course supplies")
    );
    state.badges.johto = [true, true, true, true, true, true, true, false];
    for flag in &crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..7] {
        state
            .flags
            .set_engine_flag(flag, true)
            .expect("prior badge fixture");
    }
    state
        .flags
        .set_event_flag("EVENT_MN_HEADWATERS_REPORT", true)
        .expect("prior quest access");
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(64).expect("fixture ready");
    let _ = play_chapter(c, &root, &r);
}

pub(super) fn play_chapter(
    mut c: VisibleShellController,
    root: &crystal_assets::AssetRoot,
    r: &crystal_runtime::CrystalRuntime,
) -> VisibleShellController {
    // No progression, position, party, move, HP or RNG writes after this line.
    if cinematic(r) {
        return play_cinematic(c, root, r);
    }
    for (later, required) in [
        (FEED, FOREMAN),
        (SEEN, FEED),
        (WON, SEEN),
        (OFF, WON),
        (RECOVERED, OFF),
    ] {
        assert!(
            !event(&c, later) || event(&c, required),
            "native chapter order"
        );
    }
    if !event(&c, FOREMAN) {
        walk(&mut c, r, (19, 8));
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnNDrillScoutQuestText");
        finish(&mut c);
        walk(&mut c, r, (7, 4));
        talk(&mut c, GameButton::Down);
        page(&mut c, "MnNDrillMeterDeniedText");
        finish(&mut c);
        assert!(!event(&c, RECOVERED));
        assert!(
            path(&mut c, r, (19, 11)).is_none(),
            "lower workings sealed before foreman win"
        );
        if let Some(slot) = c
            .snapshot()
            .expect("choose a carried mine partner")
            .party
            .slots
            .iter()
            .position(|slot| {
                slot.pokemon.species.type1 == "GRASS" || slot.pokemon.species.type2 == "GRASS"
            })
        {
            super::minnesota_gyms::northstar_arc_campaign::switch_lead(&mut c, slot);
        }
        walk(&mut c, r, (9, 4));
        talk(&mut c, GameButton::Down);
        assert!(super::rochester_earned::try_battle(
            &mut c,
            r,
            "MN_LODE_FOREMAN",
            FOREMAN
        ));
        finish(&mut c);
        assert!(!event(&c, OFF) && !event(&c, RECOVERED));
        c = save(&mut c, root, r, "mine-foreman-won");
    }
    walk(&mut c, r, (19, 10));
    travel(&mut c, GameButton::Down, APPROACH, (6, 21));
    let expanded = r.data().maps.contains_key("MnIronHaulage");
    if expanded {
        super::northstar_iron_workings::enter_gallery(&mut c, r, root);
    } else {
        walk(&mut c, r, (25, 6));
        travel(&mut c, GameButton::Up, GALLERY, (4, 19));
    }
    if !event(&c, FEED) {
        assert!(
            path(&mut c, r, (25, 4)).is_none(),
            "core stair physically sealed"
        );
        let long = path(&mut c, r, (25, 18)).expect("real pump maze").len();
        assert!(long > 25, "feed must require winding through pump banks");
        walk(&mut c, r, (25, 18));
        talk(&mut c, GameButton::Up);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, FEED));
        c = save(&mut c, root, r, "pump-feed-declined");
        talk(&mut c, GameButton::Up);
        choice(&mut c, true);
        finish(&mut c);
        assert!(event(&c, FEED) && !event(&c, SEEN) && !event(&c, OFF));
        assert!(path(&mut c, r, (4, 19)).expect("service return").len() < long);
        c = save(&mut c, root, r, "pump-feed-isolated");
    }
    walk(&mut c, r, (25, 5));
    travel(&mut c, GameButton::Up, CORE, (4, 15));
    if !event(&c, SEEN) {
        walk(&mut c, r, (4, 13));
        press(&mut c, GameButton::Up);
        for (label, expected) in [
            ("MnNDrillCrewCallText", 0x16),
            ("MnNDrillForemanText", 0x12),
        ] {
            page(&mut c, label);
            assert!(!event(&c, SEEN));
            press(&mut c, GameButton::Left);
            at(&mut c, CORE, (9, 9));
            let map = &c.shell.shell.session().overworld().map;
            let block = map.metatile_ids[4 * map.width as usize + 5];
            assert_eq!(
                block, expected,
                "the visible stroke must change as the native scene advances"
            );
            let directory = std::path::PathBuf::from(
                std::env::var_os("CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR")
                    .expect("actual scene capture folder"),
            );
            std::fs::create_dir_all(&directory).expect("capture folder");
            // These actual acted frames are for render review, not Continue.
            c.save(directory.join(format!("drill-piston-{block:02x}.crystalsave")))
                .expect("actual native piston frame");
        }
        assert!(
            c.shell
                .last_audio_events
                .iter()
                .any(|e| e.contains("drained runtime earthquakes")),
            "the production controller must finish the actual shaking presentation"
        );
        finish(&mut c);
        assert!(event(&c, SEEN) && !event(&c, WON) && !event(&c, OFF));
        c = save(&mut c, root, r, "drill-witnessed");
    }
    if !event(&c, WON) {
        walk(&mut c, r, (16, 3));
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnNDrillReedBlocksText");
        finish(&mut c);
        walk(&mut c, r, (8, 9));
        talk(&mut c, GameButton::Up);
        assert!(super::rochester_earned::try_battle(
            &mut c,
            r,
            "MN_REED_MINE",
            WON
        ));
        finish(&mut c);
        assert!(!event(&c, OFF) && !event(&c, RECOVERED));
        c = save(&mut c, root, r, "mine-rival-won");
    }
    if !event(&c, OFF) {
        walk(&mut c, r, (16, 3));
        talk(&mut c, GameButton::Up);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, OFF));
        talk(&mut c, GameButton::Up);
        choice(&mut c, true);
        finish(&mut c);
        assert!(event(&c, OFF) && !event(&c, RECOVERED));
        c = save(&mut c, root, r, "drill-stopped");
    }
    if !event(&c, RECOVERED) {
        assert!(
            c.snapshot()
                .expect("rescued crew")
                .visible_objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some("MN_NDRILL_FINN"))
        );
        // Snapshot object events retain authored coordinates; movement and
        // Continue restore the authoritative object-struct position separately.
        assert_eq!(
            c.shell
                .shell
                .session()
                .overworld()
                .object_runtime_tile_by_id("MN_NDRILL_FINN")
                .expect("rescued crew position"),
            crystal_core::world::map::TilePosition::new(8, 7)
        );
        walk(&mut c, r, (8, 6));
        talk(&mut c, GameButton::Down);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, RECOVERED));
        talk(&mut c, GameButton::Down);
        choice(&mut c, true);
        page(&mut c, "MnNDrillMeterQuestText");
        assert!(!event(&c, RECOVERED));
        finish(&mut c);
        assert!(event(&c, RECOVERED));
        c = save(&mut c, root, r, "crew-meter-quest-acknowledged");
    }
    walk(&mut c, r, (8, 6));
    talk(&mut c, GameButton::Down);
    page(&mut c, "MnNDrillMeterAfterText");
    finish(&mut c);
    leave_chapter(c, r)
}

fn leave_up(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    approach: (i16, i16),
    target_map: &str,
    target: (i16, i16),
) {
    let source = c.snapshot().expect("mine exit").overworld.map_name;
    walk(c, r, approach);
    for _ in 0..64 {
        let snapshot = c.snapshot().expect("native mine exit");
        if snapshot.overworld.map_name == target_map {
            at(c, target_map, target);
            return;
        }
        if let Some(battle) = snapshot.battle {
            let crystal_runtime::RuntimeBattleKind::Trainer { trainer_id, .. } = battle.kind else {
                panic!("mine exit only has authored trainers");
            };
            assert!(super::rochester_earned::try_battle(
                c,
                r,
                &trainer_id,
                &format!("EVENT_{trainer_id}_DEFEATED")
            ));
            if c.snapshot().expect("post-trainer exit").overworld.map_name == source {
                walk(c, r, approach);
            }
        } else if snapshot.ui.text.is_some() || c.has_pending_script_work() {
            press(c, GameButton::A);
        } else {
            press(c, GameButton::Up);
        }
    }
    panic!("mine exit did not reach {target_map}");
}

/// Walk the completed crew handoff back out through its actual native ladders.
pub(super) fn leave_chapter(
    mut c: VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
) -> VisibleShellController {
    assert!(event(&c, RECOVERED) && event(&c, OFF));
    if cinematic(r) {
        return leave_cinematic(c, r);
    }
    let expanded = r.data().maps.contains_key("MnIronHaulage");
    leave_up(&mut c, r, (5, 15), GALLERY, (24, 5));
    if expanded {
        super::northstar_iron_workings::leave_gallery(&mut c, r);
    } else {
        leave_up(&mut c, r, (5, 19), APPROACH, (24, 5));
    }
    walk(&mut c, r, (6, 21));
    travel(&mut c, GameButton::Right, MINE, (19, 9));
    walk(&mut c, r, (19, 8));
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnNDrillPublicAfterText");
    finish(&mut c);
    c
}

fn cinematic(r: &CrystalRuntime) -> bool {
    r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_MINE_CREW")
}

// Published current mine geometry grew substantially from the earlier
// authored blueprint. Resolve the actual door and control footprints, then
// move and interact using only the ordinary controller.
pub(super) fn actual_cross(c: &mut VisibleShellController, r: &CrystalRuntime, to: &str) {
    finish(c);
    let from = c.snapshot().expect("mine room").overworld.map_name;
    let source = &r.data().maps[&from];
    let dest = &r.data().maps[to];
    let constant = dest
        .attributes
        .map_constant
        .as_deref()
        .expect("destination constant");
    let mut choices = Vec::new();
    for warp in source
        .events
        .warps
        .iter()
        .filter(|w| w.target_map_constant == constant)
    {
        let (x, y) = (warp.x as i16, warp.y as i16);
        let permission = crystal_core::world::collision::sample_collision(
            &c.shell.shell.session().overworld().map,
            &c.shell.shell.session().overworld().tileset,
            crystal_core::world::map::TilePosition::new(x, y),
        )
        .expect("actual native warp collision")
        .permission;
        if !crystal_core::world::collision::is_warp_permission(permission) {
            continue;
        }
        let allowed = crystal_core::world::collision::directional_warp_facing(permission);
        let Some(arrival) = dest
            .events
            .warps
            .iter()
            .find(|w| i16::try_from(w.index) == Ok(warp.target_warp_id))
        else {
            continue;
        };
        for (a, b, dir) in [
            (x, y + 1, GameButton::Up),
            (x - 1, y, GameButton::Right),
            (x + 1, y, GameButton::Left),
            (x, y - 1, GameButton::Down),
        ] {
            let facing = match dir {
                GameButton::Up => crystal_core::world::map::Direction::Up,
                GameButton::Right => crystal_core::world::map::Direction::Right,
                GameButton::Down => crystal_core::world::map::Direction::Down,
                GameButton::Left => crystal_core::world::map::Direction::Left,
                _ => unreachable!(),
            };
            if allowed.is_some_and(|d| d != facing) {
                continue;
            }
            if source
                .events
                .warps
                .iter()
                .any(|w| (w.x as i16, w.y as i16) == (a, b))
            {
                continue;
            }
            if let Some(route) = path(c, r, (a, b)) {
                choices.push((
                    route.len(),
                    (a, b),
                    dir,
                    (arrival.x as i16, arrival.y as i16),
                ))
            }
        }
    }
    choices.sort_by_key(|p| p.0);
    assert!(!choices.is_empty(), "no open door {from} -> {to}");
    for (_, approach, dir, arrival) in choices {
        walk(c, r, approach);
        for _ in 0..4 {
            let snapshot = c.snapshot().expect("actual native warp");
            if snapshot.overworld.map_name == to {
                assert!(
                    snapshot.overworld.tile.x.abs_diff(arrival.0) <= 2
                        && snapshot.overworld.tile.y.abs_diff(arrival.1) <= 2,
                    "unexpected native landing {:?}",
                    snapshot.overworld.tile
                );
                finish(c);
                return;
            }
            assert_eq!(
                snapshot.overworld.map_name, from,
                "unexpected different warp"
            );
            press(c, dir);
        }
        if c.snapshot().expect("post-step").overworld.map_name == to {
            finish(c);
            return;
        }
        println!(
            "native door {from}->{to} approach {approach:?} direction {dir:?} refused, trying next"
        );
    }
    panic!(
        "{from}: native ladder did not reach {to}; actual {:?}",
        c.snapshot().expect("warp outcome").overworld.tile
    );
}
pub(super) fn actual_talk(c: &mut VisibleShellController, r: &CrystalRuntime, target: &str) {
    finish(c);
    let map = c.snapshot().expect("control room").overworld.map_name;
    let room = &r.data().maps[&map];
    let point = if let Some(p) = room.events.bg_events.iter().find(|p| p.script == target) {
        (p.x as i16, p.y as i16)
    } else {
        let p = c
            .shell
            .shell
            .session()
            .overworld()
            .object_runtime_tile_by_id(target)
            .expect("visible actor");
        (p.x, p.y)
    };
    let (x, y) = point;
    let approaches = [
        ((x, y + 1), GameButton::Up),
        ((x - 1, y), GameButton::Right),
        ((x + 1, y), GameButton::Left),
        ((x, y - 1), GameButton::Down),
    ];
    let (_, tile, button) = approaches
        .into_iter()
        .filter_map(|(a, b)| path(c, r, a).map(|p| (p.len(), a, b)))
        .min_by_key(|p| p.0)
        .unwrap_or_else(|| panic!("no approach to {target} in {map}"));
    walk(c, r, tile);
    talk(c, button);
}
fn play_cinematic(
    mut c: VisibleShellController,
    root: &crystal_assets::AssetRoot,
    r: &CrystalRuntime,
) -> VisibleShellController {
    finish(&mut c);
    if !event(&c, FOREMAN) {
        actual_talk(&mut c, r, "MN_NDRILL_NELL");
        finish(&mut c);
        actual_talk(&mut c, r, "MN_R09_DEPOT_FOREMAN");
        assert!(super::rochester_earned::try_battle(
            &mut c,
            r,
            "MN_LODE_FOREMAN",
            FOREMAN
        ));
        finish(&mut c);
        assert!(!event(&c, RECOVERED));
        c = save(&mut c, root, r, "v2-foreman-earned");
    }
    actual_cross(&mut c, r, APPROACH);
    actual_cross(&mut c, r, "MnIronHaulage");
    let network = super::northstar_iron_workings::source();
    super::northstar_iron_workings::cross(&mut c, r, &network, "service_loop", false);
    super::northstar_iron_workings::cross(&mut c, r, &network, "service_rise", false);
    super::northstar_iron_workings::cross(&mut c, r, &network, "east_drop", true);
    if !event(&c, "EVENT_MN_IRON_HAUL_PRESSURE_OFF") {
        actual_talk(&mut c, r, "MnIronPressureHAUL");
        choice(&mut c, true);
        finish(&mut c);
    }
    assert!(event(&c, "EVENT_MN_IRON_HAUL_PRESSURE_OFF"));
    assert!(!event(&c, FEED));
    super::northstar_iron_workings::cross(&mut c, r, &network, "haul_down", false);
    super::northstar_iron_workings::cross(&mut c, r, &network, "sump_rise", false);
    if !event(&c, "EVENT_MN_IRON_VENT_PRESSURE_OFF") {
        actual_talk(&mut c, r, "MnIronPressureVENT");
        choice(&mut c, true);
        finish(&mut c);
    }
    assert!(event(&c, "EVENT_MN_IRON_VENT_PRESSURE_OFF"));
    c = save(&mut c, root, r, "v2-iron-two-valves");
    super::northstar_iron_workings::cross(&mut c, r, &network, "upper_crossing", false);
    super::northstar_iron_workings::cross(&mut c, r, &network, "east_drop", false);
    super::northstar_iron_workings::cross(&mut c, r, &network, "pump_access", false);
    if !event(&c, FEED) {
        actual_talk(&mut c, r, "MnNDrillGalleryFeed");
        choice(&mut c, true);
        finish(&mut c);
    }
    assert!(event(&c, FEED) && !event(&c, OFF));
    actual_cross(&mut c, r, CORE);
    if !event(&c, SEEN) {
        // All final-layout entry lanes share the instrument test at row 14.
        walk(&mut c, r, (12, 14));
        finish(&mut c);
        assert!(event(&c, SEEN) && !event(&c, OFF));
        c = save(&mut c, root, r, "v2-iron-witnessed-test");
    }
    if !event(&c, WON) {
        actual_talk(&mut c, r, "MN_NDRILL_REED");
        assert!(super::rochester_earned::try_battle(
            &mut c,
            r,
            "MN_REED_MINE",
            WON
        ));
        finish(&mut c);
        assert!(!event(&c, OFF));
        c = save(&mut c, root, r, "v2-iron-reed-earned");
    }
    if !event(&c, OFF) {
        actual_talk(&mut c, r, "MnNDrillStop");
        page(&mut c, "MnNDrillPowerText");
        assert!(!event(&c, OFF));
        page(&mut c, "MnNDrillMeterQuestText");
        assert!(event(&c, OFF) && !event(&c, RECOVERED));
        finish(&mut c);
        assert!(event(&c, RECOVERED));
        c = save(&mut c, root, r, "v2-crew-meter-direct");
    }
    if !event(&c, RECOVERED) {
        actual_talk(&mut c, r, "MN_NDRILL_FINN");
        page(&mut c, "MnNDrillMeterQuestText");
        finish(&mut c);
    }
    assert!(event(&c, RECOVERED));
    leave_cinematic(c, r)
}
fn leave_cinematic(mut c: VisibleShellController, r: &CrystalRuntime) -> VisibleShellController {
    for target in [GALLERY, "MnIronSump", "MnIronHaulage", APPROACH, MINE] {
        actual_cross(&mut c, r, target);
    }
    c
}
