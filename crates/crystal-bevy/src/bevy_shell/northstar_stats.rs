//! The field guide view of a party member or boxed partner. Leave room for
//! the portrait on the bank and its player-sized walking sprite beside it.
use anyhow::{Result, ensure};
use crystal_core::models::Pokemon;
use crystal_runtime::RuntimeShellSnapshot;

use super::northstar_dex_art::{self as art, PAPER};
use super::northstar_lcd::{CINNAMON, CREAM, GOLD, Ink, LAKE, MINT, NIGHT, Screen};
use super::{BevyRuntimeShell, VisiblePcPokemonInfo, VisiblePcPokemonLocation, capture_art};

pub(super) const WALKER: [usize; 2] = [80, 51];

pub(super) fn render(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    mon: &Pokemon,
    info: &VisiblePcPokemonInfo,
    page: u8,
) -> Result<Vec<u8>> {
    ensure!((1..=3).contains(&page), "Stats page {page} is invalid");
    let mut lcd = Screen::new(true);
    lcd.rect(0, 0, 160, 144, NIGHT);
    let time = snapshot.progression.time.time_of_day;
    let in_box = shell
        .bill_pc_pokemon_summary
        .as_ref()
        .is_some_and(|summary| matches!(summary.location, VisiblePcPokemonLocation::Box { .. }));
    if mon.is_egg {
        art::shore(&mut lcd, time, true);
        // Browsing through an egg retains the previous tab for the next
        // partner, but never reveals the egg's species or inherited stats.
        art::masthead(&mut lcd, if in_box { "PC BOX" } else { "PARTY" }, "PROFILE")?;
        egg(&mut lcd, mon)?;
    } else {
        super::minnesota_battle_backdrop::habitat(&mut lcd.pixels, &mon.species.type1, time);
        art::bank(&mut lcd);
        lcd.tabs(&["PROFILE", "MOVES", "STATS"], usize::from(page - 1))?;
        identity(&mut lcd, snapshot, mon, info, page)?;
        match page {
            1 => profile(&mut lcd, shell, mon)?,
            2 => moves(&mut lcd, snapshot, mon)?,
            _ => stats(&mut lcd, mon, snapshot)?,
        }
    }
    let [x, y] = WALKER;
    lcd.rect(x - 1, y - 1, 18, 18, CREAM);
    lcd.rect(x - 1, y + 17, 18, 1, MINT);
    let browse = if in_box { "^v BOX" } else { "^v PARTY" };
    lcd.footer(browse, "B BACK")?;
    let action = if mon.is_egg || page == 3 {
        "A DONE"
    } else {
        "A NEXT"
    };
    lcd.text(62, 133, action, CREAM)?;
    Ok(lcd.pixels())
}

fn identity(
    lcd: &mut Screen,
    snapshot: &RuntimeShellSnapshot,
    mon: &Pokemon,
    info: &VisiblePcPokemonInfo,
    page: u8,
) -> Result<()> {
    let number = super::stats_pokedex_number(snapshot, mon);
    lcd.text(6, 20, &format!("NO.{number:03} LV{}", mon.level), GOLD)?;
    if let Some(gender) = info.gender {
        lcd.text(81, 20, &gender.to_string(), CREAM)?;
    }
    if info.is_shiny {
        art::icon(lcd, 89, 20, [8, 8, 28, 127, 28, 8, 8], GOLD);
    }
    let name: String = mon.nickname.to_uppercase().chars().take(10).collect();
    art::name(
        lcd,
        if name.trim().is_empty() {
            &mon.species.id
        } else {
            &name
        },
    )?;
    if page == 3 {
        let ot = mon.original_trainer_name.to_uppercase();
        let gender = super::stats_trainer_gender(mon).unwrap_or("");
        lcd.text(6, 50, &format!("OT {ot:.7} {gender}"), CREAM)?;
        lcd.text(6, 61, &format!("ID {:05}", mon.original_trainer_id), MINT)?;
    } else {
        let first = super::source_type_display_name(&mon.species.type1)?;
        if mon.species.type1 == mon.species.type2 {
            type_badge(lcd, 55, first)?;
        } else {
            type_badge(lcd, 50, first)?;
            type_badge(
                lcd,
                61,
                super::source_type_display_name(&mon.species.type2)?,
            )?;
        }
    }
    if let Some(ball) = &mon.capture_ball_id {
        capture_art::icon(&mut lcd.pixels, ball, 70, 59, 9);
    }
    Ok(())
}

