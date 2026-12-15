//! The Minnesota field guide. The LCD and semantic rows follow the same
//! selection, search, and registration state as the production menu.
use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Commands, Image, Sprite, Transform, default};
use crystal_assets::AssetRoot;
use crystal_runtime::{RuntimePokemonCatalogSnapshot, RuntimeShellSnapshot};

use super::northstar_dex_art::{self as art, PAPER};
use super::northstar_lcd::{CINNAMON, CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::{
    BevyRuntimeShell, FieldCommandMarker, PLAYFIELD_LEFT, PLAYFIELD_TOP, POKEDEX_SEARCH_TYPES,
    PokemonSpriteSide, PresentedFullscreenFrameSource, RenderedTilesetArt, SOURCE_TILE_SIZE,
    SpriteFrame, TILE_SIZE, VisiblePokedexMode, menu_pokemon, northstar_gear,
};

pub(super) fn spawn(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    rendered: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    let (lcd, portrait) = compose(snapshot, shell, true)?;
    let frame = super::trainer_card_sprite_frame(lcd.pixels(), images);
    super::commit_presented_fullscreen_frame(
        commands,
        rendered,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        3.4,
        images,
    )?;
    if let Some(species) = portrait
        && let Some(front) = super::pokemon_frame_for_art(
            rendered,
            root,
            species,
            PokemonSpriteSide::Front,
            false,
            images,
        )
    {
        spawn_portrait(commands, rendered, images, front, 3.8);
    }
    Ok(())
}

/// Keep the field guide and partner portraits grounded on the same shoreline.
pub(super) fn spawn_portrait(
    commands: &mut Commands,
    rendered: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    front: SpriteFrame,
    z: f32,
) {
    let frame = rendered.portraits.present(front, images);
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let size = frame.size * scale;
    commands.spawn((
        Sprite {
            image: frame.handle,
            custom_size: Some(size),
            ..default()
        },
        Transform::from_xyz(
            PLAYFIELD_LEFT + 126. * scale,
            PLAYFIELD_TOP - 71. * scale + size.y * 0.5,
            z,
        ),
        menu_pokemon::Portrait,
        FieldCommandMarker,
    ));
}

pub(super) fn lines(s: &RuntimeShellSnapshot, shell: &BevyRuntimeShell) -> Result<Vec<String>> {
    Ok(compose(s, shell, false)?.0.labels)
}

pub(super) fn compose<'a>(
    s: &'a RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    paint: bool,
) -> Result<(Screen, Option<&'a str>)> {
    let mut lcd = Screen::new(paint);
    lcd.rect(0, 0, 160, 144, NIGHT);
    let controls = &shell.pokedex_controls;
    if let Some(cursor) = controls.option_cursor {
        options(&mut lcd, shell, cursor)?;
    } else if let Some(cursor) = controls.search_cursor {
        search(&mut lcd, s, shell, cursor)?;
    } else if shell.pokedex_detail_open {
        let mon = super::selected_pokedex_catalog_species(s, shell.pokedex_cursor)?;
        if controls.stats_matchups {
            art::masthead(&mut lcd, &mon.species_id, "MATCHUPS")?;
            super::northstar_dex_matchups::draw(&mut lcd, shell, mon)?;
            stats_controls(&mut lcd, "STATS")?;
        } else if controls.stats_open {
            stats(&mut lcd, mon)?;
        } else {
            detail(&mut lcd, s, shell, mon)?;
            return Ok((lcd, Some(&mon.species_id)));
        }
    } else {
        let species = listing(&mut lcd, s, shell)?;
        return Ok((lcd, species));
    }
    Ok((lcd, None))
}

fn types(mon: &RuntimePokemonCatalogSnapshot) -> Result<Vec<&str>> {
    let mut names = vec![super::source_type_display_name(&mon.type1)?];
    if mon.type2 != mon.type1 {
        names.push(super::source_type_display_name(&mon.type2)?);
    }
    Ok(names)
}

