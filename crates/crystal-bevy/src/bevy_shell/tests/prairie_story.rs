//! Explicit local contracts plus a separate fully earned New Game chapter audit.
use std::collections::BTreeMap;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::authored_route_fixture::{RouteGrid, RouteSpec, indoor_walk};
use super::rochester::flee;
use super::winona::{at, continued, finish, load, press, travel};

const NOTE: &str = "EVENT_MN_PRAIRIE_NOTEBOOK";
fn event(c: &VisibleShellController, flag: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(flag)
        .expect("chapter event")
}
fn fixture(
    map: &str,
    tile: (i16, i16),
    care: bool,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: map.into(),
            tile_x: tile.0,
            tile_y: tile.1,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("explicit chapter fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS"))
        .expect("fixture name");
    // Explicit empty-party local setup, not earned regional progression.
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto[0] = care;
    state
        .flags
        .set_engine_flag("ENGINE_ZEPHYRBADGE", care)
        .expect("fixture Care flag");
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    (root, r, c)
}

pub(super) fn road(c: &mut VisibleShellController, r: &CrystalRuntime, target: (i16, i16)) {
    assert!(
        try_road_with(c, r, target, flee),
        "R02 walk ended at recovery"
    );
}

pub(super) fn try_road_with(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    target: (i16, i16),
    mut encounter: impl FnMut(&mut VisibleShellController),
) -> bool {
    let s = c.snapshot().expect("R02 start");
    let start = (s.overworld.tile.x, s.overworld.tile.y);
    let spec = RouteSpec {
        prefix: "MnR02",
        columns: 1,
        rows: 1,
        tileset: "mn_prairie_kanto",
        start,
        doors: BTreeMap::from([((11, 11), "MnR02Farmhouse"), ((52, 33), "MnR02ToolShed")]),
    };
    let mut grid = if s.party.slots.is_empty() {
        RouteGrid::new_with_grass(r, spec)
    } else {
        RouteGrid::new_for_battles(r, spec)
    };
    let original_blocked = grid.blocked.clone();
    let mut blocked_attempts = 0;
    for _ in 0..4096 {
        let snapshot = c.snapshot().expect("live R02 position");
        let here = (snapshot.overworld.tile.x, snapshot.overworld.tile.y);
        if here == target {
            return true;
        }
        grid.blocked.clone_from(&original_blocked);
        for object in &snapshot.visible_objects {
            let id = object
                .object_identifier
                .as_deref()
                .expect("visible actor id");
            let position = c
                .shell
                .shell
                .session()
                .overworld()
                .object_runtime_tile_by_id(id)
                .expect("live actor position");
            grid.blocked.insert((position.x, position.y));
        }
        let Some(path) = grid.try_path(here, target) else {
            blocked_attempts += 1;
            assert!(
                blocked_attempts < 32,
                "R02 route remains blocked at {here:?}"
            );
            c.wait_frames(24).expect("wait for route actor");
            continue;
        };
        let button = *path.first().expect("remaining R02 step");
        let old = snapshot.overworld.tile;
        for _ in 0..8 {
            let input = if c.shell.field_notice.is_some()
                || c.shell.pending_trainer_intro.is_some()
                || c.shell.visible_blackout_phase.is_some()
                || !c.shell.battle_messages.is_empty()
            {
                GameButton::A
            } else {
                button
            };
            press(c, input);
            if let Some(battle) = c.snapshot().expect("road encounter").battle {
                if let crystal_runtime::RuntimeBattleKind::Trainer {
                    trainer_id,
                    event_flag,
                    ..
                } = battle.kind
                {
                    super::rochester_earned::try_battle(c, r, &trainer_id, &event_flag);
                } else {
                    encounter(c);
                }
            }
            let state = c.snapshot().expect("road movement");
            if state.overworld.map_name != "MnR02C00R00" {
                return false;
            }
            if state.overworld.tile != old {
                break;
            }
        }
        if c.snapshot().expect("R02 step outcome").overworld.tile == old {
            blocked_attempts += 1;
            assert!(
                blocked_attempts < 32,
                "R02 step remains blocked at {here:?}"
            );
            c.wait_frames(24).expect("wait for moving route actor");
        } else {
            blocked_attempts = 0;
        }
    }
    panic!("bounded R02 route to {target:?}")
}

fn read_notebook(c: &mut VisibleShellController, r: &CrystalRuntime) {
    indoor_walk(c, r, (26, 26));
    press(c, GameButton::Up);
    let before = c.snapshot().expect("before notebook");
    press(c, GameButton::A);
    assert!(!event(c, NOTE));
    let expected = super::northstar_dialogue::canonical_pages(
        c.shell.shell.runtime(),
        "MS02",
        "MnMKNotebookText",
    );
    assert_eq!(
        c.snapshot()
            .expect("first page")
            .ui
            .text
            .and_then(|t| t.asm_text),
        Some(expected[0].clone())
    );
    press(c, GameButton::Down);
    at(c, "MnMankato", (26, 26));
    assert!(!event(c, NOTE));
    press(c, GameButton::A);
    assert!(
        !event(c, NOTE),
        "one acknowledgment cannot finish two pages"
    );
    assert_eq!(
        c.snapshot()
            .expect("second page")
            .ui
            .text
            .and_then(|t| t.asm_text),
        Some(expected[1].clone())
    );
    finish(c);
    assert!(event(c, NOTE));
    let after = c.snapshot().expect("recorded clue");
    assert_eq!(after.party, before.party);
    assert_eq!(after.bag, before.bag);
    let money = c.shell.shell.session().state().money;
    press(c, GameButton::Up);
    press(c, GameButton::A);
    assert!(
        c.snapshot()
            .expect("notebook repeat")
            .ui
            .text
            .is_some_and(|text| text.label == "MnMKNotebookAfterText")
    );
    finish(c);
    assert_eq!(c.snapshot().expect("repeat").bag, before.bag);
    assert_eq!(c.shell.shell.session().state().money, money);
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, false, false, false, false, false, false, false]
    );
}

#[test]
#[ignore = "requires prairie story via CRYSTAL_WINONA_TEST_PACK"]
fn prairie_story_local_care_gate_refuses_both_lanes_and_inbound_return_is_free() {
    for (y, route_y) in [(18, 14), (19, 15)] {
        let (_, _, mut c) = fixture("MnRochester", (4, y), false);
        for _ in 0..8 {
            if c.snapshot().expect("Care refusal").ui.text.is_some() {
                break;
            }
            press(&mut c, GameButton::Left);
            assert_eq!(
                c.snapshot().expect("locked departure").overworld.map_name,
                "MnRochester"
            );
        }
        assert!(c.snapshot().expect("Care refusal").ui.text.is_some());
        press(&mut c, GameButton::Left);
        at(&mut c, "MnRochester", (3, y));
        finish(&mut c);
        at(&mut c, "MnRochester", (4, y));
        assert!(!event(&c, NOTE));
        assert!(!c.shell.shell.session().state().badges.johto[0]);
        let (_, r, mut c) = fixture("MnR02C00R00", (59, route_y), false);
        travel(&mut c, GameButton::Right, "MnRochester", (0, y));
        travel(&mut c, GameButton::Right, "MnRochester", (4, y));
        indoor_walk(&mut c, &r, (15, 8));
        super::winona::enter_room(&mut c, GameButton::Up, "MnRochesterPokecenter1F");
        assert!(!c.shell.shell.session().state().badges.johto[0]);
        assert!(!event(&c, NOTE));
    }
}