fn type_badge(lcd: &mut Screen, y: usize, kind: &str) -> Result<()> {
    let (ink, glyph) = super::keepsakes_tactics::type_icon(kind);
    lcd.rect(5, y - 1, 65, 9, NIGHT);
    lcd.rect(6, y - 1, 11, 9, ink);
    lcd.rect(68, y, 2, 7, ink);
    art::icon(lcd, 8, y, glyph, NIGHT);
    lcd.text(19, y, kind, ink)
}

fn right(lcd: &mut Screen, y: usize, text: &str, ink: Ink) -> Result<()> {
    let width = text.chars().count() * 6;
    ensure!(width <= 148, "Stats label exceeds the page: {text}");
    lcd.text(154 - width, y, text, ink)
}

fn profile(lcd: &mut Screen, shell: &BevyRuntimeShell, mon: &Pokemon) -> Result<()> {
    art::focus(lcd, 74, 13);
    lcd.text(6, 77, &mon.species.id, GOLD)?;
    let status = super::stats_status(mon)?;
    let label = if mon.pokerus & 15 != 0 {
        status.to_uppercase()
    } else {
        format!("STATUS {status}")
    };
    right(lcd, 77, &label, if status == "OK" { MINT } else { GOLD })?;
    if mon.pokerus & 15 == 0 && mon.pokerus & 0xf0 != 0 {
        art::icon(lcd, 74, 77, [28, 34, 85, 65, 85, 42, 28], MINT);
    }

    lcd.rect(0, 87, 160, 42, PAPER);
    lcd.rect(0, 101, 160, 14, CREAM);
    let hp = super::battle_hud_hp_pixels(mon.hp, mon.max_hp);
    let color = match super::visible_hp_zone(hp) {
        0 => [255, 106, 94],
        1 => GOLD,
        _ => MINT,
    };
    lcd.text(
        6,
        90,
        &format!("HP  {:>3}/{:>3}", mon.hp, mon.max_hp),
        NIGHT,
    )?;
    art::meter(lcd, 90, usize::from(mon.hp), usize::from(mon.max_hp), color);
    lcd.text(6, 104, &format!("EXP {:>7}", mon.experience), NIGHT)?;
    let (next, remaining) = super::stats_next_level(shell, mon)?;
    let progress = if mon.level == 100 {
        lcd.text(6, 118, "MAX LEVEL", CINNAMON)?;
        64
    } else {
        lcd.text(6, 118, &format!("TO LV{next}"), CINNAMON)?;
        right(lcd, 118, &format!("{remaining} EXP"), NIGHT)?;
        usize::from(super::stats_exp_pixels(shell, mon)?)
    };
    art::meter(lcd, 104, progress, 64, art::stat_color(2));
    if let Some(record) = shell.shell.session().state().northstar.show.partners
        .get(&crystal_core::northstar::partner_id(mon)) {
        for (i, rank) in record.ribbons.into_iter().enumerate().filter(|(_, rank)| *rank > 0) {
            let ink = [[63, 128, 234], [91, 167, 253], [156, 100, 210], [190, 115, 240], [134, 60, 226]][usize::from(rank - 1)];
            let x = if mon.level == 100 { 66 } else { 56 };
            art::icon(lcd, x + 8 * i, 118, [28, 62, 119, 62, 28, 54, 34], ink);
        }
    }
    Ok(())
}

