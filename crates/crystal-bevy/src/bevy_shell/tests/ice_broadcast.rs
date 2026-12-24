//! Explicit pre-chapter saves. Walk, talk, battle, use the decks and take
//! the pilot's return ride entirely through production controller input.
use anyhow::Result;
use crystal_core::input::GameButton::{Down, Left, Up};
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{RuntimeBadgeRegion, VisibleShellController, mark_runtime_snapshot_dirty};
use super::northstar_ice_lair::{choice, event, page, path, save, talk, walk};
use super::winona::{at, finish, travel};
use super::{interior_life, minneapolis, rochester_earned};

const DEPOT: &str = "MnStPaulUnionDepot";
const LINE: &str = "MnIceLineRoom";
const STUDIO: &str = "MnIceStudio";
const AIR: &str = "MnIceTransmitter";
const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";
const GUARD: &str = "EVENT_MN_RADIO_ICE_GUARD";
const TECH: &str = "EVENT_MN_RADIO_ICE_TECH";
const FEED: &str = "EVENT_MN_RADIO_ICE_FEED";

fn prior(c: &mut VisibleShellController, r: &CrystalRuntime, map: &str, n: usize) -> Result<()> {
    for i in 0..n {
        c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
    }
    let state = c.shell.shell.session_mut().state_mut();
    for i in 1..=n {
        state
            .flags
            .set_event_flag(&format!("EVENT_MN_GYM_{i}_DEFEATED"), true)?;
    }
    for flag in [
        "EVENT_MN_REED_STPAUL_DEFEATED",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_REED_WORKER_RELEASED",
        "EVENT_MN_DEEP_BORE_MANIFEST_READ",
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_GYM_6_TRAINER_1_DEFEATED",
        "EVENT_MN_GYM_6_TRAINER_2_DEFEATED",
    ] {
        state.flags.set_event_flag(flag, true)?;
    }
    for id in ["BOREALYNX", "PORTABEAU", "VOYAGEAR"] {
        assert!(
            state
                .storage
                .party
                .add_pokemon(r.data().create_pokemon(id, 44, Dv::default())?)
        );
    }
    state.sync_party_from_storage();
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    r.data()
        .apply_map_setup_callbacks(state, world, map, "MAPSETUP_WARP")?;
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(48)?;
    Ok(())
}
fn shot(mut c: VisibleShellController, name: &str) -> Result<VisibleShellController> {
    c.wait_frames(30)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    minneapolis::capture(c, "CRYSTAL_RADIO_ART", name)
}

fn beat(c: &mut VisibleShellController, r: &CrystalRuntime, id: &str, won: &str) {
    talk(c, Up);
    assert!(rochester_earned::try_battle(c, r, id, won), "{id}");
    finish(c);
    assert!(event(c, won));
}

#[test]
#[ignore = "requires Basin and a private capture directory"]
fn ice_broadcast_depot_early_migrating_and_pine_winners() -> Result<()> {
    let (root, r, _) = interior_life::load();
    for n in [5, 7, 6] {
        let mut c = interior_life::fixture(&root, &r, DEPOT, (16, 17));
        prior(&mut c, &r, DEPOT, n)?;
        assert!(!event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        c = save(&mut c, &root, &r, &format!("old-{n}"));
        let reed = c
            .snapshot()?
            .visible_objects
            .iter()
            .any(|actor| actor.object_identifier.as_deref() == Some("MN_ARC_SP_REED"));
        assert_eq!(reed, n == 6);
        if n == 5 {
            c = shot(c, "before")?;
        }
        if n == 6 {
            c = shot(c, "legacy-six")?;
        }
        walk(&mut c, &r, (4, 12));
        if n == 5 {
            c = save(&mut c, &root, &r, "before-hatch");
            c = shot(c, "before-hatch")?;
        }
        if n == 6 {
            travel(&mut c, Up, LINE, (9, 14));
            travel(&mut c, Down, DEPOT, (4, 12));
        } else {
            travel(&mut c, Up, DEPOT, (4, 11));
        }
        assert!(!event(&c, CLEAR));
    }
    Ok(())
}

#[test]
#[ignore = "requires Basin and a private capture directory"]
fn ice_broadcast_pine_winner_can_claim_the_uncollected_machine() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let map = "MnBemidjiGym";
    let mut c = interior_life::fixture(&root, &r, map, (12, 4));
    prior(&mut c, &r, map, 7)?;
    c = save(&mut c, &root, &r, "pine-before-gift");
    assert!(!event(&c, "EVENT_MN_GYM_7_TM_RECEIVED"));
    talk(&mut c, Up);
    page(&mut c, "MnBemidjiGymLeaderGiftText");
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_GYM_7_TM_RECEIVED"));
    assert!(!event(&c, CLEAR));
    Ok(())
}