#[test]
#[ignore = "requires prairie story via CRYSTAL_WINONA_TEST_PACK"]
fn prairie_story_local_notebook_denies_without_care_and_preserves_progress() {
    let (_, _, mut c) = fixture("MnMankato", (26, 26), false);
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    assert!(
        c.snapshot()
            .expect("notebook prerequisite")
            .ui
            .text
            .and_then(|t| t.asm_text)
            .is_some_and(|s| s.contains("VAREL"))
    );
    finish(&mut c);
    assert!(!event(&c, NOTE));
    assert!(!c.shell.shell.session().state().badges.johto[0]);
}

#[test]
#[ignore = "requires prairie story via CRYSTAL_WINONA_TEST_PACK"]
fn prairie_story_local_route_notebook_rooms_return_and_continue() {
    let (root, r, mut c) = fixture("MnRochester", (4, 18), true);
    let money = c.shell.shell.session().state().money;
    assert!(
        !event(&c, "EVENT_MN_GYM_1_DEFEATED"),
        "badge-only gate must not invent another prerequisite"
    );
    c = continued(c, &root, &r, "prairie-local-road-ready");
    travel(&mut c, GameButton::Left, "MnR02C00R00", (59, 14));
    road(&mut c, &r, (0, 30));
    travel(&mut c, GameButton::Left, "MnMankato", (47, 18));
    travel(&mut c, GameButton::Left, "MnMankato", (46, 18));
    assert!(!event(&c, NOTE));
    // Gym entry remains independent of the optional notebook.
    indoor_walk(&mut c, &r, (10, 12));
    travel(&mut c, GameButton::Up, "MnMankatoGym", (6, 17));
    indoor_walk(&mut c, &r, (6, 18));
    travel(&mut c, GameButton::Down, "MnMankato", (10, 12));
    indoor_walk(&mut c, &r, (26, 26));
    c = continued(c, &root, &r, "mankato-local-before-notebook");
    read_notebook(&mut c, &r);
    c = continued(c, &root, &r, "mankato-local-notebook");
    assert!(event(&c, NOTE));
    for (door, room, arrival, carpet) in [
        ((31, 14), "MnMankatoPokecenter1F", (10, 13), (10, 14)),
        ((37, 28), "MnMankatoMart", (6, 5), (6, 6)),
    ] {
        indoor_walk(&mut c, &r, door);
        travel(&mut c, GameButton::Up, room, arrival);
        indoor_walk(&mut c, &r, carpet);
        travel(&mut c, GameButton::Down, "MnMankato", door);
    }
    indoor_walk(&mut c, &r, (46, 18));
    travel(&mut c, GameButton::Right, "MnR02C00R00", (0, 30));
    road(&mut c, &r, (59, 14));
    travel(&mut c, GameButton::Right, "MnRochester", (0, 18));
    travel(&mut c, GameButton::Right, "MnRochester", (4, 18));
    assert!(event(&c, NOTE));
    assert_eq!(c.shell.shell.session().state().money, money);
    assert!(!event(&c, "EVENT_MN_GYM_2_DEFEATED"));
    let _ = continued(c, &root, &r, "mankato-local-return");
}

#[test]
#[ignore = "manual live-RNG New Game to Mankato audit; requires prairie story via CRYSTAL_WINONA_TEST_PACK"]
fn prairie_story_earned_new_game_care_r02_notebook_and_return() {
    let (root, r, mut c) = mankato_arrival();
    indoor_walk(&mut c, &r, (46, 18));
    travel(&mut c, GameButton::Right, "MnR02C00R00", (0, 30));
    road(&mut c, &r, (59, 14));
    travel(&mut c, GameButton::Right, "MnRochester", (0, 18));
    travel(&mut c, GameButton::Right, "MnRochester", (4, 18));
    assert!(event(&c, NOTE));
    let _ = continued(c, &root, &r, "prairie-earned-return");
}

