//! Isolated Fair fixtures. No campaign or player save is needed.
use std::path::PathBuf;
use std::sync::OnceLock;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::{
    StartMenuOption, VisibleShellController, keepsakes_album, keepsakes_phone,
    mark_runtime_snapshot_dirty, visible_start_menu_options,
};
use super::interior_life;
use super::northstar_ice_lair::{actions, choice, event, page, talk, walk};
use super::r10_gallery::{continue_save, settle};
use super::winona::press;

const SHOW: &str = "MnFairGrandstand";
const GROUNDS: &str = "MnStateFairgrounds";
const FIDDLE: &str = "EVENT_MN_FAIR_FIDDLE";
const CHORUS: &str = "EVENT_MN_FAIR_CHORUS";
const ENCORE: &str = "EVENT_MN_FAIR_ENCORE";
const DUET: &str = "EVENT_MN_FAIR_DUET";
const CARD: &str = "EVENT_MN_FAIR_PRIZE_CLAIMED";
const STAMPS: [&str; 3] = [
    "EVENT_MN_FAIR_BARN_STAMP",
    "EVENT_MN_FAIR_DAIRY_STAMP",
    "EVENT_MN_FAIR_MIDWAY_STAMP",
];

fn load() -> &'static (AssetRoot, CrystalRuntime) {
    static INPUT: OnceLock<(AssetRoot, CrystalRuntime)> = OnceLock::new();
    INPUT.get_or_init(|| {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_GRANDSTAND_PACK").expect("Fair pack"));
        let root = AssetRoot::new(path.parent().expect("parent directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(&path).expect("verified Grandstand pack"),
        )
        .expect("Grandstand runtime");
        (root, runtime)
    })
}

#[cfg(not(feature = "voxel-view"))]
#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_keeps_the_native_view_with_any_saved_preference() {
    use super::super::renderer_policy::RendererPolicy;

    let (_, runtime) = load();
    let policy = RendererPolicy::for_runtime(runtime);
    assert!(!policy.voxel_allowed);
    for preference in [None, Some(false), Some(true)] {
        assert!(!policy.initial_view(preference));
    }
}

