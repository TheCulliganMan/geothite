//! The trainer wins are seeded. Walk and toggle the actual mill circuits.
use anyhow::Result;
use crystal_core::input::GameButton::{A, Down, Up};
use crystal_core::models::Dv;

use crate::bevy_shell::tests::{
    badge_trails::load,
    interior_life::fixture,
    northstar_ice_lair::{path, walk},
    winona::{finish, press, travel},
};
use crate::bevy_shell::{VisibleShellController, mark_runtime_snapshot_dirty};

const GYM: &str = "MnMinneapolisGym";
const WEST: &str = "EVENT_MN_GYM_3_V2_WEST_FEED_ON";
const EAST: &str = "EVENT_MN_GYM_3_V2_EAST_FEED_ON";
const OPEN: &str = "EVENT_MN_GYM_3_COURT_OPEN";

fn shot(c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    super::capture(c, "MILL_GYM_CAPTURE_DIR", label)
}

fn badge(c: &mut VisibleShellController, earned: bool) -> Result<()> {
    let state = c.shell.shell.session_mut().state_mut();
    state.badges.johto[1] = earned;
    state.flags.set_engine_flag("ENGINE_HIVEBADGE", earned)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(())
}

fn circuit(c: &VisibleShellController) -> [bool; 3] {
    let flags = &c.shell.shell.session().state().flags;
    [WEST, EAST, OPEN].map(|flag| flags.is_event_flag_set(flag).expect("Gym flag"))
}

#[test]
#[ignore = "requires Headwaters in MN_BADGE_TRAILS_PACK"]
fn mill_gym_breakers() -> Result<()> {
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, GYM, (6, 19));
    let state = c.shell.shell.session_mut().state_mut();
    let mon = runtime.data().create_pokemon("PINIT", 18, Dv::default())?;
    assert!(state.storage.party.add_pokemon(mon));
    state.sync_party_from_storage();
    for flag in ["EVENT_MN_GYM_3_TRAINER_1_DEFEATED", "EVENT_MN_GYM_3_TRAINER_2_DEFEATED"] {
        state.flags.set_event_flag(flag, true)?;
    }
    badge(&mut c, false)?;
    c = shot(c, "entry")?;
    walk(&mut c, &runtime, (4, 16));
    press(&mut c, Up);
    c = shot(c, "locked")?;
    press(&mut c, A);
    c.wait_frames(120)?;
    assert!(c.snapshot()?.ui.text_window_open);
    c = shot(c, "requirement")?;
    finish(&mut c);
    assert_eq!(circuit(&c), [false; 3]);
    assert!(path(&mut c, &runtime, (8, 8)).is_none());
    badge(&mut c, true)?;
    c = shot(c, "west-off")?;
    press(&mut c, A);
    finish(&mut c);
    assert_eq!(circuit(&c), [true, false, false]);
    c = shot(c, "west-on")?;
    walk(&mut c, &runtime, (4, 10));
    c = shot(c, "west-bridge")?;
    walk(&mut c, &runtime, (8, 8));
    press(&mut c, Up);
    c = shot(c, "east-off")?;
    assert!(path(&mut c, &runtime, (8, 3)).is_none());
    press(&mut c, A);
    finish(&mut c);
    assert_eq!(circuit(&c), [true; 3]);
    c = shot(c, "east-on")?;
    walk(&mut c, &runtime, (8, 3));
    press(&mut c, Up);
    c = shot(c, "leader")?;
    assert_eq!(
        c.shell.shell.current_overworld_interaction_checked()?.map(|talk| talk.script),
        Some("MnMinneapolisGymLeader".into())
    );
    // Earlier saves can already be north of the last bridge without a badge.
    badge(&mut c, false)?;
    walk(&mut c, &runtime, (8, 8));
    press(&mut c, Up);
    press(&mut c, A);
    finish(&mut c);
    assert_eq!(circuit(&c), [true; 3]);
    walk(&mut c, &runtime, (8, 10));
    c = shot(c, "return")?;
    walk(&mut c, &runtime, (6, 19));
    assert_eq!(circuit(&c), [true; 3]);
    travel(&mut c, Down, super::CITY, (64, 34));
    travel(&mut c, Up, GYM, (6, 19));
    assert_eq!(circuit(&c), [true; 3]);
    walk(&mut c, &runtime, (8, 19));
    super::talk(&mut c, Up);
    assert!(super::finish(&mut c).contains("MnMinneapolisGymRequirementsText"));
    badge(&mut c, true)?;
    super::talk(&mut c, Up);
    c = shot(c, "reopened")?;
    assert!(super::finish(&mut c).contains("MnMinneapolisGymProgressOpenText"));
    assert!(path(&mut c, &runtime, (8, 3)).is_some());
    Ok(())
}

#[test]
#[ignore = "requires Headwaters in MN_BADGE_TRAILS_PACK"]
fn prairie_north_road() -> Result<()> {
    let (root, runtime) = load();
    let map = "MnMankato";
    assert!(runtime.data().maps[map].scripts.contains_key("MnPrairieRoadGift"));
    let mut guide = fixture(&root, &runtime, "MnMankatoGym", (10, 17));
    press(&mut guide, Up);
    press(&mut guide, A);
    for n in 0..3 {
        guide.wait_frames(128)?;
        guide = shot(guide, &format!("guide-{n}"))?;
        press(&mut guide, A);
    }
    let potion = &runtime.data().items["SUPER_POTION"];
    for (x, earned) in [(24, false), (24, true), (25, true)] {
        let mut c = fixture(&root, &runtime, map, (x, 2));
        badge(&mut c, earned)?;
        let count = |c: &VisibleShellController| c.shell.shell.session().state().bag.quantity(potion);
        let initial = count(&c);
        travel(&mut c, Up, map, (x, 1));
        c.wait_frames(100)?;
        c = shot(c, &format!("road-{x}-{earned}"))?;
        finish(&mut c);
        assert_eq!(count(&c), initial + if earned { 1 } else { 0 });
        travel(&mut c, Down, map, (x, 2));
        travel(&mut c, Up, map, (x, 1));
        finish(&mut c);
        assert_eq!(count(&c), initial + if earned { 1 } else { 0 });
        travel(&mut c, Up, map, (x, 0));
    }
    Ok(())
}

