//! Isolated seven-badge checkpoints. Inside the works, all movement, battles,
//! recovery and rescue choices use the production controller.
use anyhow::Result;
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton::{A, Down, Left, Right, Up};
use crystal_core::models::Dv;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind};

use super::super::{
    RuntimeBadgeRegion, VisibleShellController, mark_runtime_snapshot_dirty,
    visible_field_dialogue_is_entirely_consumed,
};
use super::minnesota_gyms::northstar_arc_campaign::switch_lead;
use super::minnesota_research_access::choices;
use super::northstar_ice_lair::{choice, event, page, path, save, talk, walk};
use super::winona::{at, finish, press, travel};
use super::{interior_life, minneapolis, rochester_earned};

const SHELTER: &str = "MnBoundaryWatersSurveyShelter";
const LIFT: &str = "MnBoundaryLift";
const SLUICE: &str = "MnBoundarySluice";
const CISTERN: &str = "MnBoundaryCistern";
const SUBSTATION: &str = "MnBoundarySubstation";
const DOCKS: &str = "MnBoundaryDocks";
const TURBINE: &str = "MnBoundaryTurbine";
const INTAKE: &str = "MnBoundaryIntake";
const ALERT: &str = "EVENT_MN_RADIO_ICE_ALERT";
const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";
const CHIEF: &str = "EVENT_MN_SURVEY_CHIEF_DEFEATED";
const LINK: &str = "EVENT_MN_ARC_LINK_SENT";
const GUARD: &str = "EVENT_MN_BASIN_GUARD";
const WORKER: &str = "EVENT_MN_BASIN_WORKER";
const DIVERTED: &str = "EVENT_MN_BASIN_DIVERTED";
const RESCUE: &str = "EVENT_MN_BASIN_RESCUE";
const WATCH: &str = "EVENT_MN_BASIN_WATCH";
const ISOLATED: &str = "EVENT_MN_BASIN_ISOLATED";
const POWER: &str = "EVENT_MN_BASIN_POWER";
const DRAINED: &str = "EVENT_MN_BASIN_DRAINED";
const PONTOON: &str = "EVENT_MN_BASIN_PONTOON";
const EVAC: &str = "EVENT_MN_BASIN_EVAC";
const FOREMAN: &str = "EVENT_MN_BASIN_FOREMAN";
const SEEN: &str = "EVENT_MN_INTAKE_FIRST_SEEN";
const REED: &str = "EVENT_MN_REED_BOUNDARY_DEFEATED";
const DRIVE: &str = "EVENT_MN_VERDIGRIM_DRILL_STOPPED";
const OUTLET: &str = "EVENT_MN_VERDIGRIM_OUTLET_CLOSED";
const BYPASS: &str = "EVENT_MN_VERDIGRIM_CLEAN_BYPASS";
const RELEASED: &str = "EVENT_MN_KETTLURK_RELEASED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const AIR: &[&str] = &[
    ALERT,
    "EVENT_MN_RADIO_ICE_PASS",
    "EVENT_MN_RADIO_ICE_ROOK",
    "EVENT_MN_RADIO_ICE_POWER",
    "EVENT_MN_RADIO_ICE_TOKEN",
    "EVENT_MN_RADIO_ICE_TRAIN",
    "EVENT_MN_RADIO_ICE_PARCEL",
    "EVENT_MN_RADIO_ICE_GUARD",
    "EVENT_MN_RADIO_ICE_TECH",
    "EVENT_MN_RADIO_ICE_FIRST",
    "EVENT_MN_RADIO_ICE_SECOND",
    "EVENT_MN_RADIO_ICE_TUNED",
    "EVENT_MN_RADIO_ICE_FEED",
    "EVENT_MN_RADIO_ICE_BELL",
];

