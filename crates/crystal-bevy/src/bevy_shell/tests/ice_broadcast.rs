//! Explicit pre-chapter saves. Walk, talk, battle, use the decks and take
//! the pilot's return ride entirely through production controller input.
use anyhow::Result;
use crystal_core::input::GameButton::{A, Down, Left, Right, Up};
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{RuntimeBadgeRegion, VisibleShellController, mark_runtime_snapshot_dirty};
use super::minnesota_gyms::northstar_arc_campaign::switch_lead;
use super::northstar_ice_lair::{choice, event, page, path, save, talk, walk};
use super::winona::{at, finish, press, travel};
use super::{interior_life, minneapolis, rochester_earned};

const SORTING: &str = "MnDepotSorting";
const EXCHANGE: &str = "MnDepotExchange";
const VAULT: &str = "MnDepotVault";
const YARD: &str = "MnDepotYard";
const RINGS: &str = "MnDepotRings";
const UPLINK: &str = "MnDepotUplink";
const PASS: &str = "EVENT_MN_RADIO_ICE_PASS";
const ROOK: &str = "EVENT_MN_RADIO_ICE_ROOK";
const POWER: &str = "EVENT_MN_RADIO_ICE_POWER";
const TOKEN: &str = "EVENT_MN_RADIO_ICE_TOKEN";
const TRAIN: &str = "EVENT_MN_RADIO_ICE_TRAIN";
const ALERT: &str = "EVENT_MN_RADIO_ICE_ALERT";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";

pub(super) fn main_lift(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (4, 12));
    travel(c, Up, SORTING, (15, 22));
    walk(c, r, (5, 20));
    travel(c, Up, VAULT, (3, 4));
    walk(c, r, (15, 4));
    travel(c, Up, LINE, (9, 14));
}

fn public_hall(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (9, 14));
    travel(c, Down, VAULT, (15, 4));
    walk(c, r, (3, 4));
    travel(c, Up, SORTING, (5, 20));
    walk(c, r, (15, 22));
    travel(c, Down, DEPOT, (4, 12));
}

fn studios(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (15, 4));
    travel(c, Up, YARD, (23, 30));
    walk(c, r, (41, 4));
    travel(c, Up, UPLINK, (5, 30));
    walk(c, r, (21, 4));
    travel(c, Up, AIR, (9, 12));
}

fn lead(c: &mut VisibleShellController, id: &str) {
    let slot = c
        .shell
        .shell
        .session()
        .state()
        .storage
        .party
        .pokemon
        .iter()
        .position(|p| p.as_ref().is_some_and(|p| p.species.id == id && p.hp > 0));
    if let Some(slot) = slot.filter(|slot| *slot != 0) {
        switch_lead(c, slot);
    }
}

fn mail_route(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    root: &crystal_assets::AssetRoot,
) -> Result<VisibleShellController> {
    travel(&mut c, Up, SORTING, (15, 22));
    assert!(path(&mut c, r, (29, 20)).is_none());
    assert!(path(&mut c, r, (23, 4)).is_none());
    c = shot(c, "sorting")?;
    walk(&mut c, r, (25, 15));
    c = shot(c, "pass-lock")?;
    walk(&mut c, r, (5, 20));
    travel(&mut c, Up, VAULT, (3, 4));
    assert!(path(&mut c, r, (15, 4)).is_none() && path(&mut c, r, (25, 4)).is_none());
    walk(&mut c, r, (19, 17));
    c = shot(c, "vault-lock")?;
    walk(&mut c, r, (3, 4));
    travel(&mut c, Up, SORTING, (5, 20));
    walk(&mut c, r, (3, 4));
    travel(&mut c, Up, EXCHANGE, (3, 22));
    assert!(path(&mut c, r, (29, 4)).is_none());
    walk(&mut c, r, (3, 4));
    c = shot(c, "lift-a")?;
    travel(&mut c, Up, SORTING, (23, 4));
    assert!(path(&mut c, r, (15, 22)).is_none());
    walk(&mut c, r, (31, 8));
    c = shot(c, "lift-b")?;
    travel(&mut c, Up, VAULT, (25, 4));
    assert!(path(&mut c, r, (3, 4)).is_none());
    walk(&mut c, r, (25, 18));
    lead(&mut c, "BANKMAW");
    beat(&mut c, r, "MN_RADIO_PAX", PASS);
    c = save(&mut c, root, r, "vault-pass");
    assert!(path(&mut c, r, (15, 4)).is_none());
    walk(&mut c, r, (3, 4));
    travel(&mut c, Up, SORTING, (5, 20));
    walk(&mut c, r, (25, 15));
    c = shot(c, "pass-open")?;
    walk(&mut c, r, (29, 20));
    travel(&mut c, Up, EXCHANGE, (29, 4));
    assert!(path(&mut c, r, (3, 4)).is_none());
    walk(&mut c, r, (27, 15));
    c = shot(c, "exchange")?;
    lead(&mut c, "PITCHWICK");
    beat(&mut c, r, "MN_RADIO_ROOK", ROOK);
    walk(&mut c, r, (27, 14));
    for yes in [false, true] {
        talk(&mut c, Up);
        choice(&mut c, yes);
        finish(&mut c);
        assert_eq!(event(&c, POWER), yes);
    }
    c = save(&mut c, root, r, "exchange-power");
    assert!(path(&mut c, r, (3, 4)).is_some());
    walk(&mut c, r, (25, 22));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_RADIO_ICE_MEDIC"));
    talk(&mut c, Up);
    page(&mut c, "MnRadioEmptyText");
    finish(&mut c);
    walk(&mut c, r, (15, 4));
    travel(&mut c, Up, VAULT, (15, 22));
    walk(&mut c, r, (15, 4));
    travel(&mut c, Up, LINE, (9, 14));
    Ok(c)
}

