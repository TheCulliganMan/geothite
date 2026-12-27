//! Native checkpoints for the late cinematic overlay. No new story receipt is
//! manufactured by these fixtures. The freight encounter and rack handoff use
//! the production input controller, including actual battles and map warps.
use super::super::{RuntimeBadgeRegion, mark_runtime_snapshot_dirty};
use super::northstar_ice_lair::{event, page, save, walk};
use super::winona::{at, finish, travel};
use super::{interior_life, minneapolis, rochester_earned};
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
            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-north-bell-freight-guard")?;
            assert!(!event(&c, GUARD) && !event(&c, SHIP) && !event(&c, SIGNAL));
            assert!(rochester_earned::try_battle(
                &mut c,
                &r,
                "MN_N2_NORTH_BELL_GUARD",
                GUARD
            ));
            // The production earned-battle driver finishes its actual
            // post-battle scene, including the captain's acknowledgement.
            finish(&mut c);
            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-north-bell-hold-after-proof")?;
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
    let mut c = interior_life::fixture(&root, &r, "MnBoundaryWatersSurveyShelter", (8, 10));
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
    travel(&mut c, Down, "MnBoundaryWaters", (43, 20));
    finish(&mut c);
    travel(&mut c, Up, "MnBoundaryWatersSurveyShelter", (8, 11));
    page(&mut c, "MnN2LateCedarRevealText");
    assert!(!event(&c, "EVENT_MN_ARC_LINK_SENT"));
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-cedar-assistant-reveals-rack")?;
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_BASIN_LATCH"));
    assert!(event(&c, "EVENT_MN_ARC_LINK_SENT"));
    assert!(!event(&c, "EVENT_MN_SURVEY_RESTORED"));
    walk(&mut c, &r, (13, 7));
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-cedar-actual-open-stairs")?;
    travel(&mut c, Down, "MnBoundaryLanding", (43, 68));
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_LANDING_SEEN"));
    Ok(())
}

#[test]
#[ignore = "requires the external Minnesota pack"]
fn cinematic_late_shore_alarm_first_clinic_arrival_and_legacy_cedar_origin() -> Result<()> {
    use super::northstar_ice_lair::talk;
    use crystal_core::input::GameButton::Right;
    let (root, r, _) = interior_life::load();
    for legacy in [false, true] {
        let mut c = if legacy {
            interior_life::fixture(&root, &r, "MnBoundaryWatersSurveyShelter", (8, 5))
        } else {
            interior_life::fixture(&root, &r, "MnGrandMaraisPokecenter", (3, 6))
        };
        for i in 0..7 {
            c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
        }
        let state = c.shell.shell.session_mut().state_mut();
        for flag in [DEPOT, SIGNAL] {
            state.flags.set_event_flag(flag, true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        if legacy {
            // The old direct Cedar checkpoint must retain its own radio
            // command body; Grand Marais cinematic actors are not on this map.
            talk(&mut c, Right);
            page(&mut c, "MnRadioAlarmText");
        } else {
            travel(&mut c, Down, "MnGrandMarais", (15, 9));
            page(&mut c, "MnN2LateMaraisAlarmText");
            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "n2-grand-marais-gale-alarm")?;
        }
        assert!(!event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        if legacy {
            finish(&mut c);
        } else {
            super::winona::cinematic_read(
                &mut c, "MnN2LateMaraisAlarmText",
                &["spring DRILL", "practice", "UNION DEPOT", "MINA", "ranger"],
            );
        }
        assert!(event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        assert!(!event(&c, "EVENT_MN_RADIO_ICE_CLEAR"));
    }
    Ok(())
}