fn checkpoint(
    root: &AssetRoot,
    r: &CrystalRuntime,
    map: &str,
    tile: (i16, i16),
    flags: &[&str],
) -> Result<VisibleShellController> {
    let mut c = interior_life::fixture(root, r, map, tile);
    for i in 0..7 {
        c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
    }
    let state = c.shell.shell.session_mut().state_mut();
    for i in 1..=7 {
        state
            .flags
            .set_event_flag(&format!("EVENT_MN_GYM_{i}_DEFEATED"), true)?;
    }
    for flag in [
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_REED_STPAUL_DEFEATED",
        "EVENT_MN_HEADWATERS_REPORT",
        "EVENT_MN_DRILL_STOPPED",
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
        "EVENT_MN_REED_MINE_DEFEATED",
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
    ]
    .into_iter()
    .chain(flags.iter().copied())
    {
        state.flags.set_event_flag(flag, true)?;
    }
    if flags.contains(&CLEAR) {
        for &flag in AIR {
            state.flags.set_event_flag(flag, true)?;
        }
    }
    // Wild on Route 11 in Lighthouse Heath. The same local lead can be
    // the player's only survivor in the independent blackout checkpoint.
    let local = r
        .data()
        .create_pokemon("SPLITBEAM", 40, Dv::from_non_hp(8, 8, 8, 8))?;
    assert!(state.storage.party.add_pokemon(local));
    state.sync_party_from_storage();
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    r.data()
        .apply_map_setup_callbacks(state, world, map, "MAPSETUP_WARP")?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(48)?;
    Ok(c)
}

fn shot(mut c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    c.wait_frames(30)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    minneapolis::capture(c, "CRYSTAL_RADIO_ART", &format!("boundary-{label}"))
}

fn enter(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (13, 7));
    travel(c, Down, LIFT, (13, 18));
}

fn sealed(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (13, 7));
    assert_eq!(
        c.shell.shell.session().overworld().map.metatile_at(6, 4),
        Some(11)
    );
    press(c, Down);
    press(c, Down);
    at(c, SHELTER, (13, 7));
    assert!(!event(c, CLEAR) && !event(c, SEEN));
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_signal_and_legacy_saves() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // Unalerted old saves can hear the warning from either end of the room.
    for (tile, facing, label) in [((8, 5), Right, "hale"), ((12, 4), Up, "receiver")] {
        let mut c = checkpoint(&root, &r, SHELTER, tile, &[])?;
        talk(&mut c, facing);
        page(&mut c, "MnRadioAlarmText");
        c = shot(c, &format!("alarm-{label}"))?;
        finish(&mut c);
        c = save(&mut c, &root, &r, &format!("works-alarm-{label}"));
        assert!(event(&c, ALERT));
        talk(&mut c, facing);
        page(&mut c, "MnRadioStandbyText");
        finish(&mut c);
        assert!(!event(&c, CHIEF) && !event(&c, LINK));
        sealed(&mut c, &r);
    }

    // Winning against Bell does not clear the emergency until the microphone
    // is live. A prior Hale win alone cannot open a route into the new rooms.
    let mut c = checkpoint(&root, &r, SHELTER, (13, 7), &[CHIEF, LINK, ALERT])?;
    c = save(&mut c, &root, &r, "works-old-link");
    sealed(&mut c, &r);
    shot(c, "lift-shut")?;
    let mut c = checkpoint(&root, &r, "MnStPaulUnionDepot", (4, 12), &[ALERT])?;
    travel(&mut c, Up, "MnDepotSorting", (15, 22));
    let mut c = checkpoint(&root, &r, "MnIceTransmitter", (9, 6), AIR)?;
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, CLEAR));
    talk(&mut c, Up);
    choice(&mut c, true);
    page(&mut c, "MnRadioLiveText");
    assert!(!event(&c, CLEAR));
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-live");
    assert!(event(&c, CLEAR) && !event(&c, CHIEF));
    Ok(())
}

