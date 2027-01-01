//! Isolated post-Hale fixture. The radio, hatch, battle and rescue use native input.
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::minnesota_research_access::choices;
use super::super::northstar_ice_lair::{actions, choice, event, page, save, talk, walk};
use super::super::winona::{at, finish, press, travel};
use super::{setup, won};
use crate::bevy_shell::{VisibleShellController, visible_field_dialogue_is_entirely_consumed};

const SHELTER: &str = "MnBoundaryWatersSurveyShelter";
const INTAKE: &str = "MnBoundaryIntake";
const LINK: &str = "EVENT_MN_ARC_LINK_SENT";
const DRILL: &str = "EVENT_MN_VERDIGRIM_DRILL_STOPPED";
const OUTLET: &str = "EVENT_MN_VERDIGRIM_OUTLET_CLOSED";
const BYPASS: &str = "EVENT_MN_VERDIGRIM_CLEAN_BYPASS";
const RELEASED: &str = "EVENT_MN_KETTLURK_RELEASED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

fn block(c: &VisibleShellController, x: i16, y: i16) -> u16 {
    c.shell
        .shell
        .session()
        .overworld()
        .map
        .metatile_at(x, y)
        .expect("intake fixture inside the map")
}

fn actor_at(c: &VisibleShellController, id: &str, expected: (i16, i16)) {
    let world = c.shell.shell.session().overworld();
    let tile = world.object_runtime_tile_by_id(id).expect("rescue actor");
    assert_eq!((tile.x, tile.y), expected, "{id}");
}

fn operate(c: &mut VisibleShellController, r: &CrystalRuntime, tile: (i16, i16), flag: &str) {
    walk(c, r, tile);
    talk(c, GameButton::Up);
    choice(c, false);
    finish(c);
    at(c, INTAKE, tile);
    assert!(!event(c, flag), "declined control advanced {flag}");
    talk(c, GameButton::Up);
    choice(c, true);
}

fn lift_step(c: &mut VisibleShellController) {
    page(c, "MnLifeBootAskText");
    for _ in 0..16 {
        c.wait_frames(128).expect("Iver's rescue prompt");
        let s = c.shell.shell.presentation_snapshot().expect("rope menu");
        if c.shell.menu_cursor.is_some()
            && visible_field_dialogue_is_entirely_consumed(&c.shell, &s)
        {
            choices::select(c, Some("LIFT THE STEP"));
            page(c, "MnLifeLiftText");
            return;
        }
        press(c, GameButton::A);
    }
    panic!("Iver's rescue menu did not take input");
}

