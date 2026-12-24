//! Explicit pre-chapter saves. Walk, talk, battle, use the decks and take
//! the pilot's return ride entirely through production controller input.
use anyhow::Result;
use crystal_core::input::GameButton::{A, Down, Left, Up};
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{RuntimeBadgeRegion, VisibleShellController, mark_runtime_snapshot_dirty};
use super::minnesota_gyms::northstar_arc_campaign::switch_lead;
use super::northstar_ice_lair::{choice, event, page, path, save, talk, walk};
use super::winona::{at, finish, press, travel};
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
    // Use the sixth badge's grass starter and level range. Round out
    // Nibbin and Bristub with Route 3's Mudnip and Route 6's Pitchwick.
    // Use the pack's level moves without supplying TMs, held items or stat XP.
    for (species, level) in [
        ("SLIPPERINA", 34),
        ("CACHEEK", 33),
        ("BANKMAW", 32),
        ("PITCHWICK", 33),
        ("LATCHQUILL", 32),
    ] {
        let partner = r
            .data()
            .create_pokemon(species, level, Dv::from_non_hp(8, 8, 8, 8))?;
        if map == "MnBrainerdGym" {
            let moves: Vec<_> = partner.moves.iter().map(|m| m.name.as_str()).collect();
            eprintln!("Lake party {species} L{level} {moves:?}");
        }
        assert!(state.storage.party.add_pokemon(partner));
    }
    assert!(
        state
            .bag
            .add_item(&r.data().items["SUPER_POTION"], 4)
            .expect("four ordinary Super Potions")
    );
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

fn check_concourse(c: &VisibleShellController, taken: bool) {
    let world = c.shell.shell.session().overworld();
    let courier = world
        .objects
        .iter()
        .find(|actor| actor.script == "MN_ST_PAUL_DEPOT_COURIER")
        .expect("depot courier");
    let field = super::super::northstar_models::field(
        &c.shell.runtime,
        DEPOT,
        courier,
        &courier.sprite,
        &courier
            .sprite
            .trim_start_matches("SPRITE_")
            .to_ascii_lowercase(),
        &Default::default(),
        &Default::default(),
    );
    assert_eq!(field.model, "mn_portrait_lode");
    assert_eq!(
        field.design.map(|design| design.source),
        Some("mn_portrait_lode")
    );
    for (actor, normal, emergency) in [
        ("MN_NSTP_MINA", (18, 16), (5, 13)),
        ("MN_ST_PAUL_DEPOT_CLERK", (7, 13), (14, 17)),
        ("MN_ST_PAUL_DEPOT_COURIER", (20, 16), (17, 18)),
        ("MN_ST_PAUL_DEPOT_WAITING_PASSENGER", (12, 20), (13, 16)),
        ("MN_ST_PAUL_DEPOT_GARDENER", (25, 15), (12, 17)),
        ("MN_ST_PAUL_GLACIER_CONDUCTOR", (17, 9), (17, 9)),
    ] {
        let tile = world
            .object_runtime_tile_by_id(actor)
            .expect("station staff");
        assert_eq!(
            (tile.x, tile.y),
            if taken { emergency } else { normal },
            "{actor}"
        );
    }
    for (x, y, old, new) in [
        (14, 12, 95, 116),
        (16, 12, 95, 117),
        (14, 14, 96, 118),
        (16, 14, 96, 118),
        (12, 18, 96, 119),
        (18, 18, 96, 119),
    ] {
        assert_eq!(
            world.map.metatile_ids[y / 2 * world.map.width as usize + x / 2],
            if taken { new } else { old },
            "station detail at {x},{y}"
        );
    }
}

