//! Last Post fixtures start at one mailbox. No travel or story gates are driven.
use std::path::PathBuf;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::bag::{BALL_POCKET_CAPACITY, ITEM_POCKET_CAPACITY, MAX_ITEM_STACK};
use crystal_runtime::CrystalRuntime;

use super::super::{
    FieldPackPocket, VisibleShellController, mark_runtime_snapshot_dirty, selected_vertical_menu,
};
use super::interior_life::fixture;
use super::northstar_progression_rewards::native_toss_first_pocket_item;
use super::r10_gallery::{continue_save, flags, press};
use super::winona::at;

const FIRST: &str = "EVENT_MN_LAST_POST_BALLS";
const DELIVERED: &str = "EVENT_MN_LAST_POST_DELIVERED";
// Map, station, left panel, correct answer, symbol once stamped.
const STOPS: [(&str, &str, i16, &str, u16); 5] = [
    ("MnWinonaStation", "WINONA", 6, "THE MAIL", 65),
    ("MnStPaulUnionDepot", "ST_PAUL", 10, "A BEAN", 66),
    ("MnStCloudStation", "ST_CLOUD", 6, "THE BRIDGE", 67),
    ("MnStaplesStation", "STAPLES", 6, "TWO", 68),
    ("MnDetroitLakesStation", "DETROIT_LAKES", 8, "A NOTCH", 69),
];

fn load() -> (AssetRoot, CrystalRuntime) {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_ECHOES_PACK").expect("Echoes pack"));
    let root = AssetRoot::new(path.parent().expect("pack folder"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path).expect("verified Echoes pack"),
    )
    .expect("Echoes runtime");
    (root, runtime)
}

fn read(c: &mut VisibleShellController, choice: Option<&str>) -> String {
    press(c, GameButton::Up);
    press(c, GameButton::A);
    let mut pages = String::new();
    let mut answer = choice;
    for _ in 0..64 {
        let s = c.snapshot().expect("letterbox");
        if let Some(text) = s.ui.text {
            pages.push_str(&text.label);
            pages.push('\n');
            pages.push_str(&text.asm_text.unwrap_or_default());
            pages.push('\n');
        }
        if s.ui.menu.is_some_and(|m| m.window_open) {
            // The menu can be visible while the printer still owns A/B.
            c.wait_frames(96).expect("finish the postcard question");
            let current = c.snapshot().expect("settled postcard");
            let Some(menu) = current.ui.menu.filter(|m| m.window_open) else {
                continue;
            };
            let choices =
                selected_vertical_menu(&menu, &c.shell.menu_cursor).expect("postcard menu");
            let options = choices
                .options
                .iter()
                .map(|s| s.trim_start_matches(['>', ' ']))
                .collect::<Vec<_>>();
            assert_eq!(&options[3..], ["HINT", "LEAVE"]);
            let selection = answer.take().expect("no second quiz for a stamped card");
            if selection == "B" {
                press(c, GameButton::B);
                continue;
            }
            let row = options
                .iter()
                .position(|s| *s == selection)
                .expect("choice on screen");
            for _ in 0..row {
                press(c, GameButton::Down);
            }
            assert_eq!(
                c.shell
                    .menu_cursor
                    .as_ref()
                    .expect("answer cursor")
                    .option_index,
                row
            );
            press(c, GameButton::A);
            continue;
        }
        if !s.ui.text_window_open && !c.has_pending_script_work() {
            assert_eq!(answer, None, "quiz did not open: {pages}");
            return pages;
        }
        press(c, GameButton::A);
    }
    panic!("letterbox did not release input: {pages}");
}

