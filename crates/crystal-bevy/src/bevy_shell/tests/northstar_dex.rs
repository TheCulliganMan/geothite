//! Isolated Pokédex fixtures. Never open a player save or run a campaign.
use std::path::PathBuf;

use anyhow::Result;
use bevy::ecs::world::CommandQueue;
use bevy::prelude::{Assets, Commands, Image, World};
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};

use super::super::{
    RenderedTilesetArt, SpecialRoutineEffect, VisiblePokedexMode, VisibleShellController,
    activate_visible_special_routine_boundary, mark_runtime_snapshot_dirty, menu_pokemon,
    northstar_dex, open_visible_pokedex_menu, spawn_field_pokedex_screen,
    visible_pokedex_menu_entries, visible_pokedex_order,
};
use super::keepsakes_phone::setup;
use super::winona::press;

fn screen(c: &VisibleShellController, name: &str, portrait: bool) -> Result<String> {
    let s = c.shell.shell.presentation_snapshot()?;
    let lines = visible_pokedex_menu_entries(&s, &c.shell)?.join("\n");
    for modeled in [false, true] {
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let mut art = RenderedTilesetArt::default();
        art.portraits.enabled = modeled;
        let mut images = Assets::<Image>::default();
        spawn_field_pokedex_screen(
            &mut Commands::new(&mut queue, &world),
            &s,
            &c.shell,
            &mut art,
            &c.shell.asset_root,
            &mut images,
        )?;
        queue.apply(&mut world);
        let count = world
            .query::<&menu_pokemon::Portrait>()
            .iter(&world)
            .count();
        assert_eq!(
            count,
            usize::from(portrait),
            "{name} {lines} {:?}",
            art.pokemon_errors
        );
        let pixels = super::render_pc_audit_canvas(&mut world, &images, name);
        assert!(pixels.pixels().all(|p| p[3] == 255), "{name} transparency");
        if let Some(dir) = std::env::var_os("POKEDEX_RENDER_DIR") {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir)?;
            let view = if modeled { "model" } else { "classic" };
            pixels.save(dir.join(format!("northstar-{name}-{view}.png")))?;
        }
    }
    Ok(lines)
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn every_regional_number_fits_the_lcd_and_keeps_its_field_notes() -> Result<()> {
    let mut c = setup()?;
    let mut s = c.shell.shell.presentation_snapshot()?;
    let order = visible_pokedex_order(&s, VisiblePokedexMode::Old);
    assert!(!order.is_empty());
    s.progression.pokedex_seen_species = order
        .iter()
        .map(|&i| s.pokemon[i].species_id.clone())
        .collect();
    s.progression.pokedex_caught_species = s.progression.pokedex_seen_species.clone();
    for (row, &index) in order.iter().enumerate() {
        let mon = &s.pokemon[index];
        c.shell.pokedex_cursor = index;
        c.shell.pokedex_scroll = row.min(order.len().saturating_sub(4));
        c.shell.pokedex_detail_open = false;
        c.shell.pokedex_controls.stats_open = false;
        let (_, portrait) = northstar_dex::compose(&s, &c.shell, true)?;
        assert_eq!(portrait, Some(mon.species_id.as_str()));
        c.shell.pokedex_detail_open = true;
        let entry = &s.presentation.pokedex_entries[&mon.species_id];
        for (page, text) in entry.pages.iter().enumerate() {
            c.shell.pokedex_detail_page = page;
            northstar_dex::compose(&s, &c.shell, true)?;
            let notes = visible_pokedex_menu_entries(&s, &c.shell)?.join(" ");
            let prose = text
                .split_whitespace()
                .filter(|word| *word != "@")
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                notes.contains(&prose),
                "{} lost text: {notes} / {prose}",
                mon.species_id
            );
        }
        c.shell.pokedex_controls.stats_open = true;
        northstar_dex::compose(&s, &c.shell, true)?;
        c.shell.pokedex_controls.stats_matchups = true;
        northstar_dex::compose(&s, &c.shell, true)?;
        c.shell.pokedex_controls.stats_matchups = false;
    }
    eprintln!("Validated {} regional entries", order.len());
    Ok(())
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn a_prize_opens_its_own_entry_even_after_inspecting_another_species() -> Result<()> {
    let mut c = setup()?;
    c.shell.shell.record_pokedex_caught("BIRCHIT")?;
    c.shell.shell.record_pokedex_caught("PADDARRAY")?;
    let s = c.shell.shell.presentation_snapshot()?;
    let order = visible_pokedex_order(&s, VisiblePokedexMode::New);
    c.shell.pokedex_controls.previous_entry = Some(order[0]);
    let prize = &s.pokemon[order[1]];
    let effect = SpecialRoutineEffect::GameCornerPrizeMonCheckDex {
        species: prize.species_id.clone(),
        species_int_id: prize.int_id,
        already_caught: false,
        recorded_caught: true,
    };
    assert!(activate_visible_special_routine_boundary(
        &mut c.shell,
        &effect
    )?);
    assert_eq!(c.shell.pokedex_cursor, order[1]);
    assert!(screen(&c, "prize", true)?.contains("PADDARRAY / NEW!"));
    Ok(())
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn capture_shows_the_new_entry_before_registration() -> Result<()> {
    let mut c = setup()?;
    open_visible_pokedex_menu(&mut c.shell)?;
    let s = c.shell.shell.presentation_snapshot()?;
    let order = visible_pokedex_order(&s, VisiblePokedexMode::Old);
    c.shell.pokedex_cursor = order[6];
    c.shell.pokedex_scripted_entry = true;
    c.shell.pokedex_detail_open = true;
    let text = screen(&c, "registered", true)?;
    assert!(
        text.contains("BIRCHIT / NEW!") && text.contains("HT ") && !text.contains(">PAGE"),
        "{text}"
    );
    press(&mut c, A);
    assert!(screen(&c, "registered-2", true)?.contains("Page 2/"));
    Ok(())
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn discoveries_search_and_detail_use_the_production_cursor() -> Result<()> {
    let mut c = setup()?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    open_visible_pokedex_menu(&mut c.shell)?;
    assert!(screen(&c, "empty", false)?.contains("NO SIGHTINGS"));
    c.shell.shell.record_pokedex_caught("BIRCHIT")?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    open_visible_pokedex_menu(&mut c.shell)?;
    let first = screen(&c, "first", true)?;
    assert!(
        first.contains(">C007 BIRCHIT") && !first.contains("-----"),
        "{first}"
    );
    for species in ["LOOBIT", "PADDARRAY", "PATHFANG"] {
        c.shell.shell.record_pokedex_seen(species)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let list = screen(&c, "discoveries", true)?;
    assert!(
        list.contains("SEEN 4/") && list.contains("CAUGHT 1"),
        "{list}"
    );
    press(&mut c, A);
    let notes = screen(&c, "notes", true)?;
    assert!(
        notes.contains(">PAGE") && notes.contains("HT ") && !notes.contains('@'),
        "{notes}"
    );
    press(&mut c, A);
    assert!(screen(&c, "notes-2", true)?.contains("Page 2/"));
    for _ in 0..3 {
        press(&mut c, Right);
    }
    press(&mut c, A);
    assert!(screen(&c, "stats", false)?.contains("BASE STAT TOTAL"));
    press(&mut c, Right);
    assert!(screen(&c, "matchups", false)?.contains("WEAK 2X GRASS, ELECTRIC"));
    press(&mut c, Down);
    assert!(screen(&c, "compare", false)?.contains("PADDARRAY"));
    press(&mut c, Up);
    press(&mut c, B);
    assert!(screen(&c, "actions", true)?.contains(">STATS"));
    press(&mut c, Down);
    let seen = screen(&c, "seen", true)?;
    assert!(seen.contains(">AREA") && !seen.contains("HT "), "{seen}");
    press(&mut c, A);
    assert!(screen(&c, "area", false)?.contains(" AREA"));
    press(&mut c, B);
    press(&mut c, Left);
    press(&mut c, A);
    assert!(screen(&c, "info", true)?.contains("Choose AREA"));
    press(&mut c, B);
    let cursor = c.shell.pokedex_cursor;
    press(&mut c, Select);
    press(&mut c, Down);
    assert!(screen(&c, "sort", false)?.contains("> FULL INDEX"));
    press(&mut c, A);
    assert_eq!(c.shell.pokedex_cursor, cursor);
    let index = screen(&c, "index", true)?;
    assert!(index.contains("-----"), "{index}");
    press(&mut c, Up);
    let hidden = screen(&c, "hidden", false)?;
    assert!(
        hidden
            .lines()
            .any(|l| l.starts_with('>') && l.ends_with("-----"))
    );
    press(&mut c, A);
    assert!(!c.shell.pokedex_detail_open);
    press(&mut c, Down);
    press(&mut c, Select);
    press(&mut c, Down);
    press(&mut c, A);
    assert_eq!(c.shell.pokedex_cursor, cursor);
    screen(&c, "alphabetical", true)?;
    press(&mut c, Start);
    press(&mut c, Right);
    press(&mut c, Down);
    press(&mut c, Down);
    press(&mut c, A);
    assert!(screen(&c, "no-matches", false)?.contains("NO MATCH."));
    press(&mut c, Right);
    assert!(screen(&c, "find", false)?.contains("WATER"));
    press(&mut c, Down);
    press(&mut c, Down);
    press(&mut c, A);
    let results = screen(&c, "results", true)?;
    assert!(
        results.contains("BIRCHIT") && results.contains("LOOBIT") && !results.contains("PADDARRAY"),
        "{results}"
    );
    press(&mut c, A);
    press(&mut c, B);
    assert!(c.shell.pokedex_controls.search_results.is_some());
    press(&mut c, B);
    assert_eq!(c.shell.pokedex_controls.search_types, [3, 0]);
    press(&mut c, B);
    assert_eq!(c.shell.pokedex_cursor, cursor);
    press(&mut c, Select);
    press(&mut c, Down);
    press(&mut c, A);
    let caught = screen(&c, "caught", true)?;
    assert!(caught.contains("BIRCHIT") && !caught.contains("LOOBIT"));
    Ok(())
}
