//! Northstar pause screen, drawn from the same active options and snapshot as Start.
use anyhow::{Context, Result, ensure};
use crystal_core::northstar::weather::Sky;
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::world::encounters::TimeOfDay;

use super::super::super::northstar_journal::{Entry, Section};
use super::super::super::northstar_lcd::{CINNAMON, CREAM, GOLD, Ink, LAKE, MINT, NIGHT, Screen};
use super::super::super::{
    OptionsMenuItem, PLAYER_GENDER_FEMALE, StartMenuOption, keepsakes_illustrations,
    minnesota_atlas_routes, northstar_gear, northstar_postcard, option_value_for_item, outings,
    party_status_token, town_map_label_lines, visible_pokedex_counts,
    visible_pokegear_player_landmark, wrap_scene_dialog_line,
};
use super::super::{
    BevyRuntimeShell, RuntimeShellSnapshot, expand, keepsakes_album, pending, service,
};

const CORAL: Ink = [255, 143, 120];
const PINE: Ink = [20, 91, 82];
const PAPER: Ink = [255, 248, 225];
const STAR: [u8; 7] = [8, 8, 28, 127, 28, 8, 8];
const MEDAL: [u8; 7] = [34, 20, 62, 65, 73, 65, 62];
const PIN: [u8; 7] = [28, 34, 42, 34, 28, 8, 8];
const PHONE: [u8; 7] = [96, 104, 50, 24, 44, 7, 3];

fn icon(lcd: &mut Screen, x: usize, y: usize, rows: [u8; 7], ink: Ink) {
    for (row, bits) in rows.into_iter().enumerate() {
        for col in 0..7 {
            if bits & (64 >> col) != 0 {
                lcd.rect(x + col, y + row, 1, 1, ink);
            }
        }
    }
}

pub(in crate::bevy_shell) fn pause_label(option: StartMenuOption) -> &'static str {
    menu_item(option).0
}

fn menu_item(option: StartMenuOption) -> (&'static str, [u8; 7]) {
    use StartMenuOption::{
        Controls, Exit, Journal, Options, Outings, Pack, Personalization, Pokedex, Pokegear, Pokemon, QuitContest,
        Save, TrainerCard,
    };
    match option {
        Pokedex => ("POKEDEX", [62, 65, 93, 65, 85, 65, 62]),
        Pokemon => ("PARTY", [28, 62, 119, 8, 119, 62, 28]),
        Pack => ("PACK", [28, 34, 127, 65, 127, 93, 127]),
        Pokegear => ("POKEGEAR", PHONE),
        Journal => ("JOURNAL", [54, 73, 73, 73, 73, 73, 54]),
        Outings => ("OUTINGS", [8, 28, 42, 42, 73, 93, 127]),
        TrainerCard => ("TRAINER", [127, 65, 85, 117, 65, 125, 127]),
        Save => ("SAVE", [126, 74, 74, 65, 93, 93, 127]),
        QuitContest => ("QUIT", [65, 34, 20, 8, 20, 34, 65]),
        Personalization => ("PROFILE", [28, 34, 34, 28, 62, 93, 93]),
        Options => ("OPTIONS", [8, 42, 28, 119, 28, 42, 8]),
        Controls => ("CONTROLS", [0, 127, 65, 93, 107, 127, 0]),
        Exit => ("EXIT", [8, 4, 2, 127, 2, 4, 8]),
    }
}