// Keep the species in place as the notebook opens, even on a first catch.
fn portrait(
    lcd: &mut Screen,
    s: &RuntimeShellSnapshot,
    mon: &RuntimePokemonCatalogSnapshot,
    status: &str,
) -> Result<()> {
    art::shore(lcd, s.progression.time.time_of_day, true);
    let number = super::visible_pokedex_number(s, mon);
    lcd.text(6, 20, &format!("NO.{number:03}  {status}"), GOLD)?;
    art::name(lcd, &mon.species_id)?;
    let names = types(mon)?;
    for (i, name) in names.iter().enumerate() {
        art::kind(
            lcd,
            6,
            if names.len() == 1 { 55 } else { 50 + 11 * i },
            name,
        )?;
    }
    Ok(())
}

fn listing<'a>(
    lcd: &mut Screen,
    s: &'a RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) -> Result<Option<&'a str>> {
    let order = super::visible_pokedex_listing(s, shell);
    let controls = &shell.pokedex_controls;
    let searching = controls.search_results.is_some();
    let mode = super::pokedex_mode_labels(shell)[controls.mode.index()];
    let (seen, caught) = super::visible_pokedex_counts(s);
    let total = s
        .pokemon
        .iter()
        .filter(|p| p.minnesota_dex_number.is_some())
        .count();
    let title = if searching {
        match_count(order.len())
    } else {
        mode.to_owned()
    };
    let subtitle = if searching {
        filter_label(controls.search_types.map(|i| POKEDEX_SEARCH_TYPES[i]))
    } else {
        format!("SEEN {seen}/{total}  CAUGHT {caught}")
    };
    art::masthead(lcd, if searching { "SEARCH" } else { "POKEDEX" }, &title)?;
    lcd.text(6, 76, &subtitle, GOLD)?;
    lcd.rect(0, 85, 160, 44, PAPER);
    let mut selected = None;
    let height = super::visible_pokedex_listing_height(shell);
    for (row, &index) in order
        .iter()
        .skip(shell.pokedex_scroll)
        .take(height)
        .enumerate()
    {
        let mon = &s.pokemon[index];
        let known = s.progression.pokedex_seen_species.contains(&mon.species_id);
        let owned = s
            .progression
            .pokedex_caught_species
            .contains(&mon.species_id);
        let active = index == shell.pokedex_cursor;
        if active && known {
            selected = Some(mon);
        }
        if lcd.pixels.is_empty() {
            lcd.labels.push(super::pokedex_entry_row(
                s,
                mon,
                if active { ">" } else { " " },
            ));
            continue;
        }
        let y = 85 + row * 11;
        if active {
            art::focus(lcd, y, 11);
            lcd.text(7, y + 2, ">", GOLD)?;
        }
        let number = super::visible_pokedex_number(s, mon);
        lcd.text(
            17,
            y + 2,
            &format!("{number:03}"),
            if active { MINT } else { CINNAMON },
        )?;
        if known {
            lcd.text(
                42,
                y + 2,
                &mon.species_id,
                if active { CREAM } else { NIGHT },
            )?;
            for (i, name) in types(mon)?.iter().enumerate() {
                art::emblem(lcd, 113 + i * 12, y + 2, name);
            }
            if owned {
                art::ball(lcd, 142, y + 2);
            }
        } else {
            lcd.text(42, y + 2, "UNSEEN", if active { CREAM } else { LAKE })?;
        }
    }
    if let Some(mon) = selected {
        let status = if s
            .progression
            .pokedex_caught_species
            .contains(&mon.species_id)
        {
            "CAUGHT"
        } else {
            "SEEN"
        };
        if lcd.pixels.is_empty() {
            lcd.labels
                .push(format!("{} / {status}", types(mon)?.join("/")));
        } else {
            portrait(lcd, s, mon, status)?;
        }
    } else {
        art::shore(lcd, s.progression.time.time_of_day, false);
        if order.is_empty() {
            let empty = if controls.mode == VisiblePokedexMode::Caught {
                "NO CATCHES"
            } else {
                "NO SIGHTINGS"
            };
            lcd.text(6, 24, empty, GOLD)?;
            lcd.text(6, 41, "MINNESOTA", CREAM)?;
            lcd.text(6, 53, "FIELD GUIDE", CREAM)?;
            lcd.text(
                6,
                91,
                if seen == 0 {
                    "MEET A WILD POKEMON."
                } else {
                    "CATCH ONE TO ADD IT HERE."
                },
                NIGHT,
            )?;
        } else {
            let mon = super::selected_pokedex_catalog_species(s, shell.pokedex_cursor)?;
            let number = super::visible_pokedex_number(s, mon);
            lcd.scaled_text(6, 24, &format!("NO.{number:03}"), CREAM, 2)?;
            lcd.text(6, 47, "NOT SEEN YET", GOLD)?;
        }
    }
    if order.len() > height {
        let thumb = (44 * height / order.len()).max(3);
        let offset = shell.pokedex_scroll * (44 - thumb) / (order.len() - height);
        lcd.rect(157, 85, 3, 44, LAKE);
        lcd.rect(157, 85 + offset, 3, thumb, MINT);
    } else if order.len() <= 2 {
        art::inlet(lcd, 85 + 11 * order.len().max(1));
    }
    if searching {
        lcd.footer("A OPEN", "B EDIT SEARCH")?;
    } else {
        lcd.text(3, 133, "SEL SORT START FIND", MINT)?;
        lcd.text(
            121,
            133,
            if selected.is_some() {
                "A OPEN"
            } else {
                "B BACK"
            },
            GOLD,
        )?;
    }
    Ok(selected.map(|p| p.species_id.as_str()))
}