fn leave_works(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (4, 18));
    travel(c, Right, TURBINE, (25, 4));
    walk(c, r, (3, 20));
    travel(c, Down, LIFT, (23, 4));
    walk(c, r, (13, 18));
    travel(c, Down, SHELTER, (12, 7));
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_unseen_legacy_escape() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // An older save can be one step off the landing before the first scene.
    // Backtracking must be possible without granting a win or a rescue.
    let mut c = checkpoint(&root, &r, INTAKE, (4, 18), &[CHIEF, LINK])?;
    c = save(&mut c, &root, &r, "works-before-witness");
    leave_works(&mut c, &r);
    c = save(&mut c, &root, &r, "works-backstairs");
    assert!(event(&c, CHIEF) && event(&c, LINK));
    assert!(event(&c, "EVENT_MN_BASIN_BACKSTAIR"));
    for flag in [
        CLEAR, SEEN, GUARD, RESCUE, WATCH, EVAC, FOREMAN, REED, RESTORED,
    ] {
        assert!(!event(&c, flag), "unexpected {flag} on retreat");
    }
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_shelter_and_intake() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let open = checkpoint(&root, &r, SHELTER, (13, 7), &[CHIEF, LINK, CLEAR])?;
    let mut open = shot(open, "lift-open")?;
    enter(&mut open, &r);

    // These legacy players earned the passage before the broadcast existed.
    for proof in [RESTORED, "EVENT_MN_GYM_8_DEFEATED", "ENGINE_RISINGBADGE"] {
        let mut flags = vec![CHIEF, LINK];
        if proof != "ENGINE_RISINGBADGE" {
            flags.push(proof);
        }
        let mut c = checkpoint(&root, &r, SHELTER, (13, 7), &flags)?;
        if proof == "ENGINE_RISINGBADGE" {
            c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, 7)?;
            let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
            r.data()
                .apply_map_setup_callbacks(state, world, SHELTER, "MAPSETUP_WARP")?;
            mark_runtime_snapshot_dirty(&mut c.shell);
        }
        if proof == RESTORED {
            let map = &c.shell.shell.session().overworld().map;
            assert_eq!(map.metatile_at(6, 1), Some(9));
            let room = crystal_assets::timber_interiors::resolve(
                SHELTER,
                &r.data().maps[SHELTER].attributes.tileset_name,
                usize::from(map.width),
                &map.metatile_ids,
                &[],
            )?
            .expect("returning to the shelter keeps the lodge interior");
            assert!(room.cells[5 * 16 + 8].is_some());
            assert!(room.cells[3 * 16 + 12].is_none(), "keep the unlit radio");
            c = shot(c, "lift-restored")?;
        }
        enter(&mut c, &r);
        walk(&mut c, &r, (23, 4));
        travel(&mut c, Up, TURBINE, (3, 20));
        walk(&mut c, &r, (25, 4));
        travel(&mut c, Up, INTAKE, (4, 19));
        if proof == RESTORED {
            c = shot(c, "motor-stair")?;
        }
        assert!(
            [
                CLEAR, GUARD, WORKER, DIVERTED, RESCUE, WATCH, POWER, DRAINED, PONTOON, EVAC,
                FOREMAN
            ]
            .iter()
            .all(|f| !event(&c, f))
        );
    }

    let mut c = checkpoint(
        &root,
        &r,
        INTAKE,
        (17, 12),
        &[
            CHIEF,
            LINK,
            SEEN,
            REED,
            "EVENT_MN_VERDIGRIM_EXPOSED",
            "EVENT_MN_VERDIGRIM_PINNED",
            "EVENT_MN_VERDIGRIM_GREEN_WATER",
            "EVENT_MN_VERDIGRIM_COUNTER_CURRENT",
            "EVENT_MN_VERDIGRIM_FOREMAN_FLED",
            DRIVE,
        ],
    )?;
    c = save(&mut c, &root, &r, "works-mid-intake");
    c = shot(c, "old-intake")?;
    leave_works(&mut c, &r);
    c = save(&mut c, &root, &r, "works-old-escape");
    enter(&mut c, &r);
    walk(&mut c, &r, (23, 4));
    travel(&mut c, Up, TURBINE, (3, 20));
    walk(&mut c, &r, (25, 4));
    travel(&mut c, Up, INTAKE, (4, 19));
    assert!(event(&c, DRIVE) && event(&c, REED));
    assert!(
        [CLEAR, GUARD, FOREMAN, OUTLET, BYPASS, RESTORED]
            .iter()
            .all(|f| !event(&c, f))
    );
    walk(&mut c, &r, (21, 20));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, OUTLET) && !event(&c, BYPASS));
    Ok(())
}