fn moves(lcd: &mut Screen, snapshot: &RuntimeShellSnapshot, mon: &Pokemon) -> Result<()> {
    art::focus(lcd, 74, 11);
    lcd.text(6, 76, "ITEM", GOLD)?;
    right(
        lcd,
        76,
        &super::stats_held_item(snapshot, mon)?.to_uppercase(),
        MINT,
    )?;
    for (i, slot) in super::stats_moves(snapshot, mon)?.into_iter().enumerate() {
        let top = 85 + i * 11;
        lcd.rect(0, top, 160, 11, if i % 2 == 0 { PAPER } else { CREAM });
        let y = top + 2;
        let Some(data) = slot else {
            lcd.text(15, y, "---", LAKE)?;
            continue;
        };
        let kind = super::source_type_display_name(data.move_type).unwrap_or(data.move_type);
        art::emblem(lcd, 5, y, kind);
        lcd.text(15, y, &data.name, NIGHT)?;
        let color = if data.pp <= data.max_pp / 4 {
            CINNAMON
        } else {
            LAKE
        };
        // Keep a gutter after even the longest (15-letter) move names.
        lcd.text(109, y, "PP", LAKE)?;
        right(lcd, y, &format!("{:>2}/{:>2}", data.pp, data.max_pp), color)?;
    }
    Ok(())
}

fn values(mon: &Pokemon) -> [usize; 5] {
    [mon.attack, mon.defense, mon.special_attack, mon.special_defense, mon.speed]
        .map(usize::from)
}

fn stats(lcd: &mut Screen, mon: &Pokemon, snapshot: &RuntimeShellSnapshot) -> Result<()> {
    let mut sums = [0_usize; 5];
    let mut count = 0_usize;
    for slot in &snapshot.party.slots {
        if slot.pokemon.is_egg {
            continue;
        }
        for (sum, value) in sums.iter_mut().zip(values(&slot.pokemon)) {
            *sum += value;
        }
        count += 1;
    }
    let averages = sums.map(|sum| (sum + count / 2) / count.max(1));
    let own = values(mon);
    let scale = own.iter().chain(&averages).copied().max().unwrap_or(1).max(1);
    art::focus(lcd, 74, 10);
    lcd.text(6, 75, "STAT    NOW", GOLD)?;
    if count > 0 {
        lcd.text(99, 75, "PARTY AVG", MINT)?;
    }
    let labels = ["ATTACK", "DEFENSE", "SP. ATK", "SP. DEF", "SPEED"];
    for (i, label) in labels.into_iter().enumerate() {
        let y = 84 + i * 9;
        lcd.rect(0, y, 160, 9, if i % 2 == 0 { PAPER } else { CREAM });
        lcd.text(6, y + 1, &format!("{label:<7} {:>3}", own[i]), NIGHT)?;
        lcd.rect(76, y + 1, 55, 7, NIGHT);
        lcd.rect(77, y + 2, (53 * own[i]).div_ceil(scale), 5, art::stat_color(i + 1));
        if count > 0 {
            let mark = 77 + 52 * averages[i] / scale;
            lcd.rect(mark - 1, y + 1, 3, 7, NIGHT);
            lcd.rect(mark, y + 1, 1, 7, MINT);
            right(lcd, y + 1, &averages[i].to_string(), LAKE)?;
        }
    }
    Ok(())
}

fn egg(lcd: &mut Screen, mon: &Pokemon) -> Result<()> {
    art::name(lcd, "EGG")?;
    lcd.text(6, 50, "OT ?????", CREAM)?;
    lcd.text(6, 61, "ID ?????", MINT)?;
    art::focus(lcd, 74, 13);
    lcd.text(6, 77, "EGG CHECK", GOLD)?;
    lcd.rect(0, 87, 160, 42, PAPER);
    let message = super::stats_egg_message(mon.happiness)
        .join(" ")
        .to_uppercase();
    lcd.prose(90, 4, &message)
}
