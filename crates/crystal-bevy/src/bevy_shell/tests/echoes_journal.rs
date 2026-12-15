//! Isolated menu input and native journal art checks, no player progress required.
use std::path::PathBuf;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::northstar_journal::Section;
use super::super::{
    Assets, Image, StartMenuOption, VisibleShellController, VisibleTrainerCardPage,
    load_trainer_card_frame, selected_visible_start_menu_option, trainer_card_art_key,
    visible_start_menu_options, visible_trainer_card_entries,
};
use super::interior_life;

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK with Josie's album and the fair"]
fn journal_navigation_counts_local_pages_and_prints() -> anyhow::Result<()> {
    use crystal_assets::northstar_friend::STOPS;

    let mut snapshot = super::keepsakes_phone::setup()?.snapshot()?;
    let album = Section::Photos(0);
    assert!(
        album
            .entry(&snapshot)
            .lines()
            .join(" ")
            .contains("0/6 READY")
    );
    for (index, stop) in STOPS.iter().take(7).enumerate() {
        snapshot
            .progression
            .active_event_flags
            .insert(stop.done.into());
        // Meeting Josie starts the assignment. Each subsequent visit adds a print.
        let status = album.entry(&snapshot).lines().join(" ");
        assert!(status.contains(&format!("{index}/6 READY")), "{status}");
    }
    for (map, section, expected, name) in [
        ("MnWinona", Section::Trail, "1/5", "notes"),
        ("MnWinona", Section::Photos(0), "2/5", "josie"),
        ("MnWinona", Section::Photos(3), "2/5", "print"),
        ("MnWinona", Section::Gyms, "3/5", "gyms"),
        ("MnWinona", Section::Mail, "4/5", "mail"),
        ("MnStateFairgrounds", Section::Passport, "1/6", "fair"),
        ("MnStateFairgrounds", Section::Trail, "2/6", "fair-notes"),
        ("MnStateFairgrounds", Section::Detours(2), "6/6", "trips"),
    ] {
        snapshot.overworld.map_name = map.to_owned();
        let page = section.entry(&snapshot);
        let pixels = page.render();
        if let Some(dir) = std::env::var_os("CRYSTAL_ECHOES_FRAMES") {
            image::save_buffer(
                PathBuf::from(dir).join(format!("journal-{name}.png")),
                &pixels,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
        let text = page.lines().join(" ");
        assert!(text.contains(&format!("LEFT/RIGHT {expected}")), "{text}");
        match section {
            Section::Trail => assert!(text.contains("NEXT JOSIE"), "{text}"),
            Section::Gyms => assert!(text.contains("NEXT LAST POST"), "{text}"),
            Section::Mail => assert!(text.contains("NEXT SIDE TRIPS"), "{text}"),
            Section::Photos(0) => assert!(text.contains("6/6 READY"), "{text}"),
            Section::Photos(3) => assert!(text.contains("PRINT 3/6"), "{text}"),
            _ => {}
        }
    }
    // Without Josie's page the longer GYM CIRCUIT hint must leave the
    // whole FIELD NOTES title intact, including the last two columns.
    snapshot.overworld.map_name = "MnWinona".into();
    let with_album = Section::Trail.entry(&snapshot).render();
    snapshot.boot.modpack_id = "northstar-echoes-v1".into();
    let notes = Section::Trail.entry(&snapshot);
    assert!(notes.lines().join(" ").contains("1/4  NEXT GYM CIRCUIT"));
    let without_album = notes.render();
    for y in 4..11 {
        let title = y * 160 * 4..(y * 160 + 6 + Section::Trail.title().len() * 6) * 4;
        assert_eq!(with_album[title.clone()], without_album[title]);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET, optional CRYSTAL_ECHOES_FRAMES"]
fn beacon_trip_index_tracks_the_opened_trip_across_journal_visits() -> anyhow::Result<()> {
    use GameButton::{A, B, Down, Left, Right, Start, Up};

    let path = PathBuf::from(std::env::var("CRYSTAL_BEACON_TARGET")?);
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let mut controller = interior_life::fixture(&root, &runtime, "MnWinonaStation", (6, 11));
    controller.press(Start)?;
    let initial = controller.snapshot()?;
    let index = visible_start_menu_options(&controller.shell, &initial)
        .iter()
        .position(|&option| option == StartMenuOption::Journal)
        .expect("Journal in Beacon");
    for _ in 0..index {
        controller.press(Down)?;
    }
    let lines = |c: &mut VisibleShellController| -> anyhow::Result<Vec<String>> {
        Ok(visible_trainer_card_entries(&c.snapshot()?, &c.shell))
    };
    for key in [A, Left] {
        controller.press(key)?;
    }
    let original = lines(&mut controller)?;
    assert!(original.iter().any(|line| line.contains("A INDEX")));
    for key in [A, Right, Down, B] {
        controller.press(key)?;
    }
    assert_eq!(lines(&mut controller)?, original, "B cancels browsing");
    assert_eq!(controller.shell.journal_trip_bookmark, None);
    // Start with the first row highlighted, then jump a page to the bicycle.
    for key in [A, Right, Down, Up] {
        controller.press(key)?;
    }
    let rows = lines(&mut controller)?;
    let beacon = initial
        .boot
        .modpack_id
        .split('+')
        .any(|id| id == crystal_assets::northstar_friend::BEACON);
    assert_eq!(rows[1], if beacon { "2/6" } else { "2/5" });
    assert_eq!(rows[2], ">05 TWO WHEELS");
    if let Some(dir) = std::env::var_os("CRYSTAL_ECHOES_FRAMES") {
        let VisibleTrainerCardPage::Journal(section) = controller.shell.trainer_card_page else {
            anyhow::bail!("expected the side trip index");
        };
        image::save_buffer(
            PathBuf::from(dir).join("trip-index.png"),
            &section.entry(&controller.snapshot()?).render(),
            160,
            144,
            image::ColorType::Rgba8,
        )?;
    }
    controller.press(A)?;
    assert_eq!(lines(&mut controller)?[1], "TWO WHEELS");
    controller.press(B)?;
    let after = controller.snapshot()?;
    assert_eq!(initial.overworld, after.overworld);
    assert_eq!(
        initial.progression.active_event_flags,
        after.progression.active_event_flags
    );
    assert_eq!(initial.progression.badges, after.progression.badges);
    for (event, expected) in [
        ("EVENT_MN_STARTER_RECEIVED", "TWO WHEELS"),
        ("EVENT_MN_BICYCLE_RECEIVED", "THE ICY STEP"),
    ] {
        controller
            .shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(event, true)?;
        super::super::mark_runtime_snapshot_dirty(&mut controller.shell);
        for key in [A, Left] {
            controller.press(key)?;
        }
        assert_eq!(lines(&mut controller)?[1], expected, "{event}");
        controller.press(B)?;
    }
    assert_eq!(controller.shell.journal_trip_bookmark, None);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK with the Grandstand show"]
fn fair_passport_menu() -> anyhow::Result<()> {
    use GameButton::{A, B, Down, Left, Right, Start};
    use Section::{Detours, Gyms, Mail, Passport, Trail};

    let path = PathBuf::from(std::env::var("CRYSTAL_GRANDSTAND_PACK")?);
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let mut controller = interior_life::fixture(&root, &runtime, "MnFairGrandstand", (5, 10));
    controller.press(Start)?;
    let initial = controller.snapshot()?;
    let index = visible_start_menu_options(&controller.shell, &initial)
        .iter()
        .position(|o| *o == StartMenuOption::Journal)
        .expect("journal option");
    for _ in 0..index {
        controller.press(Down)?;
    }
    let photos = initial
        .boot
        .modpack_id
        .split('+')
        .any(|id| id == crystal_assets::northstar_friend::MANIFEST);
    for (button, section) in [
        (A, Passport),
        (Left, Detours(0)),
        (Down, Detours(1)),
        (Right, Passport),
        (A, Trail),
        (Left, Passport),
        (Right, Trail),
    ]
    .into_iter()
    .chain(photos.then_some((Right, Section::Photos(0))))
    .chain([
        (Right, Gyms),
        (Right, Mail),
        (Right, Detours(0)),
        (Right, Passport),
    ]) {
        controller.press(button)?;
        let snapshot = controller.snapshot()?;
        let page = VisibleTrainerCardPage::Journal(section);
        assert_eq!(controller.shell.trainer_card_page, page);
        let lines = visible_trainer_card_entries(&snapshot, &controller.shell);
        assert_eq!(lines[0], section.title());
        if section == Passport {
            assert_eq!(lines[1], "STAMPS 0/3");
            assert!(lines.iter().any(|s| s == "GRANDSTAND / NORTHWEST"));
        }
    }
    controller.press(B)?;
    assert_eq!(
        selected_visible_start_menu_option(&mut controller.shell)?,
        StartMenuOption::Journal
    );
    let after = controller.snapshot()?;
    assert_eq!(initial.overworld, after.overworld);
    assert_eq!(
        initial.progression.active_event_flags,
        after.progression.active_event_flags
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PACK containing an external Echoes edition"]
fn echoes_journal_moves_both_ways_and_returns_to_the_same_cursor() -> anyhow::Result<()> {
    let path = PathBuf::from(std::env::var("CRYSTAL_ECHOES_PACK")?);
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let mut controller = VisibleShellController::new_game(root.clone(), runtime, "TESS", None)?;
    let position = controller.snapshot()?.overworld;
    controller.press(GameButton::Start)?;
    let initial = controller.snapshot()?;
    let options = visible_start_menu_options(&controller.shell, &initial);
    let index = options
        .iter()
        .position(|o| *o == StartMenuOption::Journal)
        .expect("journal option");
    for _ in 0..index {
        controller.press(GameButton::Down)?;
    }
    let mut images = Assets::<Image>::default();
    for (button, section) in [
        (GameButton::A, Section::Trail),
        (GameButton::Left, Section::Detours(0)),
        (GameButton::Down, Section::Detours(1)),
        (GameButton::Up, Section::Detours(0)),
        (GameButton::Right, Section::Trail),
        (GameButton::A, Section::Gyms),
    ]
    .into_iter()
    .chain([
        (GameButton::Right, Section::Mail),
        (GameButton::Right, Section::Detours(0)),
    ]) {
        controller.press(button)?;
        let snapshot = controller.snapshot()?;
        let page = VisibleTrainerCardPage::Journal(section);
        assert_eq!(controller.shell.trainer_card_page, page);
        let lines = visible_trainer_card_entries(&snapshot, &controller.shell);
        assert_eq!(lines[0], section.title());
        let frame = load_trainer_card_frame(&root, &snapshot, page, 0, false, &mut images)?;
        let rendered = images.get(&frame.handle).expect("journal frame");
        assert_eq!((rendered.width(), rendered.height()), (160, 144));
        let data = rendered.data.as_deref().expect("CPU pixels");
        assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        if let Some(dir) = std::env::var_os("CRYSTAL_ECHOES_FRAMES") {
            image::save_buffer(
                PathBuf::from(dir).join(format!("{section:?}.png")),
                data,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
    }
    controller.press(GameButton::B)?;
    assert!(!controller.shell.trainer_card_open);
    assert_eq!(
        selected_visible_start_menu_option(&mut controller.shell)?,
        StartMenuOption::Journal
    );
    assert_eq!(controller.snapshot()?.overworld, position);

    let mut snapshot = controller.snapshot()?;
    let key = |s: &super::super::RuntimeShellSnapshot| {
        trainer_card_art_key(s, VisibleTrainerCardPage::Journal(Section::Trail), false, 0)
    };
    let opening = key(&snapshot);
    snapshot
        .progression
        .active_event_flags
        .insert("EVENT_MN_HEADWATERS_READING".into());
    assert_ne!(opening, key(&snapshot));
    assert!(
        Section::Trail
            .entry(&snapshot)
            .lines()
            .join(" ")
            .contains("BEMIDJI")
    );
    let post = |s: &super::super::RuntimeShellSnapshot| {
        trainer_card_art_key(s, VisibleTrainerCardPage::Journal(Section::Mail), false, 0)
    };
    let empty = post(&snapshot);
    snapshot
        .progression
        .active_event_flags
        .insert("EVENT_MN_LAST_POST_WINONA".into());
    assert_ne!(empty, post(&snapshot));
    assert!(
        Section::Mail
            .entry(&snapshot)
            .lines()
            .join(" ")
            .contains("1/5")
    );
    Ok(())
}