fn rail_route(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    root: &crystal_assets::AssetRoot,
) -> Result<VisibleShellController> {
    travel(&mut c, Up, YARD, (23, 30));
    assert!(path(&mut c, r, (41, 4)).is_none());
    walk(&mut c, r, (23, 18));
    c = shot(c, "train")?;
    walk(&mut c, r, (43, 20));
    talk(&mut c, Up);
    page(&mut c, "MnRadioNoTokenText");
    finish(&mut c);
    walk(&mut c, r, (5, 20));
    travel(&mut c, Up, RINGS, (5, 30));
    walk(&mut c, r, (29, 14));
    talk(&mut c, Right);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_RADIO_ICE_PARCEL"));
    talk(&mut c, Right);
    page(&mut c, "MnRadioEmptyBoxText");
    finish(&mut c);
    c = shot(c, "sorting-loop")?;
    walk(&mut c, r, (41, 4));
    travel(&mut c, Up, UPLINK, (41, 30));
    assert!(path(&mut c, r, (21, 4)).is_none());
    walk(&mut c, r, (37, 12));
    c = shot(c, "driver")?;
    lead(&mut c, "PITCHWICK");
    beat(&mut c, r, "MN_RADIO_MOSS", TOKEN);
    c = save(&mut c, root, r, "train-token");
    walk(&mut c, r, (41, 30));
    travel(&mut c, Down, RINGS, (41, 4));
    walk(&mut c, r, (22, 30));
    c = shot(c, "loop-open")?;
    walk(&mut c, r, (5, 30));
    travel(&mut c, Down, YARD, (5, 20));
    walk(&mut c, r, (13, 20));
    talk(&mut c, Up);
    page(&mut c, "MnRadioBoothText");
    finish(&mut c);
    walk(&mut c, r, (43, 20));
    c = shot(c, "token-slot")?;
    for yes in [false, true] {
        talk(&mut c, Up);
        choice(&mut c, yes);
        finish(&mut c);
        assert_eq!(event(&c, TRAIN), yes);
    }
    c = save(&mut c, root, r, "train-crossing");
    walk(&mut c, r, (23, 18));
    c = shot(c, "crossing")?;
    walk(&mut c, r, (41, 4));
    travel(&mut c, Up, UPLINK, (5, 30));
    assert!(path(&mut c, r, (41, 30)).is_none());
    walk(&mut c, r, (21, 4));
    c = shot(c, "uplink")?;
    travel(&mut c, Up, AIR, (9, 12));
    Ok(c)
}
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
    // Five local partners and the Route 11 lighthouse catch. No TMs,
    // held items, stat experience or manually selected moves.
    for (species, level) in [
        ("CYPRIELLE", 39),
        ("CACHEEK", if map == STUDIO { 33 } else { 37 }),
        ("BANKMAW", 39),
        ("PITCHWICK", 38),
        ("LATCHQUILL", 38),
        ("SPLITBEAM", 40),
    ] {
        let partner = r
            .data()
            .create_pokemon(species, level, Dv::from_non_hp(8, 8, 8, 8))?;
        if map == "MnGrandMaraisPokecenter" {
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
    for n in [4, 6, 7, 8] {
        let mut c = interior_life::fixture(&root, &r, DEPOT, (16, 17));
        prior(&mut c, &r, DEPOT, n)?;
        assert!(!event(&c, "EVENT_MN_RADIO_ICE_ALERT"));
        c = save(&mut c, &root, &r, &format!("old-{n}"));
        let reed = c
            .snapshot()?
            .visible_objects
            .iter()
            .any(|actor| actor.object_identifier.as_deref() == Some("MN_ARC_SP_REED"));
        assert!(!reed);
        check_concourse(&c, false);
        if n == 4 {
            c = shot(c, "before")?;
        }
        if n == 6 {
            c = shot(c, "legacy-six")?;
        }
        walk(&mut c, &r, (4, 12));
        if n == 4 {
            c = save(&mut c, &root, &r, "before-hatch");
            c = shot(c, "before-hatch")?;
        }
        press(&mut c, Up);
        at(&mut c, DEPOT, (4, 12));
        talk(&mut c, Up);
        page(&mut c, "MnRadioStudioDoorText");
        if n == 4 {
            c = shot(c, "sealed")?;
        }
        finish(&mut c);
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
    let rooms = [
        "room-mnstpauluniondepot",
        "room-mndepotsorting",
        "room-mndepotexchange",
        "room-mndepotvault",
        "room-mndepotyard",
        "room-mndepotrings",
        "room-mndepotuplink",
        "room-mnboundarywaterssurveyshelter",
        "room-mnboundarylanding",
        "room-mnboundaryreservoir",
        "room-mnboundarycrossing",
        "room-mnboundaryintake",
        "room-mnicelineroom",
        "room-mnicestudio",
        "room-mnicetransmitter",
    ];
    let selected = std::env::var("CRYSTAL_RADIO_ROOMS").ok();
    let views: Vec<_> = rooms
        .into_iter()
        .filter(|room| {
            selected
                .as_deref()
                .is_none_or(|list| list.split(',').any(|id| id == *room))
        })
        .collect();
    assert!(!views.is_empty(), "no matching rooms");
    super::overworld_explorer::review_views(&root, &r, &out, &views)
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
    let arrival = if r.data().maps[DEPOT]
        .scripts
        .contains_key("MnN2LateDepotScene")
    {
        (15, 23)
    } else {
        (15, 21)
    };
    travel(&mut c, Up, DEPOT, arrival);
    Ok(c)
}

#[test]
#[ignore = "isolated cleared transmitter, actual six-room return and pilot"]
fn ice_broadcast_cleared_microphone_cue_routes_to_real_pilot() -> Result<()> {
    let (root,r,_)=interior_life::load();
    let maps=&r.data().maps;
    for (from,x,y,to) in [(AIR,9,13,UPLINK),(UPLINK,5,31,YARD),
        (YARD,23,31,LINE),(LINE,9,15,VAULT),(VAULT,3,3,SORTING),(SORTING,15,23,DEPOT)] {
        assert!(maps[from].events.warps.iter().any(|w| (w.x,w.y)==(x,y)
            && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==to)),"{from} to {to}");
    }
    let city=&maps["MnStPaul"];
    assert!(city.events.warps.iter().any(|w|(w.x,w.y)==(8,7)
        && r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==DEPOT)));
    assert!(city.objects.iter().any(|o|o.script=="MN_ST_PAUL_DEPOT_PASSENGER" && (o.x,o.y)==(6,9)));
    let mut c=interior_life::fixture(&root,&r,AIR,(9,6));
    for flag in [ALERT,SIGNAL,PASS,ROOK,POWER,GUARD,TECH,FEED,TOKEN,TRAIN,CLEAR,
        "EVENT_MN_RADIO_ICE_FIRST","EVENT_MN_RADIO_ICE_SECOND","EVENT_MN_RADIO_ICE_TUNED",
        "EVENT_MN_RADIO_ICE_BELL","EVENT_MN_N2_TRANSMITTER_SEEN"] {
        c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
    }
    prior(&mut c,&r,AIR,7)?;
    talk(&mut c,Up);
    super::winona::cinematic_read(&mut c,"MnRadioQuietMicText",&["southwest stair","MAIL YARD","LINE ROOM","VAULT","SORTING","UNION DEPOT","pilot outside waits just west of its entrance","ride to GALE"]);
    walk(&mut c,&r,(9,12));travel(&mut c,Down,UPLINK,(21,4));
    walk(&mut c,&r,(5,30));travel(&mut c,Down,YARD,(41,4));
    walk(&mut c,&r,(23,30));travel(&mut c,Down,LINE,(15,4));
    public_hall(&mut c,&r);
    check_concourse(&c,false);
    walk(&mut c,&r,(15,22));travel(&mut c,Down,"MnStPaul",(8,8));
    walk(&mut c,&r,(7,9));talk(&mut c,Left);choice(&mut c,false);finish(&mut c);
    at(&mut c,"MnStPaul",(7,9));
    talk(&mut c,Left);choice(&mut c,true);finish(&mut c);
    at(&mut c,"MnGrandMarais",(15,11));
    assert!(event(&c,CLEAR) && !event(&c,"EVENT_MN_SURVEY_RESTORED"));
    Ok(())
}