pub(super) fn mankato_arrival() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, r, mut c) = if let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_CARE_SAVE") {
        // Resume an actual same-pack earned checkpoint; never synthesize the
        // party, location, badge, or story flags for the next chapter.
        let (root, runtime) = load();
        let mut controller = VisibleShellController::load_save(
            root.clone(),
            runtime.clone(),
            std::path::PathBuf::from(path),
            None,
        )
        .expect("actual earned Care Badge save");
        controller.set_runtime_journal_enabled(false);
        assert!(event(&controller, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"));
        assert!(event(&controller, "EVENT_MN_GYM_1_DEFEATED"));
        assert_eq!(
            controller.shell.shell.session().state().badges.johto,
            [true, false, false, false, false, false, false, false]
        );
        at(
            &mut controller,
            "MnRochester",
            super::rochester::gym_front(&runtime),
        );
        (root, runtime, controller)
    } else {
        super::rochester_earned::care_badge()
    };
    indoor_walk(&mut c, &r, (15, 8));
    super::winona::enter_room(&mut c, GameButton::Up, "MnRochesterPokecenter1F");
    super::rochester_earned::heal_party(&mut c, &r);
    super::rochester_earned::clinic_exit(&mut c, &r);
    super::earned_rod_visits::old_rod(&mut c, &r, &root);
    indoor_walk(&mut c, &r, (4, 18));
    travel(&mut c, GameButton::Left, "MnR02C00R00", (59, 14));
    let cinematic = r
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_R3_CONVOY_ACTIVE");
    if cinematic {
        super::winona::cinematic_read(&mut c, "MnN2SouthWitnessText", &[
            "Our pumps are gone", "ICE blocked the north road",
            "ROUTE 2 west to MANKATO", "TORVEN will meet you at the approach",
        ]);
        assert!(event(&c, "EVENT_MN_N2_ROUTE2_WITNESS"));
    }
    c = continued(c, &root, &r, "prairie-earned-road");
    road(&mut c, &r, (0, 30));
    travel(&mut c, GameButton::Left, "MnMankato", (47, 18));
    if cinematic {
        super::winona::cinematic_read(&mut c, "MnN2SouthMankatoWarningText", &[
            "TAMARACK asked me to check the fields", "ICE", "repair permit", "hauling our pumps away", "blocked the north road", "GYM"]);
        assert!(event(&c, "EVENT_MN_N2_R3_CONVOY_ACTIVE"));
        assert!(!event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
        indoor_walk(&mut c, &r, (24, 2));
        travel(&mut c, GameButton::Up, "MnMankato", (24, 1));
        super::northstar_ice_lair::page(&mut c, "MnN2SouthRoadBlockText");
        finish(&mut c);
        at(&mut c, "MnMankato", (24, 2));
        assert!(!event(&c, NOTE), "notebook is optional");
        c = continued(c, &root, &r, "mankato-earned-convoy-closed");
        return (root, r, c);
    }
    travel(&mut c, GameButton::Left, "MnMankato", (46, 18));
    read_notebook(&mut c, &r);
    c = continued(c, &root, &r, "mankato-earned-notebook");
    assert!(event(&c, NOTE));
    (root, r, c)
}

#[path = "mankato_notebook_review.rs"]
mod mankato_notebook_review;

// The gate accepts ordinary movement rather than a hidden note. Local
// fixtures deliberately declare earlier badge state, then do no flag writes
// while observing the road denial or legacy continuation.
#[test]
#[ignore = "requires final cinematic candidate via CRYSTAL_WINONA_TEST_PACK"]
fn cinematic_mankato_both_lanes_block_before_prairie_and_legacy_returns_are_safe() {
    for x in [24, 25] {
        let (_, r, mut c) = fixture("MnMankato", (x, 2), true);
        assert!(
            r.data()
                .story_event_script_constants
                .global
                .contains_key("EVENT_MN_N2_R3_CONVOY_ACTIVE")
        );
        super::super::arm_visible_current_scene_script(&mut c.shell, "cinematic_test_arrival")
            .expect("map entry");
        finish(&mut c);
        assert!(event(&c, "EVENT_MN_N2_R3_CONVOY_ACTIVE"));
        assert!(!event(&c, NOTE));
        travel(&mut c, GameButton::Up, "MnMankato", (x, 1));
        super::northstar_ice_lair::page(&mut c, "MnN2SouthRoadBlockText");
        finish(&mut c);
        at(&mut c, "MnMankato", (x, 2));
        assert!(!event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
        assert!(!event(&c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"));
    }
    let (_, r, mut c) = fixture("MnMankato", (24, 2), true);
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto[1] = true;
    state
        .flags
        .set_engine_flag("ENGINE_HIVEBADGE", true)
        .expect("old Prairie checkpoint");
    mark_runtime_snapshot_dirty(&mut c.shell);
    super::super::arm_visible_current_scene_script(&mut c.shell, "cinematic_legacy_arrival")
        .expect("legacy entry");
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
    let before = c.snapshot().expect("before crossing").bag;
    travel(&mut c, GameButton::Up, "MnR03C00R01", (18, 15));
    assert_eq!(c.snapshot().expect("northbound").bag, before);
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"));
    travel(&mut c, GameButton::Down, "MnMankato", (24, 0));
    finish(&mut c);
    travel(&mut c, GameButton::Down, "MnMankato", (24, 2));
    assert_eq!(c.snapshot().expect("southbound").bag, before);
    assert!(!event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
}

#[test]
#[ignore = "requires a cinematic pack via CRYSTAL_WINONA_TEST_PACK"]
fn mankato_road_saves_resume_before_and_after_collection() -> anyhow::Result<()> {
    use crystal_core::save;
    use crystal_core::state::{ScriptEndState, ScriptTextWait};

    use super::authored_route_fixture::{cleanup_reached_save, reached_save_path};

    const RECEIPT: &str = "EVENT_MN_PRAIRIE_ROAD_POTION";
    let (root, r, c) = fixture("MnMankato", (25, 1), true);
    let potion = &r.data().items["SUPER_POTION"];
    for collected in [false, true] {
        let mut old = c.shell.shell.session().state().clone();
        old.badges.johto[1] = true;
        old.flags.set_engine_flag("ENGINE_HIVEBADGE", true)?;
        if collected {
            old.flags.set_event_flag(RECEIPT, true)?;
            assert!(old.bag.add_item(potion, 1).expect("collected item"));
            old.script_runtime.script_ended = Some(ScriptEndState {
                source_script: "MnN2SouthPrairieGiftOriginal".into(),
                command_index: 11,
                callback: false,
                just_battled_guard: false,
            });
        } else {
            old.script_runtime.text_window_open = true;
            old.script_runtime.active_text_label = Some("MnPrairieRoadNote".into());
            old.script_runtime.pending_text_wait = Some(ScriptTextWait {
                source_script: "MnN2SouthPrairieGiftOriginal".into(),
                command_index: 6,
                command: "waitbutton".into(),
            });
        }
        let quantity = old.bag.quantity(potion);
        let path = reached_save_path(&format!(
            "mankato-road-{}-{collected}.crystalsave",
            std::process::id()
        ));
        save::write_save_game_for_modpack(&path, old, r.modpack(), &r.pack_identity().content_hash)?;
        let loaded = VisibleShellController::load_save(root.clone(), r.clone(), path.clone(), None);
        cleanup_reached_save(&path);
        let mut resumed = loaded?;
        assert!(!resumed.snapshot()?.ui.text_window_open);
        travel(&mut resumed, GameButton::Down, "MnMankato", (25, 2));
        travel(&mut resumed, GameButton::Up, "MnMankato", (25, 1));
        assert!(!resumed.snapshot()?.ui.text_window_open);
        resumed = continued(resumed, &root, &r, "mankato-road-return");
        assert_eq!(event(&resumed, RECEIPT), collected);
        assert_eq!(resumed.shell.shell.session().state().bag.quantity(potion), quantity);
    }
    Ok(())
}

// The local fixture declares two earlier badges and a previously heard convoy.
// The first fight has only a one-HP weak partner available. Blackout actually
// heals the carried reserve and returns the player to the Mankato Center. The
// second fight must be entered by walking the road again; no state is edited
// after setup and no story result is injected.
#[test]
#[ignore = "requires final cinematic candidate via CRYSTAL_WINONA_TEST_PACK"]
fn cinematic_tail_loss_blackout_reentry_actual_win() {
    let (_, r, mut c) = fixture("MnR03C00R01", (18, 15), true);
    let mut weak = r
        .data()
        .create_pokemon("NIBBIN", 3, crystal_core::models::Dv::default())
        .expect("weak fixture partner");
    weak.hp = 1;
    let mut reserve = r
        .data()
        .create_pokemon("RIMEPELT", 22, crystal_core::models::Dv::default())
        .expect("fainted reserve");
    reserve.hp = 0;
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto[1] = true;
    state
        .flags
        .set_engine_flag("ENGINE_HIVEBADGE", true)
        .expect("earlier Prairie");
    for flag in ["EVENT_MN_N2_R3_CONVOY_ACTIVE", "EVENT_MN_N2_CONVOY_LEFT"] {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("fixture earlier convoy");
    }
    state.last_spawn_map_constant = Some("MN_MANKATO_POKECENTER_1F".into());
    assert!(state.storage.party.add_pokemon(weak));
    assert!(state.storage.party.add_pokemon(reserve));
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(64).expect("initial scene presentation");
    if c.snapshot().expect("tail initial").ui.text.is_none() && !c.has_pending_script_work() {
        travel(&mut c, GameButton::Up, "MnR03C00R01", (18, 14));
    }
    super::northstar_ice_lair::page(&mut c, "MnN2SouthTailChallengeText");
    assert!(!super::rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_N2_CONVOY_TAIL",
        "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"
    ));
    assert!(!event(&c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"));
    assert!(event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
    assert_eq!(
        c.snapshot().expect("blackout").overworld.map_name,
        "MnMankatoPokecenter1F"
    );
    assert!(
        c.snapshot()
            .expect("Center restored reserve")
            .party
            .slots
            .iter()
            .all(|p| p.pokemon.hp > 0)
    );
    super::minnesota_gyms::northstar_arc_campaign::switch_lead(&mut c, 1);
    let (outside, inside) =
        super::native_city_ports::city_port(&r, "MnMankato", "MnMankatoPokecenter1F");
    indoor_walk(&mut c, &r, inside);
    travel(&mut c, GameButton::Down, "MnMankato", outside);
    finish(&mut c);
    indoor_walk(&mut c, &r, (24, 2));
    travel(&mut c, GameButton::Up, "MnR03C00R01", (18, 15));
    // Entering the southern map normally triggers this fight. If this build
    // arms coord events only on stepping, advance onto the visible approach.
    if c.snapshot().expect("tail approach").ui.text.is_none() && !c.has_pending_script_work() {
        travel(&mut c, GameButton::Up, "MnR03C00R01", (18, 14));
    }
    super::northstar_ice_lair::page(&mut c, "MnN2SouthTailChallengeText");
    assert!(super::rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_N2_CONVOY_TAIL",
        "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"
    ));
    assert!(event(&c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"));
}

// A disposable earlier-release checkpoint fixture declares only the actually
// retained first two badges. No new convoy, Jo, rescue or reunion receipts
// are installed; all subsequent progress uses actual Continue and movement.
#[test]
#[ignore = "requires cinematic candidate via CRYSTAL_WINONA_TEST_PACK"]
fn cinematic_legacy_prairie_jo_on_city_continue_and_native_reentry() {
    const JO: &str = "EVENT_MN_N2_JO_MET";
    const SEARCH: &str = "EVENT_MN_N2_JO_SEARCH_STARTED";
    const CONVOY: [&str; 3] = [
        "EVENT_MN_N2_R3_CONVOY_ACTIVE",
        "EVENT_MN_N2_CONVOY_LEFT",
        "EVENT_MN_N2_CONVOY_TAIL_DEFEATED",
    ];
    for in_city in [false, true] {
        let (root, r, mut c) = if in_city {
            fixture("MnMinneapolis", (41, 63), true)
        } else {
            fixture("MnR03C00R00", (20, 0), true)
        };
        // Explicit local fixture equivalent to an older completed Prairie gym.
        let state = c.shell.shell.session_mut().state_mut();
        state.badges.johto[1] = true;
        state
            .flags
            .set_engine_flag("ENGINE_HIVEBADGE", true)
            .expect("old engine badge");
        state
            .flags
            .set_event_flag("EVENT_MN_GYM_2_DEFEATED", true)
            .expect("old gym result");
        mark_runtime_snapshot_dirty(&mut c.shell);
        for flag in CONVOY.into_iter().chain([
            JO,
            SEARCH,
            "EVENT_MN_ICE_CAPTIVE_RESCUED",
            "EVENT_MN_REED_JOINED_ICE",
        ]) {
            assert!(!event(&c, flag), "legacy fixture must not contain {flag}");
        }
        if in_city {
            // Initial fixture map load happened before its declared earlier
            // badge was installed. The saved checkpoint represents a fully
            // idle legacy player, not a callback in mid-execution.
            finish(&mut c);
            assert!(!c.has_pending_script_work());
            c = continued(c, &root, &r, "legacy-prairie-city-before-jo");
        } else {
            let road = &r.data().maps["MnR03C00R00"];
            let link = road
                .attributes
                .connections
                .iter()
                .find(|link| link.direction == "north" && link.target_map == "MnMinneapolis")
                .expect("native city seam");
            let arrival = (
                i16::try_from(20 - link.offset * 2).expect("city landing x"),
                i16::try_from(r.data().maps["MnMinneapolis"].attributes.height * 2 - 1)
                    .expect("city landing y"),
            );
            travel(&mut c, GameButton::Up, "MnMinneapolis", arrival);
        }
        super::northstar_ice_lair::page(&mut c, "MnN2SouthJoStreetText");
        assert!(!event(&c, JO));
        super::winona::cinematic_read(
            &mut c,
            "MnN2SouthJoStreetText",
            &["ELLIS", "Rail Dispatch", "home"],
        );
        assert!(event(&c, JO));
        for flag in CONVOY {
            assert!(!event(&c, flag));
        }
        assert!(!event(&c, SEARCH));
        c = continued(c, &root, &r, "legacy-prairie-city-jo-met");
        assert!(event(&c, JO));
        assert!(
            c.snapshot().expect("heard Jo Continue").ui.text.is_none(),
            "heard lead cannot replay on Continue"
        );
        for flag in CONVOY {
            assert!(!event(&c, flag));
        }
        assert!(!event(&c, "EVENT_MN_ICE_CAPTIVE_RESCUED"));
    }
    // Earlier completion must not force a second search or rewrite the rescue.
    for old_result in ["EVENT_MN_REED_JOINED_ICE", "EVENT_MN_ICE_CAPTIVE_RESCUED"] {
        let (root, r, mut c) = fixture("MnMinneapolis", (41, 63), true);
        let state = c.shell.shell.session_mut().state_mut();
        state.badges.johto[1] = true;
        state
            .flags
            .set_engine_flag("ENGINE_HIVEBADGE", true)
            .expect("old engine badge");
        state
            .flags
            .set_event_flag(old_result, true)
            .expect("declared older result");
        mark_runtime_snapshot_dirty(&mut c.shell);
        c = continued(c, &root, &r, "legacy-prairie-prior-rescue-state");
        assert!(event(&c, old_result));
        assert!(c.snapshot().expect("legacy bypass").ui.text.is_none());
        assert!(!event(&c, JO));
        assert!(!event(&c, SEARCH));
        for flag in CONVOY {
            assert!(!event(&c, flag));
        }
    }
}

/// Capture the authoritative controller at each actual dialogue page. The
/// matching save contains the live staged actors, cursor, native text modal,
/// player tile, and clock. A later GPU renderer must load this same save and
/// exact pack, never substitute a fresh map-location fixture.
fn story_proof_read(
    mut c: VisibleShellController,
    label: &str,
    stem: &str,
    expected: &[&str],
    watched: &[&str],
    finish_after: bool,
) -> anyhow::Result<VisibleShellController> {
    use anyhow::{Context, ensure};
    let Some(dir) = std::env::var_os("NORTHSTAR_STORY_PROOF_DIR").map(std::path::PathBuf::from)
    else {
        if finish_after {
            super::winona::cinematic_read(&mut c, label, expected);
        }
        return Ok(c);
    };
    std::fs::create_dir_all(&dir)?;
    super::northstar_ice_lair::page(&mut c, label);
    let mut seen = Vec::<String>::new();
    for _ in 0..128 {
        // Wait for *this actual native page* to finish printing without input.
        c.wait_frames(90)?;
        let snap = c.snapshot()?;
        let Some(text) = snap.ui.text.as_ref() else {
            break;
        };
        if text.label != label {
            break;
        }
        let Some(page) = text.asm_text.clone() else {
            press(&mut c, GameButton::A);
            continue;
        };
        if seen.last() != Some(&page) {
            let name = format!("{stem}-p{:02}", seen.len() + 1);
            let save = dir.join(format!("{name}.crystalsave"));
            let png = dir.join(format!("{name}.png"));
            let receipt = dir.join(format!("{name}.json"));
            ensure!(
                !save.exists() && !png.exists() && !receipt.exists(),
                "use a fresh proof directory: {name}"
            );
            let world = c.shell.shell.session().overworld();
            let actors = watched.iter().map(|id| {
                let object = world.objects.iter().find(|o| o.object_identifier.as_deref() == Some(*id))
                    .with_context(|| format!("missing proof actor {id}"))?;
                let tile = world.object_runtime_tile_by_id(id)?;
                Ok(serde_json::json!({"id":id,"visible":world.is_object_visible(object),"tile":[tile.x,tile.y]}))
            }).collect::<anyhow::Result<Vec<_>>>()?;
            let details = serde_json::json!({
                "native_label": label, "native_text": page,
                "map":snap.overworld.map_name,
                "player_tile":[snap.overworld.tile.x,snap.overworld.tile.y],
                "actors":actors, "save":format!("{name}.crystalsave"),"png":format!("{name}.png"),
            });
            c.save(&save)?;
            c = super::minneapolis::capture(c, "NORTHSTAR_STORY_PROOF_DIR", &name)?;
            ensure!(
                std::fs::metadata(&png)?.len() > 0,
                "native framebuffer did not produce {png:?}"
            );
            std::fs::write(receipt, serde_json::to_vec_pretty(&details)?)?;
            eprintln!("NATIVE STORY PROOF {name}: {}", page.replace('\n', " | "));
            seen.push(page);
        }
        // The same production input gate used by the regular cold-read test:
        // direction cannot bypass the page; only the A-button can advance.
        let at = snap.overworld.tile;
        press(&mut c, GameButton::Down);
        assert_eq!(c.snapshot()?.overworld.tile, at);
        press(&mut c, GameButton::A);
    }
    let actual = seen
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    ensure!(!seen.is_empty(), "no native pages captured for {label}");
    for word in expected {
        ensure!(
            actual.contains(word),
            "{label} didn't say {word:?}: {actual}"
        );
    }
    if finish_after {
        finish(&mut c);
    }
    Ok(c)
}

/// Local post-Prairie fixture: exercise the actual gym return, not a replay of
/// the campaign, and inspect the dialogue before its receipt is committed.
#[test]
#[ignore = "requires external native Minnesota pack"]
fn cinematic_convoy_gym_exit_permit_and_dispatch_witness() -> anyhow::Result<()> {
    let (_, runtime) = load();
    let (outside, inside) =
        super::native_city_ports::city_port(&runtime, "MnMankato", "MnMankatoGym");
    let (root, r, mut c) = fixture("MnMankatoGym", inside, true);
    c.shell
        .shell
        .award_badge(super::super::RuntimeBadgeRegion::Johto, 1)?;
    let state = c.shell.shell.session_mut().state_mut();
    for flag in ["EVENT_MN_GYM_2_DEFEATED", "EVENT_MN_N2_R3_CONVOY_ACTIVE"] {
        state.flags.set_event_flag(flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    super::northstar_earned_gyms::leave(&mut c, &r, 2, "MnMankato", outside);
    super::northstar_ice_lair::page(&mut c, "MnN2SouthConvoyDepartureText");
    let world = c.shell.shell.session().overworld();
    for (id, x, y) in [
        ("MnN2SouthTorvenStreet", 9, 12),
        ("MnN2SouthConvoyCaptain", 13, 12),
        ("MnN2SouthConvoyCrew", 11, 12),
    ] {
        let actor = world
            .objects
            .iter()
            .find(|o| o.object_identifier.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("missing staged convoy actor {id}"));
        assert!(world.is_object_visible(actor), "{id}");
        assert_eq!(
            world.object_runtime_tile_by_id(id)?,
            crystal_core::world::map::TilePosition::new(x, y),
            "{id} must be in the visible LCD field above the dialogue"
        );
    }
    // Actual visible actor records must select two distinct regional ICE
    // appearances, not the identical black stock Rocket pose. Exercise the
    // same art upload path used by the native LCD and Guide export.
    let snapshot = c.shell.shell.presentation_snapshot()?;
    let mut cache = super::super::RenderedTilesetArt::default();
    let mut images = bevy::prelude::Assets::default();
    for (id, expected) in [
        ("MnN2SouthConvoyCaptain", "mn_portrait_ice_operative"),
        ("MnN2SouthConvoyCrew", "mn_portrait_ice_agent"),
    ] {
        let actor = world.objects.iter().find(|o| o.script == id).unwrap();
        let bitmap = super::super::resolve_visible_object_sprite_asset_id(
            &c.shell.asset_root,
            &actor.sprite,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        let field = super::super::northstar_models::field(
            &r,
            "MnMankato",
            actor,
            &actor.sprite,
            &bitmap,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        assert_eq!(field.model, expected);
        let look = super::super::northstar_field::Look::for_actor(
            field.design,
            actor,
            "MnMankato",
            &snapshot.trainer,
        );
        assert!(
            matches!(look, Some(super::super::northstar_field::Look::Person { design, .. }) if design.source == expected)
        );
        let palette = super::super::resolve_visible_object_palette(
            &actor.sprite,
            actor.pal,
            &snapshot.presentation.sprite_palette_defaults,
        );
        let art = super::super::northstar_field::art(
            &mut cache,
            &c.shell.asset_root,
            &bitmap,
            look,
            palette,
            "day",
            &mut images,
        )
        .expect("native convoy regional art");
        assert!(art.strides.is_some(), "stock silhouette fallback for {id}");
        assert!(actor.sprite.starts_with("SPRITE_MN_ICE_"), "{id} still publishes a stock faction placeholder");
        let design = crystal_render_api::northstar_cast::find(expected).unwrap();
        let sheet = design.walking_sheet(None);
        let pixels = images.get(&art.views.down.standing.handle)
            .and_then(|image| image.data.as_deref()).expect("actual uploaded Team ICE field frame");
        assert_eq!(pixels, sheet[0].as_slice(), "{id}: field renderer fell back to a legacy bitmap");
        let step = images.get(&art.strides.unwrap().down).and_then(|image| image.data.as_deref()).unwrap();
        assert_eq!(step, design.alternate_strides(None)[0].as_slice(), "{id}: missing second contact pose");
    }
    assert!(!event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
    c = story_proof_read(
        c,
        "MnN2SouthConvoyDepartureText",
        "03-mankato-convoy",
        &[
            "VOSS",
            "freight clerk",
            "permit",
            "MINNEAPOLIS",
            "Route 3",
            "Rail Dispatch",
        ],
        &[
            "MnN2SouthTorvenStreet",
            "MnN2SouthConvoyCaptain",
            "MnN2SouthConvoyCrew",
        ],
        true,
    )?;
    assert!(event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
    assert!(!event(&c, NOTE), "the notebook is not made mandatory");
    let c = continued(c, &root, &r, "permit-convoy-gym-return");
    assert!(event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
    let world = c.shell.shell.session().overworld();
    let torven = world
        .objects
        .iter()
        .find(|o| o.object_identifier.as_deref() == Some("MnN2SouthTorvenStreet"))
        .expect("staged gym leader");
    assert!(
        !world.is_object_visible(torven),
        "cinematic copy does not remain on sidewalk"
    );
    Ok(())
}

/// Two independent local fixtures: the professor meets a distressed aide and
/// Jo fetches the evidence from her bookshelf. Native actor positions, scene
/// receipts and Continue prove these are acted events, not just dialogue rows.
#[test]
#[ignore = "requires external native Minnesota pack"]
fn cinematic_early_native_reading_and_freight_papers_are_acted() -> anyhow::Result<()> {
    use crystal_core::world::map::TilePosition;
    fn assert_actor(c: &VisibleShellController, id: &str, x: i16, y: i16) -> anyhow::Result<()> {
        let world = c.shell.shell.session().overworld();
        let object = world
            .objects
            .iter()
            .find(|o| o.object_identifier.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("missing actor {id}"));
        assert!(world.is_object_visible(object), "visible staged {id}");
        assert_eq!(
            world.object_runtime_tile_by_id(id)?,
            TilePosition::new(x, y),
            "{id}"
        );
        Ok(())
    }
    let (root, r, mut c) = fixture("MnWinona", (18, 20), false);
    let state = c.shell.shell.session_mut().state_mut();
    for flag in [
        "EVENT_MN_HOME_INTRO",
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_R01_PARCEL_RECEIVED",
        "EVENT_MN_WINONA_BALLS_RECEIVED",
        "EVENT_MN_REED_FIRST_MET",
        "EVENT_MN_REED_WINONA_DEFEATED",
        "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
        "EVENT_MN_N2_IVY_REPORT_SENT",
    ] {
        state.flags.set_event_flag(flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    // The debrief is in Winona, not Rochester: every named next action
    // must match the real westbound first route and distinct second route.
    let maps=&r.data().maps;
    let west=|map:&str,target:&str|maps[map].attributes.connections.iter().any(|e|e.direction=="west"&&e.target_map==target);
    assert!(west("MnWinona","MnR01C00R00")&&west("MnR01C00R00","MnRochester"));
    assert!(west("MnRochester","MnR02C00R00")&&west("MnR02C00R00","MnMankato"));
    assert!(maps["MnR01C00R00"].events.warps.iter().any(|w|(w.x,w.y)==(49,15)
        && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m=="MnR01Farmhouse")));
    assert!(maps["MnR01Farmhouse"].objects.iter().any(|o|o.object_identifier.as_deref()==Some("MN_FRIEND_NELSON")&&(o.x,o.y)==(8,4)));
    assert!(maps["MnR01C00R00"].objects.iter().any(|o|o.object_identifier.as_deref()==Some("MN_FRIEND_BLUFF")&&(o.x,o.y)==(29,13)));
    // Real current native south carpet landing (4,11); the cinematic
    // also accepts (4,10) for older rooms, but the fixture must not guess.
    travel(&mut c, GameButton::Up, "MnWinonaFieldStation", (4, 11));
    super::northstar_ice_lair::page(&mut c, "MnN2SouthAideReadingText");
    assert_actor(&c, "MN_W_AIDE", 3, 9)?;
    assert_actor(&c, "MN_W_TAMARACK", 5, 8)?;
    assert!(!event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
    c = story_proof_read(
        c,
        "MnN2SouthAideReadingText",
        "01-winona-reading",
        &["river gauge", "same drop"],
        &["MN_W_AIDE", "MN_W_TAMARACK"],
        false,
    )?;
    c = story_proof_read(
        c,
        "MnN2SouthDebriefText",
        "02-winona-debrief",
        &["IVY's report", "Both rivers fell at dawn", "TORVEN", "pumps in MANKATO",
            "BLUE BELL", "AUTO", "ROCHESTER", "VAREL", "CARE BADGE"],
        &["MN_W_AIDE", "MN_W_TAMARACK"],
        true,
    )?;
    assert!(event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
    assert!(c.shell.shell.session().state().bag.key_items.get("IVY_REPORT").is_none());
    assert_actor(&c, "MN_W_AIDE", 2, 9)?;
    assert_actor(&c, "MN_W_TAMARACK", 5, 2)?;
    let c = continued(c, &root, &r, "acted-reading-return");
    assert!(event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
    assert_actor(&c, "MN_W_TAMARACK", 5, 2)?;

    let (home, _) =
        super::native_city_ports::city_port(&r, "MnMinneapolis", "MnMinneapolisDispatcherHouse");
    let (root, r, mut c) = fixture("MnMinneapolis", home, true);
    c.shell
        .shell
        .award_badge(super::super::RuntimeBadgeRegion::Johto, 1)?;
    let state = c.shell.shell.session_mut().state_mut();
    for flag in [
        "EVENT_MN_GYM_2_DEFEATED",
        "EVENT_MN_N2_R3_CONVOY_ACTIVE",
        "EVENT_MN_N2_CONVOY_LEFT",
        "EVENT_MN_N2_CONVOY_TAIL_DEFEATED",
        "EVENT_MN_N2_JO_MET",
    ] {
        state.flags.set_event_flag(flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    super::winona::enter_room(&mut c, GameButton::Up, "MnMinneapolisDispatcherHouse");
    super::northstar_ice_lair::page(&mut c, "MnN2SouthJoFetchText");
    assert_actor(&c, "MN_MP_DISPATCHER_PARTNER", 6, 5)?;
    // Actual street copy and home resident must resolve to the same named
    // auburn-haired woman, including the rendered native walking poses.
    let snapshot = c.shell.shell.presentation_snapshot()?;
    let mut cache = super::super::RenderedTilesetArt::default();
    let mut images = bevy::prelude::Assets::default();
    for (map, id) in [
        ("MnMinneapolis", "MnN2SouthJoStreet"),
        ("MnMinneapolisDispatcherHouse", "MN_MP_DISPATCHER_PARTNER"),
    ] {
        let actor = r.data().maps[map]
            .objects
            .iter()
            .find(|o| o.script == id)
            .expect("actual Jo actor");
        let bitmap = super::super::resolve_visible_object_sprite_asset_id(
            &c.shell.asset_root,
            &actor.sprite,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        let field = super::super::northstar_models::field(
            &r,
            map,
            actor,
            &actor.sprite,
            &bitmap,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        assert_eq!(field.model, "mn_story_jo");
        let look = super::super::northstar_field::Look::for_actor(
            field.design,
            actor,
            map,
            &snapshot.trainer,
        );
        let Some(super::super::northstar_field::Look::Person { design, .. }) = look else {
            panic!("Jo lost her native authored field look at {map}");
        };
        assert_eq!(design.source, "mn_story_jo");
        assert_eq!(design.hair_color, 0x673735);
        assert!(design.hair == crystal_render_api::northstar_cast::Hair::Wave);
        assert!(design.mark == crystal_render_api::northstar_cast::Mark::Spectacles);
        let palette = super::super::resolve_visible_object_palette(
            &actor.sprite,
            actor.pal,
            &snapshot.presentation.sprite_palette_defaults,
        );
        let art = super::super::northstar_field::art(
            &mut cache,
            &c.shell.asset_root,
            &bitmap,
            look,
            palette,
            "day",
            &mut images,
        )
        .expect("native Jo character art");
        assert!(art.strides.is_some(), "generic teacher fallback at {map}");
        #[cfg(feature = "voxel-view")]
        assert_eq!(
            crystal_voxel_view::authored_actor_source(&field.model),
            Some("mn_story_jo")
        );
    }
    assert!(!event(&c, "EVENT_MN_N2_JO_SEARCH_STARTED"));
    c = story_proof_read(
        c,
        "MnN2SouthJoFetchText",
        "04-minneapolis-papers",
        &["shipping orders", "same car number", "ELLIS's signature", "destination is different on each"],
        &["MN_MP_DISPATCHER_PARTNER"],
        false,
    )?;
    c = story_proof_read(
        c,
        "MnN2SouthJoPromiseText",
        "05-minneapolis-ellis",
        &["same car number", "different destinations", "RAIL DISPATCH", "ELLIS", "GYM"],
        &["MN_MP_DISPATCHER_PARTNER"],
        true,
    )?;
    assert!(event(&c, "EVENT_MN_N2_JO_SEARCH_STARTED"));
    assert_actor(&c, "MN_MP_DISPATCHER_PARTNER", 6, 3)?;
    let c = continued(c, &root, &r, "acted-jo-returns-home");
    assert!(event(&c, "EVENT_MN_N2_JO_SEARCH_STARTED"));
    assert!(!event(&c, "EVENT_MN_ICE_CAPTIVE_RESCUED"));
    assert_actor(&c, "MN_MP_DISPATCHER_PARTNER", 6, 3)?;
    Ok(())
}

// Publish the *actual open witness page* through the optional 3D actor
// extractor: the world tile and pose must still be the native 2D object,
// not a view-specific prop or merely a source art lookup.
#[cfg(feature = "voxel-view")]
pub(super) fn named_witness_world_parity(c: VisibleShellController, expected: &[(&str,&str,(i16,i16))]) -> anyhow::Result<VisibleShellController> {
    use bevy::prelude::{Transform, Vec2};
    use crystal_render_api::{VisualActorId, VisualPokemonDimensions, VisualSurfRider, VisualWorldFrame};
    use super::super::{BevyRuntimeShell, VisibleObjectSprite, install_world_actor_publication, visual_facing};
    let mut app=super::menu_render_test_app(c.shell);
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<VisualPokemonDimensions>()
        .init_resource::<VisualSurfRider>()
        .init_resource::<crystal_voxel_view::VoxelViewSettings>();
    app.world_mut().resource_mut::<crystal_voxel_view::VoxelViewSettings>().enabled=true;
    install_world_actor_publication(&mut app);
    for _ in 0..3 {app.update();}
    for &(id,role,tile) in expected {
        let (index, source, facing, classic_center) = {
            let world=app.world_mut();
            let (actor,transform)=world.query::<(&VisibleObjectSprite,&Transform)>()
                .iter(world).find(|(actor,_)|actor.object_identifier.as_deref()==Some(id))
                .expect("actual visible native actor, not a generic model");
            (actor.object_index,actor.source_id.clone(),actor.world_facing,transform.translation.truncate())
        };
        let frame=app.world().resource::<VisualWorldFrame>();
        assert!(frame.active && frame.validate().is_ok());
        let actor=frame.actors.iter().find(|a|a.id==VisualActorId::Object(index as u32)).expect("3D same native object slot");
        assert_eq!(actor.source_id,source);assert_eq!(source.as_ref(),role);
        assert_eq!(actor.facing,Some(visual_facing(facing)));
        assert_eq!(classic_center,actor.center-frame.view_center);
        assert_eq!(crystal_voxel_view::authored_actor_source(source.as_ref()),Some(role));
        let foot=crystal_voxel_view::actor_foot(actor)+Vec2::Y*frame.tile_size.y;
        let cell=crystal_voxel_view::tile_at_visual_point(frame,foot+Vec2::Y*0.01).expect("actor actual world tile");
        let local=frame.grid_origin+cell.as_ivec2();
        assert_eq!((local.x.div_euclid(2),local.y.div_euclid(2)),(i32::from(tile.0),i32::from(tile.1)));
    }
    let shell=app.world_mut().remove_resource::<BevyRuntimeShell>().expect("retain native open dialogue");
    assert!(shell.last_error.is_none());
    Ok(VisibleShellController{shell})
}

#[test]
#[ignore = "local modern post-convoy Minneapolis approach, 2D/3D witness and Continue only"]
fn cinematic_jo_actual_city_seam_approach_once_and_world_pose() -> anyhow::Result<()> {
    use crystal_core::world::map::Direction;
    const JO:&str="EVENT_MN_N2_JO_MET";
    const SEARCH:&str="EVENT_MN_N2_JO_SEARCH_STARTED";
    const ACTOR:&str="MnN2SouthJoStreet";
    for (route,start,key,landing,stage,facing,stem) in [
        ("MnR03C00R00",(20,0),GameButton::Up,(40,63),(41,61),Direction::Down,"06-jo-south-west"),
        ("MnR03C00R00",(21,0),GameButton::Up,(41,63),(41,61),Direction::Down,"07-jo-south-east"),
        ("MnR05C00R02",(22,15),GameButton::Down,(40,0),(41,2),Direction::Up,"08-jo-north-west"),
        ("MnR05C00R02",(23,15),GameButton::Down,(41,0),(41,2),Direction::Up,"09-jo-north-east"),
        ("MnR04C00R00",(0,18),GameButton::Left,(79,36),(77,37),Direction::Right,"10-jo-east-north"),
        ("MnR04C00R00",(0,19),GameButton::Left,(79,37),(77,37),Direction::Right,"11-jo-east-south"),
    ] {
        let (root,r,mut c)=fixture(route,start,true);
        c.shell.shell.award_badge(super::super::RuntimeBadgeRegion::Johto,1)?;
        let state=c.shell.shell.session_mut().state_mut();
        for flag in ["EVENT_MN_GYM_2_DEFEATED","EVENT_MN_N2_R3_CONVOY_ACTIVE","EVENT_MN_N2_CONVOY_LEFT","EVENT_MN_N2_CONVOY_TAIL_DEFEATED"] {state.flags.set_event_flag(flag,true)?;}
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c,key,"MnMinneapolis",landing);
        super::northstar_ice_lair::page(&mut c,"MnN2SouthJoStreetText");
        let before=c.snapshot()?;let tile=before.visible_object_runtime_tiles[ACTOR];
        assert_eq!((tile.x,tile.y),stage,"{stem}: exact staged witness tile");
        assert_eq!(before.visible_object_facings[ACTOR],facing,"{stem}: approaches/faces player");
        assert!((tile.x-before.overworld.tile.x).abs()<=3 && (tile.y-before.overworld.tile.y).abs()<=3);
        assert!(!event(&c,JO)&&!event(&c,SEARCH));
        #[cfg(feature="voxel-view")]
        { c=named_witness_world_parity(c,&[(ACTOR,"mn_story_jo",stage)])?; }
        assert!(!event(&c,JO),"view publication cannot consume the receipt");
        c=story_proof_read(c,"MnN2SouthJoStreetText",stem,&["ELLIS","never came home","Rail Dispatch","home","west bank"],&[ACTOR],true)?;
        assert!(event(&c,JO));assert!(!event(&c,SEARCH));
        c=continued(c,&root,&r,stem);
        assert!(event(&c,JO));assert!(!event(&c,SEARCH));
        assert!(c.snapshot()?.ui.text.is_none(),"witness cannot replay on Continue");
        assert!(!c.has_pending_script_work());
        assert!(!event(&c,"EVENT_MN_ICE_CAPTIVE_RESCUED"));
    }
    Ok(())
}

#[test]
#[ignore = "requires exact native revised pack; actual Winona west seam and clinic exit only"]
fn cinematic_winona_return_aide_is_local_from_road_and_clinic() -> anyhow::Result<()> {
    const ACTOR:&str="MnN2SouthWinonaAide";
    const IVY:&str="EVENT_MN_N2_IVY_REPORT_SENT";
    const DEBRIEF:&str="EVENT_MN_N2_TAMARACK_DEBRIEF";
    for (room,landing,stem) in [
        ("MnR01C00R00",(0,18),"15-winona-road-report"),
        ("MnWinonaPokecenter1F",(17,8),"16-winona-clinic-report"),
    ] {
        let (_,r)=load();
        let (start,button)=if room=="MnR01C00R00" {((63,24),GameButton::Right)} else {
            let warp=r.data().maps[room].events.warps.iter().find(|w|w.target_map_constant=="MN_WINONA")
                .expect("actual clinic exit mat");
            ((i16::try_from(warp.x)?,i16::try_from(warp.y)?-1),GameButton::Down)
        };
        let (root,r,mut c)=fixture(room,start,false);
        c.shell.shell.session_mut().state_mut().flags.set_event_flag(IVY,true)?;
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c,button,"MnWinona",landing);
        super::northstar_ice_lair::page(&mut c,"MnN2SouthWinonaAideText");
        let snap=c.snapshot()?;
        let aide=snap.visible_object_runtime_tiles[ACTOR];
        let (dx,dy)=(landing.0-aide.x,landing.1-aide.y);
        assert!((1..=3).contains(&(dx.abs()+dy.abs())),"{stem}: no remote aide");
        let facing=match (dx.signum(),dy.signum()) {
            (1,0)=>crystal_core::world::map::Direction::Right,
            (-1,0)=>crystal_core::world::map::Direction::Left,
            (0,1)=>crystal_core::world::map::Direction::Down,
            (0,-1)=>crystal_core::world::map::Direction::Up,
            _=>panic!("{stem}: actual guide stands on player-facing aisle"),
        };
        assert_eq!(snap.visible_object_facings.get(ACTOR),Some(&facing));
        assert!(!event(&c,DEBRIEF));
        c=story_proof_read(c,"MnN2SouthWinonaAideText",stem,&["TAMARACK","FIELD STATION","MART"],&[ACTOR],true)?;
        assert!(!event(&c,DEBRIEF));
        assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(ACTOR));
        c=continued(c,&root,&r,stem);
        assert!(!event(&c,DEBRIEF));
        assert!(c.snapshot()?.ui.text.is_none());
        // Actual debrief remains mandatory; a guidance cue is not its receipt.
        assert!(!c.shell.shell.session().state().badges.johto[0]);
    }
    Ok(())
}

#[test]
#[ignore = "local actual Center, Bridge Home and Cedar Home exits only"]
fn cinematic_jo_real_city_door_returns_never_speak_across_town() -> anyhow::Result<()> {
    const ACTOR:&str="MnN2SouthJoStreet";
    const JO:&str="EVENT_MN_N2_JO_MET";
    for (room,landing,stage,stem) in [
        ("MnMinneapolisPokecenter1F",(63,26),(62,27),"12-jo-center-return"),
        ("MnMinneapolisBridgeHome",(25,24),(26,24),"13-jo-bridge-home-return"),
        ("MnMinneapolisCedarHome",(63,52),(65,52),"14-jo-cedar-home-return"),
    ] {
        let (_,r)=load();
        let m=&r.data().maps[room];
        let warp=m.events.warps.iter().find(|w|w.target_map_constant=="MN_MINNEAPOLIS")
            .expect("actual city exit mat");
        let start=(i16::try_from(warp.x)?,i16::try_from(warp.y)?-1);
        let (root,r,mut c)=fixture(room,start,true);
        c.shell.shell.award_badge(super::super::RuntimeBadgeRegion::Johto,1)?;
        let state=c.shell.shell.session_mut().state_mut();
        for flag in ["EVENT_MN_GYM_2_DEFEATED","EVENT_MN_N2_R3_CONVOY_ACTIVE","EVENT_MN_N2_CONVOY_LEFT","EVENT_MN_N2_CONVOY_TAIL_DEFEATED"] {state.flags.set_event_flag(flag,true)?;}
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c,GameButton::Down,"MnMinneapolis",landing);
        super::northstar_ice_lair::page(&mut c,"MnN2SouthJoStreetText");
        let tile=c.snapshot()?.visible_object_runtime_tiles[ACTOR];
        assert_eq!((tile.x,tile.y),stage,"{stem}: exact local witness, not a remote Center copy");
        #[cfg(feature="voxel-view")]
        {c=named_witness_world_parity(c,&[(ACTOR,"mn_story_jo",stage)])?;}
        assert!(!event(&c,JO));
        c=story_proof_read(c,"MnN2SouthJoStreetText",stem,&["ELLIS","never came home","Rail Dispatch","home","west bank"],&[ACTOR],true)?;
        assert!(event(&c,JO));
        c=continued(c,&root,&r,stem);
        assert!(c.snapshot()?.ui.text.is_none());
    }
    Ok(())
}
