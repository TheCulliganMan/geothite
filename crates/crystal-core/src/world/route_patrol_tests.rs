//! Isolated trainer movement and sight on a single numbered route cell.
use super::tests;
use super::{OverworldInteraction, OverworldSession};
use crate::map::{MapEvents, ObjectEvent};
use crate::world::bridge;
use crate::world::collision::{MetatileCollision, permissions};
use crate::world::map::{Direction, TilePosition};

fn trainer(id: &str, x: u16, y: u16, movement: &str, width: u16, height: u16) -> ObjectEvent {
    let mut actor = tests::object(id, x, y, "-1");
    actor.object_type = "OBJECTTYPE_TRAINER".into();
    actor.script = id.into();
    actor.spritemovedata = movement.into();
    actor.move_range_x = width;
    actor.move_range_y = height;
    actor.radius = 2;
    actor
}

fn route(actors: Vec<ObjectEvent>, player: TilePosition) -> OverworldSession {
    let mut map = tests::map_with_blocks(5, 5, vec![0; 25]);
    map.name = "MnR03C00R01".into();
    OverworldSession::with_events_and_objects(
        map,
        MapEvents::default(),
        actors,
        tests::tileset(),
        player,
    )
}

fn tick(session: &mut OverworldSession, frames: u64) {
    for _ in 0..frames {
        session.frame += 1;
        session
            .advance_autonomous_objects_with_rng(None)
            .expect("fixture coordinates are valid");
    }
}

fn sight(session: &OverworldSession, previous: &OverworldSession) -> Option<OverworldInteraction> {
    session
        .check_trainer_sight_checked_with_filter(|object| {
            session.autonomous_sight_candidate(object, previous)
        })
        .expect("fixture sightline is valid")
}

#[test]
fn only_the_trainer_that_turned_can_challenge_on_an_idle_frame() {
    let mut fixed = trainer("FIXED", 1, 3, "SPRITEMOVEDATA_STANDING_RIGHT", 0, 0);
    fixed.sightline_direction_override = Some("RIGHT".into());
    let spinner = trainer("SPINNER", 2, 1, "SPRITEMOVEDATA_SPINCLOCKWISE", 0, 0);
    let mut session = route(vec![fixed, spinner], TilePosition::new(2, 3));
    tick(&mut session, 17);
    let previous = session.clone();
    tick(&mut session, 1);
    let hit = sight(&session, &previous).expect("spinner turns down toward the player");
    assert_eq!(hit.script, "SPINNER");
    let previous = session.clone();
    tick(&mut session, 1);
    assert!(sight(&session, &previous).is_none());
    let hit = session.check_trainer_sight_checked().expect("player step");
    assert_eq!(hit.expect("fixed lane retains priority").script, "FIXED");
    session.player.tile = TilePosition::new(2, 4);
    assert!(session.check_trainer_sight_checked().expect("range").is_none());
}

#[test]
fn standing_trainer_keeps_the_idle_scheduler_active_unless_invitation_only() {
    let actor = trainer("GUIDE", 1, 1, "SPRITEMOVEDATA_STANDING_DOWN", 0, 0);
    let mut session = route(vec![actor], TilePosition::new(1, 3));
    assert!(session.has_autonomous_objects());
    session.map.name = "MnStPaul".into();
    session.objects[0].radius = 0;
    assert!(!session.has_autonomous_objects());
    assert!(session.check_trainer_sight_checked().expect("city").is_none());
}

#[test]
fn out_and_back_patrol_sees_on_landing_and_resumes_the_return_leg() {
    for (movement, dx, dy, back) in [
        ("SPRITEMOVEDATA_WALK_LEFT_RIGHT", 1, 0, Direction::Left),
        ("SPRITEMOVEDATA_WALK_UP_DOWN", 0, 1, Direction::Up),
    ] {
        let at = |i: i16| TilePosition::new(1 + i * dx, 1 + i * dy);
        let actor = trainer("WALKER", 1, 1, movement, (2 * dx) as u16, (2 * dy) as u16);
        let mut session = route(vec![actor.clone()], at(3));
        assert!(session.check_trainer_sight_checked().expect("range").is_none());
        tick(&mut session, 16);
        assert!(session.check_trainer_sight_checked().expect("stride").is_none());
        let previous = session.clone();
        tick(&mut session, 1);
        assert!(session.trainer_patrol_landed_since(previous.frame));
        assert_eq!(sight(&session, &previous).expect("landing").target_tile, at(1));
        tick(&mut session, 18);
        assert_eq!(session.object_runtime_tiles["WALKER"], at(2));
        assert_eq!(session.object_facings["WALKER"], back);
        let memory = session.object_struct_roster_memory().expect("save patrol");
        let mut restored = route(vec![actor], at(3));
        restored.frame = session.frame;
        restored.restore_object_struct_roster_memory(&memory).expect("restore patrol");
        tick(&mut restored, 9);
        assert_eq!(restored.object_runtime_tiles["WALKER"], at(1));
        tick(&mut restored, 17);
        assert_eq!(restored.object_runtime_tiles["WALKER"], at(0));
    }
}

#[test]
fn corner_turn_opens_the_new_lane_before_starting_the_next_stride() {
    let actor = trainer("RUNNER", 1, 2, "SPRITEMOVEDATA_PATROL_CLOCKWISE", 1, 1);
    let mut session = route(vec![actor], TilePosition::new(2, 4));
    tick(&mut session, 9);
    let previous = session.clone();
    tick(&mut session, 1);
    assert_eq!(session.object_facings["RUNNER"], Direction::Down);
    let hit = sight(&session, &previous).expect("turn toward the player");
    assert_eq!(hit.target_tile, TilePosition::new(2, 2));
}

#[test]
fn terrain_that_blocks_an_approach_also_stops_the_patrol() {
    use crate::world::collision::permissions::{CAVE, FLOOR, WALL};
    for collision in [
        [WALL; 4],
        [permissions::HEADBUTT_TREE; 4],
        [permissions::WATER; 4],
        [permissions::HOP_LEFT; 4],
        [permissions::LEFT_WALL; 4],
        [permissions::WARP_PANEL; 4],
        [bridge::NORTH_SOUTH_RAIL; 4],
        [FLOOR, FLOOR, CAVE, WALL],
    ] {
        let actor = trainer("GUARD", 1, 2, "SPRITEMOVEDATA_WALK_LEFT_RIGHT", 2, 0);
        let mut session = route(vec![actor], TilePosition::new(3, 2));
        session.tileset.metatiles.push(MetatileCollision { collision });
        session.map.metatile_ids[6] = 1;
        assert!(session.check_trainer_sight_checked().expect("lane").is_none());
        tick(&mut session, 1);
        let tile = session.object_runtime_tile_by_id("GUARD").expect("trainer");
        assert_eq!(tile, TilePosition::new(1, 2), "terrain {collision:?}");
    }
}

#[test]
fn a_second_patrol_cannot_enter_the_first_walkers_departure_tile() {
    let front = trainer("FRONT", 2, 2, "SPRITEMOVEDATA_WALK_LEFT_RIGHT", 2, 0);
    let rear = trainer("REAR", 1, 2, "SPRITEMOVEDATA_WALK_LEFT_RIGHT", 2, 0);
    let mut session = route(vec![front, rear], TilePosition::new(3, 4));
    tick(&mut session, 10);
    assert_eq!(session.object_runtime_tiles["FRONT"], TilePosition::new(3, 2));
    let rear = session.object_runtime_tile_by_id("REAR").expect("second trainer");
    assert_eq!(rear, TilePosition::new(1, 2));
}