fn setup(map: &str, tile: (i16, i16), events: &[&str]) -> VisibleShellController {
    let (root, runtime) = load();
    let mut c = interior_life::fixture(root, runtime, map, tile);
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for key in events {
        flags.set_event_flag(key, true).expect("fixture flag");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c
}

fn photo(c: &mut VisibleShellController, expected: Option<usize>) {
    let snapshot = c.snapshot().expect("dialogue");
    assert_eq!(
        keepsakes_album::visible_scene(&snapshot, &c.shell),
        expected
    );
}

fn answer(c: &mut VisibleShellController, label: &str, yes: bool) {
    page(c, label);
    choice(c, yes);
}

fn beacon() -> bool {
    use crystal_assets::northstar_friend::{
        BEACON, BEACON_V2, BEACON_V3, BEACON_V4, BEACON_V5, BEACON_V6,
    };

    let (_, runtime) = load();
    runtime.modpack().id().split('+').any(|id| {
        matches!(
            id,
            BEACON | BEACON_V6 | BEACON_V5 | BEACON_V4 | BEACON_V3 | BEACON_V2
        )
    })
}

// The menu can open before the last printed page releases the cursor.
// Verify the selected choice on the same frame that we send for capture.
fn highlight(c: &mut VisibleShellController, option: &str) {
    use super::super::selected_vertical_menu;

    for _ in 0..16 {
        c.wait_frames(96).expect("finish Fair prompt");
        let raw = c.shell.shell.presentation_snapshot().expect("Fair prompt");
        if !super::super::visible_field_dialogue_is_entirely_consumed(&c.shell, &raw) {
            press(c, GameButton::A);
            continue;
        }
        let s = c.snapshot().expect("Fair choice");
        if let Some(menu) = s.ui.menu.filter(|m| m.window_open)
            && let Ok(choices) = selected_vertical_menu(&menu, &c.shell.menu_cursor)
        {
            let target = choices
                .options
                .iter()
                .position(|s| s.trim_start_matches(['>', ' ']) == option)
                .expect("Fair option");
            let index = c
                .shell
                .menu_cursor
                .as_ref()
                .expect("menu cursor")
                .option_index;
            if index == target {
                return;
            }
            press(c, GameButton::Down);
            if c.shell
                .menu_cursor
                .as_ref()
                .is_some_and(|m| m.option_index != index)
            {
                continue;
            }
        }
        press(c, GameButton::A);
    }
    panic!("could not select {option}");
}

#[test]
#[ignore = "requires Beacon v2 or later in CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_beacon_illustrated_cues() {
    use super::brainerd_guide::capture;
    use GameButton::{A, Up};

    if !beacon() {
        return;
    }
    let dir = std::env::var_os("CRYSTAL_GRANDSTAND_CAPTURE").map(PathBuf::from);
    let out = dir.as_deref();
    let mut barn = setup("MnFairBarn", (5, 4), &[]);
    talk(&mut barn, Up);
    page(&mut barn, "MnFairBarnVolunteerText");
    press(&mut barn, A);
    page(&mut barn, "MnFairBarnVolunteerText");
    barn = capture(barn, out, "barn-clue.png");
    highlight(&mut barn, "BRUSH NECK");
    barn = capture(barn, out, "barn-choice.png");
    press(&mut barn, A);
    page(&mut barn, "MnFairBarnVolunteerStampText");
    settle(&mut barn, "barn stamp");
    assert!(event(&barn, STAMPS[0]));

    let mut dairy = setup("MnFairDairy", (3, 3), &[]);
    talk(&mut dairy, Up);
    page(&mut dairy, "MnFairDairyDemonstratorText");
    dairy = capture(dairy, out, "dairy-clue.png");
    highlight(&mut dairy, "CHILL TRAY");
    dairy = capture(dairy, out, "dairy-choice.png");
    press(&mut dairy, A);
    page(&mut dairy, "MnFairDairyDemonstratorStampText");
    settle(&mut dairy, "dairy stamp");
    assert!(event(&dairy, STAMPS[1]));

    let mut quiz = setup(GROUNDS, (9, 26), &[]);
    talk(&mut quiz, Up);
    page(&mut quiz, "MnFairQuizQuestionText");
    highlight(&mut quiz, "BUTTER");
    quiz = capture(quiz, out, "quiz-butter.png");
    press(&mut quiz, A);
    page(&mut quiz, "MnFairMidwayHostText");
    assert!(!event(&quiz, STAMPS[2]), "one answer cannot earn the stamp");
    highlight(&mut quiz, "OATLET");
    quiz = capture(quiz, out, "quiz-oatlet.png");
    press(&mut quiz, A);
    page(&mut quiz, "MnFairQuizCorrectText");
    settle(&mut quiz, "midway stamp");
    assert!(event(&quiz, STAMPS[2]));

    let mut stage = setup(SHOW, (5, 10), &[FIDDLE, CHORUS]);
    talk(&mut stage, Up);
    answer(&mut stage, "MnGrandStartText", true);
    actions::FIRST.show(&mut stage);
    stage = capture(stage, out, "show-cue.png");
    actions::FIRST.pick(&mut stage, "WAIT");
    actions::SECOND.pick(&mut stage, "NOD");
    page(&mut stage, "MnGrandBowText");
    photo(&mut stage, Some(16));
    stage = capture(stage, out, "show-fiddle.png");
    actions::HOLD.pick(&mut stage, "OPEN HAND");
    actions::SOLO.pick(&mut stage, "SING WITH HER");
    page(&mut stage, "MnGrandSkyText");
    photo(&mut stage, Some(17));
    stage = capture(stage, out, "show-finale.png");
    settle(&mut stage, "duet");
    assert!(event(&stage, ENCORE) && event(&stage, DUET));
}

#[test]
#[ignore = "requires Beacon v2 or later in CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_beacon_toss_owns_the_lcd_and_releases_it_on_cancel() {
    use bevy::prelude::{Assets, Image, KeyCode};

    use super::super::{BevyRuntimeShell, RenderedTilesetArt};
    use super::{
        menu_render_test_app, press_key_for_runtime_hotkey_app, retained_fullscreen_surface,
    };

    if !beacon() {
        return;
    }
    let mut c = setup(GROUNDS, (17, 26), &[]);
    talk(&mut c, GameButton::Up);
    answer(&mut c, "MnFairGameInviteText", true);
    let mut app = menu_render_test_app(c.shell);
    app.update();
    app.update();
    // Feed the same post-binding keys as the gamepad adapter.
    for (key, label) in [
        (KeyCode::ArrowLeft, "Aim LEFT 1"),
        (KeyCode::ArrowUp, "Power 10 of 100"),
    ] {
        press_key_for_runtime_hotkey_app(&mut app, key);
        app.update();
        retained_fullscreen_surface(app.world_mut());
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        let game = shell.ring_toss.as_ref().expect("booth still open");
        assert!(game.lines().contains(label), "{}", game.lines());
        let art = app.world().resource::<RenderedTilesetArt>();
        let frame = art
            .intro_presented_surface
            .as_ref()
            .expect("full-screen booth");
        let texture = app
            .world()
            .resource::<Assets<Image>>()
            .get(&frame.handle)
            .expect("LCD");
        assert!(
            texture.data.as_deref() == Some(game.render().as_slice()),
            "stale booth frame"
        );
    }
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyX);
    app.update();
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(shell.ring_toss.is_none());
    assert_eq!(shell.last_error, None);
    let exit = shell
        .shell
        .presentation_snapshot()
        .expect("back at the booth");
    assert_eq!(
        exit.ui.text.expect("host's farewell").label,
        "MnFairGameEndText"
    );
}