fn attempt(c: &mut VisibleShellController, r: &CrystalRuntime, id: &str, won: &str) -> bool {
    let start = c.shell.deterministic_battle_actions.len();
    talk(c, Up);
    let success = rochester_earned::try_battle(c, r, id, won);
    let turns: Vec<_> = c
        .shell
        .deterministic_battle_actions
        .iter()
        .skip(start)
        .map(|frame| frame.action())
        .collect();
    let state = c.shell.shell.session().state();
    let party: Vec<_> = state
        .storage
        .party
        .pokemon
        .iter()
        .flatten()
        .map(|p| (&p.species.id, p.level, p.hp, p.max_hp))
        .collect();
    let potions = state.bag.quantity(&r.data().items["SUPER_POTION"]);
    eprintln!(
        "Lake battle {id} won={success} turns={} left={potions} {party:?} {turns:?}",
        turns.len()
    );
    finish(c);
    assert_eq!(event(c, won), success);
    success
}

fn beat(c: &mut VisibleShellController, r: &CrystalRuntime, id: &str, won: &str) {
    assert!(attempt(c, r, id, won), "{id}");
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
        check_concourse(&c, n == 6);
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
#[ignore = "requires Basin"]
fn ice_broadcast_dig_finishes_before_the_pack_reopens() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = interior_life::fixture(&root, &r, STUDIO, (5, 9));
    prior(&mut c, &r, STUDIO, 6)?;
    let state = c.shell.shell.session_mut().state_mut();
    // Poison damage ends turn one on an animation instead of a text page.
    state.storage.party.pokemon[1]
        .as_mut()
        .expect("Cacheek")
        .status = Some(r.data().step_event_rules.poison_status.clone());
    state.sync_party_from_storage();
    state.flags.set_event_flag(GUARD, true)?;
    state
        .flags
        .set_event_flag("EVENT_MN_RADIO_ICE_ALERT", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    switch_lead(&mut c, 1);
    talk(&mut c, Up);
    page(&mut c, "MnRadioTOVASeenText");
    for _ in 0..128 {
        if c.shell.battle_move_cursor.is_some() {
            break;
        }
        press(&mut c, A);
    }
    let slot = c
        .shell
        .battle_move_cursor
        .as_ref()
        .expect("move list")
        .option_index;
    let before = c.snapshot()?.battle.expect("Tova");
    assert_eq!(before.player_moves[slot].name, "DIG");
    let pp = before.player_moves[slot].current_pp;
    press(&mut c, A);
    assert!(
        c.shell
            .visible_move_animations
            .back()
            .is_some_and(|animation| animation.move_id == "BattleAnim_Psn")
    );
    assert!(
        c.snapshot()?
            .battle
            .expect("underground")
            .commands
            .player_turn_automatic
    );
    for _ in 0..128 {
        if c.shell.battle_messages.is_empty() {
            break;
        }
        press(&mut c, A);
    }
    let after = c.snapshot()?.battle.expect("Tova after Dig");
    assert!(c.shell.battle_messages.is_empty());
    assert!(
        !after.commands.player_turn_automatic,
        "Pack exposed during Dig"
    );
    assert!(!after.player_semi_invulnerable);
    assert_eq!(c.shell.deterministic_battle_actions.len(), 2);
    assert_eq!(after.player_moves[slot].current_pp, pp - 1);
    let state = c.shell.shell.session().state();
    assert_eq!(state.bag.quantity(&r.data().items["SUPER_POTION"]), 4);
    Ok(())
}

fn visit_clinic(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    name: &str,
) -> Result<VisibleShellController> {
    walk(&mut c, r, (13, 42));
    interior_life::walk(&mut c, r, (13, 41));
    assert_eq!(c.snapshot()?.overworld.map_name, "MnStPaulPokecenter1F");
    rochester_earned::heal_party(&mut c, r);
    eprintln!("Lake clinic {name} restored HP, PP and status");
    c = shot(c, name)?;
    interior_life::walk(&mut c, r, (3, 7));
    at(&mut c, "MnStPaul", (13, 42));
    walk(&mut c, r, (8, 9));
    travel(&mut c, Up, DEPOT, (15, 21));
    Ok(c)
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
    c = visit_clinic(c, &r, "clinic")?;
    check_concourse(&c, true);
    c = shot(c, "arrival")?;
    walk(&mut c, &r, (17, 19));
    talk(&mut c, Up);
    page(&mut c, "MnRadioGuardDutyText");
    c = shot(c, "courier")?;
    finish(&mut c);
    walk(&mut c, &r, (17, 10));
    walk(&mut c, &r, (16, 15));
    c = shot(c, "sign")?;
    walk(&mut c, &r, (16, 17));
    c = shot(c, "takeover")?;
    talk(&mut c, Up);
    page(&mut c, "MnRadioLookoutText");
    c = shot(c, "reed")?;
    finish(&mut c);
    walk(&mut c, &r, (15, 17));
    talk(&mut c, Left);
    page(&mut c, "MnRadioClerkText");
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
    switch_lead(&mut c, 3); // Pitchwick's Fire attacks cover both bugs.
    beat(&mut c, &r, "MN_RADIO_DAX", GUARD);
    assert!(path(&mut c, &r, (15, 4)).is_none());
    walk(&mut c, &r, (15, 10));
    talk(&mut c, Up);
    page(&mut c, "MnRadioPanelText");
    finish(&mut c);
    walk(&mut c, &r, (3, 4));
    travel(&mut c, Up, STUDIO, (3, 10));
    walk(&mut c, &r, (7, 10));
    c = shot(c, "sound-desk")?;
    walk(&mut c, &r, (9, 6));
    talk(&mut c, Up);
    page(&mut c, "MnRadioLockedText");
    finish(&mut c);
    assert!(!event(&c, "EVENT_MN_RADIO_ICE_FIRST"));
    walk(&mut c, &r, (5, 9));
    switch_lead(&mut c, 1); // Cacheek is immune to Psychic and Electric.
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
    // Walk back to the clinic before Bell. The solved boards and shortcut
    // must survive leaving the station and returning through the public hall.
    walk(&mut c, &r, (9, 14));
    travel(&mut c, Down, DEPOT, (4, 12));
    walk(&mut c, &r, (15, 22));
    travel(&mut c, Down, "MnStPaul", (8, 8));
    c = visit_clinic(c, &r, "clinic-bell")?;
    walk(&mut c, &r, (4, 12));
    travel(&mut c, Up, LINE, (9, 14));
    assert!(event(&c, GUARD) && event(&c, TECH) && event(&c, FEED));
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
    // Bankmaw covers Splitbeam and can keep attacking when Bell switches.
    switch_lead(&mut c, 2);
    let boss = "EVENT_MN_RADIO_ICE_BELL";
    if !attempt(&mut c, &r, "MN_RADIO_BELL", boss) {
        assert!(!event(&c, CLEAR) && event(&c, FEED));
        c = save(&mut c, &root, &r, "bell-retry");
        at(&mut c, "MnStPaulPokecenter1F", (3, 5));
        interior_life::walk(&mut c, &r, (3, 7));
        walk(&mut c, &r, (8, 9));
        travel(&mut c, Up, DEPOT, (15, 21));
        walk(&mut c, &r, (4, 12));
        travel(&mut c, Up, LINE, (9, 14));
        walk(&mut c, &r, (15, 4));
        travel(&mut c, Up, AIR, (9, 12));
        walk(&mut c, &r, (9, 8));
        switch_lead(&mut c, 4); // Latchquill resists the opener's Normal moves.
        beat(&mut c, &r, "MN_RADIO_BELL", boss);
    }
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
    check_concourse(&c, false);
    c = shot(c, "restored-stair")?;
    walk(&mut c, &r, (16, 17));
    c = shot(c, "restored")?;
    walk(&mut c, &r, (18, 17));
    talk(&mut c, Up);
    page(&mut c, "MnRadioMinaSafeText");
    finish(&mut c);
    walk(&mut c, &r, (15, 21));
    c = shot(c, "quiet")?;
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