#[test]
#[ignore = "requires Basin and a private capture directory"]
fn ice_broadcast_clinic_and_pc_stay_open() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = interior_life::fixture(&root, &r, "MnStPaul", (8, 9));
    prior(&mut c, &r, "MnStPaul", 6)?;
    let state = c.shell.shell.session_mut().state_mut();
    state.storage.party.pokemon[0].as_mut().expect("partner").hp = 1;
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    walk(&mut c, &r, (13, 42));
    interior_life::walk(&mut c, &r, (13, 41));
    assert_eq!(c.snapshot()?.overworld.map_name, "MnStPaulPokecenter1F");
    interior_life::walk(&mut c, &r, (3, 3));
    talk(&mut c, Up);
    for _ in 0..128 {
        let s = c.snapshot()?;
        if s.party.slots[0].pokemon.hp > 1 && !s.ui.text_window_open && !c.has_pending_script_work()
        {
            break;
        }
        super::winona::press(&mut c, crystal_core::input::GameButton::A);
    }
    assert!(c.snapshot()?.party.slots[0].pokemon.hp > 1);
    interior_life::walk(&mut c, &r, (9, 2));
    talk(&mut c, Up);
    for _ in 0..32 {
        if c.shell.pc_hub_cursor.is_some() {
            break;
        }
        super::winona::press(&mut c, crystal_core::input::GameButton::A);
    }
    assert!(c.shell.pc_hub_session_open && c.shell.pc_hub_cursor.is_some());
    assert!(!event(&c, CLEAR));
    Ok(())
}

#[test]
#[ignore = "requires Basin and a private capture directory"]
fn ice_broadcast_native_room_views() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let out = std::path::PathBuf::from(std::env::var("CRYSTAL_RADIO_ART")?);
    super::overworld_explorer::review_views(
        &root,
        &r,
        &out,
        &[
            "room-mnstpauluniondepot",
            "room-mnicelineroom",
            "room-mnicestudio",
            "room-mnicetransmitter",
        ],
    )
}