fn detail(
    lcd: &mut Screen,
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    mon: &RuntimePokemonCatalogSnapshot,
) -> Result<()> {
    let entry = s
        .presentation
        .pokedex_entries
        .get(&mon.species_id)
        .context("regional Pokédex entry")?;
    let number = super::visible_pokedex_number(s, mon);
    let new = shell.pokedex_scripted_entry;
    let caught = new
        || s.progression
            .pokedex_caught_species
            .contains(&mon.species_id);
    let status = if new {
        "NEW!"
    } else if caught {
        "CAUGHT"
    } else {
        "SEEN"
    };
    let kinds = types(mon)?;
    let page = shell.pokedex_detail_page;
    let pages = if caught { entry.pages.len() } else { 2 };
    let notes = if caught {
        let text = entry.pages.get(page).context("regional field notes page")?;
        super::wrap_boot_text_for_box(text, 18, 3)
    } else if page == 0
        && let Some((source, level)) = super::northstar_dex_area::level_evolution(s, shell, mon)
    {
        vec![
            format!("To get {},", mon.species_id),
            format!("raise {source}"),
            format!("to level {level}."),
        ]
    } else if page == 0 {
        vec![
            "Catch this Pokemon to".into(),
            "add its size and field".into(),
            "notes to your guide.".into(),
        ]
    } else {
        vec![
            "Choose AREA to look for".into(),
            "wild sightings. Use CRY".into(),
            "to hear its call again.".into(),
        ]
    };
    let actions = [if caught { "PAGE" } else { "INFO" }, "AREA", "CRY", "STATS"];
    let selected = shell.pokedex_controls.entry_action;
    if lcd.pixels.is_empty() {
        lcd.labels.extend([
            format!("No.{number:03} {} / {status}", mon.species_id),
            entry.classification.clone(),
            kinds.join("/"),
        ]);
        if caught {
            let (height, weight) = super::pokedex_measurements(entry, true);
            lcd.labels.push(format!("HT {height} WT {weight}"));
        }
        lcd.labels.push(format!("Page {}/{pages}", page + 1));
        lcd.labels.extend(notes);
        if new {
            lcd.labels.push("A Continue".into());
        } else {
            for (i, label) in actions.iter().enumerate() {
                lcd.labels
                    .push(format!("{}{label}", if i == selected { ">" } else { " " }));
            }
            lcd.labels.push("Left/Right action".into());
        }
        return Ok(());
    }
    if new {
        art::masthead(lcd, "POKEDEX", "NEW ENTRY")?;
    } else {
        lcd.tabs(&actions, selected)?;
    }
    portrait(lcd, s, mon, status)?;
    lcd.rect(0, 74, 160, 13, LAKE);
    lcd.rect(0, 74, 3, 13, GOLD);
    lcd.text(6, 77, &entry.classification.to_ascii_uppercase(), GOLD)?;
    let position = format!("{}/{pages}", page + 1);
    lcd.text(155 - position.len() * 6, 77, &position, MINT)?;
    lcd.rect(0, 87, 160, 42, CREAM);
    if caught {
        let h = entry.height_digits;
        let w = entry.weight_digits;
        lcd.text(6, 89, &format!("{} FT {} IN", h / 100, h % 100), CINNAMON)?;
        let weight = format!("{}.{} LB", w / 10, w % 10);
        lcd.text(155 - 6 * weight.len(), 89, &weight, CINNAMON)?;
    } else {
        lcd.text(6, 89, "SIZE UNKNOWN", CINNAMON)?;
    }
    for (i, line) in notes.iter().enumerate() {
        lcd.text(6, 99 + i * 10, &line.to_ascii_uppercase(), NIGHT)?;
    }
    if new {
        lcd.footer(
            "ADDED TO DEX",
            if page + 1 == pages {
                "A CONTINUE"
            } else {
                "A NEXT"
            },
        )?;
    } else {
        lcd.footer("^v ENTRY", "B BACK")?;
        let action = ["A NEXT", "A MAP", "A PLAY", "A STATS"][selected];
        lcd.text(80 - action.len() * 3, 133, action, CREAM)?;
    }
    Ok(())
}

