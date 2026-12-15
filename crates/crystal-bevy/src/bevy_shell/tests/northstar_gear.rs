//! Isolated Minnesota Pokégear checks. No campaign replay or save I/O.
use std::path::PathBuf;

use anyhow::{Context, Result};
use bevy::prelude::{ButtonInput, KeyCode};
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};
use crystal_core::world::encounters::TimeOfDay;

use super::super::northstar_journal::Section;
use super::super::{
    PokegearPage, RuntimeShellSnapshot, StartMenuOption, VisibleShellController,
    apply_visible_pokegear_card_controls, mark_runtime_snapshot_dirty, northstar_gear,
    northstar_radio, visible_pokegear_menu_entries, visible_start_menu_options,
};
use super::keepsakes_phone::setup;
use super::winona::press;

fn open() -> Result<VisibleShellController> {
    let mut c = setup()?;
    press(&mut c, Start);
    let s = c.snapshot()?;
    let gear = visible_start_menu_options(&c.shell, &s)
        .iter()
        .position(|o| *o == StartMenuOption::Pokegear)
        .context("Pokégear option")?;
    for _ in 0..gear {
        press(&mut c, Down);
    }
    press(&mut c, A);
    assert_eq!(c.shell.pokegear_page, PokegearPage::Phone);
    assert!(entries(&c)?.contains(">MOM"));
    Ok(c)
}

fn entries(c: &VisibleShellController) -> Result<String> {
    Ok(visible_pokegear_menu_entries(&c.shell.shell.snapshot()?, &c.shell)?.join(" "))
}

