//! Real clue, branch walk and hidden item on the existing Pine Country pond.
//! Declared local prepared checkpoint only: no full campaign or battle skip
//! in production, no granting the hidden-item receipt before touching it.
use super::super::mark_runtime_snapshot_dirty;
use super::authored_route_fixture::{RouteGrid, RouteSpec, position};
use super::interior_life::fixture;
use super::northstar_ice_lair::event;
use super::winona::{cinematic_read, finish, load, press};
use anyhow::{Context, Result};
use crystal_assets::route6_pool_lure as q;
use crystal_core::input::GameButton::{A, Down, Right};
use crystal_core::models::Dv;
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use std::collections::BTreeMap;

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK; focused Needle Lake pond excursion"]
fn route6_pool_lure_native_warden_clue_and_grass_detour() -> Result<()> {
    const MAP: &str = "MnR06C00R01";
    let (root, r) = load();
    let data = r.data();
    let room = &data.maps[MAP];
    assert!(
        room.events
            .bg_events
            .iter()
            .any(|e| e.script == "MN_HIDDEN_R06"),
        "keep the original western spruce discovery"
    );
    assert_eq!(
        room.events
            .bg_events
            .iter()
            .filter(|e| e.script == q::CACHE && (e.x, e.y) == q::TARGET)
            .count(),
        1
    );
    assert_eq!(
        room.script_field_pickups
            .iter()
            .filter(|p| p.source_script == q::CACHE
                && p.item_id.as_deref() == Some("LURE_BALL")
                && p.event_flag.as_deref() == Some(q::RECEIPT)
                && p.quantity == 1)
            .count(),
        1
    );

    // Return visit after St Cloud's five badges and previously met route
    // trainers; a native active Repel keeps this small discovery test from
    // spending time in unrelated wild encounters. No reward flag is set.
    let mut c = fixture(&root, &r, MAP, (13, 22));
    let state = c.shell.shell.session_mut().state_mut();
    for (i, flag) in BADGE_ENGINE_FLAGS[..5].iter().enumerate() {
        state.badges.johto[i] = true;
        state.flags.set_engine_flag(flag, true)?;
    }
    for request in room.trainer_scripts.values() {
        state.flags.set_event_flag(&request.event_flag, true)?;
    }
    assert!(
        state
            .storage
            .party
            .add_pokemon(data.create_pokemon("VOYAGEAR", 50, Dv::default())?)
    );
    state.sync_party_from_storage();
    state.repel_steps_remaining = 200;
    state.active_repel_item = Some("MAX_REPEL".into());
    mark_runtime_snapshot_dirty(&mut c.shell);
    let item = &data.items["LURE_BALL"];
    let before = c.shell.shell.session().state().bag.quantity(item);
    assert!(!event(&c, q::RECEIPT));
    press(&mut c, Down);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("actual camp warden")?
            .script,
        "MN_R06_CAMP_WARDEN"
    );
    press(&mut c, A);
    cinematic_read(
        &mut c,
        "MN_R06_CAMP_WARDENText",
        &["LURE BALL", "little pool east", "by the pines."],
    );
    assert!(!event(&c, q::RECEIPT));
    let start = position(&mut c);
    let grid = RouteGrid::new_for_battles(
        &r,
        RouteSpec {
            prefix: "MnR06",
            columns: 1,
            rows: 2,
            tileset: "mn_headwaters",
            start,
            doors: BTreeMap::new(),
        },
    );
    // Runtime-local row 19 -> stitched route y67. All subsequent movement
    // uses the real controller, not a teleport or special scripted warp.
    let bridge = (40, 67);
    grid.walk(&mut c, bridge);
    assert_eq!(position(&mut c), bridge);
    press(&mut c, Down);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("actual Needle Outlet sign")?
            .script,
        "MN_R06_BRIDGE_SIGN"
    );
    press(&mut c, A);
    cinematic_read(
        &mut c,
        "MN_R06_BRIDGE_SIGNText",
        &["NEEDLE OUTLET", "PINE POOL", "Southeast trail."],
    );
    let approach = (q::APPROACH.0 as i16, q::APPROACH.1 as i16 + 48);
    let path = grid
        .try_path(bridge, approach)
        .context("existing optional grass and pond branch")?;
    assert!(
        path.len() >= 28,
        "Pine Pool is a real detour, not a main road gift"
    );
    grid.walk(&mut c, approach);
    let snap = c.snapshot()?;
    assert_eq!(snap.overworld.map_name, MAP);
    assert_eq!(position(&mut c), approach);
    assert!(!event(&c, q::RECEIPT));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before);
    press(&mut c, Right);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("native pine and flower cache")?
            .script,
        q::CACHE
    );
    press(&mut c, A);
    finish(&mut c);
    assert!(event(&c, q::RECEIPT));
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    press(&mut c, A);
    finish(&mut c);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    Ok(())
}
