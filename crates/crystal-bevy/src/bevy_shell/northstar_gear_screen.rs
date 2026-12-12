//! Compose both native pixels and semantic rows from the same card.
#[path = "northstar_gear_art.rs"]
mod art;

use anyhow::{Context, Result};

use super::super::minnesota_atlas_routes::Stop;
use super::super::northstar_directions::Guide;
use super::super::northstar_journal::Section;
use super::super::northstar_lcd::{CINNAMON, CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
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
                atlas(
                    &mut lcd,
                    shell,
                    here,
                    &trip,
                    s.progression
                        .active_engine_flags
                        .contains("ENGINE_PHONE_CARD"),
                )?;
            }
        }
        PokegearPage::Phone => anyhow::bail!("phone owns its own screen"),
    }
    Ok(lcd)
}

fn strip(lcd: &mut Screen, left: &str, right: &str) -> Result<()> {
    lcd.rect(0, 0, 160, 14, NIGHT);
    lcd.rect(0, 14, 160, 1, GOLD);
    lcd.text(5, 4, left, CREAM)?;
    lcd.text(155 - right.len() * 6, 4, right, MINT)
}

fn stop_name(stop: &Stop) -> String {
    if let Some(n) = stop.route {
        format!("ROUTE {n}")
    } else {
        stop.landmark.name.to_ascii_uppercase()
    }
}

fn atlas(
    lcd: &mut Screen,
    shell: &BevyRuntimeShell,
    here: &Stop,
    trip: &Guide,
    phone: bool,
) -> Result<()> {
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
    if lcd.pixels.is_empty() {
        lcd.labels.extend([
            format!("POKEGEAR MAP MINNESOTA / {filter}"),
            format!(">{}", trip.title),
            format!("You: {}", here.landmark.name),
        ]);
        if pinned {
            lcd.labels.push("PINNED".into());
        }
        if let Some(n) = selected.route {
            let (a, b) = super::super::minnesota_atlas_routes::endpoints(n);
            lcd.labels.push(format!("Route {n}: {a} - {b}"));
        }
        lcd.labels.extend([
            "Up/Down: location".into(),
            "Select: filter".into(),
            "A: route guide".into(),
            "Left/Right: card".into(),
            "B: close".into(),
        ]);
        return Ok(());
    }
    strip(lcd, "< CLOCK", if phone { "PHONE >" } else { "RADIO >" })?;
    lcd.text(80 - filter.len() * 3, 4, filter, GOLD)?;
    art::map(lcd, stops, here, selected, &trip.path, gear.pin);
    lcd.rect(0, 106, 160, 12, LAKE);
    lcd.rect(0, 106, 3, 12, GOLD);
    lcd.text(6, 108, &trip.title, CREAM)?;
    lcd.text(6, 120, "YOU", CINNAMON)?;
    lcd.text(30, 120, &stop_name(here), LAKE)?;
    lcd.footer(
        "^v MOVE  SEL TYPE",
        if pinned { "A PINNED" } else { "A PLAN" },
    )
}

