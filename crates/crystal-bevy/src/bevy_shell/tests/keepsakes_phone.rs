//! Isolated local phone fixtures, including direct use of the production inputs.
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::{
    StartMenuOption, VisibleShellController, keepsakes_phone, mark_runtime_snapshot_dirty,
    visible_pokegear_menu_entries, visible_start_menu_options,
};
use super::interior_life::fixture;
use super::winona::press;

pub(super) fn setup() -> Result<VisibleShellController> {
    let path = PathBuf::from(std::env::var("CRYSTAL_KEEPSAKES_PACK")?);
    let root = AssetRoot::new(path.parent().context("parent folder")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let mut c = fixture(&root, &runtime, "MnWinonaStation", (6, 11));
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for name in ["ENGINE_POKEGEAR", "ENGINE_MAP_CARD", "ENGINE_PHONE_CARD"] {
        flags.set_engine_flag(name, true)?;
    }
    for name in [
        "EVENT_MN_HOME_INTRO",
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_WINONA_CYNDAQUIL",
    ] {
        flags.set_event_flag(name, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(c)
}

fn check(c: &mut VisibleShellController, name: &str, expected: &str) -> Result<()> {
    let snapshot = c.snapshot()?;
    let data = keepsakes_phone::active(&c.shell)
        .context("phone screen")?
        .render(&snapshot)?;
    let text = visible_pokegear_menu_entries(&snapshot, &c.shell)?.join(" ");
    assert!(text.contains(expected), "{name} => {text}");
    assert_eq!(data.len(), 160 * 144 * 4);
    assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    if let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE") {
        image::save_buffer(
            PathBuf::from(path).join(format!("{name}.png")),
            &data,
            160,
            144,
            image::ColorType::Rgba8,
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pause_readout_uses_the_drawn_labels_only_on_the_regional_screen() -> Result<()> {
    use super::super::{start_menu_option_display_label, visible_start_menu_entries};
    let mut c = setup()?;
    press(&mut c, GameButton::Start);
    let entries = visible_start_menu_entries(&c.shell)?.join(" ");
    for label in ["POKEGEAR", "TRAINER", "OPTIONS"] {
        assert!(entries.contains(label), "{entries}");
    }
    let mut s = c.snapshot()?;
    let label = |s: &crystal_runtime::RuntimeShellSnapshot| {
        start_menu_option_display_label(StartMenuOption::Pokemon, s)
    };
    assert_eq!(label(&s), "PARTY");
    s.bug_contest.timer_active = true;
    assert_eq!(label(&s), "#MON");
    s.bug_contest.timer_active = false;
    s.link_session.link_mode = 1;
    assert_eq!(label(&s), "#MON");
    s.link_session.link_mode = 0;
    s.boot.modpack_id.clear();
    assert_eq!(label(&s), "#MON");
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pause_previews_follow_the_snapshot_and_fit_all_ten_rows() -> Result<()> {
    use crystal_core::models::Dv;

    let mut c = setup()?;
    c.shell.shell.add_party_pokemon(
        "KINDLIT",
        8,
        None,
        None,
        "CHRIS",
        1,
        Dv::from_non_hp(10, 10, 10, 10),
    )?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    let mut s = c.snapshot()?;
    let mut options = visible_start_menu_options(&c.shell, &s);
    // A browser-only Profile row is the densest layout. Keep the controller
    // untouched while inspecting both the native and browser presentations.
    let render = |snapshot: &crystal_runtime::RuntimeShellSnapshot,
                  rows: &[StartMenuOption],
                  option: StartMenuOption,
                  name: &str|
     -> Result<Vec<u8>> {
        let i = rows
            .iter()
            .position(|&row| row == option)
            .context("missing row")?;
        let frame = keepsakes_phone::pause(&c.shell, snapshot, rows, i)?;
        assert_eq!(frame.len(), 160 * 144 * 4);
        assert!(frame.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        if let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE") {
            image::save_buffer(
                PathBuf::from(path).join(format!("pause-{name}.png")),
                &frame,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(frame)
    };
    let party = render(&s, &options, StartMenuOption::Pokemon, "healthy")?;
    s.party.slots[0].pokemon.hp = 1;
    let low = render(&s, &options, StartMenuOption::Pokemon, "low")?;
    assert_ne!(party, low);
    let meter = (111 * 160 + 4) * 4;
    assert_eq!(low[meter..meter + 3], [255, 143, 120]);
    s.party.slots[0].pokemon.is_egg = true;
    let egg = render(&s, &options, StartMenuOption::Pokemon, "egg")?;
    assert_ne!(low, egg);
    s.party.slots[0].pokemon.is_egg = false;
    if !options.contains(&StartMenuOption::Personalization) {
        let i = options
            .iter()
            .position(|&row| row == StartMenuOption::Options)
            .context("Options")?;
        options.insert(i, StartMenuOption::Personalization);
    }
    assert_eq!(options.len(), 10);
    s.trainer.player_name = "LONG-NAME!".to_owned();
    s.trainer.money = 999_999;
    for (i, &option) in options.iter().enumerate() {
        let frame = render(&s, &options, option, &format!("row-{i}"))?;
        // A single gold strip spanning the menu column must follow focus.
        for row in 0..options.len() {
            let offset = ((20 + row * 10) * 160 + 84) * 4;
            assert_eq!(frame[offset..offset + 3] == [255, 195, 90], row == i);
        }
    }
    s.boot.modpack_id.push_str("+northstar-grandstand-v1");
    s.overworld.map_name = "MnStateFairgrounds".to_owned();
    let passport = render(&s, &options, StartMenuOption::Journal, "passport")?;
    s.progression
        .active_event_flags
        .insert("EVENT_MN_FAIR_BARN_STAMP".into());
    let stamped = render(&s, &options, StartMenuOption::Journal, "stamped")?;
    assert_ne!(
        passport, stamped,
        "the Journal preview must update on a stamp"
    );
    // Compare the actual glyphs in the preview to the atlas road. Several
    // interiors share a caught-location ID with a different town or road.
    for (map, road) in [
        ("MnStateFairgrounds", "ROUTE 5"),
        ("MnSplitRockPokecenter1F", "ROUTE 11"),
        ("MnStaplesStation", "ROUTE 15"),
    ] {
        use super::super::northstar_lcd::{CREAM, Screen};
        s.overworld.map_name = map.into();
        let exit = render(&s, &options, StartMenuOption::Exit, map)?;
        let mut expected = Screen::new(true);
        expected.text(4, 93, road, CREAM)?;
        for y in 93..100 {
            for x in 4..76 {
                let i = (y * 160 + x) * 4;
                assert_eq!(
                    exit[i..i + 3] == CREAM,
                    expected.pixels[i..i + 3] == CREAM,
                    "{map} should show {road} at ({x},{y})"
                );
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_field_line_controls_album_topics_and_map() -> Result<()> {
    use GameButton::{A, B, Down, Left, Right, Start};
    let mut c = setup()?;
    let position = c.snapshot()?.overworld;
    press(&mut c, Start);
    let before = c.snapshot()?;
    let index = visible_start_menu_options(&c.shell, &before)
        .iter()
        .position(|o| *o == StartMenuOption::Pokegear)
        .context("gear")?;
    for _ in 0..index {
        press(&mut c, Down);
    }
    press(&mut c, A);
    check(&mut c, "book", "MOM")?;
    press(&mut c, A);
    check(&mut c, "call", "KINDLIT")?;
    press(&mut c, Down);
    press(&mut c, A);
    check(&mut c, "reply", "POCKET")?;
    press(&mut c, Left);
    check(&mut c, "history", "CHRIS")?;
    press(&mut c, B);
    press(&mut c, Down);
    press(&mut c, A);
    check(&mut c, "prints", "FIRST IMPRESSIONS")?;
    press(&mut c, Right);
    check(&mut c, "first", "LEFT BOOT")?;
    press(&mut c, B);
    press(&mut c, Left);
    assert!(keepsakes_phone::active(&c.shell).is_none());
    press(&mut c, Right);
    check(&mut c, "return", "MOM")?;
    press(&mut c, B);
    c.wait_frames(48)?;
    assert!(!c.shell.pokegear_menu_open);
    assert_eq!(c.snapshot()?.overworld, position);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_all_call_branches_and_album_entries_fit() -> Result<()> {
    let mut c = setup()?;
    let mut snapshot = c.snapshot()?;
    keepsakes_phone::audit(&mut snapshot)
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_incoming_calls_offer_once_per_milestone_and_respect_decline() -> Result<()> {
    use GameButton::{A, B, Down, Start};
    let mut c = setup()?;
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    flags.set_event_flag("EVENT_MN_REED_FIRST_MET", true)?;
    flags.set_engine_flag("ENGINE_POKEDEX", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, Start);
    let s = c.snapshot()?;
    let opts = visible_start_menu_options(&c.shell, &s);
    let gear = opts
        .iter()
        .position(|o| *o == StartMenuOption::Pokegear)
        .context("gear")?;
    for i in 0..opts.len() {
        let data = keepsakes_phone::pause(&c.shell, &s, &opts, i)?;
        assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        if i == gear
            && let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE")
        {
            image::save_buffer(
                PathBuf::from(path).join("incoming-menu.png"),
                &data,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
    }
    for _ in 0..gear {
        press(&mut c, Down);
    }
    press(&mut c, A);
    check(
        &mut c,
        "incoming",
        "INCOMING CALL OPTIONAL TAMARACK FIELD STN. THE CASE",
    )?;
    check(&mut c, "decline", "A PICK UP B LATER")?;
    press(&mut c, B);
    check(&mut c, "later", "FIELD LINE OPTIONAL")?;
    press(&mut c, A);
    check(&mut c, "callback", "THE CASE")?;
    press(&mut c, B);
    press(&mut c, B);
    c.wait_frames(48)?;
    press(&mut c, A);
    check(&mut c, "no-repeat", "FIELD LINE")?;
    press(&mut c, B);
    c.wait_frames(48)?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag("EVENT_MN_DELIVERED_ROCHESTER_PARCEL", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, A);
    check(
        &mut c,
        "mom",
        "INCOMING CALL OPTIONAL MOM WINONA FIRST NIGHT",
    )?;
    press(&mut c, A);
    check(&mut c, "answered", "FIRST NIGHT")?;
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_real_home_dialogue_owns_art_only_while_open() -> Result<()> {
    use super::super::keepsakes_album::{MEMORIES, visible_scene};
    use super::northstar_ice_lair::page;
    let path = PathBuf::from(std::env::var("CRYSTAL_KEEPSAKES_PACK")?);
    let root = AssetRoot::new(path.parent().context("parent folder")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    for memory in MEMORIES {
        assert!(
            runtime
                .data()
                .maps
                .values()
                .any(|map| map.scripts.contains_key(memory.label)),
            "missing hook {}",
            memory.label
        );
    }
    let mut c = fixture(&root, &runtime, "MnWinonaHome1F", (6, 5));
    press(&mut c, GameButton::Down);
    for (label, scene) in [("MnWHomeIntroText", 0), ("MnWHomeGearReceivedText", 13)] {
        page(&mut c, label);
        let snapshot = c.snapshot()?;
        assert_eq!(visible_scene(&snapshot, &c.shell), Some(scene));
    }
    for _ in 0..16 {
        if !c.snapshot()?.ui.text_window_open {
            break;
        }
        press(&mut c, GameButton::A);
        c.wait_frames(128)?;
    }
    assert!(
        c.snapshot()?
            .progression
            .active_engine_flags
            .contains("ENGINE_PHONE_CARD")
    );
    assert_eq!(visible_scene(&c.snapshot()?, &c.shell), None);
    Ok(())
}
