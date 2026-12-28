//! Two actual directional crossings and the park arrival scene. The ten
//! false exits are checked natively, not accepted as Guide-only warnings.
use super::interior_life::fixture;
use super::northstar_ice_lair::event;
use super::winona::{cinematic_read, load, press, travel};
use anyhow::Result;
use crystal_core::input::GameButton::{Left, Right};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::{
    map::{Direction, TilePosition},
    movement::MovementMode,
};

#[path = "../../guide_geometry.rs"]
mod geometry;

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK; actual paired Mille Lacs park seam"]
fn route18_mille_lacs_reciprocal_native_lanes_and_original_arrival() -> Result<()> {
    const ROUTE: &str = "MnR18C01R00";
    const PARK: &str = "MnMilleLacs";
    const WELCOME: &str = "EVENT_MN_N2_MILLE_WELCOME";
    let (root, r) = load();
    let data = r.data();
    let route = geometry::room(data, ROUTE)?;
    let park = geometry::room(data, PARK)?;
    let exits = route["seams"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["to"] == PARK)
        .map(|s| {
            (
                s["x"].as_i64().unwrap(),
                s["y"].as_i64().unwrap(),
                s["toX"].as_i64().unwrap(),
                s["toY"].as_i64().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let back = park["seams"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["to"] == ROUTE)
        .map(|s| {
            (
                s["x"].as_i64().unwrap(),
                s["y"].as_i64().unwrap(),
                s["toX"].as_i64().unwrap(),
                s["toY"].as_i64().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(exits, [(15, 10, 0, 12), (15, 11, 0, 13)]);
    assert_eq!(back, [(0, 12, 15, 10), (0, 13, 15, 11)]);
    // Native actual collision retains all interior walking cells adjacent to
    // the false seam, while only the easternmost quadrants become forest.
    for y in [8, 9, 12, 13, 14, 15, 16, 17, 18, 19] {
        let line = route["rows"][y as usize].as_str().unwrap();
        assert_eq!(&line[14 * 4..14 * 4 + 2], "00");
        assert_eq!(&line[15 * 4..15 * 4 + 2], "07");
        let mut old = GameState::reset_wram_for_new_game();
        old.overworld = OverworldMemory::Active {
            map_name: ROUTE.into(),
            tile: TilePosition::new(15, y),
            facing: Direction::Right,
            mode: MovementMode::Normal,
        };
        let mut expected = old.clone();
        let OverworldMemory::Active { tile, .. } = &mut expected.overworld else {
            unreachable!()
        };
        tile.x = 14;
        data.restore_route18_mille_seam_landing(&mut old);
        assert_eq!(old, expected);
        data.restore_route18_mille_seam_landing(&mut old);
        assert_eq!(old, expected, "idempotent local save repair");
    }
    for y in [8, 14, 19] {
        let mut c = fixture(&root, &r, ROUTE, (14, y));
        press(&mut c, Right);
        press(&mut c, Right);
        let s = c.snapshot()?;
        assert_eq!(s.overworld.map_name, ROUTE);
        assert_eq!(
            s.overworld.tile,
            TilePosition::new(14, y),
            "former false seam is now ordinary blocked woodland"
        );
    }
    // Independently enter each real lane, cold-read the original optional
    // park arrival scene, and return using real controller movement.
    for y in [10, 11] {
        let mut c = fixture(&root, &r, ROUTE, (15, y));
        assert!(!event(&c, WELCOME));
        travel(&mut c, Right, PARK, (0, y + 2));
        travel(&mut c, Right, PARK, (1, y + 2));
        cinematic_read(
            &mut c,
            "MnN2OptionalMilleMeetText",
            &["ANGLER: See the", "marked", "ice fishing hole", "DOT is southeast", "DOT counts bites", "want to fish."],
        );
        assert!(event(&c, WELCOME));
        travel(&mut c, Left, PARK, (0, y + 2));
        travel(&mut c, Left, ROUTE, (15, y));
    }
    Ok(())
}