#[test]
#[ignore = "requires Basin and private native scene directory"]
fn ice_broadcast_return_flight_nine_rooms_and_all_clear() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let clinic = "MnGrandMaraisPokecenter";
    let mut c = interior_life::fixture(&root, &r, clinic, (3, 6));
    prior(&mut c, &r, clinic, 7)?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag(SIGNAL, true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    assert!(!event(&c, ALERT));
    travel(&mut c, Down, "MnGrandMarais", (15, 9));
    page(
        &mut c,
        if r.data().maps["MnGrandMarais"]
            .scripts
            .contains_key("MnN2LateMaraisAlert")
        {
            "MnN2LateMaraisAlarmText"
        } else {
            "MnRadioAlarmText"
        },
    );
    c = shot(c, "call")?;
    finish(&mut c);
    assert!(event(&c, ALERT));
    let _ = play_earned(c, &r, &root)?;
    Ok(())
}

/// Same controller traversal used by the full, carried-party campaign; no
/// flags or party values are supplied here.
pub(super) fn play_earned(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    root: &crystal_assets::AssetRoot,
) -> Result<VisibleShellController> {
    finish(&mut c);
    assert!(event(&c, ALERT) && !event(&c, CLEAR));
    walk(&mut c, &r, (15, 11));
    talk(&mut c, Left);
    page(&mut c, "MnRadioPhotoText");
    c = shot(c, "josie")?;
    choice(&mut c, false);
    finish(&mut c);
    at(&mut c, "MnGrandMarais", (15, 11));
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
    c = mail_route(c, &r, &root)?;
    walk(&mut c, &r, (9, 13));
    assert!(path(&mut c, &r, (3, 4)).is_none());
    c = shot(c, "line-room")?;
    lead(&mut c, "PITCHWICK"); // Pitchwick's Fire attacks cover both bugs.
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
    lead(&mut c, "CACHEEK"); // Cacheek is immune to Psychic and Electric.
    beat(&mut c, &r, "MN_RADIO_TOVA", TECH);
    walk(&mut c, &r, (9, 6));
    c = shot(c, "studio")?;
    // Standing under the printed numbers reaches the same decks as
    // standing under the lamps. The recorder has a readable order slip.
    walk(&mut c, &r, (14, 4));
    talk(&mut c, Up);
    page(&mut c, "MnRadioOrderText");
    finish(&mut c);
    for x in [9, 5, 8, 12, 4] {
        walk(&mut c, &r, (x, 6));
        talk(&mut c, Up);
        finish(&mut c);
        if x == 5 && !event(&c, "EVENT_MN_RADIO_ICE_TUNED") {
            assert!(!event(&c, "EVENT_MN_RADIO_ICE_FIRST"));
        }
        if x == 12 {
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
    public_hall(&mut c, &r);
    walk(&mut c, &r, (15, 22));
    travel(&mut c, Down, "MnStPaul", (8, 8));
    c = visit_clinic(c, &r, "clinic-bell")?;
    main_lift(&mut c, &r);
    assert!(event(&c, GUARD) && event(&c, TECH) && event(&c, FEED));
    walk(&mut c, &r, (15, 4));
    c = shot(c, "shortcut")?;
    c = rail_route(c, &r, &root)?;
    // The current layout automatically begins Bell's original challenge
    // from the front approach; legacy layouts retain the authored A-button.
    if r.data().maps[AIR]
        .scripts
        .contains_key("MnN2LateBellApproach")
    {
        finish(&mut c);
        let boss = "EVENT_MN_RADIO_ICE_BELL";
        lead(&mut c, "BANKMAW");
        walk(&mut c, r, (9, 10));
        for _ in 0..6 {
            let snap = c.snapshot()?;
            if snap.ui.text_window_open || snap.battle.is_some() {
                break;
            }
            press(&mut c, Up);
        }
        if !rochester_earned::try_battle(&mut c, r, "MN_RADIO_BELL", boss) {
            assert!(!event(&c, CLEAR) && event(&c, FEED));
            c = save(&mut c, root, r, "bell-retry");
            at(&mut c, "MnStPaulPokecenter1F", (3, 5));
            interior_life::walk(&mut c, r, (3, 7));
            walk(&mut c, r, (8, 9));
            travel(&mut c, Up, DEPOT, (15, 23));
            main_lift(&mut c, r);
            studios(&mut c, r);
            finish(&mut c);
            lead(&mut c, "LATCHQUILL");
            walk(&mut c, r, (9, 10));
            for _ in 0..6 {
                let snap = c.snapshot()?;
                if snap.ui.text_window_open || snap.battle.is_some() {
                    break;
                }
                press(&mut c, Up);
            }
            assert!(rochester_earned::try_battle(
                &mut c,
                r,
                "MN_RADIO_BELL",
                boss
            ));
        }
        finish(&mut c);
    } else {
        walk(&mut c, &r, (9, 6));
        talk(&mut c, Up);
        page(&mut c, "MnRadioUnreadyText");
        finish(&mut c);
        assert!(!event(&c, CLEAR));
        walk(&mut c, &r, (9, 8));
        c = shot(c, "bell")?;
        // Bankmaw covers Splitbeam and can keep attacking when Bell switches.
        lead(&mut c, "BANKMAW");
        let boss = "EVENT_MN_RADIO_ICE_BELL";
        if !attempt(&mut c, &r, "MN_RADIO_BELL", boss) {
            assert!(!event(&c, CLEAR) && event(&c, FEED));
            c = save(&mut c, &root, &r, "bell-retry");
            at(&mut c, "MnStPaulPokecenter1F", (3, 5));
            interior_life::walk(&mut c, &r, (3, 7));
            walk(&mut c, &r, (8, 9));
            travel(&mut c, Up, DEPOT, (15, 21));
            main_lift(&mut c, &r);
            studios(&mut c, &r);
            walk(&mut c, &r, (9, 8));
            lead(&mut c, "LATCHQUILL"); // Latchquill resists the opener's Normal moves.
            beat(&mut c, &r, "MN_RADIO_BELL", boss);
        }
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
    travel(&mut c, Down, UPLINK, (21, 4));
    walk(&mut c, &r, (5, 30));
    travel(&mut c, Down, YARD, (41, 4));
    walk(&mut c, &r, (23, 30));
    travel(&mut c, Down, LINE, (15, 4));
    public_hall(&mut c, &r);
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
    at(&mut c, "MnGrandMarais", (15, 11));
    assert!(event(&c, CLEAR) && !event(&c, "EVENT_MN_GYM_8_DEFEATED"));
    finish(&mut c);
    Ok(c)
}

/// Isolated studio fixture: no campaign traversal, no battles injected
/// past this room. Every relay, monitor and recorder uses native A input.
#[test]
#[ignore = "requires installed Northstar Basin pack"]
fn ice_broadcast_studio_headset_diagnoses_each_physical_relay() -> Result<()> {
    let (root,r,_)=interior_life::load();
    let mut c=interior_life::fixture(&root,&r,STUDIO,(4,10));
    for i in 0..7 {c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,i)?;}
    let first="EVENT_MN_RADIO_ICE_FIRST";
    let second="EVENT_MN_RADIO_ICE_SECOND";
    let tuned="EVENT_MN_RADIO_ICE_TUNED";
    for flag in [ALERT,GUARD,TECH,PASS,ROOK,POWER,"EVENT_MN_N2_STUDIO_SEEN"] {
        c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
    }
    let (state,world)=c.shell.shell.session_mut().state_and_overworld_mut();
    r.data().apply_map_setup_callbacks(state,world,STUDIO,"MAPSETUP_WARP")?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(48)?;
    let headset=r.data().maps[STUDIO].events.bg_events.iter()
        .find(|e|e.script=="MnRadioHeadset").expect("authored headset");
    assert_eq!(headset.y,8);
    let at=(headset.x as i16,7);
    let listen=|c:&mut VisibleShellController,label:&str| {
        walk(c,&r,at);talk(c,Down);page(c,label);finish(c);
    };
    // The source stair lands at (3,10); the adjacent floor (4,10)
    // is ordinary arrival space. Both north edges must have live paths
    // from this room entrance, not just the FLOOR token behind the desk.
    for x in [10, 11] {
        assert!(path(&mut c,&r,(x,7)).is_some(), "headset north face {x}");
        walk(&mut c,&r,(x,7));talk(&mut c,Down);
        page(&mut c,"MnRadioOrderText");finish(&mut c);
    }
    // Wrong first input is a real reset; no progression skipped.
    walk(&mut c,&r,(12,6));talk(&mut c,Up);page(&mut c,"MnRadioResetText");finish(&mut c);
    assert!(!event(&c,first)&&!event(&c,second)&&!event(&c,tuned));
    walk(&mut c,&r,(9,6));talk(&mut c,Up);page(&mut c,"MnRadioMiddleText");finish(&mut c);
    assert!(event(&c,first)&&!event(&c,second));
    listen(&mut c,"MnRadioHeadsetOneText");
    // The actual master recorder refuses partial activation and supplies
    // the same actionable status, never pretending to have a complete tape.
    walk(&mut c,&r,(14,4));talk(&mut c,Up);page(&mut c,"MnRadioHeadsetOneText");finish(&mut c);
    assert!(!event(&c,FEED));
    walk(&mut c,&r,(12,6));talk(&mut c,Up);page(&mut c,"MnRadioRightText");finish(&mut c);
    assert!(event(&c,first)&&event(&c,second)&&!event(&c,tuned));
    listen(&mut c,"MnRadioHeadsetTwoText");
    walk(&mut c,&r,(4,6));talk(&mut c,Up);page(&mut c,"MnRadioLeftText");finish(&mut c);
    assert!(event(&c,tuned));
    listen(&mut c,"MnRadioHeadsetReadyText");
    walk(&mut c,&r,(15,4));talk(&mut c,Up);choice(&mut c,false);finish(&mut c);
    assert!(!event(&c,FEED));
    talk(&mut c,Up);choice(&mut c,true);
    super::winona::cinematic_read(&mut c,"MnRadioPatchText",&["southwest corner","line room, B4","northeast MAIL YARD stair"]);
    assert!(event(&c,FEED));
    // Existing recorder visual status is authoritative, block 4 after patch.
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(7,1),Some(4));
    walk(&mut c,&r,at);talk(&mut c,Down);
    super::winona::cinematic_read(&mut c,"MnRadioHeadsetAfterText",&["southwest studio stair","B4","northeast MAIL YARD stair"]);
    walk(&mut c,&r,(15,4));talk(&mut c,Up);
    super::winona::cinematic_read(&mut c,"MnRadioRecordedText",&["patched through","B4","northeast MAIL YARD stair"]);
    // Both stated stairs must be real, accessible native warps after FEED.
    walk(&mut c,&r,(3,10));travel(&mut c,Down,LINE,(3,4));
    walk(&mut c,&r,(15,4));travel(&mut c,Up,YARD,(23,30));
    assert!(!event(&c,"EVENT_MN_RADIO_ICE_BELL")&&!event(&c,CLEAR));
    Ok(())
}

/// The real clerk in B1 distinguishes all four progress states. The
/// west-vault return instruction belongs to PAX's actual victory, not to
/// somebody already standing in Sorting. Reviewing the puzzle does not
/// award any receipt or cross either locked gate.
#[test]
#[ignore = "requires installed Northstar Basin pack"]
fn ice_broadcast_sorter_next_action_tracks_pass_rook_and_breaker() -> Result<()> {
    let (root,r,_)=interior_life::load();
    let maps=&r.data().maps;
    let warp=|map:&str,x,y,target:&str|maps[map].events.warps.iter().any(|w|
        (w.x,w.y)==(x,y)&&r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==target));
    assert!(warp(SORTING,3,3,EXCHANGE)&&warp(EXCHANGE,3,3,SORTING));
    assert!(warp(SORTING,31,7,VAULT)&&warp(VAULT,3,3,SORTING));
    assert!(warp(SORTING,29,19,EXCHANGE)&&warp(EXCHANGE,29,3,SORTING));
    assert!(warp(EXCHANGE,15,3,VAULT)&&warp(VAULT,15,3,LINE));
    assert!(maps[EXCHANGE].events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(27,13,"MnRadioBreaker")));
    assert!(maps[EXCHANGE].objects.iter().any(|o|(o.x,o.y,o.script.as_str())==(27,14,"MN_RADIO_ROOK")));
    let source_text=|map:&str,label:&str|maps[map].scripts[label].as_array().unwrap().iter()
        .flat_map(|r|r["args"].as_array().into_iter().flatten())
        .filter_map(|a|a.as_str()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ")
        .split_whitespace().collect::<Vec<_>>().join(" ");
    let pax=source_text(VAULT,"MnRadioPAXAfterText");
    assert!(pax.contains("WEST vault lift")&&pax.contains("southeast LIFT C"));
    let rook=source_text(EXCHANGE,"MnRadioROOKAfterText");
    assert!(rook.contains("face north")&&rook.contains("BREAKER")&&rook.contains("B3 stair"));
    for (earned,text,phrases) in [
        (vec![],"MnRadioSorterText",&["northwest stair","B2","LIFT A","LIFT B"][..]),
        (vec![PASS],"MnRadioSorterPassText",&["southeast red shutter","LIFT C","Battle ROOK"][..]),
        (vec![PASS,ROOK],"MnRadioSorterRookText",&["ROOK's gone","southeast LIFT C","face north","breaker"][..]),
        (vec![PASS,ROOK,POWER],"MnRadioSorterReadyText",&["studio has power","Southwest LIFT D","north B4 stair"][..]),
    ] {
        let mut c=interior_life::fixture(&root,&r,SORTING,(14,22));
        for i in 0..7 {c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,i)?;}
        for flag in [ALERT,"EVENT_MN_N2_SORTING_SEEN"].into_iter().chain(earned.iter().copied()) {
            c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
        }
        let (state,world)=c.shell.shell.session_mut().state_and_overworld_mut();
        r.data().apply_map_setup_callbacks(state,world,SORTING,"MAPSETUP_WARP")?;
        mark_runtime_snapshot_dirty(&mut c.shell);c.wait_frames(48)?;
        assert!(path(&mut c,&r,(15,21)).is_some(),"real clerk is reachable");
        walk(&mut c,&r,(15,21));
        assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id("MN_RADIO_SORTER").unwrap(),
            crystal_core::world::map::TilePosition::new(15,20));
        talk(&mut c,Up);
        super::winona::cinematic_read(&mut c,text,phrases);
        for flag in [PASS,ROOK,POWER] {assert_eq!(event(&c,flag),earned.contains(&flag),"clerk gave {flag}");}
        assert_eq!(path(&mut c,&r,(29,20)).is_some(),earned.contains(&PASS),"native pass lock still authoritative");
        assert!(!event(&c,CLEAR));
    }
    Ok(())
}