fn card(c: &VisibleShellController, s: &RuntimeShellSnapshot, name: &str) -> Result<()> {
    let pixels = northstar_gear::render(&c.shell, s)?;
    assert_eq!(pixels.len(), 160 * 144 * 4);
    assert!(pixels.chunks_exact(4).all(|rgba| rgba[3] == 255));
    if !name.is_empty()
        && let Some(dir) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE")
    {
        image::save_buffer(
            PathBuf::from(dir).join(format!("gear-{name}.png")),
            &pixels,
            160,
            144,
            image::ColorType::Rgba8,
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn atlas_pins_and_clock_reminders_follow_the_real_controller() -> Result<()> {
    let mut c = open()?;
    let mut s = c.snapshot()?;
    let phone = entries(&c)?;
    assert!(phone.contains("CLOCK MAP [PHONE] RADIO"));
    assert!(phone.contains("Up/Down PICK  A CALL  B CLOSE"));
    press(&mut c, Down);
    assert!(entries(&c)?.contains(">PHOTO ALBUM"));
    assert!(entries(&c)?.contains("A VIEW"));
    press(&mut c, A);
    assert!(!entries(&c)?.contains("[PHONE]"), "album owns Left/Right");
    press(&mut c, B);
    press(&mut c, Right);
    press(&mut c, Left);
    assert!(entries(&c)?.contains(">PHOTO ALBUM"));
    press(&mut c, Left);
    assert!(entries(&c)?.contains(">WINONA"));
    assert!(entries(&c)?.contains("CLOCK [MAP] PHONE RADIO"));
    assert!(entries(&c)?.contains("ALL 01/40"));
    assert!(entries(&c)?.contains("A EXITS"));
    card(&c, &s, "here")?;
    press(&mut c, A);
    assert!(entries(&c)?.contains("R01 W > ROCHESTER"));
    press(&mut c, B);
    press(&mut c, Select);
    assert!(entries(&c)?.contains("PLACES 01/20"));
    press(&mut c, Up);
    assert!(entries(&c)?.contains(">ROCHESTER"));
    assert!(entries(&c)?.contains("PLACES 02/20"));
    card(&c, &s, "places")?;
    press(&mut c, Select);
    assert!(entries(&c)?.contains("ROADS 02/20"));
    card(&c, &s, "roads")?;
    press(&mut c, Select);
    assert!(entries(&c)?.contains("ALL"));
    for _ in 0..c.shell.minnesota_atlas.len() {
        if entries(&c)?.contains(">DULUTH") {
            break;
        }
        press(&mut c, Up);
    }
    assert!(entries(&c)?.contains(">DULUTH"));
    card(&c, &s, "duluth")?;
    press(&mut c, A);
    card(&c, &s, "guide")?;
    assert!(entries(&c)?.contains("1/2"));
    assert!(!entries(&c)?.contains("[MAP]"));
    press(&mut c, Start);
    assert!(entries(&c)?.contains("DULUTH"));
    press(&mut c, Right);
    assert_eq!(c.shell.pokegear_page, PokegearPage::Map);
    press(&mut c, Down);
    assert!(entries(&c)?.contains("R10 E > DULUTH"));
    press(&mut c, A);
    assert!(entries(&c)?.contains("A UNPIN"));
    card(&c, &s, "pinned")?;
    press(&mut c, B);
    let pinned = entries(&c)?;
    assert!(pinned.contains(">DULUTH  PINNED"));
    assert!(pinned.contains("A GUIDE"));
    assert!(pinned.contains("Start: jump to YOU"));
    card(&c, &s, "destination")?;
    press(&mut c, Start);
    assert!(entries(&c)?.contains(">WINONA"));
    assert!(entries(&c)?.contains("Start: jump to PIN"));
    card(&c, &s, "recall")?;
    press(&mut c, Start);
    assert_eq!(entries(&c)?, pinned);
    press(&mut c, Left);
    assert!(entries(&c)?.contains("PINNED TRIP"));
    assert!(entries(&c)?.contains("[CLOCK] MAP PHONE RADIO"));
    card(&c, &s, "trip")?;
    assert!(entries(&c)?.contains("SELECT MORE"));
    // A compatible filter should still be in effect on return.
    press(&mut c, Right);
    press(&mut c, Select);
    assert!(entries(&c)?.contains("PLACES"));
    press(&mut c, Left);
    press(&mut c, Select);
    assert!(entries(&c)?.contains("ROUTE GUIDE  PINNED"));
    press(&mut c, B);
    assert!(entries(&c)?.contains("PLACES"));
    // Browsing away from a pin must not send the shortcut to another stop.
    press(&mut c, Select);
    assert!(entries(&c)?.contains("ROADS"));
    press(&mut c, Left);
    press(&mut c, Select);
    let guide = entries(&c)?;
    assert!(
        guide.contains("ROUTE GUIDE  PINNED") && guide.contains("DULUTH"),
        "{guide}"
    );
    press(&mut c, Down);
    assert!(entries(&c)?.contains("R10 E > DULUTH"));
    press(&mut c, B);
    assert!(entries(&c)?.contains(">DULUTH  PINNED"));
    press(&mut c, Left);
    press(&mut c, Up);
    assert!(entries(&c)?.contains("VAREL"));
    press(&mut c, Down);
    assert!(entries(&c)?.contains("PINNED TRIP"));
    press(&mut c, A);
    assert!(entries(&c)?.contains(Section::Trail.entry(&s).reminder().0));
    for (period, hour, name, expected) in [
        (TimeOfDay::Morning, 7, "morning", "7:05 AM"),
        (TimeOfDay::Day, 12, "day", "12:05 PM"),
        (TimeOfDay::Night, 0, "night", "12:05 AM"),
    ] {
        let time = &mut s.progression.time;
        time.time_of_day = period;
        time.registers.hours = hour;
        time.registers.minutes = 5;
        card(&c, &s, name)?;
        assert!(
            visible_pokegear_menu_entries(&s, &c.shell)?
                .join(" ")
                .contains(expected)
        );
    }
    press(&mut c, A);
    assert!(entries(&c)?.contains("VAREL"));
    card(&c, &s, "gym")?;
    press(&mut c, B);
    c.wait_frames(48)?;
    assert!(!c.shell.pokegear_menu_open);
    press(&mut c, A);
    press(&mut c, Left);
    assert!(entries(&c)?.contains("PINNED"));
    assert!(entries(&c)?.contains(">DULUTH"));
    press(&mut c, A);
    press(&mut c, A);
    assert!(entries(&c)?.contains("A PIN"));
    press(&mut c, B);
    press(&mut c, Select);
    press(&mut c, Start);
    assert!(entries(&c)?.contains("PLACES 01/20"));
    press(&mut c, Select);
    assert!(entries(&c)?.contains("ROADS 01/20"));
    press(&mut c, Start);
    let here = entries(&c)?;
    assert!(
        here.contains("ALL 01/40"),
        "jump must reveal the current stop"
    );
    assert!(!here.contains("Start:"), "no pin to return to");
    press(&mut c, B);
    c.wait_frames(48)?;
    assert_eq!(s.overworld, c.snapshot()?.overworld);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn gear_tabs_follow_unlocks_and_keep_the_clock_usable_without_a_pin() -> Result<()> {
    let mut c = setup()?;
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for key in ["ENGINE_MAP_CARD", "ENGINE_PHONE_CARD"] {
        flags.set_engine_flag(key, false)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    super::super::open_visible_pokegear_menu(&mut c.shell)?;
    let s = c.snapshot()?;
    let clock = entries(&c)?;
    assert!(clock.starts_with("Right [CLOCK] RADIO"), "{clock}");
    card(&c, &s, "two-tabs")?;
    press(&mut c, Left);
    assert_eq!(c.shell.pokegear_page, PokegearPage::Clock);
    press(&mut c, Up);
    assert!(entries(&c)?.contains("VAREL"));
    press(&mut c, Down);
    assert!(entries(&c)?.contains(Section::Trail.entry(&s).reminder().0));
    press(&mut c, Right);
    assert!(entries(&c)?.starts_with("Left CLOCK [RADIO]"));
    press(&mut c, Right);
    assert_eq!(c.shell.pokegear_page, PokegearPage::Radio);
    press(&mut c, Left);
    assert_eq!(c.shell.pokegear_page, PokegearPage::Clock);
    // Check both long readouts against the lake reflection in the morning.
    c.shell.pokegear_cursor = c
        .shell
        .minnesota_atlas
        .iter()
        .find(|stop| stop.landmark.name == "INTERNATIONAL FALLS")
        .context("International Falls")?
        .cursor;
    let mut morning = s;
    morning.progression.time.day_of_week = 3;
    morning.progression.time.time_of_day = TimeOfDay::Morning;
    morning.progression.time.registers.hours = 7;
    northstar_gear::open(&mut c.shell, &morning);
    card(&c, &morning, "long-labels")?;
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn regional_radio_wraps_pages_and_restores_music_on_both_exits() -> Result<()> {
    let mut c = open()?;
    let s = c.snapshot()?;
    let original = c
        .shell
        .shell
        .current_music_id()
        .unwrap_or("MUSIC_NONE")
        .to_owned();
    assert!(
        !s.progression
            .active_engine_flags
            .contains("ENGINE_RADIO_CARD")
    );
    press(&mut c, Right);
    assert_eq!(c.shell.pokegear_page, PokegearPage::Radio);
    assert!(entries(&c)?.contains("CLOCK MAP PHONE [RADIO]"));
    for (i, station) in northstar_radio::STATIONS.iter().enumerate() {
        let expected = c
            .shell
            .shell
            .runtime()
            .data()
            .minnesota_cue(&s.overworld.map_name, station.music)
            .unwrap_or(station.fallback_music);
        assert_eq!(c.shell.active_music.as_deref(), Some(expected));
        assert!(c.shell.pokegear_radio_broadcast.is_none());
        for page in 0..northstar_radio::PAGES {
            let text = entries(&c)?;
            assert!(text.contains(station.name), "{text}");
            assert!(text.contains(&format!("{}/{}", page + 1, northstar_radio::PAGES)));
            card(&c, &s, &format!("radio-{i}-{page}"))?;
            press(&mut c, A);
            assert_eq!(c.shell.active_music.as_deref(), Some(expected));
        }
        assert!(entries(&c)?.contains("1/3"));
        press(&mut c, Down);
    }
    assert!(entries(&c)?.contains(northstar_radio::STATIONS[0].name));
    press(&mut c, Left);
    assert_eq!(c.shell.active_music.as_deref(), Some(original.as_str()));
    assert!(entries(&c)?.contains("FIELD LINE"));
    press(&mut c, Right);
    press(&mut c, Up);
    assert!(entries(&c)?.contains("LANTERN HOUR"));
    press(&mut c, B);
    c.wait_frames(48)?;
    assert!(!c.shell.pokegear_menu_open);
    assert_eq!(c.shell.active_music.as_deref(), Some(original.as_str()));
    let after = c.snapshot()?;
    assert_eq!(s.overworld, after.overworld);
    assert_eq!(
        s.progression.radio_tuning_knob,
        after.progression.radio_tuning_knob
    );
    assert_eq!(
        s.progression.active_engine_flags,
        after.progression.active_engine_flags
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn physical_confirm_does_not_double_pin_and_all_stops_render() -> Result<()> {
    let mut c = open()?;
    let s = c.snapshot()?;
    press(&mut c, Left);
    let mut keys = ButtonInput::default();
    assert!(apply_visible_pokegear_card_controls(
        &keys,
        &mut c.shell,
        true
    ));
    keys.press(KeyCode::KeyZ);
    for _ in 0..20 {
        assert!(apply_visible_pokegear_card_controls(
            &keys,
            &mut c.shell,
            true
        ));
    }
    assert!(entries(&c)?.contains("ROUTE GUIDE"));
    assert!(!entries(&c)?.contains("A UNPIN"));
    keys.release(KeyCode::KeyZ);
    apply_visible_pokegear_card_controls(&keys, &mut c.shell, true);
    press(&mut c, B);
    assert_eq!(c.shell.minnesota_atlas.len(), 40);
    for i in 0..c.shell.minnesota_atlas.len() {
        c.shell.pokegear_cursor = c.shell.minnesota_atlas[i].cursor;
        card(&c, &s, "")?;
        northstar_gear::choose(&mut c.shell);
        assert!(
            !northstar_gear::lines(&c.shell, &s)?
                .join(" ")
                .contains("NO MAPPED ROAD")
        );
        card(&c, &s, "")?;
        assert!(northstar_gear::back(&mut c.shell));
    }
    Ok(())
}
