//! Isolated fixtures for the new spur and the registration boundary.
//! No trainer progression or player save is needed.
use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_assets::soudan::{DRY_HOUSE, MINE};
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};
use crystal_core::models::Dv;
use crystal_core::northstar::frontier::Venue;
use crystal_core::state::BattleStyle;
use crystal_runtime::CrystalRuntime;

use super::super::{
    VisibleShellController, mark_runtime_snapshot_dirty, minnesota_atlas_routes as atlas,
    northstar_frontier as frontier,
};
use super::interior_life::{fixture, fixture_at_tile, load, talk};
use super::winona::{enter_room, press, travel};

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_INTERIOR_PACK"]
fn visitor_can_reach_the_dry_house_and_walk_back_without_a_title() {
    let (root, runtime, _) = load();
    let places = atlas::walking_stops(runtime.data());
    let local = |map: &str| {
        let mark = &runtime.data().pokegear_landmarks.map_to_landmark[map];
        atlas::player_cursor(&places, map, mark).expect("walking atlas cursor")
    };
    assert_eq!(local(MINE), local(DRY_HOUSE));
    assert_ne!(local(MINE), local("MnEly"));
    let mut c = fixture_at_tile(&root, &runtime, "MnEly", (5, 18));
    enter_room(&mut c, Left, MINE);
    for x in [29, 21, 17] {
        travel(&mut c, Left, MINE, (x, 18));
    }
    enter_room(&mut c, Up, DRY_HOUSE);
    travel(&mut c, Up, DRY_HOUSE, (8, 6));
    let invitation = talk(&mut c, (8, 5));
    assert!(invitation.contains("MnSoudanDryHouseTalk0Text"));
    assert!(!frontier::active(&c.shell));
    enter_room(&mut c, Down, MINE);
    travel(&mut c, Down, MINE, (17, 18));
    for x in [26, 36] {
        travel(&mut c, Right, MINE, (x, 18));
    }
    enter_room(&mut c, Right, "MnEly");
}

fn lines(c: &VisibleShellController) -> String {
    frontier::lines(&c.shell).expect("visible Frontier desk").1
}

fn entrant(root: &AssetRoot, runtime: &CrystalRuntime) -> Result<VisibleShellController> {
    let mut c = fixture(root, runtime, DRY_HOUSE, (8, 6));
    for (id, level) in [("KINDLIT", 8), ("POUCHID", 12), ("BIRCHIT", 56)] {
        c.shell
            .shell
            .add_party_pokemon(id, level, None, None, "CHRIS", 1, Dv::default())?;
    }
    let state = c.shell.shell.session_mut().state_mut();
    state.hall_of_fame.count = 1;
    state.options.battle_style = BattleStyle::Shift;
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(c)
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_INTERIOR_PACK"]
fn old_entry_can_replace_duplicate_cards_without_restarting_or_rerolling() -> Result<()> {
    let (root, runtime, _) = load();
    let mut c = entrant(&root, &runtime)?;
    for key in [Up, A, A, A, Right, A, Right, A, Start, B, B] {
        press(&mut c, key);
    }
    assert!(!frontier::active(&c.shell));
    let board = &mut c.shell.shell.session_mut().state_mut().northstar.frontier;
    for _ in 0..2 {
        assert_eq!(board.win(), 0);
    }
    let old = board.tour.as_mut().context("old Mine cards")?;
    let seed = old.seed;
    old.team[0].hp = 0;
    old.team[1] = old.team[2].clone();
    assert_eq!(board.validate(), Ok(()));
    mark_runtime_snapshot_dirty(&mut c.shell);
    frontier::open(&mut c.shell, frontier::Entrance::Map);
    press(&mut c, A);
    press(&mut c, A);
    assert!(lines(&c).contains("REPICK THREE"));
    for key in [A, A, Right, A, Right, A, Start] {
        press(&mut c, key);
    }
    assert!(lines(&c).contains("BOUT 3/7"));
    let board = &c.shell.shell.session().state().northstar.frontier;
    let tour = board.tour.as_ref().context("replacement cards")?;
    assert_eq!((tour.seed, tour.wins), (seed, 2));
    assert_eq!(board.results[Venue::Mine as usize].starts, 1);
    assert_eq!(board.results[Venue::Mine as usize].streak, 2);
    assert!(tour.team.iter().all(|m| m.hp > 0));
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_INTERIOR_PACK"]
fn local_entry_and_outings_share_one_locked_team_and_exhibition() -> Result<()> {
    let (root, runtime, _) = load();
    let mut c = entrant(&root, &runtime)?;
    c.shell.shell.add_bag_item("POTION", 2)?;
    let field_bag = c.shell.shell.session().state().bag.clone();
    let original = c.shell.shell.session().state().storage.party.clone();
    press(&mut c, Up);
    press(&mut c, A);
    assert!(lines(&c).contains("SOUDAN BATTLE MINE"));
    press(&mut c, Start);
    assert!(lines(&c).contains("SHIFT BOOK"));
    for key in [B, A, A, Right, A, Right, A, Start, Right, A] {
        press(&mut c, key);
    }
    let departure = lines(&c);
    assert!(departure.contains("LEVELS DOWN") && departure.contains("BOUT 1/7"));
    assert!(departure.contains("LEAD POUCHID"));
    press(&mut c, Select);
    assert!(!lines(&c).contains("SCOUT"));
    for key in [B, B, B] {
        press(&mut c, key);
    }
    assert!(!frontier::active(&c.shell));
    frontier::open(&mut c.shell, frontier::Entrance::Map);
    for key in [A, A] {
        press(&mut c, key);
    }
    assert_eq!(lines(&c), departure);
    press(&mut c, Start);
    assert!(frontier::in_match(&c.shell));
    let snap = c.shell.shell.snapshot()?;
    let battle = snap.battle.as_ref().context("staged singles")?;
    assert!(!battle.is_double);
    assert_eq!(battle.battle_type, "BATTLETYPE_BATTLE_TOWER");
    assert_eq!(battle.enemy_party.len(), 3);
    assert!(battle.enemy_party.iter().all(|m| m.level == 50));
    let scene = frontier::mine_scene(&c.shell, &snap).context("mine station")?;
    assert!((1..=4).contains(&scene.level));
    let state = c.shell.shell.session_mut().state_mut();
    assert_eq!(state.options.battle_style, BattleStyle::Set);
    assert!(runtime.validate_save_state_for_runtime_pack(state).is_err());
    assert!(state.bag.items.is_empty());
    assert_eq!(state.bag.tm_hm, vec![0; field_bag.tm_hm.len()]);
    let lead = state.storage.party.pokemon[0].as_mut().context("lead")?;
    assert_eq!(lead.species.id, "POUCHID");
    assert_eq!(lead.level, 50);
    lead.hp = 1;
    lead.moves[0].current_pp = 0;
    // Inject only the terminal outcome. This covers parking, scoring and
    // restoration independently of the turn planner and presentation.
    frontier::finish(&mut c.shell, true)?;
    let state = c.shell.shell.session().state();
    assert_eq!(state.options.battle_style, BattleStyle::Shift);
    assert_eq!(state.storage.party, original);
    assert_eq!(state.bag, field_bag);
    let board = &state.northstar.frontier;
    assert_eq!(board.points, 0);
    assert_eq!(board.results[Venue::Mine as usize].starts, 1);
    let tour = board.tour.as_ref().context("ongoing shift")?;
    assert_eq!(tour.wins, 1);
    assert!(tour.team[0].hp > 1 && tour.team[0].moves[0].current_pp > 0);
    assert_eq!(board.validate(), Ok(()));
    Ok(())
}