#[test]
#[ignore = "requires Beacon v2 or later in CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_beacon_ring_toss_from_invite_through_prize() {
    use GameButton::{A, Left, Right, Up};
    const PRIZE: &str = "EVENT_MN_FAIR_GAME_PRIZE";
    const PENDING: &str = "EVENT_MN_FAIR_GAME_PENDING";

    if !beacon() {
        return;
    }
    let mut c = setup(GROUNDS, (17, 26), &[]);
    talk(&mut c, Up);
    answer(&mut c, "MnFairGameInviteText", true);
    let read = |c: &mut VisibleShellController| {
        assert!(c.shell.ring_toss.is_some(), "the toss owns input");
        let snapshot = c.snapshot().expect("ring toss snapshot");
        assert_eq!(snapshot.overworld.map_name, GROUNDS);
        let tile = snapshot.overworld.tile;
        assert_eq!((tile.x, tile.y), (17, 26), "aiming moved the player");
        assert!(snapshot.ui.text_window_open && snapshot.ui.pending_yes_no.is_none());
        let text = snapshot.ui.text.expect("ring toss text");
        assert_eq!(text.label, "visible-shell:ring-toss");
        text.asm_text.expect("ring toss cues")
    };
    let start = read(&mut c);
    for cue in ["0 of 2", "Wind RIGHT 3", "Aim CENTER", "Target 50"] {
        assert!(start.contains(cue), "missing {cue} in {start}");
    }
    for _ in 0..3 {
        c.press(Left).expect("aim against wind");
    }
    assert!(read(&mut c).contains("Aim LEFT 3"));
    c.press(A).expect("start power meter");
    c.wait_frames(49).expect("time the release");
    c.press(A).expect("throw the first ring");
    let flight = read(&mut c);
    assert!(
        flight.contains("IN FLIGHT") && flight.contains("Power 50 of 100"),
        "{flight}"
    );
    c.wait_frames(80).expect("first landing");
    assert!(read(&mut c).contains("ON THE PEG! WIND REVERSES"));
    assert!(!event(&c, PRIZE) && !event(&c, PENDING));

    c.press(A).expect("next ring");
    assert!(read(&mut c).contains("Wind LEFT 4"));
    for _ in 0..4 {
        c.press(Right).expect("aim into the reversed wind");
    }
    for _ in 0..5 {
        c.press(Up).expect("set power without timing");
    }
    let ready = read(&mut c);
    assert!(
        ready.contains("Aim RIGHT 4") && ready.contains("Power 50 of 100"),
        "{ready}"
    );
    c.press(A).expect("throw the second ring");
    c.wait_frames(80).expect("second landing");
    assert!(read(&mut c).contains("BOTH RINGS ON THE PEG!"));
    assert!(!event(&c, PRIZE) && !event(&c, PENDING));
    c.press(A).expect("return the result to the booth host");
    assert!(c.shell.ring_toss.is_none());
    page(&mut c, "MnFairGameWinText");
    settle(&mut c, "sweet corn prize");
    assert!(event(&c, PRIZE) && !event(&c, PENDING));
    let (_, runtime) = load();
    let corn = &runtime.data().items["FAIR_CORN_STICK"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(corn), 1);
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_rehearsal_in_either_order_and_decline() {
    let (root, runtime) = load();
    for fiddle_first in [true, false] {
        let mut c = setup(SHOW, (5, 10), &[]);
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnFairShowHostText");
        settle(&mut c, "host");
        for fiddle in [fiddle_first, !fiddle_first] {
            let (x, text, flag) = if fiddle {
                (4, "MnFairFolkPerformerText", FIDDLE)
            } else {
                (8, "MnFairRangeChorusText", CHORUS)
            };
            walk(&mut c, runtime, (x, 6));
            talk(&mut c, GameButton::Up);
            page(&mut c, text);
            photo(&mut c, fiddle.then_some(16));
            settle(&mut c, text);
            assert!(event(&c, flag));
            photo(&mut c, None);
            walk(&mut c, runtime, (5, 10));
            talk(&mut c, GameButton::Up);
            if fiddle == fiddle_first {
                page(
                    &mut c,
                    if fiddle {
                        "MnGrandFindChoirText"
                    } else {
                        "MnGrandFindFiddleText"
                    },
                );
                c = continue_save(root.clone(), runtime.clone(), &mut c);
                assert!(event(&c, flag));
            } else {
                answer(&mut c, "MnGrandStartText", false);
                page(&mut c, "MnGrandLaterText");
                settle(&mut c, "decline");
            }
        }
        assert!(event(&c, FIDDLE) && event(&c, CHORUS));
        assert!(!event(&c, ENCORE));
        walk(&mut c, runtime, (5, 11));
    }
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_missed_cues_duet_continue_and_solo_replay() {
    let (root, runtime) = load();
    let mut c = setup(SHOW, (5, 10), &[FIDDLE, CHORUS]);
    let bag = c.snapshot().expect("initial").bag;
    for duet in [true, false] {
        talk(&mut c, GameButton::Up);
        answer(
            &mut c,
            if duet {
                "MnGrandStartText"
            } else {
                "MnGrandReplayText"
            },
            true,
        );
        if duet {
            actions::FIRST.pick(&mut c, "NOD");
            answer(&mut c, "MnGrandEarlyText", true);
            actions::FIRST.pick(&mut c, "WAIT");
            actions::SECOND.pick(&mut c, "WAIT");
            answer(&mut c, "MnGrandLateText", true);
            assert!(!event(&c, ENCORE));
        }
        actions::FIRST.pick(&mut c, "WAIT");
        actions::SECOND.pick(&mut c, "NOD");
        page(&mut c, "MnGrandBowText");
        photo(&mut c, Some(16));
        if duet {
            actions::HOLD.pick(&mut c, "KEEP CLOSED");
            answer(&mut c, "MnGrandHumText", true);
        }
        actions::HOLD.pick(&mut c, "OPEN HAND");
        actions::SOLO.pick(&mut c, if duet { "SING WITH HER" } else { "STAY QUIET" });
        page(
            &mut c,
            if duet {
                "MnGrandDuetText"
            } else {
                "MnGrandSoloText"
            },
        );
        page(&mut c, "MnGrandSkyText");
        photo(&mut c, Some(17));
        page(&mut c, "MnGrandDadText");
        photo(&mut c, None);
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        assert!(event(&c, ENCORE));
        assert_eq!(event(&c, DUET), duet);
        assert!(!event(&c, CARD));
        let saved = c.snapshot().expect("after encore");
        assert_eq!(saved.bag, bag);
        let photos: Vec<_> = keepsakes_album::unlocked(&saved)
            .iter()
            .map(|p| p.scene)
            .collect();
        assert_eq!(photos, [16, 17]);
    }
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_midway_print_and_balloon_kid_remember_the_performance() {
    let mut c = setup(GROUNDS, (21, 66), &STAMPS);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnFairPrizeGotText");
    photo(&mut c, Some(15));
    settle(&mut c, "prize");
    assert!(event(&c, CARD));
    let saved = c.snapshot().expect("stamped");
    assert_eq!(keepsakes_album::unlocked(&saved)[0].scene, 15);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnFairPrizeRepeatText");
    settle(&mut c, "no double prize");
    assert_eq!(saved.bag, c.snapshot().expect("second visit").bag);
    for (flags, response) in [
        (&[][..], "MnFairBalloonKidText"),
        (&[ENCORE][..], "MnGrandKidSoloText"),
        (&[ENCORE, DUET][..], "MnGrandKidDuetText"),
    ] {
        let mut kid = setup(GROUNDS, (24, 43), flags);
        talk(&mut kid, GameButton::Up);
        page(&mut kid, response);
        settle(&mut kid, response);
    }
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_signed_card_and_fair_line() {
    use GameButton::{A, Down, Start, Up};
    let mut c = setup(
        SHOW,
        (5, 10),
        &[FIDDLE, CHORUS, CARD, "EVENT_MN_HOME_INTRO"],
    );
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for name in STAMPS {
        flags.set_event_flag(name, true).expect("stamp");
    }
    for name in ["ENGINE_POKEGEAR", "ENGINE_PHONE_CARD"] {
        flags.set_engine_flag(name, true).expect("gear");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    talk(&mut c, Up);
    for yes in [true, false, true, true, false] {
        choice(&mut c, yes);
    }
    page(&mut c, "MnGrandCardText");
    settle(&mut c, "signed card");
    press(&mut c, Start);
    let snapshot = c.snapshot().expect("menu");
    let expanded = super::super::afterglow::enabled(&snapshot.boot.modpack_id);
    assert_eq!(
        keepsakes_album::total(&snapshot),
        if expanded { 22 } else { 18 }
    );
    let position = visible_start_menu_options(&c.shell, &snapshot)
        .iter()
        .position(|o| *o == StartMenuOption::Pokegear)
        .expect("Gear");
    for _ in 0..position {
        press(&mut c, Down);
    }
    press(&mut c, A);
    let screen = |c: &mut VisibleShellController| {
        let s = c.snapshot().expect("Gear snapshot");
        let line = keepsakes_phone::active(&c.shell).expect("field line");
        line.render(&s).expect("native phone");
        line.lines(&s).expect("phone labels").join(" ")
    };
    assert!(screen(&mut c).contains("FAIR LINE"));
    press(&mut c, Down);
    press(&mut c, A);
    assert!(screen(&mut c).contains("THE LAST NOTE"));
    if let Some(dir) = std::env::var_os("CRYSTAL_GRANDSTAND_CAPTURE") {
        let album = keepsakes_phone::active(&c.shell).expect("photo album");
        image::save_buffer(
            PathBuf::from(dir).join("encore-album.png"),
            &album
                .render(&c.snapshot().expect("photo"))
                .expect("picture"),
            160,
            144,
            image::ColorType::Rgba8,
        )
        .expect("save native album frame");
    }
    press(&mut c, GameButton::B);
    // Mom, Cousin and Tamarack all unlock with the home introduction.
    for _ in 0..3 {
        press(&mut c, Down);
    }
    assert!(screen(&mut c).contains(">FAIR LINE"));
    press(&mut c, A);
    assert!(screen(&mut c).contains("ON THE AIR"));
    press(&mut c, Down);
    press(&mut c, A);
    assert!(screen(&mut c).contains("HALF THE FAIR"));
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn grandstand_both_gate_lanes_offer_the_passport_without_stopping_walkers() {
    use super::super::{RenderedViewport, field_arrival_sign, northstar_journal};
    use super::winona::travel;

    for lane in 0..2 {
        // This local visitor already owns the ticket; the separate admission
        // test pays the real fee and verifies unpaid/legacy gates.
        let mut c = setup("MnStPaul", (28 + lane, 5), &["EVENT_MN_FAIR_ADMISSION_PAID"]);
        let money = c.shell.shell.session().state().money;
        travel(&mut c, GameButton::Up, "MnStPaul", (28 + lane, 2));
        // Both destinations share a landmark. Track the actual map change
        // so the test exercises the arrival trigger as well as the ticket.
        let mut rendered = RenderedViewport::default();
        let city = c.snapshot().expect("Snelling Avenue");
        assert!(field_arrival_sign(&mut rendered, &mut c.shell, &city).is_none());
        rendered.map_name = Some(city.overworld.map_name);
        travel(&mut c, GameButton::Up, GROUNDS, (92 + lane, 69));
        let arrival = c.snapshot().expect("Fair gate");
        assert!(northstar_journal::at_fair_gate(&arrival));
        assert_eq!(c.shell.shell.session().state().money, money, "no duplicate ticket charge");
        let sign = field_arrival_sign(&mut rendered, &mut c.shell, &arrival).expect("gate sign");
        assert_eq!(sign.map, GROUNDS);
        assert_eq!(sign.label, "STATE FAIR");
        assert_eq!(sign.landmark, "LANDMARK_MN_TWIN_CITIES");
        travel(&mut c, GameButton::Up, GROUNDS, (92 + lane, 68));
    }
}

#[test]
fn fair_passport_arrival_ticket_fits_the_map_sign() {
    let ticket = super::super::northstar_postcard::arrival(GROUNDS, "STATE FAIR", true);
    assert_eq!(ticket.len(), 160 * 72 * 4);
    assert!(ticket.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    if let Some(dir) = std::env::var_os("CRYSTAL_GRANDSTAND_CAPTURE") {
        image::save_buffer(
            PathBuf::from(dir).join("ticket.png"),
            &ticket,
            160,
            72,
            image::ColorType::Rgba8,
        )
        .expect("save native ticket");
    }
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK"]
fn gate_five_walkway_connects_the_three_real_midway_attractions() {
    use super::winona::travel;
    use std::collections::{BTreeSet, VecDeque};
    // Authentic city threshold and open gate approach, not a warp injection.
    let (_, runtime) = load();
    // This local visitor already owns the ticket; the separate admission
    // test pays the real fee and verifies unpaid/legacy gates.
    let mut c = setup("MnStPaul", (28, 5), &["EVENT_MN_FAIR_ADMISSION_PAID"]);
    let money = c.shell.shell.session().state().money;
    travel(&mut c, GameButton::Up, "MnStPaul", (28, 2));
    travel(&mut c, GameButton::Up, GROUNDS, (92, 69));
    assert_eq!(c.shell.shell.session().state().money, money, "no duplicate ticket charge");
    // The first public square intentionally triggers the child's OATLET
    // scene. It is an unavoidable offer, not a blocked walkway. Respect the
    // native choice before continuing; declining must leave the rescue open.
    travel(&mut c, GameButton::Up, GROUNDS, (92, 68));
    page(&mut c, "MnN2OptionalFairOfferText");
    choice(&mut c, false);
    super::winona::finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_FAIR_WELCOME"));
    assert!(!event(&c, "EVENT_MN_N2_FAIR_CHASE"));
    assert!(!event(&c, "EVENT_MN_N2_FAIR_REUNION"));
    super::winona::at(&mut c, GROUNDS, (92, 68));

    // Continue actual movement to the directory after the scene releases
    // input. Never seed the welcome flag or bypass the arrival trigger.
    interior_life::walk(&mut c, runtime, (93, 66));
    let snap = c.snapshot().expect("Gate 5 directory approach");
    assert_eq!(snap.overworld.map_name, GROUNDS);
    assert_eq!((snap.overworld.tile.x, snap.overworld.tile.y), (93, 66));

    // Check actual layout connectivity, without another multi-map traversal.
    // Corn roast and wheel match the existing native game tests; the hay
    // slide is inside the Barn via its real grounds warp.
    let fair = &runtime.data().maps[GROUNDS];
    let barn = fair
        .events
        .warps
        .iter()
        .find(|w| (w.x, w.y) == (7, 51))
        .expect("actual livestock barn warp");
    assert_eq!(
        interior_life::target_name(runtime, &barn.target_map),
        "MnFairBarn"
    );
    let occupied: BTreeSet<_> = fair
        .objects
        .iter()
        .map(|o| (o.x as i16, o.y as i16))
        .collect();
    let distance = |start: (i16, i16), goal: (i16, i16)| {
        let mut queue = VecDeque::from([(start, 0usize)]);
        let mut seen = BTreeSet::from([start]);
        while let Some((p, steps)) = queue.pop_front() {
            if p == goal {
                return Some(steps);
            }
            for q in [
                (p.0 + 1, p.1),
                (p.0 - 1, p.1),
                (p.0, p.1 + 1),
                (p.0, p.1 - 1),
            ] {
                if seen.contains(&q) || (q != goal && occupied.contains(&q)) {
                    continue;
                }
                let kind = interior_life::collision(runtime, fair, q);
                if !matches!(kind, Some("FLOOR" | "BRIDGE_NS_DECK" | "BRIDGE_EW_DECK"))
                    && !(q == goal && kind == Some("DOOR"))
                {
                    continue;
                }
                seen.insert(q);
                queue.push_back((q, steps + 1));
            }
        }
        None
    };
    for (from, to) in [
        ((93, 66), (59, 12)),
        ((59, 12), (6, 15)),
        ((6, 15), (7, 51)),
        ((7, 51), (92, 69)),
    ] {
        let count = distance(from, to)
            .unwrap_or_else(|| panic!("Fair walkway blocked: {from:?} -> {to:?}"));
        assert!(
            count < 180,
            "Fair walkway needlessly convoluted: {count} steps"
        );
        eprintln!("FAIR WALKWAY {from:?} -> {to:?}: {count} steps");
    }
}