fn header(lcd: &mut Screen, s: &RuntimeShellSnapshot) -> Result<()> {
    icon(lcd, 4, 4, STAR, GOLD);
    lcd.rect(7, 7, 1, 1, PAPER);
    let name = expand("{name}", s);
    let trainer = if name.trim().is_empty() {
        "TRAINER"
    } else {
        &name
    };
    lcd.text(15, 4, trainer, PAPER)?;
    let badges = s
        .progression
        .badges
        .johto
        .iter()
        .filter(|&&won| won)
        .count();
    icon(lcd, 80, 4, MEDAL, GOLD);
    lcd.text(90, 4, &format!("{badges}/8"), GOLD)?;
    let clock = &s.progression.time.registers;
    let (sky, ink) = if s.progression.time.time_of_day == TimeOfDay::Night {
        ([12, 24, 48, 48, 57, 30, 12], MINT)
    } else {
        ([8, 42, 28, 119, 28, 42, 8], GOLD)
    };
    icon(lcd, 116, 4, sky, ink);
    lcd.text(
        126,
        4,
        &format!("{:02}:{:02}", clock.hours, clock.minutes),
        PAPER,
    )?;
    lcd.rect(0, 14, 160, 1, GOLD);
    Ok(())
}

fn choices(
    lcd: &mut Screen,
    options: &[StartMenuOption],
    selected: usize,
    incoming: bool,
) -> Result<()> {
    // Reserve at least one pixel between the seven-pixel glyph rows.
    // The browser also reserves one row for Profile.
    let spacing = (102 / options.len()).min(17);
    let top = 15 + (102 - options.len() * spacing) / 2;
    lcd.rect(80, 15, 80, 102, NIGHT);
    lcd.rect(81, 15, 79, 102, PAPER);
    lcd.rect(81, 15, 15, 102, [193, 227, 201]);
    for (i, &option) in options.iter().enumerate() {
        let y = top + i * spacing;
        let baseline = y + (spacing - 7) / 2;
        let (label, shape) = menu_item(option);
        let active = i == selected;
        if active {
            lcd.rect(81, y, 79, spacing, GOLD);
            lcd.rect(81, y, 15, spacing, NIGHT);
            lcd.rect(96, y, 64, 1, [255, 230, 152]);
            lcd.rect(96, y + spacing - 1, 64, 1, [222, 146, 67]);
            lcd.text(150, baseline, ">", NIGHT)?;
        }
        let color = if active { GOLD } else { PINE };
        icon(lcd, 85, baseline, shape, color);
        lcd.text(98, baseline, label, NIGHT)?;
        if incoming && option == StartMenuOption::Pokegear && !active {
            lcd.text(150, baseline, "!", CINNAMON)?;
        }
    }
    Ok(())
}

fn trainer(lcd: &mut Screen, s: &RuntimeShellSnapshot) {
    let look = s.trainer.player_appearance.unwrap_or_else(|| {
        PlayerAppearance::field_lead(s.trainer.player_gender == PLAYER_GENDER_FEMALE)
    });
    let scene = northstar_postcard::panorama(s);
    lcd.rect(3, 18, 74, 59, NIGHT);
    lcd.rect(4, 19, 72, 57, CREAM);
    for y in 0..41 {
        let from = (y * 160 + 70) * 4;
        let to = ((y + 20) * 160 + 5) * 4;
        lcd.pixels[to..to + 280].copy_from_slice(&scene[from..from + 280]);
    }
    lcd.rect(5, 61, 70, 14, PINE);
    for x in [11, 66] {
        icon(lcd, x - 3, 65, STAR, GOLD);
    }
    for (i, pixel) in look.portrait().as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            lcd.rect(
                16 + i % 48,
                19 + i / 48,
                1,
                1,
                [pixel[0], pixel[1], pixel[2]],
            );
        }
    }
}

fn here<'a>(
    shell: &'a BevyRuntimeShell,
    s: &RuntimeShellSnapshot,
) -> Option<&'a minnesota_atlas_routes::Stop> {
    let landmark = visible_pokegear_player_landmark(s).ok()?;
    let stops = &shell.minnesota_atlas;
    let cursor =
        minnesota_atlas_routes::player_cursor(stops, &s.overworld.map_name, &landmark.constant)?;
    stops.iter().find(|stop| stop.cursor == cursor)
}

