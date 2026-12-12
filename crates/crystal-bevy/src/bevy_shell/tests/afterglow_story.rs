//! Isolated fairground conversations and the family photograph.
use std::path::PathBuf;
use std::sync::OnceLock;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::systems::time::GameDate;
use crystal_runtime::CrystalRuntime;

use super::super::{VisibleShellController, keepsakes_album, mark_runtime_snapshot_dirty};
use super::interior_life;
use super::northstar_ice_lair::{choice, event, page, talk};
use super::r10_gallery::{continue_save, settle};

const GROUNDS: &str = "MnStateFairgrounds";
const ROAST: &str = "EVENT_MN_FAIR_ROAST";
const HERD: &str = "EVENT_MN_FAIR_HERD";
const SKY: &str = "EVENT_MN_FAIR_SKY";
const ENCORE: &str = "EVENT_MN_FAIR_ENCORE";
const DUET: &str = "EVENT_MN_FAIR_DUET";
const FAMILY: &str = "EVENT_MN_FAIR_FAMILY";

fn pack() -> &'static (AssetRoot, CrystalRuntime) {
    static INPUT: OnceLock<(AssetRoot, CrystalRuntime)> = OnceLock::new();
    INPUT.get_or_init(|| {
        let path =
            PathBuf::from(std::env::var_os("CRYSTAL_AFTERGLOW_PACK").expect("Afterglow pack"));
        let root = AssetRoot::new(path.parent().expect("pack directory"));
        let loaded =
            read_loaded_verified_compiled_game_pack(path).expect("verified Afterglow pack");
        let runtime =
            CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("Afterglow runtime");
        (root, runtime)
    })
}

