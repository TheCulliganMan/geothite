//! Earned opening/travel/delivery plus a separately identified gym combat fixture.
use crystal_core::world::map::{Direction, TilePosition};
use std::collections::{HashMap, HashSet, VecDeque};

use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind, RuntimeShellPhase};

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::authored_route_fixture::indoor_walk;
use super::northstar_earned_gyms;
use super::winona::{at, continued, finish, load, opening, press, travel};

const DELIVERED: &str = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL";
pub(super) fn gym_front(runtime: &CrystalRuntime) -> (i16, i16) {
    let town = &runtime.data().maps["MnRochester"];
    let door = town
        .events
        .warps
        .iter()
        .find(|warp| warp.target_map_constant == "MN_ROCHESTER_GYM")
        .expect("actual installed Rochester Gym door");
    let passive = town
        .events
        .warps
        .iter()
        .find(|warp| warp.index == door.index + 1)
        .expect("paired exterior Gym return");
    assert_eq!(passive.target_map_constant, "MN_ROCHESTER");
    assert_eq!(passive.x, door.x);
    assert_eq!(passive.y, door.y + 1);
    (
        i16::try_from(passive.x).expect("native Gym x"),
        i16::try_from(passive.y).expect("native Gym y"),
    )
}
fn delivered(c: &VisibleShellController) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(DELIVERED)
        .expect("delivery event")
}

