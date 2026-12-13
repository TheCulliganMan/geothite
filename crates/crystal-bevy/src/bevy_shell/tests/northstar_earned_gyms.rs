//! Use the installed hall actors and indexed city doors for the earned party.
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::VisibleShellController;
use super::minnesota_gyms::walk_to;
use super::native_city_ports::city_port;
use super::winona::travel;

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

pub(super) fn arrival(r: &CrystalRuntime, slot: usize) -> (i16, i16) {
    let name = HALLS[slot - 1];
    city_port(r, name.trim_end_matches("Gym"), name).1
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
    let name = HALLS[slot - 1];
    assert_eq!(city_port(r, city, name).0, outside);
    let exit = r.data().maps[name]
        .events
        .warps
        .iter()
        .find(|warp| warp.index == 1)
        .expect("first hall carpet");
    walk_to(c, r, (exit.x, exit.y - 1));
    travel(c, GameButton::Down, city, outside);
}
