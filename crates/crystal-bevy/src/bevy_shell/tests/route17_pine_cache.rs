//! Native entrance clue, real existing western detour and one-time TM reward.
//! Local checkpoint only; previous trainer victories are declared fixture state.
use super::super::mark_runtime_snapshot_dirty;
use super::authored_route_fixture::{RouteGrid, RouteSpec, position};
use super::interior_life::fixture;
use super::northstar_ice_lair::event;
use super::winona::{cinematic_read, finish, load, press};
use anyhow::{Context, Result};
use crystal_assets::route17_pine_cache as q;
use crystal_core::input::GameButton::{A, Up};
use crystal_core::models::Dv;
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use std::collections::BTreeMap;

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK; focused Border Pines side trip"]
fn route17_pine_cache_native_sign_detour_and_unique_tm() -> Result<()> {
    const MAP: &str = "MnR17C00R02";
    let (root, r) = load();
    let data = r.data();
    let room = &data.maps[MAP];
    assert!(room.objects.iter().any(|a| a.script == "MN_R17_T01"));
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
                && p.item_id.as_deref() == Some("TM_ENDURE")
                && p.event_flag.as_deref() == Some(q::RECEIPT)
                && p.quantity == 1)
            .count(),
        1
    );
    let mut c = fixture(&root, &r, MAP, (35, 12));
    let state = c.shell.shell.session_mut().state_mut();
    // Already earned seven badges and the local trainer receipt; no cache or
    // other progression is granted by the route's production code.
    for (i, flag) in BADGE_ENGINE_FLAGS[..7].iter().enumerate() {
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
            .add_pokemon(data.create_pokemon("VOYAGEAR", 60, Dv::default())?)
    );
    state.sync_party_from_storage();
    state.repel_steps_remaining = 200;
    state.active_repel_item = Some("MAX_REPEL".into());
    mark_runtime_snapshot_dirty(&mut c.shell);
    let item = &data.items["TM_ENDURE"];
    assert_eq!(item.tmhm_move.as_deref(), Some("ENDURE"));
    let before = c.shell.shell.session().state().bag.quantity(item);
    assert!(!event(&c, q::RECEIPT));
    press(&mut c, Up);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("native Border Pines entrance board")?
            .script,
        "MN_R17_SIGN_01"
    );
    press(&mut c, A);
    cinematic_read(
        &mut c,
        "MN_R17_SIGN_01Text",
        &["BORDER PINES", "TM ENDURE", "northwest pines."],
    );
    assert!(!event(&c, q::RECEIPT));
    let start = position(&mut c);
    let grid = RouteGrid::new_for_battles(
        &r,
        RouteSpec {
            prefix: "MnR17",
            columns: 1,
            rows: 3,
            tileset: "mn_winter_border_pines_south",
            start,
            doors: BTreeMap::new(),
        },
    );
    let approach = (q::APPROACH.0 as i16, q::APPROACH.1 as i16 + 96);
    assert!(
        grid.try_path(start, approach)
            .context("existing dry western loop")?
            .len()
            >= 32,
        "real trail detour"
    );
    grid.walk(&mut c, approach);
    assert_eq!(c.snapshot()?.overworld.map_name, MAP);
    assert_eq!(position(&mut c), approach);
    assert!(!event(&c, q::RECEIPT));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before);
    press(&mut c, Up);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("real hidden pine edge")?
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