pub(super) fn flee(c: &mut VisibleShellController) {
    for _ in 0..512 {
        let s = c.snapshot().expect("wild encounter");
        if let Some(b) = &s.battle {
            assert!(
                matches!(
                    b.kind,
                    RuntimeBattleKind::Wild { .. } | RuntimeBattleKind::StaticWild { .. }
                ),
                "safe trail planner must not skip a trainer battle"
            );
        } else if s.phase == RuntimeShellPhase::Overworld
            && !s.ui.text_window_open
            && !c.has_pending_script_work()
        {
            return;
        }
        let button = if !c.shell.battle_messages.is_empty()
            || (s.battle.is_none()
                && s.ui.menu.is_none()
                && s.ui.text_window_open
                && s.ui.text.is_some())
        {
            GameButton::A
        } else if let Some(cursor) = &c.shell.battle_faint_prompt_cursor {
            if cursor.option_index > 0 {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_switch_cursor {
            let target = s
                .party
                .slots
                .iter()
                .position(|p| {
                    p.pokemon.hp > 0
                        && Some(p.index)
                            != s.battle.as_ref().and_then(|b| b.active_player_party_index)
                })
                .expect("living partner for native RUN retry");
            if cursor.option_index < target {
                GameButton::Down
            } else if cursor.option_index > target {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_party_action_cursor {
            if cursor.option_index > 0 {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_action_cursor {
            match cursor.option_index {
                0 | 1 => GameButton::Down,
                2 => GameButton::Right,
                3 => GameButton::A,
                _ => panic!("battle menu"),
            }
        } else {
            GameButton::A
        };
        press(c, button);
    }
    panic!("native RUN did not release the encounter");
}

pub(super) fn trail(
    c: &mut VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
    to: (i16, i16),
) {
    trail_with(c, r, to, flee);
}

pub(super) fn trail_with(
    c: &mut VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
    to: (i16, i16),
    mut encounter: impl FnMut(&mut VisibleShellController),
) {
    let arrived = try_trail_with(c, r, to, &mut encounter);
    let position = c.snapshot().expect("trail result").overworld;
    assert!(
        arrived,
        "R01 walk to {to:?} interrupted by native transition to {} {:?}",
        position.map_name, position.tile
    );
}

/// A dry planning probe uses the same movement/collision kernel as normal
/// controller inputs, on a disposable copy of movement state only. This
/// exposes directional cliff walls and retained moving-actor footprints that a
/// static undirected FLOOR grid cannot represent. No game state, battle RNG,
/// events, objects, or player position are modified by this path search.
fn r01_next_input(
    c: &VisibleShellController,
    target: TilePosition,
    failed: &HashSet<(TilePosition, Direction)>,
) -> Option<(Direction, GameButton)> {
    use crystal_core::world::collision::{can_jump_ledge, is_warp_permission, sample_collision};
    use crystal_core::world::movement::{
        LedgeJumpOutcome, StepOptions, StepOutcome, attempt_ledge_jump_with_occupied_tiles,
        attempt_step_with_occupied_tiles,
    };
    let world = c.shell.shell.session().overworld();
    let start = world.player.tile;
    let occupied = world
        .occupied_tiles_checked()
        .expect("actual loaded object occupancy");
    let options = StepOptions {
        force_step_after_turn: true,
        ..StepOptions::default()
    };
    let warp_tiles: HashSet<_> = world
        .map_events
        .warps
        .iter()
        .filter_map(|warp| {
            let tile = TilePosition::new(i16::try_from(warp.x).ok()?, i16::try_from(warp.y).ok()?);
            sample_collision(&world.map, &world.tileset, tile)
                .filter(|s| is_warp_permission(s.permission))
                .map(|_| tile)
        })
        .collect();
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    let mut predecessor = HashMap::<TilePosition, (TilePosition, Direction, GameButton)>::new();
    while let Some(tile) = queue.pop_front() {
        if tile == target {
            let mut end = target;
            while let Some((prior, direction, button)) = predecessor.get(&end).copied() {
                if prior == start {
                    return Some((direction, button));
                }
                end = prior;
            }
            return None;
        }
        for (direction, button) in [
            (Direction::Left, GameButton::Left),
            (Direction::Right, GameButton::Right),
            (Direction::Up, GameButton::Up),
            (Direction::Down, GameButton::Down),
        ] {
            if failed.contains(&(tile, direction)) {
                continue;
            }
            let mut probe = world.player.clone();
            probe.tile = tile;
            let landing = if can_jump_ledge(
                &world.map,
                &world.tileset,
                tile,
                direction,
                options.stride_tiles,
            ) {
                match attempt_ledge_jump_with_occupied_tiles(
                    &mut probe,
                    direction,
                    &world.map,
                    &world.tileset,
                    options,
                    &occupied,
                ) {
                    LedgeJumpOutcome::Jumped { to, .. } => to,
                    _ => continue,
                }
            } else {
                match attempt_step_with_occupied_tiles(
                    &mut probe,
                    direction,
                    &world.map,
                    &world.tileset,
                    options,
                    &occupied,
                ) {
                    StepOutcome::Moved { to, .. } => to,
                    _ => continue,
                }
            };
            // A road path is not an invitation to enter a cave or farmhouse.
            // Stop at native map edges; the caller owns the intended crossing.
            if landing.x < 0
                || landing.y < 0
                || landing.x >= world.map.width as i16 * 2
                || landing.y >= world.map.height as i16 * 2
                || (warp_tiles.contains(&landing) && landing != target)
                || !seen.insert(landing)
            {
                continue;
            }
            queue.push_back(landing);
            predecessor.insert(landing, (tile, direction, button));
        }
    }
    None
}

/// Choose a nearby, reachable pair of real encounter-grass cells from the
/// currently loaded native map rather than repeating an old coordinate which
/// might now be a road, snowbank, ledge or decorative tile.
pub(super) fn r01_encounter_grass_pair(c: &VisibleShellController) -> [(i16, i16); 2] {
    use crystal_core::world::collision::{is_grass_encounter_permission, sample_collision};
    use crystal_core::world::movement::{
        StepOptions, StepOutcome, attempt_step_with_occupied_tiles,
    };
    let world = c.shell.shell.session().overworld();
    assert_eq!(world.map.name, "MnR01C00R00");
    let origin = world.player.tile;
    let occupied = world
        .occupied_tiles_checked()
        .expect("live actors while looking for grass");
    let options = StepOptions {
        force_step_after_turn: true,
        ..StepOptions::default()
    };
    let grass = |tile| {
        sample_collision(&world.map, &world.tileset, tile)
            .is_some_and(|sample| is_grass_encounter_permission(sample.permission))
    };
    let mut pairs = Vec::new();
    for y in 1..world.map.height as i16 * 2 - 1 {
        for x in 1..world.map.width as i16 * 2 - 1 {
            let a = TilePosition::new(x, y);
            if !grass(a) || occupied.iter().any(|entry| entry.tile == a) {
                continue;
            }
            for (direction, back) in [
                (Direction::Right, Direction::Left),
                (Direction::Down, Direction::Up),
            ] {
                let b = a.moved(direction);
                if !grass(b) {
                    continue;
                }
                let mut probe = world.player.clone();
                probe.tile = a;
                if !matches!(attempt_step_with_occupied_tiles(&mut probe, direction, &world.map, &world.tileset, options, &occupied), StepOutcome::Moved { to, .. } if to == b)
                {
                    continue;
                }
                if !matches!(attempt_step_with_occupied_tiles(&mut probe, back, &world.map, &world.tileset, options, &occupied), StepOutcome::Moved { to, .. } if to == a)
                {
                    continue;
                }
                let distance = origin.x.abs_diff(a.x) + origin.y.abs_diff(a.y);
                pairs.push((distance, a, b));
            }
        }
    }
    pairs.sort_by_key(|(distance, a, b)| (*distance, a.y, a.x, b.y, b.x));
    let failed = HashSet::new();
    let (_, a, b) = pairs
        .into_iter()
        .find(|(_, a, b)| {
            (origin == *a || r01_next_input(c, *a, &failed).is_some())
                && (origin == *b || r01_next_input(c, *b, &failed).is_some())
        })
        .expect("reachable pair of actual native encounter grass cells");
    eprintln!("R01 live encounter grass: {:?} and {:?}", a, b);
    [(a.x, a.y), (b.x, b.y)]
}

/// A blackout ends this walk at the real recovery map instead of resuming a
/// stale route plan. The caller must heal and plan a fresh departure.
pub(super) fn try_trail_with(
    c: &mut VisibleShellController,
    r: &crystal_runtime::CrystalRuntime,
    to: (i16, i16),
    mut encounter: impl FnMut(&mut VisibleShellController),
) -> bool {
    let target = TilePosition::new(to.0, to.1);
    let mut failed_edges = HashSet::new();
    let mut blocked_attempts = 0;
    for _ in 0..4096 {
        let snapshot = c.snapshot().expect("live trail position");
        let tile = snapshot.overworld.tile;
        if tile == target {
            return true;
        }
        let Some((direction, button)) = r01_next_input(c, target, &failed_edges) else {
            c.wait_frames(24).expect("wait for route actor");
            // Temporary failed edges must not permanently remove a one-way
            // narrow corridor after its real moving NPC steps aside.
            failed_edges.clear();
            blocked_attempts += 1;
            assert!(
                blocked_attempts < 32,
                "R01 native collision route remains blocked at {tile:?} toward {to:?}"
            );
            continue;
        };
        let old = c.snapshot().expect("before trail tile").overworld.tile;
        for _ in 0..8 {
            let input = if c.shell.field_notice.is_some()
                || c.shell.pending_trainer_intro.is_some()
                || c.shell.visible_blackout_phase.is_some()
                || !c.shell.battle_messages.is_empty()
            {
                GameButton::A
            } else {
                button
            };
            press(c, input);
            if let Some(battle) = c.snapshot().expect("trail battle").battle {
                if let RuntimeBattleKind::Trainer {
                    trainer_id,
                    event_flag,
                    ..
                } = battle.kind
                {
                    super::rochester_earned::try_battle(c, r, &trainer_id, &event_flag);
                } else {
                    encounter(c);
                }
            }
            let now = c.snapshot().expect("trail tile");
            if now.overworld.map_name != "MnR01C00R00" {
                // Native movement may complete the seam in one D-pad input.
                // A matching endpoint in the intended adjacent city is an
                // arrival, not a recovery or unwanted interior transition.
                if (to == (63, 24)
                    && now.overworld.map_name == "MnWinona"
                    && (now.overworld.tile.x, now.overworld.tile.y) == (0, 18))
                    || (to == (0, 24)
                        && now.overworld.map_name == "MnRochester"
                        && (now.overworld.tile.x, now.overworld.tile.y) == (39, 18))
                {
                    return true;
                }
                eprintln!(
                    "R01 NATIVE TRANSITION: from {old:?} input {input:?} intended {to:?} -> {} {:?}",
                    now.overworld.map_name, now.overworld.tile
                );
                if now.overworld.map_name.ends_with("Pokecenter1F")
                    && let Some(directory) = std::env::var_os("CRYSTAL_WINONA_SAVE_DIR")
                {
                    let nonce = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .expect("native blackout checkpoint clock")
                        .as_nanos();
                    let path = std::path::PathBuf::from(directory).join(format!(
                        "r01-native-blackout-{}-{nonce}.crystalsave",
                        std::process::id()
                    ));
                    c.save(path).expect("retain actual route blackout recovery");
                }
                return false;
            }
            if now.overworld.tile != old {
                break;
            }
        }
        let after = c.snapshot().expect("native trail step outcome");
        if after.overworld.tile == old {
            // If a newly loaded object or native presentation blocks the
            // predicted edge, use the observed failure to replan. Never
            // teleport, remove the NPC, or substitute a fake trainer result.
            let world = c.shell.shell.session().overworld();
            let blocked = old.moved(direction);
            eprintln!(
                "R01 OBSERVED BLOCK: {old:?} {direction:?} -> {blocked:?}, collision {:?}, occupied {:?}",
                crystal_core::world::collision::sample_collision(
                    &world.map,
                    &world.tileset,
                    blocked
                )
                .map(|s| s.permission),
                world
                    .occupied_tiles_checked()
                    .expect("current loaded actor occupancy")
                    .into_iter()
                    .filter(|o| o.tile == blocked)
                    .collect::<Vec<_>>()
            );
            failed_edges.insert((old, direction));
            blocked_attempts += 1;
            if blocked_attempts < 32 {
                c.wait_frames(24)
                    .expect("wait or replan around the actual route blocker");
                continue;
            }
            if let Some(directory) = std::env::var_os("CRYSTAL_WINONA_SAVE_DIR") {
                let path = std::path::PathBuf::from(directory).join(format!(
                    "r01-blocked-{}-{}-{}.crystalsave",
                    std::process::id(),
                    old.x,
                    old.y
                ));
                c.save(path).expect("retain the actual blocked route state");
            }
            panic!(
                "R01 step {button:?} from {old:?} did not move; ui={:?}, pending={}",
                after.ui,
                c.has_pending_script_work()
            );
        }
        blocked_attempts = 0;
    }
    panic!("bounded native R01 walk did not reach {to:?}");
}

pub(super) fn delivery() -> (
    crystal_assets::AssetRoot,
    crystal_runtime::CrystalRuntime,
    VisibleShellController,
) {
    let starter = super::winona::campaign_starter();
    if load()
        .1
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_TAMARACK_INTRO")
    {
        return super::dialogue_overhaul::delivery(starter.index);
    }
    let (root, r, mut c) = opening(starter.index, starter.legacy_species);
    travel(&mut c, GameButton::Down, "MnWinona", (7, 8));
    indoor_walk(&mut c, &r, (4, 18));
    travel(&mut c, GameButton::Left, "MnR01C00R00", (63, 24));
    assert!(!delivered(&c));
    c = continued(c, &root, &r, "r01-earned-arrival");
    trail(&mut c, &r, (0, 24));
    travel(&mut c, GameButton::Left, "MnRochester", (39, 18));
    assert!(!delivered(&c));
    c = continued(c, &root, &r, "rochester-earned-arrival");
    indoor_walk(&mut c, &r, gym_front(&r));
    northstar_earned_gyms::enter(&mut c, 1);
    super::minnesota_gyms::interact(&mut c, &r, northstar_earned_gyms::guide(&r, 1));
    assert!(c.snapshot().expect("gym guide").ui.text.is_some());
    finish(&mut c);
    assert!(!delivered(&c));
    assert!(!c.shell.shell.session().state().badges.johto[0]);
    northstar_earned_gyms::leave(&mut c, &r, 1, "MnRochester", gym_front(&r));
    indoor_walk(&mut c, &r, (15, 8));
    travel(&mut c, GameButton::Up, "MnRochesterPokecenter1F", (10, 13));
    indoor_walk(&mut c, &r, (11, 9));
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    assert!(!delivered(&c));
    let before = c.snapshot().expect("delivery page");
    let expected = super::northstar_dialogue::canonical_pages(
        c.shell.shell.runtime(),
        "MS01",
        "MnRCDeliveryText",
    );
    assert_eq!(
        before.ui.text.as_ref().and_then(|t| t.asm_text.as_ref()),
        Some(&expected[0])
    );
    press(&mut c, GameButton::Down);
    at(&mut c, "MnRochesterPokecenter1F", (11, 9));
    assert!(!delivered(&c));
    press(&mut c, GameButton::A);
    assert!(
        !delivered(&c),
        "first acknowledgment cannot finish both pages"
    );
    assert_eq!(
        c.snapshot()
            .expect("second page")
            .ui
            .text
            .and_then(|t| t.asm_text),
        Some(expected[1].clone())
    );
    finish(&mut c);
    assert!(delivered(&c));
    assert!(!c.shell.shell.session().state().badges.johto[0]);
    c = continued(c, &root, &r, "rochester-originals-delivered");
    assert!(delivered(&c));
    let resources = c.snapshot().expect("before repeat");
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    finish(&mut c);
    let repeated = c.snapshot().expect("after repeat");
    assert_eq!(resources.party, repeated.party);
    assert_eq!(resources.bag, repeated.bag);
    (root, r, c)
}

#[test]
#[ignore = "requires the connected Rochester pack via CRYSTAL_WINONA_TEST_PACK"]
fn rochester_new_game_walks_r01_delivers_acknowledged_originals_and_returns_home() {
    let (root, r, mut c) = delivery();
    indoor_walk(&mut c, &r, (10, 14));
    travel(&mut c, GameButton::Down, "MnRochester", (15, 8));
    indoor_walk(&mut c, &r, (38, 18));
    travel(&mut c, GameButton::Right, "MnR01C00R00", (0, 24));
    trail(&mut c, &r, (63, 24));
    travel(&mut c, GameButton::Right, "MnWinona", (0, 18));
    travel(&mut c, GameButton::Right, "MnWinona", (4, 18));
    indoor_walk(&mut c, &r, (7, 8));
    travel(&mut c, GameButton::Up, "MnWinonaHome1F", (7, 6));
    assert!(delivered(&c));
    c = continued(c, &root, &r, "delivery-earned-return-home");
    assert!(delivered(&c));
}

#[test]
#[ignore = "requires the connected Rochester pack via CRYSTAL_WINONA_TEST_PACK"]
fn rochester_winona_starter_checkpoint_denies_both_lanes_without_granting_progress() {
    let (root, r) = load();
    let mut c = VisibleShellController::new_game(root, r.clone(), "CHRIS", None).expect("New Game");
    indoor_walk(&mut c, &r, (7, 1));
    travel(&mut c, GameButton::Up, "MnWinonaHome1F", (9, 0));
    finish(&mut c);
    press(&mut c, GameButton::Down);
    indoor_walk(&mut c, &r, (6, 6));
    travel(&mut c, GameButton::Down, "MnWinona", (7, 8));
    for y in [18, 19] {
        indoor_walk(&mut c, &r, (4, y));
        for _ in 0..8 {
            if c.snapshot().expect("checkpoint").ui.text.is_some() {
                break;
            }
            press(&mut c, GameButton::Left);
            assert_eq!(
                c.snapshot().expect("blocked exit").overworld.map_name,
                "MnWinona"
            );
        }
        assert!(c.snapshot().expect("starter refusal").ui.text.is_some());
        finish(&mut c);
        at(&mut c, "MnWinona", (4, y));
        assert!(!delivered(&c));
        assert!(c.snapshot().expect("empty party").party.slots.is_empty());
    }
}

fn gym_battle(c: &mut VisibleShellController, expected: &str) {
    let before = c.snapshot().expect("before gym battle").party;
    let mut saw = false;
    for _ in 0..1024 {
        let s = c.snapshot().expect("gym battle");
        if let Some(b) = &s.battle {
            saw = true;
            assert!(
                matches!(&b.kind,RuntimeBattleKind::Trainer{trainer_id,..} if trainer_id==expected)
            );
        } else if saw {
            break;
        }
        let button = if s.ui.menu.is_none() && s.ui.text.is_some() {
            GameButton::A
        } else if let (Some(cursor), Some(b)) = (&c.shell.battle_move_cursor, &s.battle) {
            let target = b
                .player_moves
                .iter()
                .position(|m| m.name == "EMBER" && m.current_pp > 0)
                .expect("legal Ember with PP");
            if cursor.option_index < target {
                GameButton::Down
            } else if cursor.option_index > target {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_action_cursor {
            match cursor.option_index {
                0 => GameButton::A,
                1 => GameButton::Left,
                2 | 3 => GameButton::Up,
                _ => panic!("battle cursor"),
            }
        } else {
            GameButton::A
        };
        press(c, button);
    }
    assert!(saw);
    finish(c);
    let after = c.snapshot().expect("gym outcome");
    assert!(after.battle.is_none());
    assert_eq!(
        after.overworld.map_name, "MnRochesterGym",
        "a loss must not masquerade as victory"
    );
    assert!(after.party.slots[0].pokemon.experience > before.slots[0].pokemon.experience);
    let pp = |p: &crystal_runtime::RuntimePartySnapshot| {
        p.slots[0]
            .pokemon
            .moves
            .iter()
            .find(|m| m.name == "EMBER")
            .expect("Ember")
            .current_pp
    };
    assert!(pp(&after.party) < pp(&before));
}

#[test]
#[ignore = "requires the connected Rochester pack via CRYSTAL_WINONA_TEST_PACK"]
fn rochester_gym_native_trainers_badge_tm_both_city_returns_and_continue() {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: "MnRochesterGym".into(),
            tile_x: 6,
            tile_y: 17,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("explicit local gym placement");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS"))
        .expect("fixture name");
    // Legal level16 evolved partner and completed delivery are explicit setup.
    // Every qualification, battle, badge, reward and return below uses input.
    let mut p = r
        .data()
        .create_pokemon("QUILAVA", 16, Dv::default())
        .expect("legal fixture partner");
    let trainer = c.snapshot().expect("fixture trainer").trainer;
    p.original_trainer_name = trainer.player_name;
    p.original_trainer_id = trainer.player_id;
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(p));
    state.sync_party_from_storage();
    state
        .flags
        .set_event_flag(DELIVERED, true)
        .expect("local delivery setup");
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    for (tile, id) in [
        ((6, 16), "MN_GYM_1_TRAINER_1"),
        ((6, 8), "MN_GYM_1_TRAINER_2"),
    ] {
        indoor_walk(&mut c, &r, tile);
        press(&mut c, GameButton::Left);
        press(&mut c, GameButton::A);
        gym_battle(&mut c, id);
        assert!(
            c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set(&format!("EVENT_{id}_DEFEATED"))
                .expect("actual trainer win")
        );
        assert!(!c.shell.shell.session().state().badges.johto[0]);
    }
    indoor_walk(&mut c, &r, (6, 4));
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    gym_battle(&mut c, "MN_GYM_1");
    assert!(c.shell.shell.session().state().badges.johto[0]);
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_GYM_1_DEFEATED")
            .expect("leader victory event")
    );
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_HEADBUTT"]),
        1
    );
    c = continued(c, &root, &r, "rochester-gym-local-win");
    assert!(c.shell.shell.session().state().badges.johto[0]);
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_GYM_1_DEFEATED")
            .expect("continued leader victory")
    );
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    finish(&mut c);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_HEADBUTT"]),
        1
    );
    for x in [6, 7] {
        indoor_walk(&mut c, &r, (x, 18));
        travel(&mut c, GameButton::Down, "MnRochester", gym_front(&r));
        if x == 6 {
            travel(&mut c, GameButton::Up, "MnRochesterGym", (6, 17));
        }
    }
}

// This is a real earned campaign save at the observed native R01 blocker.
// The optional environment input points to that exact, same-pack checkpoint,
// not an arbitrary state fixture. Only actual movement and battles follow.
#[test]
#[ignore = "requires actual same-pack CRYSTAL_R01_NATIVE_BLOCKED_SAVE"]
fn r01_earned_blocked_checkpoint_replans_around_directional_collision() {
    let (root, runtime) = load();
    let save = std::path::PathBuf::from(
        std::env::var_os("CRYSTAL_R01_NATIVE_BLOCKED_SAVE").expect("actual reached R01 blocker"),
    );
    let mut c = VisibleShellController::load_save(root, runtime.clone(), save, None)
        .expect("Continue exact earned blocked route state");
    c.set_runtime_journal_enabled(false);
    let before = c.snapshot().expect("actual blocker checkpoint");
    assert_eq!(before.overworld.map_name, "MnR01C00R00");
    assert_eq!(before.overworld.tile, TilePosition::new(37, 18));
    let state = c.shell.shell.session().state();
    let badges = state.badges.johto;
    assert!(
        state
            .flags
            .is_event_flag_set("EVENT_MN_N2_TAMARACK_DEBRIEF")
            .expect("actual report receipt")
    );
    {
        use crystal_core::world::collision::sample_collision;
        use crystal_core::world::movement::{StepOptions, attempt_step_with_occupied_tiles};
        let world = c.shell.shell.session().overworld();
        let mut probe = world.player.clone();
        let occupied = world
            .occupied_tiles_checked()
            .expect("actual loaded occupancy");
        let left = probe.tile.moved(Direction::Left);
        let source = sample_collision(&world.map, &world.tileset, probe.tile).map(|s| s.permission);
        let target = sample_collision(&world.map, &world.tileset, left).map(|s| s.permission);
        let native = attempt_step_with_occupied_tiles(
            &mut probe,
            Direction::Left,
            &world.map,
            &world.tileset,
            StepOptions {
                force_step_after_turn: true,
                ..StepOptions::default()
            },
            &occupied,
        );
        eprintln!(
            "R01 actual failed-edge checkpoint: source {source:?}, left target {target:?}, native read-only outcome {native:?}, occupied {:?}",
            occupied
                .iter()
                .filter(|entry| entry.tile == left)
                .collect::<Vec<_>>()
        );
    }
    let first = r01_next_input(&c, TilePosition::new(33, 14), &HashSet::new());
    eprintln!(
        "R01 saved route first native plan from {:?}: {first:?}",
        before.overworld.tile
    );
    assert!(
        first.is_some(),
        "saved route must have a legal native approach"
    );
    assert!(
        try_trail_with(&mut c, &runtime, (33, 14), flee),
        "native route must reach the remaining trainer approach or actually battle on the way"
    );
    at(&mut c, "MnR01C00R00", (33, 14));
    let state = c.shell.shell.session().state();
    assert_eq!(
        state.badges.johto, badges,
        "route navigation cannot grant a gym badge"
    );
    assert!(
        state
            .flags
            .is_event_flag_set("EVENT_MN_N2_TAMARACK_DEBRIEF")
            .expect("retained report receipt")
    );
}
