//! Player-input chapter checkpoints against the fully materialized release pack.
//! Chapter fixtures grant only previously earned prerequisites; they do not grant
//! any scene result. The production scene scheduler, dialogue and crossings do.
use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController, arm_visible_current_scene_script,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::northstar_ice_lair::{event, page, walk};
use super::winona::{continue_in_place, finish, load, travel};
use crystal_assets::AssetRoot;
use crystal_core::{input::GameButton::Up, models::Dv};
use crystal_runtime::CrystalRuntime;

fn fixture(
    map: &str,
    tile: (i16, i16),
    events: &[&str],
    badge: Option<(usize, &str)>,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, runtime) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        runtime.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: runtime.title_new_game_spawn_identifier().expect("HOME"),
            map_name: map.into(),
            tile_x: tile.0,
            tile_y: tile.1,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("northern chapter setup");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS"))
        .expect("fixture name");
    let state = c.shell.shell.session_mut().state_mut();
    for flag in events {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("earned prerequisite");
    }
    if let Some((index, flag)) = badge {
        state.badges.johto[index] = true;
        state
            .flags
            .set_engine_flag(flag, true)
            .expect("earned badge");
    }
    let p = runtime
        .data()
        .create_pokemon("KINDLIT", 45, Dv::default())
        .expect("partner");
    assert!(state.storage.party.add_pokemon(p));
    state.sync_party_from_storage();
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    (root, runtime, c)
}
fn arrival(c: &mut VisibleShellController) {
    arm_visible_current_scene_script(&mut c.shell, "northern_story_entry").expect("native arrival");
    c.wait_frames(512).expect("actor approaches");
}
const REQUEST: &str = "EVENT_MN_N2_ITASCA_REQUEST";
const WITNESS: &str = "EVENT_MN_N2_ITASCA_WITNESSED";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const METER: &str = "EVENT_MN_MINE_INSTRUMENT_RECOVERED";

#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK and isolated checkpoint folder"]
fn northern_itascawitness_both_gate_lanes_and_continue() {
    for tile in [(42, 24), (42, 25)] {
        let (root, runtime, mut c) = fixture(
            "MnLakeItasca",
            tile,
            &[REQUEST],
            Some((5, "ENGINE_MINERALBADGE")),
        );
        arrival(&mut c);
        page(&mut c, "MnN2NorthMnLakeItascaArrivalText");
        let snapshot = c.snapshot().expect("keeper scene");
        assert!(
            snapshot
                .visible_object_runtime_tiles
                .contains_key("MnN2NorthMnLakeItascaKeeper")
        );
        assert!(!event(&c, WITNESS));
        finish(&mut c);
        assert!(event(&c, WITNESS));
        assert!(event(&c, "EVENT_MN_HEADWATERS_READING"));
        assert!(!event(&c, REPORT));
        continue_in_place(&mut c, &root, &runtime, "itascawitness");
        arrival(&mut c);
        assert!(!c.snapshot().expect("repeat").ui.text_window_open);
    }
}
#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK"]
fn northern_grand_rapids_meter_is_read_on_real_depot_entry() {
    let (_, r, mut c) = fixture(
        "MnGrandRapids",
        (21, 24),
        &[METER, "EVENT_MN_DEPOT_FOREMAN_DEFEATED"],
        Some((6, "ENGINE_GLACIERBADGE")),
    );
    arrival(&mut c);
    page(&mut c, "MnN2NorthMnGrandRapidsArrivalText");
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_DEPOT_CLEARED"));
    walk(&mut c, &r, (21, 24));
    travel(&mut c, Up, "MnGrandRapidsSurveyDepot", (12, 17));
    page(&mut c, "MnN2NorthMnGrandRapidsSurveyDepotArrivalText");
    assert!(!event(&c, "EVENT_MN_DEPOT_CLEARED"));
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_DEPOT_CLEARED"));
    assert!(event(&c, "EVENT_MN_N2_DULUTH_WITNESS_CALL"));
}
#[test]
#[ignore = "requires revised CRYSTAL_WINONA_TEST_PACK"]
fn northern_early_itascavisits_do_not_claim_the_keeper_testimony() {
    let (_, _, mut c) = fixture("MnLakeItasca", (42, 24), &[], None);
    arrival(&mut c);
    assert!(!c.snapshot().expect("early visit").ui.text_window_open);
    assert!(!event(&c, WITNESS));
    assert!(!event(&c, REPORT));
}
