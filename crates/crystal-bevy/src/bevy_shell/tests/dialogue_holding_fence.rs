//! The gray fence keeps shutdown, battle, release and evidence separate.
use std::path::PathBuf;

use crystal_core::input::GameButton;

use super::super::VisibleShellController;
use super::super::northstar_dialogue::acknowledge;
use super::super::northstar_ice_lair::{choice, page, talk};
use super::super::winona::{at, continue_in_place, finish, press, travel};
use super::fixture;

const ROOM: &str = "MnMinneapolisDispatchOffice";
const JOINED: &str = "EVENT_MN_REED_JOINED_ICE";
const POWER: &str = "EVENT_MN_ICE_HOLDING_POWER_OFF";
const ENFORCER: &str = "EVENT_MN_ICE_ENFORCER_DEFEATED";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const NOTE: &str = "EVENT_MN_DISPATCH_NOTE";

fn event(c: &VisibleShellController, id: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(id)
        .expect("holding event")
}

fn gate(c: &VisibleShellController) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .map_block_overrides
        .get(ROOM)
        .and_then(|blocks| blocks.get(&(6, 3)))
        .copied()
        .unwrap_or(0x38)
}

fn capture(c: &mut VisibleShellController, stage: &str) {
    let directory = PathBuf::from(
        std::env::var_os("CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR")
            .expect("isolated actual scene captures"),
    );
    std::fs::create_dir_all(&directory).expect("scene capture directory");
    c.save(directory.join(format!("holding-fence-{stage}.crystalsave")))
        .expect("actual native scene frame");
}

#[test]
#[ignore = "declared rescue prerequisites; requires the current candidate and isolated saves"]
fn overhaul_unanswered_rescue_choice_preserves_no_through_continue() {
    let (root, r, mut c) = fixture(ROOM, (11, 6), &[JOINED, POWER, ENFORCER]);
    talk(&mut c, GameButton::Right);
    let mut owns_choice = false;
    for _ in 0..96 {
        c.wait_frames(128).expect("ordinary prompt presentation");
        if let Some(before) = c
            .shell
            .yes_no_cursor
            .as_ref()
            .map(|cursor| cursor.option_index)
        {
            press(
                &mut c,
                if before == 0 {
                    GameButton::Down
                } else {
                    GameButton::Up
                },
            );
            if c.shell
                .yes_no_cursor
                .as_ref()
                .is_some_and(|cursor| cursor.option_index != before)
            {
                owns_choice = true;
                break;
            }
        }
        press(&mut c, GameButton::A);
    }
    assert!(
        owns_choice,
        "rescue prompt must accept a cursor move before saving"
    );
    if c.shell
        .yes_no_cursor
        .as_ref()
        .expect("owned prompt")
        .option_index
        == 0
    {
        press(&mut c, GameButton::Down);
    }
    assert!(!event(&c, RESCUED) && !event(&c, NOTE));
    assert_eq!(gate(&c), 0x38);
    continue_in_place(&mut c, &root, &r, "overhaul-unanswered-rescue-no");
    assert_eq!(
        c.shell
            .yes_no_cursor
            .as_ref()
            .expect("continued prompt")
            .option_index,
        1
    );
    assert!(!event(&c, RESCUED) && !event(&c, NOTE));
    assert_eq!(gate(&c), 0x38);
    press(&mut c, GameButton::A);
    page(&mut c, "MnMPCellDeclinedText");
    finish(&mut c);
    assert!(!event(&c, RESCUED) && !event(&c, NOTE));
    assert_eq!(gate(&c), 0x38);
    at(&mut c, ROOM, (11, 6));
}