fn map_preview(
    lcd: &mut Screen,
    stops: &[minnesota_atlas_routes::Stop],
    place: &minnesota_atlas_routes::Stop,
) -> Result<()> {
    let mut map = Screen::new(true);
    northstar_gear::map(&mut map, stops, place, None, &[], None);
    // Halve the atlas, then stamp the pin at native resolution so even a
    // one-pixel shift of the sampling grid can't erase the player's marker.
    for y in 0..46 {
        for x in 0..80 {
            let src = ((15 + y * 2) * 160 + x * 2) * 4;
            let dst = ((17 + y) * 160 + x) * 4;
            lcd.pixels[dst..dst + 4].copy_from_slice(&map.pixels[src..src + 4]);
        }
    }
    let (x, y) = northstar_gear::point(place);
    let x = (x / 2).clamp(4, 75) as usize;
    let y = (17 + (y - 15) / 2).clamp(21, 58) as usize;
    for i in 0usize..9 {
        let r = 4 - i.abs_diff(4);
        lcd.rect(x - r, y + i - 4, 1 + 2 * r, 1, NIGHT);
        if r > 0 {
            lcd.rect(x - r + 1, y + i - 4, 2 * r - 1, 1, GOLD);
        }
    }
    lcd.rect(x - 1, y - 1, 3, 3, NIGHT);
    lcd.rect(0, 63, 80, 13, NIGHT);
    icon(lcd, 6, 66, PIN, GOLD);
    lcd.text(17, 66, "YOUR STOP", CREAM)
}

fn photo(lcd: &mut Screen, scene: usize, count: usize, total: usize) -> Result<()> {
    let art = keepsakes_illustrations::render(scene);
    lcd.rect(5, 21, 73, 55, NIGHT);
    lcd.rect(3, 19, 74, 55, CREAM);
    // Retain the latest unlocked illustration at a crisp 2:1 sampling ratio.
    for y in 0..40 {
        for x in 0..70 {
            let src = ((8 + 2 * y) * 160 + 10 + 2 * x) * 4;
            let dst = ((21 + y) * 160 + 5 + x) * 4;
            lcd.pixels[dst..dst + 4].copy_from_slice(&art[src..src + 4]);
        }
    }
    lcd.rect(30, 17, 20, 5, [231, 198, 138]);
    for x in (31..50).step_by(4) {
        lcd.rect(x, 17, 2, 1, CREAM);
    }
    lcd.text(5, 64, &format!("PHOTOS {count:02}/{total}"), CINNAMON)
}

// Each left-column line holds 12 glyphs, including the gap between label and value.
fn stat(lcd: &mut Screen, y: usize, label: &str, value: &str) -> Result<()> {
    ensure!(
        label.len() + value.len() < 12,
        "pause stat overflow {label} {value}"
    );
    lcd.text(4, y, label, CREAM)?;
    lcd.text(76 - value.len() * 6, y, value, MINT)
}

fn display_name(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            'é' | 'É' => 'E',
            c if c.is_ascii() => c.to_ascii_uppercase(),
            _ => '?',
        })
        .collect()
}

fn party(lcd: &mut Screen, s: &RuntimeShellSnapshot) -> Result<()> {
    let slots = &s.party.slots;
    let lead = &slots
        .first()
        .context("party preview requires a lead")?
        .pokemon;
    if lead.is_egg {
        lcd.text(4, 80, "EGG", GOLD)?;
        stat(lcd, 92, "PARTY", &format!("{}/6", slots.len()))?;
    } else {
        let mut nickname = display_name(&lead.nickname);
        nickname.truncate(12);
        lcd.text(4, 80, &nickname, GOLD)?;
        stat(
            lcd,
            91,
            &format!("LV {}", lead.level),
            party_status_token(lead),
        )?;
        stat(
            lcd,
            101,
            "HP",
            &format!("{}/{}", lead.hp.min(999), lead.max_hp.min(999)),
        )?;
    }
    // The six meters use actual HP. Eggs and empty slots never show health.
    for i in 0..6 {
        let x = 4 + i * 12;
        lcd.rect(x, 111, 10, 3, NIGHT);
        if let Some(slot) = slots.get(i) {
            let mon = &slot.pokemon;
            if mon.is_egg {
                lcd.rect(x + 4, 111, 3, 3, CREAM);
            } else if mon.hp == 0 {
                lcd.rect(x, 112, 10, 1, CORAL);
            } else {
                let width =
                    (usize::from(mon.hp) * 10 / usize::from(mon.max_hp.max(1))).clamp(1, 10);
                let ink = match width {
                    1..=2 => CORAL,
                    3..=5 => GOLD,
                    _ => MINT,
                };
                lcd.rect(x, 111, width, 3, ink);
            }
        }
    }
    Ok(())
}

