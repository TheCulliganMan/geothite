//! The first press is free. Every later press must use exactly one Apricorn.
use std::path::PathBuf;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::bag::{BALL_POCKET_CAPACITY, MAX_ITEM_STACK};
use crystal_runtime::CrystalRuntime;

use super::super::{
    FieldPackPocket, VisibleShellController, mark_runtime_snapshot_dirty, selected_vertical_menu,
};
use super::interior_life::fixture;
use super::minneapolis::capture;
use super::northstar_ice_lair::{choice, event, page, talk, walk};
use super::northstar_progression_rewards::native_toss_first_pocket_item;
use super::r10_gallery::{continue_save, press, settle};
use super::winona::{at, travel};

const TOWN: &str = "MnMoorhead";
const PRAIRIE: &str = "MnR16C00R00";
const SAMPLE: &str = "EVENT_MN_RED_RIVER_SAMPLE";
const STAND: (i16, i16) = (21, 16);

fn inventory(c: &VisibleShellController) -> (u16, u16) {
    let shell = &c.shell.shell;
    let bag = &shell.session().state().bag;
    let items = &shell.runtime().data().items;
    (
        bag.quantity(&items["GRN_APRICORN"]),
        bag.quantity(&items["FRIEND_BALL"]),
    )
}

fn open(c: &mut VisibleShellController, free: bool) {
    at(c, TOWN, STAND);
    talk(c, GameButton::Right);
    let offer = if free {
        "MnPressSampleText"
    } else {
        "MnPressTradeText"
    };
    page(c, offer);
    for _ in 0..16 {
        c.wait_frames(96).expect("finish the offer");
        if let Some(menu) = c
            .snapshot()
            .expect("press")
            .ui
            .menu
            .filter(|m| m.window_open)
        {
            let choices = selected_vertical_menu(&menu, &c.shell.menu_cursor).expect("colors");
            let rows = choices
                .options
                .iter()
                .map(|s| s.trim_start_matches(['>', ' ']))
                .collect::<Vec<_>>();
            assert_eq!(rows, ["GREEN FRIEND", "BLUE LURE", "RED LEVEL", "MORE"]);
            return;
        }
        press(c, GameButton::A);
    }
    panic!("press did not offer the color menu");
}

fn green(c: &mut VisibleShellController, free: bool, yes: bool, result: Option<&str>) {
    open(c, free);
    press(c, GameButton::A);
    let question = if free {
        "MnPressGreenFreeText"
    } else {
        "MnPressGreenCostText"
    };
    page(c, question);
    choice(c, yes);
    if let Some(label) = result {
        page(c, label);
    }
    settle(c, "press returns control");
    at(c, TOWN, STAND);
}

#[test]
#[ignore = "requires CRYSTAL_WEST_PACK"]
fn west_moorhead_press_from_route_16_preserves_fruit_and_charges_after_continue() {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_WEST_PACK").expect("western towns pack"));
    let root = AssetRoot::new(path.parent().expect("pack folder"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path).expect("verified western towns"),
    )
    .expect("runtime");

    // Buy the first harvest in town. The full Ball pocket is intentional.
    let mut c = fixture(&root, &runtime, PRAIRIE, (0, 24));
    let state = c.shell.shell.session_mut().state_mut();
    state.money = 500;
    let bag = &mut state.bag;
    let items = &runtime.data().items;
    assert_eq!(items["GRN_APRICORN"].price, 200);
    assert!(bag.add_item(&items["POKE_BALL"], 1).expect("tossable ball"));
    for _ in 1..BALL_POCKET_CAPACITY {
        assert!(
            bag.add_item(&items["ULTRA_BALL"], MAX_ITEM_STACK)
                .expect("fill pocket")
        );
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(32).expect("prairie arrival");

    travel(&mut c, GameButton::Left, TOWN, (31, 12));
    walk(&mut c, &runtime, STAND);
    // Stand just below the press and wait for the gardener's short patrol.
    press(&mut c, GameButton::Down);
    at(&mut c, TOWN, (21, 17));
    let post = crystal_core::world::map::TilePosition::new(21, 18);
    for _ in 0..1024 {
        if c.shell
            .shell
            .session()
            .overworld()
            .visible_object_at_checked(post)
            .expect("gardener's row")
            .is_some()
        {
            break;
        }
        c.wait_frames(1).expect("gardener's step");
    }
    press(&mut c, GameButton::A);
    super::rochester_earned::checkout(&mut c, &runtime, "GRN_APRICORN", 1);
    assert_eq!(inventory(&c), (1, 0));
    walk(&mut c, &runtime, STAND);
    c = capture(c, "CRYSTAL_WEST_FRAMES", "moorhead-garden").expect("optional garden image");
    let before = c.snapshot().expect("before offer").bag;
    open(&mut c, true);
    c = capture(c, "CRYSTAL_WEST_FRAMES", "moorhead-press").expect("optional menu image");
    press(&mut c, GameButton::B);
    settle(&mut c, "cancel color menu");
    assert_eq!(c.snapshot().expect("canceled").bag, before);
    green(&mut c, true, true, Some("MnPressFullText"));
    assert_eq!(c.snapshot().expect("no room").bag, before);
    assert!(!event(&c, SAMPLE));

    native_toss_first_pocket_item(&mut c, &FieldPackPocket::Balls);
    for _ in 0..8 {
        press(&mut c, GameButton::B);
    }
    green(&mut c, true, true, Some("MnPressGreenDoneText"));
    assert_eq!(inventory(&c), (1, 1));
    assert!(event(&c, SAMPLE));

    walk(&mut c, &runtime, (31, 12));
    travel(&mut c, GameButton::Right, PRAIRIE, (0, 24));
    let mut c = continue_save(root, runtime.clone(), &mut c);
    travel(&mut c, GameButton::Left, TOWN, (31, 12));
    walk(&mut c, &runtime, STAND);
    green(&mut c, false, false, None);
    assert_eq!(inventory(&c), (1, 1));
    green(&mut c, false, true, Some("MnPressGreenDoneText"));
    assert_eq!(inventory(&c), (0, 2));
    green(&mut c, false, true, Some("MnPressMissingText"));
    assert_eq!(inventory(&c), (0, 2));
    assert!(event(&c, SAMPLE));
}
