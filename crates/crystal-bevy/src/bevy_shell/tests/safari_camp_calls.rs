//! The ranger, markers, return trip and reward use production input.
//! Local placement skips travel. Only the separate guide cases seed calls.

use crystal_assets::boundary_calls::{CAMPS, REWARDED};
use crystal_core::input::GameButton;
use crystal_core::models::bag::ITEM_POCKET_CAPACITY;
use crystal_core::models::item::ITEM_POCKET_ITEM;
use crystal_core::systems::field_moves::CANOE_ITEM;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::systems::safari::ADMISSION_FEE;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_runtime::CrystalRuntime;

use super::super::northstar_progression_rewards::native_toss_first_pocket_item;
use super::super::r10_gallery::settle;
use super::{active, continue_save, fixture, load, press};
use crate::bevy_shell::{
    FieldPackPocket, VisibleShellController, mark_runtime_snapshot_dirty,
    reset_visible_navigation_state, visible_field_dialog_pages,
};

const CAMP: &str = "MnBoundaryWaters";
const GIFT: &str = "MYSTIC_WATER";

#[test]
#[ignore = "requires the Boundary Waters edition in CRYSTAL_INTERIOR_PACK"]
fn journal_map_browses_camps_and_returns_to_the_guide() -> anyhow::Result<()> {
    use crate::bevy_shell::northstar_journal::Section;
    use crate::bevy_shell::{
        StartMenuOption, VisibleTrainerCardPage, visible_start_menu_options,
        visible_trainer_card_entries,
    };
    use GameButton::{A, B, Down, Left, Right, Start, Up};
    let (root, runtime, _) = load();
    let mut c = fixture(&root, &runtime, CAMP, (46, 38));
    c.press(Start)?;
    let initial = c.snapshot()?;
    let index = visible_start_menu_options(&c.shell, &initial)
        .iter()
        .position(|o| *o == StartMenuOption::Journal)
        .expect("Journal option");
    for _ in 0..index {
        c.press(Down)?;
    }
    for (button, section) in [
        (A, Section::Waters(0)),
        (Down, Section::Waters(1)),
        (Up, Section::Waters(0)),
        (Up, Section::Waters(4)),
        (Right, Section::Trail),
        (Left, Section::Waters(0)),
    ] {
        c.press(button)?;
        let snapshot = c.snapshot()?;
        assert_eq!(
            c.shell.trainer_card_page,
            VisibleTrainerCardPage::Journal(section)
        );
        let lines = visible_trainer_card_entries(&snapshot, &c.shell);
        assert_eq!(lines[0], section.title());
        if matches!(section, Section::Waters(_)) {
            assert_eq!(lines[1], "CALLS 0/4");
            assert!(lines.iter().any(|s| s == "REED / UNHEARD"));
        }
    }
    c.press(B)?;
    let after = c.snapshot()?;
    assert_eq!(after.overworld, initial.overworld);
    assert_eq!(after.trainer.money, initial.trainer.money);
    assert!(after.safari.is_none());
    Ok(())
}

fn place(c: &mut VisibleShellController, runtime: &CrystalRuntime, map: &str, x: i16, y: i16) {
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    runtime
        .data()
        .transition_overworld_session(
            state,
            world,
            map,
            TilePosition::new(x, y),
            SpawnMemoryUpdate::Preserve,
            &runtime.music_ids(),
        )
        .expect("local camp fixture");
    reset_visible_navigation_state(&mut c.shell);
    mark_runtime_snapshot_dirty(&mut c.shell);
}

fn flag(c: &VisibleShellController, event: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(event)
        .expect("camp event")
}

fn reward(c: &VisibleShellController) -> (bool, u16) {
    let item = &c.shell.shell.runtime().data().items[GIFT];
    (
        flag(c, REWARDED),
        c.shell.shell.session().state().bag.quantity(item),
    )
}

fn read(c: &mut VisibleShellController) {
    c.wait_frames(16).expect("settle arrival");
    let origin = c.snapshot().expect("arrival").overworld;
    for _ in 0..4 {
        if c.snapshot().expect("face sign").overworld.facing == Direction::Up {
            break;
        }
        press(c, GameButton::Up);
    }
    let facing = c.snapshot().expect("ready to read").overworld;
    assert_eq!(facing.tile, origin.tile, "moved at {}", origin.map_name);
    assert_eq!(facing.facing, Direction::Up, "{}", origin.map_name);
    press(c, GameButton::A);
    let s = c.snapshot().expect("camp text");
    assert!(
        s.ui.text_window_open || visible_field_dialog_pages(&s, &c.shell).is_some(),
        "no dialogue at {} {:?}, facing {:?}, pending script {}, notice {:?}",
        origin.map_name,
        origin.tile,
        s.overworld.facing,
        c.has_pending_script_work(),
        c.shell.field_notice,
    );
}

