//! Independent checkpoint fixtures, never a full campaign traversal.
use super::north_shore_story::choice;
use super::{at, controller, finish, interact, load, press};
use crystal_core::input::GameButton;
use serde_json::json;

#[test]
#[ignore = "requires published Minnesota compiled pack"]
fn route_pacing_portage_and_aid_are_native() {
    let (root, r, _) = load();
    let mut c = controller(
        &root,
        &r,
        &json!({"id":"MnR07C00R00","arrival_core":[4,45],"slot":5}),
        false,
    );
    let target = "MnR07C00R01";
    for _ in 0..7 {
        if c.snapshot().expect("portage step").overworld.map_name == target {
            break;
        }
        press(&mut c, GameButton::Down);
        c.wait_frames(16).expect("connection movement");
    }
    assert_eq!(
        c.snapshot().expect("portage seam").overworld.map_name,
        target
    );
    assert!(at(&mut c).0 == 4 && at(&mut c).1 <= 2);
    for _ in 0..7 {
        if c.snapshot().expect("return step").overworld.map_name == "MnR07C00R00" {
            break;
        }
        press(&mut c, GameButton::Up);
        c.wait_frames(16).expect("connection return");
    }
    assert_eq!(
        c.snapshot().expect("return seam").overworld.map_name,
        "MnR07C00R00"
    );
    // Direct isolated fresh entry: one HP team, decline then accept field aid.
    let mut c = controller(
        &root,
        &r,
        &json!({"id":"MnR07C00R01","arrival_core":[15,30],"slot":5}),
        true,
    );
    for yes in [false, true] {
        interact(&mut c, &r, (14, 30));
        choice(&mut c, yes);
        finish(&mut c);
        let p = c.snapshot().expect("field aid result").party.slots[0]
            .pokemon
            .clone();
        assert_eq!(p.hp, if yes { p.max_hp } else { 1 });
        assert_eq!(
            c.snapshot().expect("aid stays on map").overworld.map_name,
            target
        );
    }
}

#[test]
#[ignore = "requires published Minnesota compiled pack"]
fn route_pacing_coastal_bypass_and_optional_posts_are_native() {
    let (root, r, _) = load();
    // This wooded strip used to be a wall, sending the main coastal walk on
    // a long detour to the west. Walk all three newly joined path blocks.
    let mut c = controller(
        &root,
        &r,
        &json!({"id":"MnR11C00R01","arrival_core":[40,34],"slot":6}),
        false,
    );
    for _ in 0..28 {
        if at(&mut c).1 == 41 {
            break;
        }
        press(&mut c, GameButton::Down);
        c.wait_frames(12).expect("forest cut movement");
    }
    assert_eq!(at(&mut c), (40, 41));
    // Every rerouted ordinary trainer remains a native battle binding.
    for (room, script) in [
        ("MnR07C00R01", "MN_R07_T11"),
        ("MnR11C00R01", "MN_R11_T05"),
        ("MnR03C00R01", "MN_R03_T06"),
    ] {
        let m = &r.data().maps[room];
        let a = m
            .objects
            .iter()
            .find(|a| a.script == script)
            .expect("original optional trainer retained");
        assert_eq!(a.object_type, "OBJECTTYPE_TRAINER");
        assert!(a.radius <= 2);
        assert!(
            m.trainer_scripts.contains_key(script),
            "native battle script {script}"
        );
    }
}
