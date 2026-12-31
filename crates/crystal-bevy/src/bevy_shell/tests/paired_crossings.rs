use super::{badge_trails::load, interior_life::fixture_at_tile};

#[test]
#[ignore = "requires the Shores pack in MN_BADGE_TRAILS_PACK"]
fn itasca_contact_station_is_the_through_trail() {
    use crystal_core::input::GameButton::{A, Down, Left, Right};

    use super::interior_life::{collision, fixture};
    use super::winona::{at, press, travel};

    let (root, runtime) = load();
    let lake = "MnLakeItasca";
    let road = "MnR14C00R00";
    let gate = "MnItascaGatehouse";
    for (map, side) in [(lake, "east"), (road, "west")] {
        let room = &runtime.data().maps[map];
        assert!(!room.attributes.connections.iter().any(|edge| edge.direction == side));
        assert_eq!(runtime.data().map_attributes[map], room.attributes);
    }
    // The route berry must not obstruct either lane. Its old harvest identity
    // remains valid on the south shoulder, including the daily receipt.
    let data = runtime.data();
    let room = &data.maps[road];
    for y in 42..=43 {
        for x in 5..=14 {
            assert_eq!(collision(&runtime, room, (x, y)), Some("FLOOR"));
            assert!(!room.objects.iter().any(|o| (o.x, o.y) == (x as u16, y as u16)));
        }
    }
    const TREE: &str = "FRUITTREE_MN_R14C00R00_7_43";
    const PICK: &str = "MnPick_R14C00R00_7_43";
    let trees: Vec<_> = room.objects.iter().filter(|o| o.script == PICK).collect();
    assert_eq!(trees.len(), 1);
    assert_eq!((trees[0].x, trees[0].y), (15, 45));
    assert_eq!(trees[0].object_identifier.as_deref(), Some(TREE));
    assert_eq!(data.fruit_trees.0[TREE], "MN_BLUEBERRY");
    assert_eq!(
        data.script_field_pickup(road, PICK, 0).expect("native tree script")
            .fruit_tree_id.as_deref(),
        Some(TREE)
    );
    assert_eq!(collision(&runtime, room, (15, 44)), Some("FLOOR"));
    for lane in 0..2 {
        let mut c = fixture(&root, &runtime, road, (6, 42 + lane));
        // No prerequisites. Walk the full width, turn around outside, and
        // enter again. Stop on each mat to catch a misplaced return anchor.
        travel(&mut c, Left, gate, (9, 4 + lane));
        travel(&mut c, Left, gate, (1, 4 + lane));
        travel(&mut c, Left, lake, (42, 24 + lane));
        travel(&mut c, Left, lake, (40, 24 + lane));
        travel(&mut c, Right, gate, (0, 4 + lane));
        travel(&mut c, Right, gate, (8, 4 + lane));
        travel(&mut c, Right, road, (5, 42 + lane));
        travel(&mut c, Right, road, (14, 42 + lane));
        // Leave the existing through-lane assertions intact. Approach the
        // relocated tree by the actual shoulder, then harvest with native A.
        travel(&mut c, Down, road, (14, 44));
        travel(&mut c, Right, road, (15, 44));
        press(&mut c, Down);
        at(&mut c, road, (15, 44));
        assert_eq!(
            c.shell.shell.current_overworld_interaction().expect("reachable tree").script,
            PICK
        );
        let berry = &data.items["MN_BLUEBERRY"];
        let flag = crystal_core::systems::field_items::fruit_tree_collected_flag(TREE);
        let before = c.shell.shell.session().state().bag.quantity(berry);
        assert!(!c.shell.shell.session().state().flags.is_event_flag_set(&flag).expect("daily flag"));
        c.press(A).expect("actual berry harvest");
        assert_eq!(c.shell.shell.session().state().bag.quantity(berry), before + 1);
        assert!(c.shell.shell.session().state().flags.is_event_flag_set(&flag).expect("same daily flag"));
    }
}

