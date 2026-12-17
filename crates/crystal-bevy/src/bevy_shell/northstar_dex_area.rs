//! Wild sites and the trainer's position on the illustrated Pokégear atlas.
use anyhow::{Context, Result};
use crystal_core::systems::evolution::METHOD_LEVEL;
use crystal_runtime::RuntimePokemonCatalogSnapshot;

use super::minnesota_atlas_routes::{self, Stop};
use super::northstar_lcd::{CINNAMON, CREAM, GOLD, LAKE, NIGHT, Screen};
use super::{BevyRuntimeShell, RuntimeShellSnapshot, northstar_directions, northstar_gear};

/// Only disclose how to obtain an evolution after the player has seen it.
/// Follow the installed regional family, including its actual level threshold.
pub(super) fn level_evolution<'a>(
    s: &'a RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    target: &RuntimePokemonCatalogSnapshot,
) -> Option<(&'a str, u8)> {
    if target.minnesota_dex_number.is_none()
        || !s
            .progression
            .pokedex_seen_species
            .contains(&target.species_id)
    {
        return None;
    }
    let table = &shell.runtime.data().evolutions;
    for source in s
        .pokemon
        .iter()
        .filter(|mon| mon.minnesota_dex_number.is_some())
    {
        let Ok(entries) = table.entries_for(&source.species_id) else {
            continue;
        };
        for rule in entries {
            if rule.method == METHOD_LEVEL && rule.species == target.species_id {
                return Some((&source.species_id, rule.level?));
            }
        }
    }
    None
}

fn no_site(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    species: &RuntimePokemonCatalogSnapshot,
) -> [String; 2] {
    let locked = super::regional_dex_areas::starter_habitats(s).locked(&species.species_id);
    if let Some((source, level)) = level_evolution(s, shell, species) {
        [
            if locked {
                "WIN AT ELY FOR STARTERS"
            } else {
                "NO KNOWN WILD SITES"
            }
            .into(),
            format!("RAISE {source} TO LV{level}"),
        ]
    } else if locked && s.progression.pokedex_seen_species.contains(&species.species_id) {
        [
            "BECOME CHAMPION AT ELY".into(),
            "VISIT THE WINONA AIDE".into(),
        ]
    } else {
        ["AREA UNKNOWN".into(), "NO KNOWN WILD SITES".into()]
    }
}

fn player_stop<'a>(s: &RuntimeShellSnapshot, stops: &'a [Stop]) -> Result<&'a Stop> {
    let player = super::visible_pokegear_player_landmark(s)?;
    let cursor =
        minnesota_atlas_routes::player_cursor(stops, &s.overworld.map_name, &player.constant)
            .context("trainer location has no Minnesota atlas cursor")?;
    stops
        .iter()
        .find(|stop| stop.cursor == cursor)
        .context("missing trainer stop")
}

pub(super) fn render(s: &RuntimeShellSnapshot, shell: &BevyRuntimeShell) -> Result<Vec<u8>> {
    let species = super::selected_pokedex_catalog_species(s, shell.pokedex_cursor)?;
    let controls = &shell.pokedex_controls;
    let stops = &shell.minnesota_atlas;
    let here = player_stop(s, stops)?;
    let site = controls.regional_areas.get(controls.area_cursor);
    let mut lcd = Screen::new(true);
    let status = if site.is_some() {
        format!(
            "{}/{}",
            controls.area_cursor + 1,
            controls.regional_areas.len()
        )
    } else {
        "MINNESOTA".to_owned()
    };
    northstar_gear::strip(&mut lcd, &format!("{} AREA", species.species_id), &status)?;

    // Select temporarily focuses the trainer without changing either menu's
    // cursor, the saved travel pin or the currently selected encounter.
    let destination = if controls.area_show_player {
        Some(here)
    } else if let Some(site) = site {
        Some(
            stops
                .iter()
                .find(|stop| stop.cursor == site.atlas_cursor)
                .context("habitat has no Minnesota atlas stop")?,
        )
    } else {
        None
    };
    let guide =
        destination.and_then(|to| northstar_directions::guide(stops, here.cursor, to.cursor));
    let path = guide.as_ref().map_or(&[][..], |trip| trip.path.as_slice());
    northstar_gear::map(&mut lcd, stops, here, destination, path, None);

    lcd.rect(0, 106, 160, 12, LAKE);
    lcd.rect(0, 106, 3, 12, GOLD);
    lcd.rect(0, 118, 160, 11, CREAM);
    if controls.area_show_player {
        lcd.text(6, 108, "YOU ARE HERE", CREAM)?;
        lcd.text(6, 120, &northstar_gear::stop_name(here), LAKE)?;
        lcd.footer("RELEASE SEL", "B BACK")?;
    } else if let Some(site) = site {
        lcd.text(6, 108, &site.name.to_ascii_uppercase(), CREAM)?;
        let time = site.availability();
        // Even SUPER ROD SWARM and MORN/NIGHT fit on one line.
        let inset = if site.method.len() + time.len() + usize::from(site.chance.is_some()) * 4 > 24
        {
            2
        } else {
            6
        };
        lcd.text(inset, 120, &site.method, CINNAMON)?;
        if let Some(chance) = site.chance {
            let odds = format!("{chance}%");
            let end = 160 - inset - 6 * time.len();
            let start = inset + 6 * site.method.len();
            lcd.text((start + end - 6 * odds.len()) / 2, 120, &odds, LAKE)?;
        }
        lcd.text(160 - inset - 6 * time.len(), 120, time, LAKE)?;
        let hint = if controls.regional_areas.len() > 1 {
            "^v SITE  SEL HERE"
        } else {
            "HOLD SEL TO LOCATE"
        };
        lcd.footer(hint, "B BACK")?;
    } else {
        let [status, hint] = no_site(s, shell, species);
        lcd.text(6, 108, &status, CREAM)?;
        lcd.text(6, 120, &hint, NIGHT)?;
        lcd.footer("HOLD SEL TO LOCATE", "B BACK")?;
    }
    Ok(lcd.pixels())
}

pub(super) fn lines(s: &RuntimeShellSnapshot, shell: &BevyRuntimeShell) -> Result<Vec<String>> {
    let species = super::selected_pokedex_catalog_species(s, shell.pokedex_cursor)?;
    let controls = &shell.pokedex_controls;
    let mut rows = vec![format!("{} AREA", species.species_id), "MINNESOTA".into()];
    if let Some(area) = controls.regional_areas.get(controls.area_cursor) {
        rows.push(format!(
            "{} / {}",
            controls.area_cursor + 1,
            controls.regional_areas.len()
        ));
        rows.push(area.name.clone());
        rows.push(area.method.clone());
        if let Some(chance) = area.chance {
            rows.push(format!("{chance}% OF ENCOUNTERS"));
        }
        rows.push(area.availability().into());
        if controls.regional_areas.len() > 1 {
            rows.push("Up/Down site".into());
        }
    } else {
        rows.extend(no_site(s, shell, species));
    }
    if controls.area_show_player {
        let here = player_stop(s, &shell.minnesota_atlas)?;
        rows.push(format!("You are here: {}", northstar_gear::stop_name(here)));
    }
    rows.push("Hold Select to locate".into());
    rows.push("B Back".into());
    Ok(rows)
}