#[test]
#[ignore = "requires Basin and private native scene directory"]
fn ice_broadcast_return_flight_three_rooms_and_all_clear() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = interior_life::fixture(&root, &r, "MnBrainerdGym", (8, 3));
    prior(&mut c, &r, "MnBrainerdGym", 5)?;
    beat(&mut c, &r, "MN_GYM_6", "EVENT_MN_GYM_6_DEFEATED");
    assert!(event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
    assert!(event(&c, "EVENT_MN_GYM_6_TM_RECEIVED"));
    walk(&mut c, &r, (8, 12));
    travel(&mut c, Down, "MnBrainerd", (12, 36));
    walk(&mut c, &r, (11, 37));
    talk(&mut c, Left);
    page(&mut c, "MnRadioPhotoText");
    c = shot(c, "josie")?;
    choice(&mut c, false);
    finish(&mut c);
    at(&mut c, "MnBrainerd", (11, 37));
    talk(&mut c, Left);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, "MnStPaul", (8, 9));
    travel(&mut c, Up, DEPOT, (15, 21));
    walk(&mut c, &r, (16, 15));
    c = shot(c, "sign")?;
    walk(&mut c, &r, (16, 17));
    c = shot(c, "takeover")?;
    talk(&mut c, Up);
    page(&mut c, "MnRadioLookoutText");
    c = shot(c, "reed")?;
    finish(&mut c);
    walk(&mut c, &r, (5, 14));
    talk(&mut c, Up);
    page(&mut c, "MnRadioMinaText");
    c = shot(c, "mina")?;
    finish(&mut c);
    walk(&mut c, &r, (4, 12));
    c = shot(c, "hatch")?;
    travel(&mut c, Up, LINE, (9, 14));
    walk(&mut c, &r, (9, 13));
    assert!(path(&mut c, &r, (3, 4)).is_none());
    c = shot(c, "line-room")?;
    beat(&mut c, &r, "MN_RADIO_DAX", GUARD);
    assert!(path(&mut c, &r, (15, 4)).is_none());
    walk(&mut c, &r, (15, 10));
    talk(&mut c, Up);
    page(&mut c, "MnRadioPanelText");
    finish(&mut c);
    walk(&mut c, &r, (3, 4));
    travel(&mut c, Up, STUDIO, (3, 10));
    walk(&mut c, &r, (9, 6));
    talk(&mut c, Up);
    page(&mut c, "MnRadioLockedText");
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_RADIO_ICE_FIRST"));
    walk(&mut c, &r, (5, 9));
    beat(&mut c, &r, "MN_RADIO_TOVA", TECH);
    walk(&mut c, &r, (9, 6));
    c = shot(c, "studio")?;
    for x in [9, 5, 9, 13, 5] {
        walk(&mut c, &r, (x, 6));
        talk(&mut c, Up);
        finish(&mut c);
        if x == 5 && !event(&c, "EVENT_MN_RADIO_ICE_TUNED") {
            assert!(!event(&c, "EVENT_MN_RADIO_ICE_FIRST"));
        }
        if x == 13 {
            c = save(&mut c, &root, &r, "studio-mid");
        }
    }
    assert!(event(&c, "EVENT_MN_RADIO_ICE_TUNED"));
    walk(&mut c, &r, (15, 4));
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, FEED));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, FEED));
    c = shot(c, "recorded")?;
    walk(&mut c, &r, (3, 10));
    travel(&mut c, Down, LINE, (3, 4));
    walk(&mut c, &r, (15, 4));
    c = shot(c, "shortcut")?;
    travel(&mut c, Up, AIR, (9, 12));
    walk(&mut c, &r, (9, 6));
    talk(&mut c, Up);
    page(&mut c, "MnRadioUnreadyText");
    finish(&mut c);
    assert!(!event(&c, CLEAR));
    walk(&mut c, &r, (9, 8));
    c = shot(c, "bell")?;
    beat(&mut c, &r, "MN_RADIO_BELL", "EVENT_MN_RADIO_ICE_BELL");
    c = save(&mut c, &root, &r, "bell");
    walk(&mut c, &r, (9, 6));
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, CLEAR));
    talk(&mut c, Up);
    choice(&mut c, true);
    page(&mut c, "MnRadioLiveText");
    c = shot(c, "live")?;
    finish(&mut c);
    c = save(&mut c, &root, &r, "clear");
    assert!(event(&c, CLEAR));
    walk(&mut c, &r, (9, 12));
    travel(&mut c, Down, LINE, (15, 4));
    walk(&mut c, &r, (9, 14));
    travel(&mut c, Down, DEPOT, (4, 12));
    walk(&mut c, &r, (16, 17));
    c = shot(c, "restored")?;
    walk(&mut c, &r, (18, 17));
    talk(&mut c, Up);
    page(&mut c, "MnRadioMinaSafeText");
    finish(&mut c);
    walk(&mut c, &r, (15, 22));
    travel(&mut c, Down, "MnStPaul", (8, 8));
    walk(&mut c, &r, (7, 9));
    talk(&mut c, Left);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, "MnBrainerd", (12, 37));
    assert!(event(&c, CLEAR) && !event(&c, "EVENT_MN_GYM_7_DEFEATED"));
    Ok(())
}