#[test]
#[ignore = "declared rescue prerequisites; requires the gray-fence candidate and isolated saves"]
fn overhaul_holding_fence_requires_shutdown_and_battle_then_opens_on_acknowledgment() {
    for (flags, label) in [
        (vec![JOINED, ENFORCER], "MnNICEPowerLockedText"),
        (vec![JOINED, POWER], "MnMPCellLockedText"),
    ] {
        let (_, r, mut c) = fixture(ROOM, (11, 6), &flags);
        assert_eq!(
            r.data().maps[ROOM].attributes.tileset_name,
            "mn_northstar_holding"
        );
        talk(&mut c, GameButton::Right);
        page(&mut c, label);
        assert_eq!(gate(&c), 0x38);
        assert!(!event(&c, RESCUED) && !event(&c, NOTE));
        press(&mut c, GameButton::Right);
        at(&mut c, ROOM, (11, 6));
        let expected: &[&str] = if label == "MnNICEPowerLockedText" {
            assert!(r.data().maps[ROOM].events.warps.iter().any(|w|
                (w.x,w.y)==(5,2) && w.target_map_constant=="MN_ICE_CARGO_BASEMENT"));
            assert!(r.data().maps["MnIceCargoBasement"].events.warps.iter().any(|w|
                (w.x,w.y)==(23,4) && w.target_map_constant=="MN_ICE_OPERATIONS"));
            assert!(r.data().maps["MnIceOperations"].events.warps.iter().any(|w|
                (w.x,w.y)==(27,18) && w.target_map_constant=="MN_ICE_RELAY_FLOOR"));
            &["northwest loading stair", "CARGO", "breaker", "OPERATIONS", "southeast stairs", "RELAY", "REED", "CELL LOCK"]
        } else {
            &["power is off", "VOSS", "Beat him", "latch again"]
        };
        super::super::winona::cinematic_read(&mut c,label,expected);
        assert_eq!(gate(&c),0x38);
        assert!(!event(&c,RESCUED) && !event(&c,NOTE));
        press(&mut c, GameButton::Right);
        at(&mut c, ROOM, (11, 6));
    }

    let (root, r, mut c) = fixture(ROOM, (11, 6), &[JOINED, POWER, ENFORCER]);
    let before = c.snapshot().expect("declared rescue party and bag");
    talk(&mut c, GameButton::Right);
    choice(&mut c, false);
    finish(&mut c);
    assert_eq!(gate(&c), 0x38);
    assert!(!event(&c, RESCUED) && !event(&c, NOTE));
    capture(&mut c, "closed");
    continue_in_place(&mut c, &root, &r, "overhaul-holding-gate-declined");
    assert_eq!(gate(&c), 0x38);

    talk(&mut c, GameButton::Right);
    choice(&mut c, true);
    page(&mut c, "MnMPCellReleaseText");
    assert_eq!(gate(&c), 0x38);
    assert!(!event(&c, RESCUED) && !event(&c, NOTE));
    capture(&mut c, "release-conversation");
    acknowledge(&mut c, "MS03_RESCUE", "MnMPCellReleaseText", RESCUED);
    finish(&mut c);
    assert_eq!(gate(&c), 5);
    assert!(event(&c, RESCUED) && !event(&c, NOTE));
    let after = c.snapshot().expect("Ellis visibly left by the carpet");
    assert!(
        !after
            .visible_objects
            .iter()
            .any(|o| o.object_identifier.as_deref() == Some("MN_ICE_CAPTIVE_DISPATCHER"))
    );
    assert_eq!(after.party, before.party);
    assert_eq!(after.bag, before.bag);
    capture(&mut c, "open");
    continue_in_place(&mut c, &root, &r, "overhaul-holding-released");
    assert_eq!(gate(&c), 5);
    assert!(event(&c, RESCUED) && !event(&c, NOTE));
    travel(&mut c, GameButton::Right, ROOM, (12, 6));
    travel(&mut c, GameButton::Right, ROOM, (13, 6));
    travel(&mut c, GameButton::Left, ROOM, (12, 6));
    travel(&mut c, GameButton::Left, ROOM, (11, 6));
    talk(&mut c, GameButton::Right);
    page(&mut c, "MnMPCellAlreadyText");
    finish(&mut c);
    assert_eq!(gate(&c), 5);
    assert!(event(&c, RESCUED) && !event(&c, NOTE));
    // Release, departure, Continue and reopening the latch must never grant
    // the separate sketch. Only the actual office desk interaction may do it.
    let desk=r.data().maps[ROOM].events.bg_events.iter()
        .find(|e| e.script=="MnMPDispatchCopy").expect("physical dispatch background event");
    assert_eq!((desk.x,desk.y),(9,11));
    super::super::northstar_ice_lair::walk(&mut c,&r,(10,11));
    talk(&mut c,GameButton::Left);
    page(&mut c,"MnMPDispatchReadText");
    assert!(!event(&c,NOTE));
    acknowledge(&mut c,"MS03_RESCUE","MnMPDispatchReadText",NOTE);
    finish(&mut c);
    assert!(event(&c,RESCUED) && event(&c,NOTE));
    continue_in_place(&mut c,&root,&r,"overhaul-holding-copy-earned");
    talk(&mut c,GameButton::Left);
    page(&mut c,"MnMPDispatchDoneText");
    finish(&mut c);
    assert!(event(&c,RESCUED) && event(&c,NOTE));
}
