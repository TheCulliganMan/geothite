use super::{badge_trails::load, interior_life::fixture_at_tile};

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
        }
    }
}