fn battle(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    won: &str,
    label: &str,
) -> Result<VisibleShellController> {
    for _ in 0..64 {
        if c.snapshot()?.battle.is_some() {
            break;
        }
        press(&mut c, A);
    }
    c.wait_frames(60)?;
    let battle = c.snapshot()?.battle.expect("Boundary trainer");
    assert!(
        matches!(&battle.kind, RuntimeBattleKind::Trainer { trainer_id, .. } if trainer_id == id)
    );
    let levels: Vec<_> = battle.enemy_party.iter().map(|p| p.level).collect();
    assert!(!event(&c, won));
    c = shot(c, label)?;
    let first_turn = c.shell.deterministic_battle_actions.len();
    let success = rochester_earned::try_battle(&mut c, r, id, won);
    let turns: Vec<_> = c
        .shell
        .deterministic_battle_actions
        .iter()
        .skip(first_turn)
        .map(|f| f.action())
        .collect();
    let state = c.shell.shell.session().state();
    let team: Vec<_> = state
        .storage
        .party
        .pokemon
        .iter()
        .flatten()
        .map(|p| (&p.species.id, p.level, p.hp, p.max_hp))
        .collect();
    let potions = state.bag.quantity(&r.data().items["SUPER_POTION"]);
    eprintln!(
        "Boundary {id} {levels:?} won={success} turns={} potions={potions} {team:?} {turns:?}",
        turns.len()
    );
    assert!(success && event(&c, won), "{id}");
    assert!(!event(&c, RESTORED));
    Ok(c)
}

fn healthy(c: &mut VisibleShellController, r: &CrystalRuntime) -> Result<()> {
    assert!(c.snapshot()?.party.slots.iter().all(|s| {
        let p = &s.pokemon;
        p.hp == p.max_hp
            && p.status.is_none()
            && p.moves
                .iter()
                .all(|m| m.current_pp == r.data().moves[&m.name].pp)
    }));
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_guard_blackout() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = checkpoint(&root, &r, LIFT, (13, 15), &[CLEAR, CHIEF, LINK])?;
    let state = c.shell.shell.session_mut().state_mut();
    state.last_spawn_map_constant = Some("MN_BOUNDARY_WATERS_SURVEY_SHELTER".into());
    state.storage.party.pokemon[0]
        .as_mut()
        .expect("last survivor")
        .hp = 1;
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    talk(&mut c, Up);
    assert!(!rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_BASIN_GUARD",
        GUARD
    ));
    c = save(&mut c, &root, &r, "works-guard-loss");
    at(&mut c, SHELTER, (3, 6));
    assert!(event(&c, LINK) && event(&c, CLEAR));
    assert!(!event(&c, GUARD) && !event(&c, WORKER));
    healthy(&mut c, &r)?;
    enter(&mut c, &r);
    walk(&mut c, &r, (13, 15));
    talk(&mut c, Up);
    page(&mut c, "MnBasinGuardSeenText");
    assert!(!event(&c, GUARD));
    Ok(())
}

fn lead(c: &mut VisibleShellController, species: &str) -> Result<()> {
    let slot = c
        .snapshot()?
        .party
        .slots
        .iter()
        .position(|p| p.pokemon.species.id == species && p.pokemon.hp > 0)
        .expect("healthy partner");
    switch_lead(c, slot);
    Ok(())
}

fn service_lift(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
) -> Result<VisibleShellController> {
    walk(&mut c, r, (23, 4));
    talk(&mut c, Up);
    page(&mut c, "MnBasinMotorLockedText");
    finish(&mut c);
    walk(&mut c, r, (21, 4));
    travel(&mut c, Up, CISTERN, (3, 30));
    walk(&mut c, r, (15, 20));
    talk(&mut c, Up);
    page(&mut c, "MnBasinDrainColdText");
    c = shot(c, "cistern")?;
    finish(&mut c);
    assert!(!event(&c, DRAINED));
    walk(&mut c, r, (5, 4));
    travel(&mut c, Up, SUBSTATION, (3, 30));
    walk(&mut c, r, (9, 25));
    // Keep Bankmaw in front for Canalarm's electric attacks.
    c = shot(c, "watch-post")?;
    talk(&mut c, Up);
    c = battle(c, r, "MN_BASIN_WATCH", WATCH, "watch")?;
    walk(&mut c, r, (11, 8));
    talk(&mut c, Up);
    page(&mut c, "MnBasinOverloadText");
    c = shot(c, "overload")?;
    finish(&mut c);
    assert!(!event(&c, POWER) && !event(&c, ISOLATED));
    walk(&mut c, r, (33, 24));
    talk(&mut c, Up);
    finish(&mut c);
    c = save(&mut c, root, r, "works-isolated");
    assert!(event(&c, ISOLATED) && !event(&c, POWER));
    walk(&mut c, r, (11, 8));
    talk(&mut c, Up);
    finish(&mut c);
    c = shot(c, "substation")?;
    assert!(event(&c, POWER));
    walk(&mut c, r, (3, 30));
    travel(&mut c, Down, CISTERN, (5, 4));
    walk(&mut c, r, (15, 20));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    c = save(&mut c, root, r, "works-drained");
    assert!(event(&c, DRAINED) && !event(&c, PONTOON));
    c = shot(c, "drained")?;
    walk(&mut c, r, (37, 4));
    travel(&mut c, Up, DOCKS, (3, 30));
    walk(&mut c, r, (33, 24));
    c = shot(c, "docks")?;
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, PONTOON) && !event(&c, EVAC));
    walk(&mut c, r, (9, 8));
    talk(&mut c, Up);
    page(&mut c, "MnBasinPilotText");
    c = shot(c, "pilot")?;
    finish(&mut c);
    c = save(&mut c, root, r, "works-pilot");
    assert!(event(&c, EVAC) && !event(&c, FOREMAN));
    walk(&mut c, r, (37, 4));
    travel(&mut c, Up, LIFT, (25, 4));
    Ok(c)
}

