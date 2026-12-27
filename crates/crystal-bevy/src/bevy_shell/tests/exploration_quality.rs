//! Local checkpoints for exploration boards and receipts, not a campaign run.
use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::{badge_trails, interior_life, winona};
use crystal_core::world::map::TilePosition;

fn at_board(c: &mut VisibleShellController, (x, y): (i16, i16)) {
    let world = c.shell.shell.session_mut().overworld_mut();
    world.player.tile = TilePosition::new(x, y);
    world.begin_map_object_setup();
    world
        .finish_map_object_setup()
        .expect("local discovery roster");
    mark_runtime_snapshot_dirty(&mut c.shell);
}
fn got(c: &VisibleShellController, name: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(name)
        .expect("exploration receipt")
}
#[test]
#[ignore = "requires current MN_BADGE_TRAILS_PACK with exploration quality materializer"]
fn discovery_lookout_receipts_reward_after_both_and_continue() {
    let (root, runtime) = badge_trails::load();
    let mut c = interior_life::fixture(&root, &runtime, "MnDetroitLakesApproach", (9, 12));
    let item = &runtime.data().items["SILVERPOWDER"];
    let before = c.shell.shell.session().state().bag.quantity(item);
    assert!(interior_life::talk(&mut c, (8, 12)).contains("WILDLIFE TRAIL"));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before);
    at_board(&mut c, (41, 2));
    interior_life::talk(&mut c, (40, 2));
    assert!(got(&c, "EVENT_MN_EXPL_DETROIT_NORTH"));
    assert!(!got(&c, "EVENT_MN_EXPL_DETROIT_SOUTH"));
    at_board(&mut c, (9, 12));
    interior_life::talk(&mut c, (8, 12));
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), before);
    at_board(&mut c, (15, 30));
    interior_life::talk(&mut c, (14, 30));
    assert!(got(&c, "EVENT_MN_EXPL_DETROIT_SOUTH"));
    at_board(&mut c, (9, 12));
    interior_life::talk(&mut c, (8, 12));
    assert!(got(&c, "EVENT_MN_EXPL_DETROIT_CLAIMED"));
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    winona::continue_in_place(&mut c, &root, &runtime, "optional-lookouts-only");
    interior_life::talk(&mut c, (8, 12));
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    let mut c = interior_life::fixture(&root, &runtime, "MnPreservePineEntry", (37, 6));
    let item = &runtime.data().items["DRAGON_FANG"];
    let before = c.shell.shell.session().state().bag.quantity(item);
    interior_life::talk(&mut c, (36, 6));
    assert!(got(&c, "EVENT_MN_EXPL_PINE_FANG"));
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    interior_life::talk(&mut c, (36, 6));
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    for (map, at) in [
        ("MnDetroitLakesApproach", (36, 2)),
        ("MnPreservePineEntry", (34, 2)),
        ("MnRainyRiverIcefields", (58, 28)),
        ("MnFormerShores", (12, 16)),
    ] {
        let wild = &runtime.data().wild_encounters[map];
        let zone = wild.zone_at(at.0, at.1).expect("visible local habitat");
        assert!(zone.id.starts_with("MN_EXPL_"));
        let normal = wild.grass.as_ref().expect("ordinary habitat");
        assert_eq!(zone.grass.day[3], normal.day[6]);
        assert_eq!(zone.grass.night[3], normal.night[6]);
        assert_eq!(zone.grass.morning[3], normal.morning[6]);
    }
}