#[test]
#[ignore = "requires the Snelling Avenue Fair pack in MN_BADGE_TRAILS_PACK"]
fn route_five_and_the_fair_have_no_crossing_through_the_trees() {
    use crystal_core::input::GameButton::{Left, Right};

    use super::interior_life::fixture;
    use super::winona::{at, press, travel};

    let (root, runtime) = load();
    for lane in 0..2 {
        let road = "MnR05C00R02";
        let fair = "MnStateFairgrounds";
        let mut c = fixture(&root, &runtime, road, (18, 8 + lane));
        // Hold west long enough to cross the entire former approach.
        for _ in 0..24 {
            press(&mut c, Left);
            let world = c.snapshot().expect("Route 5 clearing").overworld;
            assert_eq!(world.map_name, road);
            assert!((16..=18).contains(&world.tile.x));
            assert_eq!(world.tile.y, 8 + lane);
        }
        travel(&mut c, Right, road, (19, 8 + lane));

        let mut c = fixture(&root, &runtime, fair, (93, 64 + lane));
        // The ring fan can spot either lane while we face the trees. Test
        // the retired crossing on a revisit after that battle is complete.
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag("EVENT_MN_FAIR_RING_FAN_DEFEATED", true)
            .expect("completed ring fan battle");
        super::super::mark_runtime_snapshot_dirty(&mut c.shell);
        for _ in 0..4 {
            press(&mut c, Right);
            at(&mut c, fair, (93, 64 + lane));
        }
        travel(&mut c, Left, fair, (92, 64 + lane));
    }
}

#[test]
#[ignore = "requires the paired Headwaters pack in MN_BADGE_TRAILS_PACK"]
fn paired_gate_and_park_crossings() {
    use crystal_core::input::GameButton::{Down, Left, Right, Up};
    let (root, runtime) = load();
    for lane in 0..2 {
        for (start, x, y, key, end, tx, ty) in [
            (
                "MnStPaul",
                28 + lane,
                2,
                Up,
                "MnStateFairgrounds",
                92 + lane,
                69,
            ),
            (
                "MnStateFairgrounds",
                92 + lane,
                69,
                Down,
                "MnStPaul",
                28 + lane,
                2,
            ),
            (
                "MnMinneapolis",
                79,
                36 + lane,
                Right,
                "MnR04C00R00",
                0,
                18 + lane,
            ),
            (
                "MnR04C00R00",
                0,
                18 + lane,
                Left,
                "MnMinneapolis",
                79,
                36 + lane,
            ),
            (
                "MnR04C00R00",
                55,
                18 + lane,
                Right,
                "MnStPaul",
                0,
                48 + lane,
            ),
            ("MnStPaul", 0, 48 + lane, Left, "MnR04C00R00", 55, 18 + lane),
        ] {
            let mut c = fixture_at_tile(&root, &runtime, start, (x, y));
            // The Fair is now ticketed. These paired lanes exercise an
            // already-paid visitor, independently of the native admission
            // test's unpaid, cancellation, insufficient-funds and legacy cases.
            if start == "MnStateFairgrounds" || end == "MnStateFairgrounds" {
                c.shell.shell.session_mut().state_mut().flags
                    .set_event_flag("EVENT_MN_FAIR_ADMISSION_PAID", true)
                    .expect("already paid local crossing fixture");
                super::super::mark_runtime_snapshot_dirty(&mut c.shell);
            }
            let money = c.shell.shell.session().state().money;
            for _ in 0..2 {
                c.press(key).expect("crossing input");
                c.wait_frames(24).expect("settle crossing");
                if c.snapshot().expect("crossing").overworld.map_name != start {
                    break;
                }
            }
            let arrived = c.snapshot().expect("arrival").overworld;
            eprintln!(
                "{start} {x},{y} -> {} {},{}",
                arrived.map_name, arrived.tile.x, arrived.tile.y
            );
            assert_eq!(arrived.map_name, end);
            assert_eq!((arrived.tile.x, arrived.tile.y), (tx, ty));
            assert_eq!(c.shell.shell.session().state().money, money, "no extra crossing charge");
        }
    }
}
