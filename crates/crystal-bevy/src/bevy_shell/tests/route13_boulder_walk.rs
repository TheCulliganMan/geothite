//! A late local checkpoint; actual clue, actual exploration and one-time
//! physical hidden TM claim. No campaign traversal or fabricated pickup.
use super::super::mark_runtime_snapshot_dirty;
use super::interior_life::fixture;
use super::northstar_ice_lair::{event, path, walk};
use super::winona::{cinematic_read, finish, load, press};
use anyhow::{Context, Result};
use crystal_assets::route13_boulder_walk as q;
use crystal_core::input::GameButton::{A, Left, Up};
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK and actual Long Lake route"]
fn route13_boulder_walk_native_clue_to_existing_tm() -> Result<()> {
    const MAP: &str = "MnR13C00R01";
    let (root, r) = load();
    let data = r.data();
    let room = &data.maps[MAP];
    for (x, y) in [
        (12, 3),
        (13, 3),
        (14, 3),
        (15, 3),
        (16, 3),
        (17, 3),
        (18, 3),
        (19, 3),
        (19, 4),
        (20, 4),
    ] {
        assert_eq!(room.blocks[y * 32 + x], 0x01);
    }
    assert_eq!(
        data.tilesets[&room.attributes.tileset_name].collision["01"],
        data.tilesets[&room.attributes.tileset_name].collision["83"]
    );
    assert!(
        room.events
            .bg_events
            .iter()
            .any(|e| e.script == q::CACHE && (e.x, e.y) == (41, 7))
    );
    assert_eq!(
        room.script_field_pickups
            .iter()
            .filter(|p| p.source_script == q::CACHE
                && p.item_id.as_deref() == Some("TM_DRAGONBREATH")
                && p.event_flag.as_deref() == Some(q::RECEIPT))
            .count(),
        1
    );
    // Optional repeat trip after the League Approach was already traversed.
    // Do not suggest the original mandatory battles are skippable; the
    // declared checkpoint grants their receipts but NOT the boulder reward.
    let mut c = fixture(&root, &r, MAP, (17, 8));
    let state = c.shell.shell.session_mut().state_mut();
    for (i, flag) in BADGE_ENGINE_FLAGS[..8].iter().enumerate() {
        state.badges.johto[i] = true;
        state.flags.set_engine_flag(flag, true)?;
    }
    state
        .flags
        .set_event_flag("EVENT_MN_SURVEY_RESTORED", true)?;
    for request in room.trainer_scripts.values() {
        state.flags.set_event_flag(&request.event_flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    assert!(!event(&c, q::RECEIPT));
    let item = &data.items["TM_DRAGONBREATH"];
    let before = c.shell.shell.session().state().bag.quantity(item);
    press(&mut c, Left);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("actual Cedar Shelter sign")?
            .script,
        "MN_R13_SIGN_04"
    );
    press(&mut c, A);
    cinematic_read(
        &mut c,
        "MN_R13_SIGN_04Text",
        &["CEDAR SHELTER", "BOULDER WALK", "East below bluff."],
    );
    assert!(!event(&c, q::RECEIPT));

    let approach = path(&mut c, &r, (41, 8)).context("actual dry boulder spur")?;
    assert!(
        approach.len() >= 24,
        "the hidden TM is a real side excursion, not a sign reward"
    );
    // Follow the visible trail with native inputs, including its final bend.
    walk(&mut c, &r, (24, 6));
    walk(&mut c, &r, (38, 6));
    walk(&mut c, &r, (38, 8));
    walk(&mut c, &r, (41, 8));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before);
    press(&mut c, Up);
    assert_eq!(
        c.shell
            .shell
            .current_overworld_interaction_checked()?
            .context("glacial boulder native item")?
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