fn rescue(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
) -> Result<VisibleShellController> {
    for (tile, flag, label) in [
        ((17, 12), DRIVE, "drive"),
        ((21, 20), OUTLET, "outlet"),
        ((13, 12), BYPASS, "bypass"),
    ] {
        walk(&mut c, r, tile);
        talk(&mut c, Up);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, flag));
        talk(&mut c, Up);
        choice(&mut c, true);
        if flag == BYPASS {
            break;
        }
        finish(&mut c);
        c = save(&mut c, root, r, &format!("works-{label}"));
        assert!(event(&c, flag) && !event(&c, BYPASS) && !event(&c, RELEASED));
        c = shot(c, label)?;
    }
    page(&mut c, "MnVerdigrimBypassDoneText");
    assert!(event(&c, BYPASS));
    c = shot(c, "clean-water")?;
    page(&mut c, "MnArcIntakeEscapeText");
    assert!(!event(&c, RELEASED));
    c = shot(c, "escape")?;
    page(&mut c, "MnAssistRopeAskText");
    assert!(event(&c, RELEASED) && !event(&c, RESTORED));
    choice(&mut c, false);
    page(&mut c, "MnLifeBootAskText");
    for _ in 0..16 {
        c.wait_frames(128)?;
        let view = c.shell.shell.presentation_snapshot()?;
        if c.shell.menu_cursor.is_some()
            && visible_field_dialogue_is_entirely_consumed(&c.shell, &view)
        {
            choices::select(&mut c, Some("LIFT THE STEP"));
            break;
        }
        press(&mut c, A);
    }
    page(&mut c, "MnLifeLiftText");
    page(&mut c, "MnArcIntakeCrewText");
    c = shot(c, "crew")?;
    page(&mut c, "MnArcIntakeDoneText");
    assert!(!event(&c, RESTORED));
    finish(&mut c);
    c = save(&mut c, root, r, "works-restored");
    at(&mut c, INTAKE, (13, 15));
    for flag in [
        CLEAR,
        CHIEF,
        LINK,
        GUARD,
        WORKER,
        DIVERTED,
        RESCUE,
        WATCH,
        POWER,
        DRAINED,
        PONTOON,
        EVAC,
        FOREMAN,
        SEEN,
        REED,
        DRIVE,
        OUTLET,
        BYPASS,
        RELEASED,
        "EVENT_MN_VERDIGRIM_CONTAINED",
        RESTORED,
    ] {
        assert!(event(&c, flag), "missing {flag} after Continue");
    }
    shot(c, "restored")
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_five_battles_and_restoration() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = checkpoint(&root, &r, SHELTER, (8, 5), &[CLEAR])?;
    // Grass starter plus Mudnip (R3), Bristub (R5), Vanechick (R2)
    // and Pelletor (R9). Use only level moves and ordinary DVs.
    let state = c.shell.shell.session_mut().state_mut();
    for (species, level) in [
        ("CYPRIELLE", 38),
        ("BANKMAW", 38),
        ("LATCHQUILL", 37),
        ("SILOHAWK", 37),
        ("MESABLAST", 37),
    ] {
        let partner = r
            .data()
            .create_pokemon(species, level, Dv::from_non_hp(8, 8, 8, 8))?;
        assert!(state.storage.party.add_pokemon(partner));
    }
    assert!(
        state
            .bag
            .add_item(&r.data().items["SUPER_POTION"], 5)
            .expect("five Super Potions")
    );
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c = shot(c, "shelter")?;
    talk(&mut c, Right);
    page(&mut c, "MnBoundarySurveyChiefSeenText");
    c = battle(c, &r, "MN_LODE_CHIEF", CHIEF, "hale")?;
    c = save(&mut c, &root, &r, "works-hale");
    assert!(event(&c, LINK) && !event(&c, GUARD));
    walk(&mut c, &r, (4, 7));
    talk(&mut c, Left);
    finish(&mut c);
    healthy(&mut c, &r)?;
    // Water hits Pelletor twice over. Bankmaw also withstands Braclaw.
    lead(&mut c, "BANKMAW")?;
    enter(&mut c, &r);
    walk(&mut c, &r, (13, 15));
    c = shot(c, "lift")?;
    talk(&mut c, Up);
    c = battle(c, &r, "MN_BASIN_GUARD", GUARD, "grit")?;
    walk(&mut c, &r, (13, 11));
    talk(&mut c, Up);
    page(&mut c, "MnBasinWorkerText");
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-worker");
    assert!(event(&c, WORKER) && !event(&c, DIVERTED));
    assert!(path(&mut c, &r, (23, 4)).is_none());
    walk(&mut c, &r, (3, 4));
    travel(&mut c, Up, SLUICE, (27, 18));
    walk(&mut c, &r, (23, 6));
    c = shot(c, "sluice")?;
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, DIVERTED));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-valve");
    assert!(event(&c, DIVERTED) && !event(&c, RESCUE));
    walk(&mut c, &r, (9, 12));
    c = shot(c, "barbelisk")?;
    talk(&mut c, Up);
    page(&mut c, "MnBasinFishFreeText");
    choice(&mut c, true);
    page(&mut c, "MnBasinFishAwayText");
    c = shot(c, "fish-free")?;
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-fish");
    assert!(event(&c, RESCUE) && !event(&c, FOREMAN));
    walk(&mut c, &r, (27, 18));
    travel(&mut c, Down, LIFT, (3, 4));
    walk(&mut c, &r, (13, 11));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    healthy(&mut c, &r)?;
    c = service_lift(c, &root, &r)?;
    lead(&mut c, "SPLITBEAM")?;
    walk(&mut c, &r, (23, 4));
    c = shot(c, "east")?;
    travel(&mut c, Up, TURBINE, (3, 20));
    walk(&mut c, &r, (21, 9));
    c = shot(c, "turbine")?;
    talk(&mut c, Up);
    c = battle(c, &r, "MN_BASIN_FOREMAN", FOREMAN, "rusk")?;
    c = save(&mut c, &root, &r, "works-rusk");
    walk(&mut c, &r, (25, 4));
    travel(&mut c, Up, INTAKE, (4, 19));
    for _ in 0..8 {
        press(&mut c, Up);
        if c.snapshot()?.ui.text_window_open {
            break;
        }
    }
    page(&mut c, "MnArcIntakeSeenText");
    choice(&mut c, true);
    page(&mut c, "MnVerdigrimGreenText");
    c = shot(c, "intake")?;
    finish(&mut c);
    assert!(event(&c, SEEN) && event(&c, "EVENT_MN_VERDIGRIM_COUNTER_CURRENT"));
    walk(&mut c, &r, (17, 12));
    talk(&mut c, Up);
    page(&mut c, "MnVerdigrimDeniedText");
    finish(&mut c);
    assert!(!event(&c, DRIVE));
    // Latchquill resists the opening Slash and cannot be poisoned.
    lead(&mut c, "LATCHQUILL")?;
    walk(&mut c, &r, (14, 9));
    talk(&mut c, Right);
    choice(&mut c, true);
    c = battle(c, &r, "MN_REED_BOUNDARY", REED, "reed")?;
    c = rescue(c, &root, &r)?;
    leave_works(&mut c, &r);
    walk(&mut c, &r, (12, 4));
    talk(&mut c, Up);
    page(&mut c, "MnBoundarySurveyReceiverAlreadyText");
    c = shot(c, "safe")?;
    finish(&mut c);
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, true, true, true, false]
    );
    Ok(())
}
