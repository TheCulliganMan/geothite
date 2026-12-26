//! Native checkpoints for the late cinematic overlay. No new story receipt is
//! manufactured by these fixtures. The freight encounter and rack handoff use
//! the production input controller, including actual battles and map warps.
use super::super::{RuntimeBadgeRegion, mark_runtime_snapshot_dirty};
use super::northstar_ice_lair::{event, page, save, walk};
use super::winona::{at, finish, travel};
use super::{interior_life, rochester_earned};
use anyhow::Result;
use crystal_core::input::GameButton::{Down, Up};
use crystal_core::models::Dv;

const DEPOT: &str = "EVENT_MN_DEPOT_CLEARED";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
const GUARD: &str = "EVENT_MN_N2_NORTH_BELL_GUARD_WON";
const SHIP: &str = "EVENT_MN_N2_NORTH_BELL_CLEARED";

#[test]
#[ignore = "requires the external Minnesota pack and private checkpoint directory"]
fn cinematic_late_native_freight_battle_retreat_and_legacy() -> Result<()> {
    let (root, r, _) = interior_life::load();
    for legacy in [true, false] {
        let mut c = interior_life::fixture(&root, &r, "MnDuluthOreDeck", (18, 7));
        for index in 0..7 {
            c.shell
                .shell
                .award_badge(RuntimeBadgeRegion::Johto, index)?;
        }
        let state = c.shell.shell.session_mut().state_mut();
        state.flags.set_event_flag(DEPOT, true)?;
        if legacy {
            state.flags.set_event_flag(SIGNAL, true)?;
        }
        for species in ["BANKMAW", "PITCHWICK"] {
            let pokemon = r.data().create_pokemon(species, 50, Dv::default())?;
            assert!(state.storage.party.add_pokemon(pokemon));
        }
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c, Up, "MnDuluthOreHold", (8, 10));
        if legacy {
            finish(&mut c);
            assert!(!event(&c, GUARD) && !event(&c, SHIP));
        } else {
            page(&mut c, "MnN2LateFreightText");
            assert!(!event(&c, GUARD) && !event(&c, SHIP) && !event(&c, SIGNAL));
            assert!(rochester_earned::try_battle(
                &mut c,
                &r,
                "MN_N2_NORTH_BELL_GUARD",
                GUARD
            ));
            finish(&mut c);
            assert!(event(&c, GUARD) && event(&c, SHIP));
            assert!(
                !event(&c, SIGNAL),
                "only the harbor receiver may grant the signal"
            );
            c = save(&mut c, &root, &r, "n2-freight");
        }
        at(&mut c, "MnDuluthOreHold", (8, 10));
        travel(&mut c, Down, "MnDuluthOreDeck", (18, 7));
        finish(&mut c);
        travel(&mut c, Up, "MnDuluthOreHold", (8, 10));
        finish(&mut c);
        assert_eq!(event(&c, SHIP), !legacy);
        assert_eq!(event(&c, SIGNAL), legacy);
    }
    Ok(())
}

#[test]
#[ignore = "requires the external Minnesota pack"]
fn cinematic_late_cedar_legacy_chief_auto_reveals_real_stairs() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // Enter from the shop's front door, with an old save paused immediately
    // after its real Hale battle but before anyone found the paddle rack.
    let room = &r.data().maps["MnBoundaryWatersSurveyShelter"];
    let warp = room
        .events
        .warps
        .iter()
        .find(|w| w.target_map == "MnBoundaryWaters" || w.target_map == "MnMaraisCedarApproach")
        .expect("front door");
    let mut c = interior_life::fixture_at_tile(
        &root,
        &r,
        "MnBoundaryWatersSurveyShelter",
        (warp.x as i16, warp.y as i16),
    );
    for index in 0..7 {
        c.shell
            .shell
            .award_badge(RuntimeBadgeRegion::Johto, index)?;
    }
    {
        let state = c.shell.shell.session_mut().state_mut();
        for flag in [
            SIGNAL,
            "EVENT_MN_RADIO_ICE_ALERT",
            "EVENT_MN_RADIO_ICE_CLEAR",
            "EVENT_MN_SURVEY_CHIEF_DEFEATED",
        ] {
            state.flags.set_event_flag(flag, true)?;
        }
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    // Exit then re-enter with production joypad movement. The actual front
    // door goes to the current parent map (no guessed exterior coordinate).
    let outside = warp.target_map.clone();
    let arrival = &r.data().maps[&outside].events.warps[(warp.target_warp_id - 1) as usize];
    travel(&mut c, Down, &outside, (arrival.x as i16, arrival.y as i16));
    finish(&mut c);
    travel(
        &mut c,
        Up,
        "MnBoundaryWatersSurveyShelter",
        (warp.x as i16, warp.y as i16),
    );
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_BASIN_LATCH"));
    assert!(event(&c, "EVENT_MN_ARC_LINK_SENT"));
    assert!(!event(&c, "EVENT_MN_SURVEY_RESTORED"));
    walk(&mut c, &r, (12, 9));
    travel(&mut c, Up, "MnBoundaryLanding", (43, 68));
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_LANDING_SEEN"));
    Ok(())
}