#[test]
#[ignore = "requires the Boundary Waters camp calls edition in CRYSTAL_INTERIOR_PACK"]
fn four_calls_survive_continue_and_earn_one_gift_after_return() {
    let (root, runtime, _) = load();
    let mut c = fixture(&root, &runtime, CAMP, (30, 10));
    let state = c.shell.shell.session_mut().state_mut();
    state.money = ADMISSION_FEE;
    assert!(
        state
            .bag
            .add_item(&runtime.data().items[CANOE_ITEM], 1)
            .expect("canoe")
    );
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    assert!(c.snapshot().expect("ranger").safari_prompt.is_some());
    press(&mut c, GameButton::A);
    assert_eq!(c.shell.shell.session().state().money, 0);
    let permit = active(&mut c);

    // Visit in reverse order so the guide's hint sequence cannot be a prerequisite.
    for camp in CAMPS.iter().rev() {
        let event = camp.flag;
        let marker = runtime.data().maps[camp.map]
            .events
            .bg_events
            .iter()
            .find(|sign| sign.script == camp.marker)
            .expect("native listening post");
        assert_eq!([marker.x, marker.y], camp.tile);
        let x = i16::try_from(marker.x).expect("local marker x");
        let y = i16::try_from(marker.y).expect("local marker y");
        place(&mut c, &runtime, camp.map, x, y + 1);
        read(&mut c);
        assert!(
            !flag(&c, event),
            "opening the marker credited {event} early"
        );
        settle(&mut c, event);
        assert!(flag(&c, event), "did not record {event}");
        assert_eq!(active(&mut c), permit, "listening changed the trip budget");
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        assert!(flag(&c, event), "Continue lost {event}");
        let before = c.snapshot().expect("first listen");
        read(&mut c);
        settle(&mut c, "repeat listen");
        let after = c.snapshot().expect("heard again");
        assert_eq!(
            after.progression.active_event_flags,
            before.progression.active_event_flags
        );
        assert_eq!(after.bag, before.bag);
        assert_eq!(active(&mut c), permit);
    }

    place(&mut c, &runtime, "MnBoundarySafariC00R02", 10, 8);
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    assert!(c.snapshot().expect("return ranger").safari_prompt.is_some());
    press(&mut c, GameButton::A);
    let returned = c.snapshot().expect("free basecamp");
    assert!(returned.safari.is_none());
    assert_eq!(returned.overworld.map_name, CAMP);
    assert_eq!(reward(&c), (false, 0));
    place(&mut c, &runtime, CAMP, 46, 38);
    read(&mut c);
    settle(&mut c, "guide gives the reward");
    assert_eq!(reward(&c), (true, 1));
    c = continue_save(root, runtime, &mut c);
    read(&mut c);
    settle(&mut c, "already collected");
    assert_eq!(reward(&c), (true, 1));
    assert!(!flag(&c, "EVENT_MN_SURVEY_RESTORED"));
}

#[test]
#[ignore = "requires the Boundary Waters camp calls edition in CRYSTAL_INTERIOR_PACK"]
fn guide_requires_every_call_and_defers_the_gift_if_the_pack_is_full() {
    let (root, runtime, _) = load();
    for missing in CAMPS {
        let mut c = fixture(&root, &runtime, CAMP, (46, 38));
        let state = c.shell.shell.session_mut().state_mut();
        for camp in CAMPS {
            if camp.flag != missing.flag {
                state
                    .flags
                    .set_event_flag(camp.flag, true)
                    .expect("three prior calls");
            }
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        read(&mut c);
        settle(&mut c, "guide hint");
        assert!(!flag(&c, missing.flag), "guide supplied the missing call");
        assert_eq!(reward(&c), (false, 0), "gift without {}", missing.name);
    }

    let mut c = fixture(&root, &runtime, CAMP, (46, 38));
    let state = c.shell.shell.session_mut().state_mut();
    for camp in CAMPS {
        state
            .flags
            .set_event_flag(camp.flag, true)
            .expect("completed camp survey");
    }
    assert!(
        state
            .bag
            .add_item(&runtime.data().items["POTION"], 1)
            .expect("tossable first slot")
    );
    let fillers = runtime
        .data()
        .items
        .iter()
        .filter(|(id, item)| {
            item.pocket == ITEM_POCKET_ITEM && !matches!(id.as_str(), "POTION" | GIFT)
        })
        .take(ITEM_POCKET_CAPACITY - 1);
    for (_, item) in fillers {
        assert!(state.bag.add_item(item, 1).expect("fill item pocket"));
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let full = c.snapshot().expect("full pocket").bag;
    assert_eq!(full.items.len(), ITEM_POCKET_CAPACITY);
    read(&mut c);
    settle(&mut c, "deferred reward");
    assert_eq!(reward(&c), (false, 0));
    assert_eq!(c.snapshot().expect("no lost items").bag, full);
    c = continue_save(root, runtime, &mut c);
    native_toss_first_pocket_item(&mut c, &FieldPackPocket::Items);
    for _ in 0..8 {
        press(&mut c, GameButton::B);
    }
    assert_eq!(
        c.snapshot().expect("one open slot").bag.items.len(),
        ITEM_POCKET_CAPACITY - 1
    );
    read(&mut c);
    settle(&mut c, "collect on retry");
    assert_eq!(reward(&c), (true, 1));
}
