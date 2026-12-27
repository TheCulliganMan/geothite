//! Use the installed hall actors and indexed city doors for the earned party.
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::VisibleShellController;
use super::minnesota_gyms::walk_to;
use super::winona::{enter_room, travel};

const HALLS: [&str; 8] = [
    "MnRochesterGym",
    "MnMankatoGym",
    "MnMinneapolisGym",
    "MnStPaulGym",
    "MnStCloudGym",
    "MnBrainerdGym",
    "MnBemidjiGym",
    "MnDuluthGym",
];

/// Ordinary building entry is not a script warp: a hall's native paired
/// entrance carpet can differ from the indexed passive arrival by two tiles.
/// Stop the real D-pad input as soon as the intended gym is actually loaded.
/// The callers still have to approach the real guide/trainers, solve the
/// authored facility, and earn every victory using their carried party.
pub(super) fn enter(c: &mut VisibleShellController, slot: usize) {
    let name = HALLS[slot - 1];
    enter_room(c, GameButton::Up, name);
}

fn actor(r: &CrystalRuntime, room: &str, script: &str) -> (u16, u16) {
    let object = r.data().maps[room]
        .objects
        .iter()
        .find(|object| object.script == script)
        .expect("installed hall actor");
    (object.x, object.y)
}

pub(super) fn guide(r: &CrystalRuntime, slot: usize) -> (u16, u16) {
    let name = HALLS[slot - 1];
    actor(r, name, &format!("{name}Guide"))
}

pub(super) fn opponent(r: &CrystalRuntime, slot: usize, id: &str) -> (u16, u16) {
    let name = HALLS[slot - 1];
    if id == format!("MN_GYM_{slot}") {
        actor(r, name, &format!("{name}Leader"))
    } else {
        actor(r, name, id)
    }
}

pub(super) fn leave(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    slot: usize,
    city: &str,
    outside: (i16, i16),
) {
    use crystal_core::world::collision::{directional_warp_facing, sample_collision};
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::session::WarpTrigger;
    let name = HALLS[slot - 1];
    let exit = {
        let world = c.shell.shell.session().overworld();
        assert_eq!(world.map.name, name, "must leave the actual gym");
        let (warp, tile, permission) = world
            .map_events
            .warps
            .iter()
            .find_map(|warp| {
                let tile =
                    TilePosition::new(i16::try_from(warp.x).ok()?, i16::try_from(warp.y).ok()?);
                let permission = sample_collision(&world.map, &world.tileset, tile)?.permission;
                (super::interior_life::target_name(r, &warp.target_map_constant) == city
                    && directional_warp_facing(permission) == Some(Direction::Down))
                .then_some((warp, tile, permission))
            })
            .expect("actual loaded gym exit carpet");
        let landing = r
            .data()
            .resolve_warp_transition(&WarpTrigger {
                map_name: name.into(),
                tile,
                permission,
                warp: warp.clone(),
            })
            .expect("native indexed gym return")
            .destination;
        assert_eq!(landing.map_name, city);
        assert_eq!(
            (landing.tile.x, landing.tile.y),
            outside,
            "actual corresponding city sidewalk"
        );
        (warp.x, warp.y - 1)
    };
    walk_to(c, r, exit);
    travel(c, GameButton::Down, city, outside);
}