fn quantity(c: &VisibleShellController, item: &str) -> u16 {
    let shell = &c.shell.shell;
    shell
        .session()
        .state()
        .bag
        .quantity(&shell.runtime().data().items[item])
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PACK"]
fn last_post_all_eighty_local_stamp_combinations_offer_only_missing_stops() {
    let (root, runtime) = load();
    for (map, id, x, correct, _) in STOPS {
        let others = STOPS
            .iter()
            .filter(|s| s.1 != id)
            .map(|s| s.1)
            .collect::<Vec<_>>();
        for mask in 0_u8..16 {
            // Each case is an independent fixture with a different set of
            // *other* stations completed and, when applicable, the first gift.
            let mut c = fixture(&root, &runtime, map, (x, 11));
            let prior = &mut c.shell.shell.session_mut().state_mut().flags;
            let mut missing = None;
            for (bit, &station) in others.iter().enumerate() {
                if mask & (1 << bit) == 0 {
                    missing.get_or_insert(station);
                } else {
                    prior
                        .set_event_flag(&format!("EVENT_MN_LAST_POST_{station}"), true)
                        .expect("other station fixture");
                }
            }
            prior
                .set_event_flag(FIRST, mask != 0)
                .expect("first reward fixture");
            mark_runtime_snapshot_dirty(&mut c.shell);
            c.wait_frames(2).expect("station entry");
            let mut expected = flags(&c);
            expected.0.insert(format!("EVENT_MN_LAST_POST_{id}"));
            expected.0.insert(FIRST.into());
            let reply = read(&mut c, Some(correct));
            assert_eq!(reply.contains("IntroText"), mask == 0, "{id} {mask}");
            assert_eq!(reply.contains("FirstText"), mask == 0, "{id} {mask}");
            assert_eq!(
                reply.contains("FinishText"),
                missing.is_none(),
                "{id} {mask}"
            );
            assert_eq!(reply.contains("GiftText"), missing.is_none(), "{id} {mask}");
            if let Some(next) = missing {
                assert!(
                    reply.contains(&format!("Missing{next}Text")),
                    "{id} {mask}: {reply}"
                );
            } else {
                assert!(!reply.contains("Missing"), "{id} {mask}: {reply}");
                expected.0.insert(DELIVERED.into());
            }
            assert_eq!(quantity(&c, "GREAT_BALL"), if mask == 0 { 2 } else { 0 });
            assert_eq!(quantity(&c, "LEFTOVERS"), u16::from(mask == 15));
            assert_eq!(flags(&c), expected, "{id} {mask}");
            at(&mut c, map, (x, 11));
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PACK"]
fn last_post_every_box_accepts_first_stamp_and_remembers_it() {
    let (root, runtime) = load();
    for (map, id, x, correct, symbol) in STOPS {
        let mut c = fixture(&root, &runtime, map, (x, 11));
        c.wait_frames(2).expect("station entry");
        let mut expected = flags(&c);
        let before = c.snapshot().expect("prior bag").bag;
        let wrong = match id {
            "WINONA" => "THE STEP",
            "ST_PAUL" => "A DAISY",
            "ST_CLOUD" => "THE SUNSET",
            "STAPLES" => "ONE",
            _ => "A CRACK",
        };
        for choice in ["B", "LEAVE", "HINT", wrong] {
            let reply = read(&mut c, Some(choice));
            assert!(reply.contains("IntroText"), "{id}: {reply}");
            if runtime.data().maps[map]
                .scripts
                .contains_key(&format!("MnLastPost{id}AskStoryText"))
            {
                assert!(
                    reply.contains("ELSIE") && reply.contains("AskStoryText"),
                    "{id}: {reply}"
                );
            } else {
                assert!(reply.contains("LAST POST"), "{id}: {reply}");
            }
            assert_eq!(
                reply.contains("HintText"),
                matches!(choice, "HINT") || choice == wrong
            );
            assert_eq!(flags(&c), expected);
            assert_eq!(c.snapshot().expect("unchanged bag").bag, before);
            at(&mut c, map, (x, 11));
        }

        let reply = read(&mut c, Some(correct));
        assert!(
            reply.contains("CardText") && reply.contains("FirstText"),
            "{id}: {reply}"
        );
        let next = if id == "WINONA" { "ST_PAUL" } else { "WINONA" };
        assert!(reply.contains(&format!("Missing{next}Text")), "{reply}");
        expected.0.insert(format!("EVENT_MN_LAST_POST_{id}"));
        expected.0.insert(FIRST.into());
        assert_eq!(flags(&c), expected);
        assert_eq!(quantity(&c, "GREAT_BALL"), 2);
        assert_eq!(quantity(&c, "LEFTOVERS"), 0);

        let mut c = continue_save(root.clone(), runtime.clone(), &mut c);
        let panel = (u16::try_from(x / 2).expect("panel x"), 5);
        assert_eq!(
            c.shell.shell.session().state().map_block_overrides[map].get(&panel),
            Some(&symbol)
        );
        let repeat = read(&mut c, None);
        assert!(repeat.contains("CardText") && !repeat.contains("FirstText"));
        assert_eq!(quantity(&c, "GREAT_BALL"), 2);
        assert_eq!(flags(&c), expected);
        press(&mut c, GameButton::Start);
        assert!(c.shell.start_menu_cursor.is_some());
    }
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PACK"]
fn last_post_final_box_holds_both_gifts_and_pays_once_across_continue() {
    let (root, runtime) = load();
    let (map, id, x, correct, _) = STOPS[2];
    // A four-stamp fixture with both award pockets full. The right half of
    // the panel must be as functional as the left. No later state writes.
    let mut c = fixture(&root, &runtime, map, (x + 1, 11));
    let state = c.shell.shell.session_mut().state_mut();
    for (_, station, _, _, _) in STOPS {
        if station != id {
            state
                .flags
                .set_event_flag(&format!("EVENT_MN_LAST_POST_{station}"), true)
                .expect("upstream stamp fixture");
        }
    }
    for (capacity, filler, bulk) in [
        (ITEM_POCKET_CAPACITY, "POTION", "REPEL"),
        (BALL_POCKET_CAPACITY, "POKE_BALL", "ULTRA_BALL"),
    ] {
        assert!(
            state
                .bag
                .add_item(&runtime.data().items[filler], 1)
                .expect("tossable item")
        );
        for _ in 1..capacity {
            assert!(
                state
                    .bag
                    .add_item(&runtime.data().items[bulk], MAX_ITEM_STACK)
                    .expect("fill award pocket")
            );
        }
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(2).expect("station entry");
    let mut expected = flags(&c);
    expected.0.insert(format!("EVENT_MN_LAST_POST_{id}"));
    let full_bag = c.snapshot().expect("packed bags").bag;
    assert_eq!(full_bag.items.len(), ITEM_POCKET_CAPACITY);
    assert_eq!(full_bag.balls.len(), BALL_POCKET_CAPACITY);
    let reply = read(&mut c, Some(correct));
    assert!(
        reply.contains("BallsFullText") && reply.contains("ItemsFullText"),
        "{reply}"
    );
    assert_eq!(flags(&c), expected);
    assert_eq!(c.snapshot().expect("held gifts").bag, full_bag);
    let mut c = continue_save(root.clone(), runtime.clone(), &mut c);
    for (pocket, claim, receipt) in [
        (FieldPackPocket::Items, DELIVERED, "GiftText"),
        (FieldPackPocket::Balls, FIRST, "FirstText"),
    ] {
        native_toss_first_pocket_item(&mut c, &pocket);
        for _ in 0..8 {
            press(&mut c, GameButton::B);
        }
        let retry = read(&mut c, None);
        assert!(retry.contains(receipt), "{retry}");
        expected.0.insert(claim.into());
        assert_eq!(flags(&c), expected);
        assert_eq!(quantity(&c, "LEFTOVERS"), 1);
        c = continue_save(root.clone(), runtime.clone(), &mut c);
    }
    let after = read(&mut c, None);
    assert!(after.contains("EpilogueText") && !after.contains("GiftText"));
    assert_eq!(quantity(&c, "LEFTOVERS"), 1);
    assert_eq!(quantity(&c, "GREAT_BALL"), 2);
    assert_eq!(flags(&c), expected);
}