#[test]
#[ignore = "requires current CRYSTAL_WINONA_TEST_PACK and isolated CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR"]
fn boundary_intake_radio_controls_escape_and_return() {
    let (root, r, mut c) = setup(
        SHELTER,
        (13, 7),
        &[("VOYAGEAR", 70), ("BOREALYNX", 70), ("MESABLAST", 70)],
        &[
            "EVENT_MN_LIGHTHOUSE_SIGNAL",
            "EVENT_MN_SURVEY_CHIEF_DEFEATED",
        ],
        7,
    );
    // The closed shutter blocks the stair. Only the radio has a read event.
    assert_eq!(block(&c, 6, 4), 0x0b);
    press(&mut c, GameButton::Down);
    press(&mut c, GameButton::Down);
    at(&mut c, SHELTER, (13, 7));
    walk(&mut c, &r, (12, 4));
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnArcLinkText");
    assert!(!event(&c, LINK));
    page(&mut c, "MnArcLinkAfterText");
    finish(&mut c);
    c = save(&mut c, &root, &r, "boundary-radio");
    assert!(event(&c, LINK));
    assert_eq!(block(&c, 6, 4), 0x0a);
    walk(&mut c, &r, (13, 7));
    travel(&mut c, GameButton::Down, INTAKE, (4, 19));
    for _ in 0..8 {
        press(&mut c, GameButton::Up);
        if c.snapshot().expect("intake landing").ui.text_window_open {
            break;
        }
    }
    page(&mut c, "MnArcIntakeSeenText");
    at(&mut c, INTAKE, (18, 9));
    choice(&mut c, true);
    page(&mut c, "MnVerdigrimGreenText");
    finish(&mut c);
    at(&mut c, INTAKE, (19, 11));
    assert!(event(&c, "EVENT_MN_VERDIGRIM_COUNTER_CURRENT"));
    let green = block(&c, 10, 6);
    assert_ne!(green, 0x40);
    assert!((10..15).all(|x| block(&c, x, 6) == green));

    walk(&mut c, &r, (17, 12));
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnVerdigrimDeniedText");
    finish(&mut c);
    assert!(!event(&c, DRILL));
    walk(&mut c, &r, (14, 9));
    talk(&mut c, GameButton::Right);
    choice(&mut c, true);
    won(&mut c, &r, "MN_REED_BOUNDARY");
    assert!(event(&c, "EVENT_MN_REED_BOUNDARY_DEFEATED"));
    assert!(!event(&c, RELEASED) && !event(&c, RESTORED));

    for (tile, flag, stage) in [
        ((17, 12), DRILL, "boundary-drill"),
        ((21, 20), OUTLET, "boundary-outlet"),
    ] {
        operate(&mut c, &r, tile, flag);
        finish(&mut c);
        c = save(&mut c, &root, &r, stage);
        assert!(event(&c, flag), "lost {flag} on Continue");
        assert_eq!(block(&c, tile.0 / 2, tile.1 / 2 - 1), 0x44);
        assert!(!event(&c, BYPASS) && !event(&c, RELEASED));
    }
    operate(&mut c, &r, (13, 12), BYPASS);
    page(&mut c, "MnVerdigrimBypassDoneText");
    c = super::super::minneapolis::capture(c, "CRYSTAL_RESCUE_CAPTURE", "clean-water")
        .expect("intake release");
    at(&mut c, INTAKE, (19, 11));
    assert!(event(&c, BYPASS));
    page(&mut c, "MnArcIntakeOpenText");
    assert_eq!(block(&c, 10, 4), 7);
    actor_at(&c, "MN_ARC_KETTLURK", (23, 7));
    page(&mut c, "MnArcIntakeEscapeText");
    actor_at(&c, "MN_ARC_KETTLURK", (22, 13));
    assert!(!event(&c, RELEASED));
    page(&mut c, "MnEchoesCurrentText");
    assert!(event(&c, RELEASED));
    actions::ROPE.show(&mut c);
    actor_at(&c, "MN_ARC_INTAKE_IVY", (9, 15));
    actor_at(&c, "MN_ARC_INTAKE_FINN", (11, 15));
    actions::ROPE.pick(&mut c, "GO ALONE");
    lift_step(&mut c);
    page(&mut c, "MnLifeHaulText");
    page(&mut c, "MnArcIntakeCrewText");
    at(&mut c, INTAKE, (13, 15));
    page(&mut c, "MnArcIntakeDoneText");
    assert!(!event(&c, RESTORED));
    finish(&mut c);
    c = save(&mut c, &root, &r, "boundary-clear");
    at(&mut c, INTAKE, (13, 15));
    assert!(event(&c, RESTORED) && event(&c, "EVENT_MN_VERDIGRIM_CONTAINED"));
    walk(&mut c, &r, (4, 18));
    travel(&mut c, GameButton::Right, SHELTER, (12, 7));
    walk(&mut c, &r, (13, 7));
    travel(&mut c, GameButton::Down, INTAKE, (4, 19));
    assert_eq!(block(&c, 10, 4), 7);
    assert_eq!(block(&c, 6, 5), 0x45);
    assert!((10..13).all(|x| block(&c, x, 6) == 0x40));
    assert!((13..15).all(|x| block(&c, x, 6) == green));
    walk(&mut c, &r, (4, 18));
    travel(&mut c, GameButton::Right, SHELTER, (12, 7));
    assert!(event(&c, RESTORED) && !c.has_pending_script_work());
}