fn stats(lcd: &mut Screen, mon: &RuntimePokemonCatalogSnapshot) -> Result<()> {
    let b = &mon.base_stats;
    let values = [
        ("HP", b.hp),
        ("ATTACK", b.attack),
        ("DEFENSE", b.defense),
        ("SP. ATK", b.special_attack),
        ("SP. DEF", b.special_defense),
        ("SPEED", b.speed),
    ];
    let total: u32 = values.iter().map(|&(_, n)| u32::from(n)).sum();
    art::masthead(lcd, &mon.species_id, "BASE STATS")?;
    lcd.rect(0, 15, 160, 16, LAKE);
    for (i, name) in types(mon)?.iter().enumerate() {
        art::kind(lcd, 7 + 77 * i, 19, name)?;
    }
    for (i, (label, value)) in values.into_iter().enumerate() {
        let y = 31 + i * 13;
        lcd.rect(0, y, 160, 13, if i % 2 == 0 { PAPER } else { CREAM });
        lcd.text(6, y + 3, &format!("{label:<7} {value:>3}"), NIGHT)?;
        art::meter(lcd, y + 3, usize::from(value), 255, art::stat_color(i));
    }
    lcd.rect(0, 109, 160, 20, LAKE);
    lcd.text(6, 115, &format!("BASE STAT TOTAL   {total:>3}"), GOLD)?;
    stats_controls(lcd, "CHART")
}

fn stats_controls(lcd: &mut Screen, next: &str) -> Result<()> {
    if lcd.pixels.is_empty() {
        lcd.labels
            .push(format!("Up/Down entry  Left/Right {next}  B Back"));
        return Ok(());
    }
    lcd.footer("^v ENTRY", "B BACK")?;
    lcd.text(61, 133, &format!("<>{next}"), CREAM)
}

fn options(lcd: &mut Screen, shell: &BevyRuntimeShell, cursor: usize) -> Result<()> {
    let labels = super::pokedex_mode_labels(shell);
    let descriptions = [
        "SEEN IN NUMBER ORDER",
        "ALL REGIONAL NUMBERS",
        "SEEN IN NAME ORDER",
        "ONLY POKEMON YOU CAUGHT",
    ];
    ensure!(cursor < descriptions.len(), "invalid regional sort");
    art::masthead(lcd, "POKEDEX", "SORT")?;
    lcd.rect(0, 15, 160, 114, CREAM);
    lcd.photo(12, 15, 45);
    for (i, label) in labels.iter().enumerate() {
        let y = 60 + i * 13;
        let active = cursor == i;
        if active {
            art::focus(lcd, y, 13);
        }
        lcd.text(
            7,
            y + 3,
            &format!("{}{label}", if active { "> " } else { "  " }),
            if active { CREAM } else { NIGHT },
        )?;
        if shell.pokedex_controls.mode.index() == i {
            lcd.text(117, y + 3, "IN USE", if active { MINT } else { CINNAMON })?;
        }
    }
    lcd.rect(0, 112, 160, 17, LAKE);
    lcd.text(6, 117, descriptions[cursor], GOLD)?;
    lcd.footer("A APPLY", "B BACK")
}