/// The physical sorting desks must explain the visible (B2, A, B, C, D)
/// plates in actual order and update only after existing earned receipts.
/// Each case is an isolated floor checkpoint, never a campaign run.
#[test]
#[ignore = "requires installed Northstar Basin pack"]
fn ice_broadcast_mail_directories_match_actual_stairs_and_receipts() -> Result<()> {
    let (root, r, _) = interior_life::load();
    for (progress, sorting_text, exchange_text) in [
        (vec![], "MnRadioDirectoryText", "MnRadioTubeText"),
        (vec![PASS], "MnQualityMailPassText", "MnQualityTubePassText"),
        (vec![PASS, ROOK], "MnQualityMailRookText", "MnQualityTubeRookText"),
        (vec![PASS, ROOK, POWER], "MnQualityMailPowerText", "MnQualityTubePowerText"),
    ] {
        for (map, entry, stand, text) in [
            (SORTING, (14,22), (5,11), sorting_text),
            (EXCHANGE, (4,22), (3,11), exchange_text),
        ] {
            let mut c = interior_life::fixture(&root, &r, map, entry);
            for i in 0..7 { c.shell.shell.award_badge(RuntimeBadgeRegion::Johto,i)?; }
            for flag in [ALERT, "EVENT_MN_N2_SORTING_SEEN"].into_iter().chain(progress.iter().copied()) {
                c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
            }
            let (state,world)=c.shell.shell.session_mut().state_and_overworld_mut();
            r.data().apply_map_setup_callbacks(state,world,map,"MAPSETUP_WARP")?;
            mark_runtime_snapshot_dirty(&mut c.shell);
            c.wait_frames(48)?;
            assert!(path(&mut c,&r,stand).is_some(),"directory must be reachable from actual arrival");
            walk(&mut c,&r,stand);
            talk(&mut c,Right);
            page(&mut c,text);
            if progress.is_empty() {
                super::winona::cinematic_read(&mut c,text,if map==SORTING {
                    &["B2","Exchange","LIFT A","LIFT B"]
                } else { &["LIFT A","northwest","B1"] });
            } else {
                finish(&mut c);
            }
            for flag in [PASS,ROOK,POWER] {
                assert_eq!(event(&c,flag),progress.contains(&flag),"reading directory gave {flag}");
            }
            if map == SORTING {
                // A read never opens the actual southeast pass gate.
                assert_eq!(path(&mut c,&r,(29,20)).is_some(), progress.contains(&PASS));
                assert_eq!(c.shell.shell.session().overworld().map.metatile_at(1,1),Some(7),
                    "northwest source is the B2 plate, not A");
            } else {
                // The physical dividing shutter opens only with real power.
                assert_eq!(path(&mut c,&r,(29,4)).is_some(),progress.contains(&POWER));
                assert_eq!(c.shell.shell.session().overworld().map.metatile_at(7,1),Some(8),
                    "north center source is the B3 plate");
            }
        }
    }
    Ok(())
}

