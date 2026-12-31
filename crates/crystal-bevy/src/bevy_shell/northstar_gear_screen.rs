//! Compose both native pixels and semantic rows from the same card.
#[path = "northstar_gear_art.rs"]
pub(in crate::bevy_shell) mod art;
#[path = "northstar_gear_dials.rs"]
mod dials;

use anyhow::{Context, Result};

use super::super::minnesota_atlas_routes::Stop;
use super::super::northstar_directions::Guide;
use super::super::northstar_journal::Section;
use super::super::northstar_lcd::{CINNAMON, CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::super::visible_pokegear_pages;
use super::{
    BevyRuntimeShell, Filter, PokegearPage, Reminder, RuntimeShellSnapshot, guide, northstar_radio,
};

pub(super) const STEPS: usize = 5;

pub(super) fn compose(
    shell: &BevyRuntimeShell,
    s: &RuntimeShellSnapshot,
    paint: bool,
) -> Result<Screen> {
    let mut lcd = Screen::new(paint);
    lcd.rect(0, 0, 160, 144, CREAM);
    let gear = &shell.northstar_gear;
    let here = shell
        .minnesota_atlas
        .iter()
        .find(|stop| Some(stop.cursor) == gear.here)
        .context("Minnesota gear has no current stop")?;
    if !gear.reading_guide() {
        tabs(&mut lcd, s, shell.pokegear_page)?;
    }
    match shell.pokegear_page {
        PokegearPage::Clock => clock(&mut lcd, shell, s, here)?,
        PokegearPage::Radio => radio(&mut lcd, shell, s)?,
        PokegearPage::Map => {
            let trip = guide(shell, shell.pokegear_cursor)?;
            if let Some(page) = gear.guide_page {
                directions(
                    &mut lcd,
                    &trip,
                    page,
                    gear.pin == Some(shell.pokegear_cursor),
                )?;
            } else {
                atlas(&mut lcd, shell, here, &trip)?;
            }
        }
        PokegearPage::Phone => anyhow::bail!("phone owns its own screen"),
    }
    Ok(lcd)
}

/// Only the four main cards own Left/Right. Nested screens show their own controls.
pub(in crate::bevy_shell) fn tabs(
    lcd: &mut Screen,
    s: &RuntimeShellSnapshot,
    current: PokegearPage,
) -> Result<()> {
    let pages = visible_pokegear_pages(s, true);
    let index = pages
        .iter()
        .position(|&page| page == current)
        .context("inactive Pokégear card")?;
    let names: Vec<_> = pages
        .iter()
        .map(|page| match page {
            PokegearPage::Clock => "CLOCK",
            PokegearPage::Map => "MAP",
            PokegearPage::Phone => "PHONE",
            PokegearPage::Radio => "RADIO",
        })
        .collect();
    if !lcd.pixels.is_empty() {
        return lcd.tabs(&names, index);
    }
    let mut row = match index {
        0 => String::from("Right"),
        i if i + 1 == names.len() => String::from("Left"),
        _ => String::from("Left/Right"),
    };
    for (i, name) in names.iter().enumerate() {
        row.push(' ');
        if i == index {
            row.push_str(&format!("[{name}]"));
        } else {
            row.push_str(name);
        }
    }
    lcd.labels.push(row);
    Ok(())
}

pub(in crate::bevy_shell) fn controls(
    lcd: &mut Screen,
    movement: &str,
    action: &str,
) -> Result<()> {
    if lcd.pixels.is_empty() {
        lcd.labels
            .push(format!("Up/Down {movement}  A {action}  B CLOSE"));
        return Ok(());
    }
    lcd.footer(&format!("^v {movement}"), "B CLOSE")?;
    lcd.text(
        80 - (action.len() + 2) * 3,
        133,
        &format!("A {action}"),
        CREAM,
    )
}

pub(in crate::bevy_shell) fn strip(lcd: &mut Screen, left: &str, right: &str) -> Result<()> {
    lcd.rect(0, 0, 160, 14, NIGHT);
    lcd.rect(0, 14, 160, 1, GOLD);
    lcd.text(5, 4, left, CREAM)?;
    lcd.text(155 - right.len() * 6, 4, right, MINT)
}

pub(in crate::bevy_shell) fn stop_name(stop: &Stop) -> String {
    if let Some(n) = stop.route {
        format!("ROUTE {n}")
    } else {
        stop.landmark.name.to_ascii_uppercase()
    }
}

fn atlas(lcd: &mut Screen, shell: &BevyRuntimeShell, here: &Stop, trip: &Guide) -> Result<()> {
    let gear = &shell.northstar_gear;
    let stops = &shell.minnesota_atlas;
    let selected = stops
        .iter()
        .find(|s| s.cursor == shell.pokegear_cursor)
        .context("map selection")?;
    let filter = match gear.filter {
        Filter::All => "ALL",
        Filter::Towns => "PLACES",
        Filter::Routes => "ROADS",
    };
    let pinned = gear.pin == Some(selected.cursor);
    let mut matches = stops.iter().filter(|stop| gear.filter.matches(stop));
    let index = matches
        .position(|stop| stop.cursor == selected.cursor)
        .context("map selection outside filter")?
        + 1;
    let count = format!("{index:02}/{:02}", index + matches.count());
    let jump = gear
        .jump_target(selected.cursor)
        .map(|target| if target == here.cursor { "YOU" } else { "PIN" });
    let action = if selected.cursor == here.cursor {
        "EXITS"
    } else {
        "GUIDE"
    };
    if lcd.pixels.is_empty() {
        lcd.labels.extend([
            format!(">{}{}", trip.title, if pinned { "  PINNED" } else { "" }),
            format!("POKEGEAR MAP MINNESOTA / {filter} {count}"),
            format!("You: {}", here.landmark.name),
        ]);
        controls(lcd, "PICK", action)?;
        lcd.labels.push("Select: filter".into());
        if let Some(target) = jump {
            lcd.labels.push(format!("Start: jump to {target}"));
        }
        if let Some(n) = selected.route {
            let (a, b) = super::super::minnesota_atlas_routes::endpoints(n);
            lcd.labels.push(format!("Route {n}: {a} - {b}"));
            if selected.itasca_gate {
                lcd.labels.push("WEST VIA ITASCA GATE".into());
            }
        } else if selected.is_soudan() {
            lcd.labels.push("WEST OF ELY / DRY HOUSE".into());
        } else if selected.fair.is_some_and(|gates| gates.st_paul) {
            lcd.labels.push("ST PAUL GATE 5 / SNELLING".into());
        } else if selected.fair.is_some_and(|gates| gates.route_5) {
            lcd.labels.push("ROUTE 5 WEST GATE".into());
        }
        return Ok(());
    }
    art::map(lcd, stops, here, Some(selected), &trip.path, gear.pin);
    if let Some(fair) = stops.iter().find(|stop| stop.fair.is_some()) {
        art::fair_label(lcd, fair, fair.cursor == selected.cursor)?;
    }
    // The western margins clear even the outer brackets of Routes 17 and 19.
    lcd.rect(1, 16, 44, 32, NIGHT);
    lcd.rect(2, 17, 42, 11, MINT);
    lcd.text(5, 19, "SELECT", NIGHT)?;
    lcd.text(23 - filter.len() * 3, 29, filter, GOLD)?;
    lcd.text(8, 39, &count, CREAM)?;
    if let Some(target) = jump {
        lcd.rect(1, 82, 44, 23, NIGHT);
        lcd.rect(2, 83, 42, 11, MINT);
        lcd.text(8, 85, "START", NIGHT)?;
        lcd.text(8, 95, &format!("> {target}"), CREAM)?;
    }
    if pinned {
        lcd.rect(116, 77, 44, 13, NIGHT);
        lcd.text(120, 80, "PINNED", GOLD)?;
    }
    lcd.rect(0, 106, 160, 12, LAKE);
    lcd.text(4, 108, ">", GOLD)?;
    lcd.text(13, 108, &trip.title, CREAM)?;
    art::player_marker(lcd, (6, 123));
    if selected.cursor == here.cursor {
        lcd.text(13, 120, "YOU ARE HERE", LAKE)?;
    } else {
        lcd.text(13, 120, "YOU", CINNAMON)?;
        lcd.text(37, 120, &stop_name(here), LAKE)?;
    }
    controls(lcd, "PICK", action)
}

fn directions(lcd: &mut Screen, trip: &Guide, page: usize, pinned: bool) -> Result<()> {
    let pages = trip.rows.len().div_ceil(STEPS).max(1);
    let status = if pinned {
        "ROUTE GUIDE  PINNED"
    } else {
        "ROUTE GUIDE"
    };
    let count = format!("{}/{}", page + 1, pages);
    let action = if pinned { "A UNPIN" } else { "A PIN" };
    let paging = match (page > 0, page + 1 < pages) {
        (true, true) => "^v PAGE",
        (true, false) => "^ PREV",
        (false, true) => "v NEXT",
        (false, false) => "",
    };
    if lcd.pixels.is_empty() {
        lcd.labels.push(format!("{status}  {count}"));
        lcd.labels
            .push(format!("{} / {}", trip.title, trip.subtitle));
        let scroll = if pages > 1 { "Up/Down page  " } else { "" };
        lcd.labels.push(format!("{scroll}{action}  B MAP"));
        lcd.labels
            .extend(trip.rows.iter().skip(page * STEPS).take(STEPS).cloned());
        lcd.labels.push("MAP SHOWS WALKING ROUTE".into());
        return Ok(());
    }
    strip(lcd, status, &count)?;
    lcd.rect(0, 15, 160, 27, LAKE);
    lcd.text(7, 18, &trip.title, GOLD)?;
    lcd.text(7, 30, &trip.subtitle, CREAM)?;
    for (i, row) in trip.rows.iter().skip(page * STEPS).take(STEPS).enumerate() {
        let y = 44 + i * 14;
        if i == 0 && page == 0 {
            lcd.rect(0, y, 160, 13, MINT);
            lcd.rect(0, y, 3, 13, LAKE);
        }
        lcd.text(7, y + 3, row, NIGHT)?;
    }
    lcd.text(7, 118, "MAP SHOWS WALKING ROUTE", CINNAMON)?;
    lcd.footer(paging, "B MAP")?;
    lcd.text(80 - action.len() * 3, 133, action, CREAM)
}

fn clock(
    lcd: &mut Screen,
    shell: &BevyRuntimeShell,
    s: &RuntimeShellSnapshot,
    here: &Stop,
) -> Result<()> {
    const DAYS: [&str; 7] = [
        "SUNDAY",
        "MONDAY",
        "TUESDAY",
        "WEDNESDAY",
        "THURSDAY",
        "FRIDAY",
        "SATURDAY",
    ];
    let time = &s.progression.time;
    let h = time.registers.hours;
    let hour = (h + 11) % 12 + 1;
    let meridiem = if h < 12 { "AM" } else { "PM" };
    let face = format!("{hour}:{:02}", time.registers.minutes);
    let day = DAYS[usize::from(time.day_of_week % 7)];
    let period = time.time_of_day.as_key().to_ascii_uppercase();
    if lcd.pixels.is_empty() {
        lcd.labels
            .push(format!("POKEGEAR CLOCK  {face} {meridiem}"));
        lcd.labels
            .push(format!("{day} {period} / {}", stop_name(here)));
    } else {
        art::shore(lcd, time.time_of_day, false);
        dials::watch(lcd, h, time.registers.minutes, time.day_of_week);
        lcd.scaled_text(6, 20, &face, CREAM, 2)?;
        lcd.text(7 + face.len() * 12, 27, meridiem, GOLD)?;
        // Keep longer readouts legible over the sun and its reflection.
        for (y, text, ink) in [
            (41, format!("{day}  {period}"), MINT),
            (55, stop_name(here), CREAM),
        ] {
            lcd.rect(3, y - 2, (text.len() * 6 + 5).min(157), 11, NIGHT);
            lcd.text(6, y, &text, ink)?;
        }
    }
    lcd.rect(0, 68, 160, 14, LAKE);
    let gear = &shell.northstar_gear;
    let rule_spacing = if gear.reminder == Reminder::Pin { 10 } else { 11 };
    for i in 0..4 {
        lcd.rect(4, 94 + i * rule_spacing, 152, 1, [227, 214, 186]);
    }
    match gear.reminder {
        Reminder::Pin => {
            let pin = gear.pin.context("missing travel pin")?;
            let trip = guide(shell, pin)?;
            lcd.text(6, 71, &trip.title, GOLD)?;
            const PREVIEW_ROWS: usize = 3;
            let action = if trip.rows.len() > PREVIEW_ROWS {
                "SELECT MORE"
            } else {
                "SELECT GUIDE"
            };
            lcd.text(154 - action.len() * 6, 86, action, LAKE)?;
            if pin == here.cursor {
                lcd.text(6, 86, "YOU ARE HERE", CINNAMON)?;
                lcd.text(6, 102, "A IN GUIDE TO UNPIN", NIGHT)?;
            } else {
                lcd.text(6, 86, "PINNED TRIP", CINNAMON)?;
                for (i, line) in trip.rows.iter().take(PREVIEW_ROWS).enumerate() {
                    lcd.text(6, 97 + 10 * i, line, NIGHT)?;
                }
            }
        }
        reminder => {
            let section = if reminder == Reminder::Trail {
                Section::Trail
            } else {
                Section::Gyms
            };
            let entry = section.entry(s);
            let (title, body) = entry.reminder();
            lcd.text(5, 71, title, GOLD)?;
            for (i, line) in body.iter().enumerate() {
                lcd.text(5, 85 + 11 * i, line, NIGHT)?;
            }
        }
    };
    let next = match gear.adjacent_reminder(1) {
        Reminder::Trail => "NOTES",
        Reminder::Gyms => "GYMS",
        Reminder::Pin => "TRIP",
    };
    controls(lcd, "READ", next)
}

fn radio(lcd: &mut Screen, shell: &BevyRuntimeShell, s: &RuntimeShellSnapshot) -> Result<()> {
    let gear = &shell.northstar_gear;
    let station = &northstar_radio::STATIONS[gear.station];
    let count = northstar_radio::STATIONS.len();
    let channel = format!("STATION {}/{count}", gear.station + 1);
    let page = format!("PAGE {}/{}", gear.bulletin + 1, northstar_radio::PAGES);
    if lcd.pixels.is_empty() {
        lcd.labels
            .push(format!("{}  {} FM", station.name, station.frequency));
        lcd.labels.push(format!("{channel}  {page}"));
    } else {
        art::shore(lcd, s.progression.time.time_of_day, true);
        dials::broadcast(lcd, gear.station);
        lcd.scaled_text(6, 21, station.frequency, CREAM, 2)?;
        lcd.text(8 + station.frequency.len() * 12, 28, "FM", MINT)?;
        lcd.text(6, 41, station.name, GOLD)?;
        lcd.rect(0, 68, 160, 14, LAKE);
        lcd.text(6, 71, &channel, MINT)?;
        lcd.text(154 - page.len() * 6, 71, &page, CREAM)?;
    }
    lcd.prose(
        87,
        4,
        &northstar_radio::bulletin(s, gear.station, gear.bulletin),
    )?;
    controls(lcd, "TUNE", "NEXT")
}