fn fixture(at: (i16, i16), events: &[&str]) -> VisibleShellController {
    let (root, runtime) = pack();
    let mut c = interior_life::fixture(root, runtime, GROUNDS, at);
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for flag in events {
        flags.set_event_flag(flag, true).expect("fair fixture flag");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c
}

fn midday_visit(tile: (i16, i16), flags: &[&str]) -> VisibleShellController {
    // A map entry loads the scheduled guests once. Advancing the clock in
    // place keeps the previous crowd, so assemble the noon entry roster here.
    let mut c = fixture(tile, flags);
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    state
        .time
        .update_server_datetime(GameDate::new(2000, 1, 1), 12, 0, 0);
    world.set_time(state.time.registers.hours, state.time.time_of_day);
    *world = world.clone().with_event_flag_memory(&state.flags);
    c
}

fn scene(c: &mut VisibleShellController, label: &str, expected: Option<usize>) {
    page(c, label);
    let snapshot = c.snapshot().expect("fair conversation");
    assert_eq!(
        keepsakes_album::visible_scene(&snapshot, &c.shell),
        expected,
        "{label}"
    );
}

#[test]
#[ignore = "requires CRYSTAL_AFTERGLOW_PACK"]
fn afterglow_garden_and_lookout_have_one_time_finds() {
    let (root, runtime) = pack();
    for (sign, text, spot, flag) in [
        (
            (4, 11),
            "MnGlowGardenText",
            (14, 5),
            "EVENT_MN_FAIR_STAR_WISH",
        ),
        (
            (90, 11),
            "MnGlowLookoutText",
            (92, 7),
            "EVENT_MN_FAIR_LEMONADE_COOLER",
        ),
    ] {
        let mut c = fixture(sign, &[]);
        talk(&mut c, GameButton::Up);
        page(&mut c, text);
        settle(&mut c, text);
        let mut c = fixture(spot, &[]);
        assert!(!event(&c, flag));
        let before = c.snapshot().expect("empty hands").bag;
        talk(&mut c, GameButton::Up);
        settle(&mut c, flag);
        assert!(event(&c, flag));
        let reward = c.snapshot().expect("found item").bag;
        assert_ne!(before, reward);
        let mut c = continue_save(root.clone(), runtime.clone(), &mut c);
        talk(&mut c, GameButton::Up);
        settle(&mut c, flag);
        assert!(event(&c, flag));
        assert_eq!(c.snapshot().expect("return visit").bag, reward);
    }
}

#[test]
#[ignore = "requires CRYSTAL_AFTERGLOW_PACK"]
fn afterglow_neighbors_remember_only_their_own_activity() {
    // Approach the Midway guest from the side, outside Max's sight line on row 27.
    for (tile, facing, win, before, after, print) in [
        (
            (11, 26),
            GameButton::Right,
            SKY,
            "MnFairMazeGuest070Text",
            "MnGlowSkyText",
            20,
        ),
        (
            (57, 14),
            GameButton::Up,
            ROAST,
            "MnFairMazeGuest052Text",
            "MnGlowRoastText",
            18,
        ),
        (
            (11, 56),
            GameButton::Up,
            HERD,
            "MnFairBarnExplorerText",
            "MnGlowHerdText",
            19,
        ),
    ] {
        let others: Vec<_> = [SKY, ROAST, HERD]
            .into_iter()
            .filter(|flag| *flag != win)
            .collect();
        let mut c = midday_visit(tile, &others);
        talk(&mut c, facing);
        scene(&mut c, before, None);
        settle(&mut c, before);
        assert!(!event(&c, win));

        let mut c = midday_visit(tile, &[win]);
        talk(&mut c, facing);
        scene(&mut c, after, Some(print));
        settle(&mut c, after);
        assert!(event(&c, win));
        assert!(!event(&c, FAMILY));
    }
}

#[test]
#[ignore = "requires CRYSTAL_AFTERGLOW_PACK"]
fn afterglow_kid_preserves_both_endings_until_all_four_events() {
    for (flags, label) in [
        (&[SKY, ROAST, HERD][..], "MnFairBalloonKidText"),
        (&[ENCORE, ROAST, HERD], "MnGrandKidSoloText"),
        (&[ENCORE, SKY, HERD, DUET], "MnGrandKidDuetText"),
        (&[ENCORE, SKY, ROAST], "MnGrandKidSoloText"),
    ] {
        let mut c = fixture((24, 43), flags);
        talk(&mut c, GameButton::Up);
        scene(&mut c, label, None);
        settle(&mut c, label);
        assert!(!event(&c, FAMILY));
    }
}

#[test]
#[ignore = "requires CRYSTAL_AFTERGLOW_PACK"]
fn afterglow_family_can_decline_then_keep_one_photo_across_continue() {
    let (root, runtime) = pack();
    let mut c = fixture((24, 43), &[SKY, ROAST, HERD, ENCORE, DUET]);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnGlowInviteText");
    choice(&mut c, false);
    scene(&mut c, "MnGlowLaterText", None);
    c = continue_save(root.clone(), runtime.clone(), &mut c);
    assert!(!event(&c, FAMILY));
    let before = c.snapshot().expect("declined invitation");
    assert!(
        !keepsakes_album::unlocked(&before)
            .iter()
            .any(|m| m.scene == 21)
    );

    talk(&mut c, GameButton::Up);
    page(&mut c, "MnGlowInviteText");
    choice(&mut c, true);
    scene(&mut c, "MnGlowPhotoText", Some(21));
    page(&mut c, "MnGlowKeepText");
    c = continue_save(root.clone(), runtime.clone(), &mut c);
    for flag in [FAMILY, ROAST, HERD, SKY, ENCORE, DUET] {
        assert!(event(&c, flag), "{flag}");
    }
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnGlowReturnText");
    settle(&mut c, "return visit");
    let after = c.snapshot().expect("family photograph");
    let photos = keepsakes_album::unlocked(&after);
    assert_eq!(photos.len(), keepsakes_album::unlocked(&before).len() + 1);
    assert_eq!(photos.iter().filter(|m| m.scene == 21).count(), 1);
    assert_eq!(before.bag, after.bag);
}