/// Start with only the earned B7 driver token and original prior chapter
/// results. This is the exact return through the open B6 shortcut, not a
/// campaign or a warp around the mail train.
#[test]
#[ignore = "targeted native train token return; installed Northstar Basin pack"]
fn ice_broadcast_train_token_return_follows_real_shortcut_and_crossing() -> Result<()> {
    let (root,r,_)=interior_life::load();
    let maps=&r.data().maps;
    let warp=|map:&str,x,y,target:&str|maps[map].events.warps.iter().any(|w|
        (w.x,w.y)==(x,y)&&r.data().map_name_for_constant(&w.target_map_constant).is_ok_and(|m|m==target));
    assert!(warp(UPLINK,41,31,RINGS)&&warp(RINGS,41,3,UPLINK));
    assert!(warp(RINGS,5,31,YARD)&&warp(YARD,5,19,RINGS));
    assert!(warp(YARD,41,3,UPLINK)&&warp(UPLINK,5,31,YARD));
    assert!(warp(UPLINK,21,3,"MnIceTransmitter")&&warp("MnIceTransmitter",9,13,UPLINK));
    assert!(maps[YARD].events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(43,19,"MnRadioShunt")));
    let moss=maps[UPLINK].scripts["MN_RADIO_MOSS"].as_array().expect("actual driver battle");
    let earned=moss.iter().position(|v|v["command"]=="setevent"&&v["args"][0]==TOKEN).expect("driver token receipt");
    assert!(moss[..earned].iter().any(|v|v["command"]=="startbattle"));
    assert!(moss[earned..].iter().any(|v|v["command"]=="jumptext"&&v["args"][0]=="MnRadioMOSSAfterText"));
    let aftermath=maps[UPLINK].scripts["MnRadioMOSSAfterText"].as_array().expect("actual receipt text")
        .iter().filter_map(|v|v["args"][0].as_str()).map(|v|v.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for cue in ["southeast LIFT E","lower shortcut","southwest B5 stair","red slot","east end of the south platform"] {
        assert!(aftermath.contains(cue),"MOSS receipt missing {cue}: {aftermath}");
    }
    let mut c=interior_life::fixture(&root,&r,UPLINK,(41,30));
    for flag in [ALERT,SIGNAL,PASS,ROOK,POWER,GUARD,TECH,"EVENT_MN_N2_YARD_SEEN","EVENT_MN_RADIO_ICE_FIRST","EVENT_MN_RADIO_ICE_SECOND","EVENT_MN_RADIO_ICE_TUNED",FEED,TOKEN] {
        c.shell.shell.session_mut().state_mut().flags.set_event_flag(flag,true)?;
    }
    prior(&mut c,&r,UPLINK,7)?;
    assert!(event(&c,TOKEN)&&!event(&c,TRAIN));
    assert!(path(&mut c,&r,(21,4)).is_none(),"east B7 cannot reach transmitter yet");
    travel(&mut c,Down,RINGS,(41,4));
    walk(&mut c,&r,(22,30)); // exact shortcut the token unlocked
    walk(&mut c,&r,(5,30));travel(&mut c,Down,YARD,(5,20));
    assert!(path(&mut c,&r,(41,4)).is_none(),"train still blocks the crossing");
    walk(&mut c,&r,(43,20));talk(&mut c,Up);choice(&mut c,false);finish(&mut c);
    assert!(!event(&c,TRAIN));
    talk(&mut c,Up);choice(&mut c,true);
    super::winona::cinematic_read(&mut c,"MnRadioYardClearText",&["middle of the platform","northeast B7 stair","west half of UPLINK","north-center B8 stair","BELL is at the transmitter"]);
    assert!(event(&c,TOKEN)&&event(&c,TRAIN));
    walk(&mut c,&r,(23,18));walk(&mut c,&r,(41,4));travel(&mut c,Up,UPLINK,(5,30));
    assert!(path(&mut c,&r,(21,4)).is_some());
    assert!(path(&mut c,&r,(41,30)).is_none());
    assert!(!event(&c,"EVENT_MN_RADIO_ICE_BELL")&&!event(&c,CLEAR));
    // Actually walk the indicated west-side passage into B8. This is one
    // local dungeon transition, never a campaign or synthetic BELL victory.
    walk(&mut c,&r,(21,4));
    travel(&mut c,Up,"MnIceTransmitter",(9,12));
    assert!(!event(&c,"EVENT_MN_RADIO_ICE_BELL")&&!event(&c,CLEAR));
    Ok(())
}
