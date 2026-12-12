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

// Keep the original pack's input sequence, inserting the collection only
// where the installed edition exposes it.
fn masters_pages(modpack: &str) -> impl Iterator<Item = (GameButton, Section)> {
    use GameButton::{A, Down, Left, Right, Up};
    use Section::{Gyms, Mail, Masters};

    let enabled = modpack
        .split('+')
        .any(|part| part == "northstar-masters-v1");
    [
        (Right, Masters(0)),
        (Up, Masters(7)),
        (Down, Masters(0)),
        (Down, Masters(1)),
        (A, Mail),
        (Left, Masters(0)),
        (Left, Gyms),
        (A, Masters(0)),
    ]
    .into_iter()
    .filter(move |_| enabled)
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PACK containing the external Grandstand edition"]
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
    for (button, section) in [
        (A, Passport),
        (Left, Detours(0)),
        (Down, Detours(1)),
        (Right, Passport),
        (A, Trail),
        (Left, Passport),
        (Right, Trail),
        (Right, Gyms),
    ]
    .into_iter()
    .chain(masters_pages(&initial.boot.modpack_id))
    .chain([(Right, Mail), (Right, Detours(0)), (Right, Passport)])
    {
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
    .chain(masters_pages(&initial.boot.modpack_id))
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