fn match_count(n: usize) -> String {
    if n == 1 {
        "1 MATCH".into()
    } else {
        format!("{n} MATCHES")
    }
}

fn filter_label([a, b]: [&str; 2]) -> String {
    if b == "----" {
        a.into()
    } else {
        format!("{a} + {b}")
    }
}

fn search(
    lcd: &mut Screen,
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    cursor: usize,
) -> Result<()> {
    let controls = &shell.pokedex_controls;
    let matches = super::regional_pokedex_matches(s, controls.mode, controls.search_types);
    let names = controls.search_types.map(|i| POKEDEX_SEARCH_TYPES[i]);
    if lcd.pixels.is_empty() {
        lcd.labels
            .push(format!("FIND BY TYPE / {}", match_count(matches.len())));
        let second = if names[1] == "----" { "ANY" } else { names[1] };
        let rows = [
            format!("TYPE 1 {}", names[0]),
            format!("TYPE 2 {second}"),
            "SHOW MATCHES".into(),
            "CANCEL".into(),
        ];
        for (i, row) in rows.into_iter().enumerate() {
            lcd.labels
                .push(format!("{}{row}", if i == cursor { ">" } else { " " }));
        }
        if matches.is_empty() {
            lcd.labels.push("NO MATCH. CHANGE TYPE.".into());
        }
        for &i in matches.iter().take(3) {
            lcd.labels.push(s.pokemon[i].species_id.clone());
        }
        lcd.labels.push("Left/Right change type".into());
        return Ok(());
    }
    art::masthead(lcd, "TYPE SEARCH", &match_count(matches.len()))?;
    northstar_gear::shore(lcd, s.progression.time.time_of_day, false);
    lcd.text(6, 19, "DISCOVERIES", GOLD)?;
    if matches.is_empty() {
        lcd.text(6, 34, "NO MATCH.", CREAM)?;
        lcd.text(6, 47, "CHANGE TYPE.", MINT)?;
    } else {
        for (row, &i) in matches.iter().take(3).enumerate() {
            let mon = &s.pokemon[i];
            let y = 31 + row * 12;
            lcd.text(6, y, &mon.species_id, CREAM)?;
            if s.progression
                .pokedex_caught_species
                .contains(&mon.species_id)
            {
                art::ball(lcd, 71, y);
            }
        }
        if matches.len() > 3 {
            lcd.text(84, 55, "...", CREAM)?;
        }
    }
    lcd.rect(0, 68, 160, 61, PAPER);
    for (i, label) in ["TYPE 1", "TYPE 2", "SHOW MATCHES", "CANCEL"]
        .into_iter()
        .enumerate()
    {
        let y = 68 + i * 15;
        let active = cursor == i;
        if active {
            art::focus(lcd, y, 15);
        }
        lcd.text(
            9,
            y + 4,
            &format!("{}{label}", if active { "> " } else { "  " }),
            if active { CREAM } else { NIGHT },
        )?;
        if i < 2 {
            lcd.rect(66, y + 1, 87, 13, LAKE);
            lcd.text(69, y + 4, "<", MINT)?;
            if names[i] == "----" {
                lcd.text(100, y + 4, "ANY", CREAM)?;
            } else {
                art::kind(lcd, 80, y + 4, names[i])?;
            }
            lcd.text(145, y + 4, ">", MINT)?;
        }
    }
    lcd.footer(
        if cursor < 2 {
            "< > CHANGE TYPE"
        } else {
            "A SELECT"
        },
        "B BACK",
    )
}