fn directions(lcd: &mut Screen, trip: &Guide, page: usize, pinned: bool) -> Result<()> {
    let pages = trip.rows.len().div_ceil(STEPS).max(1);
    let status = if pinned { "PINNED" } else { "ROUTE GUIDE" };
    strip(lcd, status, &format!("{}/{}", page + 1, pages))?;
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
    lcd.text(7, 118, "GATES MAY BE CLOSED", CINNAMON)?;
    let scroll = if pages > 1 { "^v PAGE  " } else { "" };
    let action = if pinned { "A UNPIN" } else { "A PIN" };
    lcd.footer(&format!("{scroll}{action}"), "B MAP")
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
    if lcd.pixels.is_empty() {
        lcd.labels.push("POKEGEAR CLOCK".into());
    }
    strip(
        lcd,
        DAYS[usize::from(time.day_of_week % 7)],
        &time.time_of_day.as_key().to_ascii_uppercase(),
    )?;
    if !lcd.pixels.is_empty() {
        art::shore(lcd, time.time_of_day, false);
    }
    let face = format!("{hour}:{:02}", time.registers.minutes);
    lcd.scaled_text(6, 22, &face, CREAM, 2)?;
    lcd.text(7 + face.len() * 12, 29, meridiem, GOLD)?;
    lcd.text(6, 43, &stop_name(here), CREAM)?;
    lcd.rect(0, 68, 160, 14, LAKE);
    let gear = &shell.northstar_gear;
    let next = match gear.reminder {
        Reminder::Pin => {
            let pin = gear.pin.context("missing travel pin")?;
            let trip = guide(shell, pin)?;
            lcd.text(6, 71, &trip.title, GOLD)?;
            if pin == here.cursor {
                lcd.text(6, 88, "YOU ARE HERE", CINNAMON)?;
                lcd.text(6, 102, "UNPIN IN ROUTE GUIDE", NIGHT)?;
            } else {
                lcd.text(6, 86, "PINNED TRIP", CINNAMON)?;
                for (i, line) in trip.rows.iter().take(3).enumerate() {
                    lcd.text(6, 97 + 10 * i, line, NIGHT)?;
                }
            }
            "NOTES"
        }
        reminder => {
            let (section, next) = if reminder == Reminder::Trail {
                (Section::Trail, "GYMS")
            } else {
                (
                    Section::Gyms,
                    if gear.pin.is_some() { "PIN" } else { "NOTES" },
                )
            };
            let entry = section.entry(s);
            let (title, body) = entry.reminder();
            lcd.text(5, 71, title, GOLD)?;
            for (i, line) in body.iter().enumerate() {
                lcd.text(5, 85 + 11 * i, line, NIGHT)?;
            }
            next
        }
    };
    let flags = &s.progression.active_engine_flags;
    let right = if flags.contains("ENGINE_MAP_CARD") {
        "MAP >"
    } else if flags.contains("ENGINE_PHONE_CARD") {
        "PHONE >"
    } else {
        "RADIO >"
    };
    lcd.footer(&format!("A {next}  B CLOSE"), right)
}

fn radio(lcd: &mut Screen, shell: &BevyRuntimeShell, s: &RuntimeShellSnapshot) -> Result<()> {
    let gear = &shell.northstar_gear;
    let station = &northstar_radio::STATIONS[gear.station];
    let count = northstar_radio::STATIONS.len();
    let flags = &s.progression.active_engine_flags;
    let previous = if flags.contains("ENGINE_PHONE_CARD") {
        "< PHONE"
    } else if flags.contains("ENGINE_MAP_CARD") {
        "< MAP"
    } else {
        "< CLOCK"
    };
    strip(
        lcd,
        previous,
        &format!("RADIO  {}/{count}", gear.station + 1),
    )?;
    if !lcd.pixels.is_empty() {
        art::shore(lcd, s.progression.time.time_of_day, true);
    }
    lcd.scaled_text(6, 21, station.frequency, CREAM, 2)?;
    lcd.text(8 + station.frequency.len() * 12, 28, "FM", MINT)?;
    lcd.text(6, 41, station.name, GOLD)?;
    lcd.rect(0, 56, 160, 12, NIGHT);
    for k in 0..=32 {
        let height = if k % 8 == 0 {
            7
        } else if k % 2 == 0 {
            4
        } else {
            2
        };
        lcd.rect(16 + k * 4, 60, 1, height, MINT);
    }
    lcd.rect(15 + gear.station * 32, 56, 3, 12, GOLD);
    lcd.rect(0, 68, 160, 14, LAKE);
    lcd.text(6, 71, "ON AIR", MINT)?;
    lcd.text(
        118,
        71,
        &format!("{}/{}", gear.bulletin + 1, northstar_radio::PAGES),
        CREAM,
    )?;
    lcd.prose(
        87,
        4,
        &northstar_radio::bulletin(s, gear.station, gear.bulletin),
    )?;
    lcd.footer("^v TUNE  A NEXT", "B CLOSE")
}