fn preview(
    lcd: &mut Screen,
    shell: &BevyRuntimeShell,
    s: &RuntimeShellSnapshot,
    selected: StartMenuOption,
) -> Result<()> {
    let time = &s.progression.time;
    let play_time = format!("{}:{:02}", time.game_time_hours, time.game_time_minutes);
    match selected {
        StartMenuOption::Pokedex => {
            let (seen, owned) = visible_pokedex_counts(s);
            lcd.text(4, 81, "LOCAL DEX", GOLD)?;
            stat(lcd, 93, "SEEN", &seen.to_string())?;
            stat(lcd, 105, "OWNED", &owned.to_string())
        }
        StartMenuOption::Pokemon => party(lcd, s),
        StartMenuOption::Outings => {
            let state = shell.shell.session().state();
            let sky = Sky::at(&state.time, shell.shell.current_map_name());
            lcd.text(4, 81, sky.region.name(), GOLD)?;
            lcd.text(4, 93, sky.weather.name(), CREAM)?;
            lcd.text(4, 105, outings::reminder(state), MINT)
        }
        StartMenuOption::Pack => {
            let items: u32 = s
                .bag
                .items
                .iter()
                .map(|item| u32::from(item.quantity))
                .sum();
            let balls: u32 = s
                .bag
                .balls
                .iter()
                .map(|item| u32::from(item.quantity))
                .sum();
            lcd.text(4, 81, "SUPPLIES", GOLD)?;
            stat(lcd, 93, "ITEMS", &items.to_string())?;
            stat(lcd, 105, "BALLS", &balls.to_string())
        }
        StartMenuOption::Pokegear => {
            let cards = &s.progression.active_engine_flags;
            let phone = if !cards.contains("ENGINE_PHONE_CARD") {
                "OFF"
            } else if service(s) {
                "READY"
            } else {
                "NO NET"
            };
            lcd.text(4, 81, "FIELD LINE", GOLD)?;
            stat(lcd, 93, "PHONE", phone)?;
            stat(
                lcd,
                105,
                "MAP",
                if cards.contains("ENGINE_MAP_CARD") {
                    "READY"
                } else {
                    "OFF"
                },
            )
        }
        StartMenuOption::TrainerCard => {
            lcd.text(4, 81, "TRAINER CARD", GOLD)?;
            stat(lcd, 93, "ID", &format!("{:05}", s.trainer.player_id))?;
            stat(lcd, 105, "MONEY", &s.trainer.money.to_string())
        }
        StartMenuOption::Save => {
            lcd.text(4, 81, "SAVE GAME", GOLD)?;
            stat(lcd, 93, "TIME", &play_time)?;
            stat(lcd, 105, "PARTY", &format!("{}/6", s.party.slots.len()))
        }
        StartMenuOption::Options => {
            let settings = &s.trainer.options;
            let text = option_value_for_item(settings, OptionsMenuItem::TextSpeed);
            let sound = option_value_for_item(settings, OptionsMenuItem::Sound);
            lcd.text(4, 81, "SETTINGS", GOLD)?;
            stat(lcd, 93, "TEXT", text.trim())?;
            stat(lcd, 105, "SOUND", sound.trim())
        }
        StartMenuOption::Controls => {
            lcd.text(4, 81, "KEYBINDINGS", GOLD)?;
            lcd.text(4, 93, "KEYBOARD", CREAM)?;
            if cfg!(not(target_arch = "wasm32")) {
                lcd.text(4, 105, "AND GAMEPAD", CREAM)
            } else {
                lcd.text(4, 105, "QUICK HELP", CREAM)
            }
        }
        StartMenuOption::Personalization => {
            lcd.text(4, 81, "YOUR PROFILE", GOLD)?;
            lcd.text(4, 93, "EDIT NAME", CREAM)?;
            lcd.text(4, 105, "AND STYLE", CREAM)
        }
        StartMenuOption::Exit => {
            let location = here(shell, s)
                .map(northstar_gear::stop_name)
                .unwrap_or_else(|| {
                    visible_pokegear_player_landmark(s)
                        .map(|landmark| display_name(&landmark.name))
                        .unwrap_or_else(|_| "THE FIELD".to_owned())
                });
            let [first, second] = town_map_label_lines(&location);
            lcd.text(4, 81, "RETURN TO", GOLD)?;
            lcd.text(4, 93, &first, CREAM)?;
            lcd.text(4, 105, &second, CREAM)
        }
        StartMenuOption::QuitContest => {
            lcd.text(4, 81, "END ENTRY", GOLD)?;
            lcd.text(4, 93, "LEAVE THE", CREAM)?;
            lcd.text(4, 105, "CONTEST", CREAM)
        }
        StartMenuOption::Journal => Ok(()),
    }
}

fn objective(lcd: &mut Screen, text: &str) -> Result<()> {
    // The longest authored lead needs ten lines. Keep the larger line spacing
    // for shorter notes and center the whole passage between the two rules.
    let lines = wrap_scene_dialog_line(text, 12);
    let count = lines.len().clamp(1, 10);
    let spacing = (82 / count).min(11);
    let top = 35 + (82 - (count - 1) * spacing - 7) / 2;
    for (i, line) in lines.iter().take(count).enumerate() {
        let y = top + i * spacing;
        if i + 1 == count && lines.len() > count {
            let prefix: String = line.chars().take(9).collect();
            lcd.text(4, y, &format!("{}...", prefix.trim_end()), CREAM)?;
        } else {
            lcd.text(4, y, line, CREAM)?;
        }
    }
    Ok(())
}

fn journal(lcd: &mut Screen, entry: &Entry, section: Section) -> Result<()> {
    // Crop the landscape from the top of the actual journal page.
    let page = entry.render();
    for y in 0..18 {
        for x in 0..80 {
            let src = ((18 + y * 2) * 160 + x * 2) * 4;
            let dst = ((15 + y) * 160 + x) * 4;
            lcd.pixels[dst..dst + 4].copy_from_slice(&page[src..src + 4]);
        }
    }
    lcd.rect(0, 33, 80, 1, GOLD);
    if section == Section::Passport {
        lcd.text(4, 40, "PASSPORT", GOLD)?;
        for (i, (stop, stamped)) in entry.passport_stops().enumerate() {
            lcd.text(4, 51 + i * 21, stop, CREAM)?;
            let (status, ink) = if stamped {
                ("STAMPED", MINT)
            } else {
                ("NEEDED", CORAL)
            };
            lcd.text(10, 61 + i * 21, status, ink)?;
        }
    } else {
        objective(lcd, &display_name(&entry.reminder().1.join(" ")))?;
    }
    Ok(())
}

fn footer(
    lcd: &mut Screen,
    lead: &str,
    caller: Option<&str>,
    option: StartMenuOption,
) -> Result<()> {
    lcd.rect(0, 117, 160, 1, GOLD);
    if let Some(caller) = caller.filter(|_| option == StartMenuOption::Pokegear) {
        icon(lcd, 4, 121, PHONE, CORAL);
        lcd.text(
            15,
            121,
            &format!("OPTIONAL CALL  {}", caller.to_ascii_uppercase()),
            CREAM,
        )?;
    } else {
        icon(lcd, 4, 121, PIN, GOLD);
        lcd.text(15, 121, lead, MINT)?;
    }
    lcd.rect(0, 131, 160, 13, LAKE);
    lcd.text(4, 134, "^v", MINT)?;
    lcd.text(19, 134, "PICK", CREAM)?;
    for (x, key, label, ink) in [
        (
            56,
            "A",
            if option == StartMenuOption::Exit {
                "EXIT"
            } else {
                "OPEN"
            },
            GOLD,
        ),
        (112, "B", "CLOSE", MINT),
    ] {
        lcd.rect(x, 133, 10, 9, ink);
        lcd.text(x + 2, 134, key, NIGHT)?;
        lcd.text(x + 14, 134, label, PAPER)?;
    }
    Ok(())
}

pub(in crate::bevy_shell) fn pause(
    shell: &BevyRuntimeShell,
    s: &RuntimeShellSnapshot,
    options: &[StartMenuOption],
    selected: usize,
) -> Result<Vec<u8>> {
    if crate::bevy_shell::northstar_controls::active(shell) {
        return crate::bevy_shell::northstar_controls::render(shell);
    }
    let option = *options.get(selected).context("invalid Start row")?;
    ensure!(options.len() <= 12, "too many Start rows");
    let mut lcd = Screen::new(true);
    lcd.rect(0, 0, 160, 144, NIGHT);
    lcd.rect(0, 15, 80, 102, LAKE);
    let caller = pending(shell, s).map(|(_, caller, _)| caller);
    let first = Section::first(&s.boot.modpack_id, &s.overworld.map_name);
    let entry = first.entry(s);
    header(&mut lcd, s)?;
    choices(&mut lcd, options, selected, caller.is_some())?;
    if option == StartMenuOption::Journal {
        journal(&mut lcd, &entry, first)?;
    } else {
        let incoming = caller.is_some() && option == StartMenuOption::Pokegear;
        if matches!(
            option,
            StartMenuOption::TrainerCard | StartMenuOption::Personalization
        ) {
            trainer(&mut lcd, s);
        } else if matches!(option, StartMenuOption::Pokegear | StartMenuOption::Exit)
            && !incoming
            && s.progression
                .active_engine_flags
                .contains("ENGINE_MAP_CARD")
            && let Some(place) = here(shell, s)
        {
            map_preview(&mut lcd, &shell.minnesota_atlas, place)?;
        } else {
            let photos = keepsakes_album::unlocked(s);
            let scene = if incoming {
                13
            } else {
                photos.last().map_or(0, |memory| memory.scene)
            };
            photo(&mut lcd, scene, photos.len(), keepsakes_album::total(s))?;
        }
        preview(&mut lcd, shell, s, option)?;
    }
    let hint = if option == StartMenuOption::Journal
        && first == Section::Passport
        && crate::bevy_shell::afterglow::enabled(&s.boot.modpack_id)
    {
        "OPEN: UP MAP  DOWN GAMES"
    } else {
        entry.reminder().0
    };
    footer(&mut lcd, hint, caller, option)?;
    Ok(lcd.pixels())
}

#[test]
fn northstar_pause_keeps_ten_line_journal_directions_complete() -> Result<()> {
    let mut lcd = Screen::new(false);
    let lead = "ROUTE 11 TO GRAND MARAIS, THEN 12 TO BOUNDARY. FIND HALE AT THE SURVEY SHELTER. ENTRY IS FREE.";
    objective(&mut lcd, lead)?;
    assert_eq!(lcd.labels.len(), 10);
    assert!(lcd.labels.iter().all(|line| line.len() <= 12));
    assert_eq!(lcd.labels.join(" "), lead);
    Ok(())
}

#[test]
fn optional_call_leaves_the_next_destination_visible_outside_gear() -> Result<()> {
    for option in [StartMenuOption::Journal, StartMenuOption::Pokegear] {
        let mut lcd = Screen::new(false);
        footer(&mut lcd, "BOUNDARY SHELTER", Some("Tamarack"), option)?;
        let text = lcd.labels.join(" ");
        let gear = option == StartMenuOption::Pokegear;
        assert_eq!(text.contains("BOUNDARY SHELTER"), !gear);
        assert_eq!(text.contains("OPTIONAL CALL  TAMARACK"), gear);
    }
    Ok(())
}
