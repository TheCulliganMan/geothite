//! Enamel signs, backlit standings and the prize carousel on the cartridge LCD.
//! The text client collects the very same labels from the unpainted screen.
mod enamel;

use crystal_core::northstar::arcade::ArcadeRecords;

use super::super::{Ink, Screen, center, label, pinball, portraits};
use super::{Desk, Page, Status, ledger, prizes};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, MINT};

const BLACK: Ink = [17, 13, 40];
const BLUE: Ink = [33, 42, 86];
const INK: Ink = [30, 25, 61];
const VIOLET: Ink = [77, 54, 123];
const SKY: Ink = [122, 220, 252];
const PINK: Ink = [255, 147, 193];
const WHITE: Ink = [255, 255, 241];
const MUTED: Ink = [162, 164, 210];
const BRASS: Ink = [181, 89, 48];
const LAMPS: [Ink; 5] = [GOLD, SKY, MINT, PINK, [205, 156, 255]];

pub(super) fn draw(desk: Desk, coins: u16, records: &ArcadeRecords, paint: bool) -> Screen {
    let mut lcd = Screen::new(paint);
    let accent = LAMPS[desk.page as usize];
    let step = usize::from(desk.frame / 6);
    enamel::marquee(&mut lcd, accent, step, desk.page as usize);
    center(&mut lcd, 5, desk.page.name(), WHITE);
    label(&mut lcd, 6, 22, &format!("COINS {coins:04}"), GOLD);
    label(
        &mut lcd,
        91,
        22,
        &format!("MEDALS {}/8", records.medals.count_ones()),
        MINT,
    );
    let action = match desk.page {
        Page::Club => club(&mut lcd, desk, records, step),
        Page::Cups => cups(&mut lcd, desk.cursor(), records, step),
        Page::Medals => medals(&mut lcd, desk.cursor(), records, step),
        Page::Prizes => booth(&mut lcd, desk.cursor(), records, step),
        Page::Records => records_board(&mut lcd, desk.cursor(), records),
    };
    lcd.rect(0, 119, 160, 13, VIOLET);
    lcd.rect(0, 119, 160, 1, accent);
    lcd.rect(1, 120, 158, 1, BLUE);
    let (message, controls) = match desk.status {
        Status::Browse => (action, "L/R PAGE  U/D PICK  B BACK"),
        Status::Confirm => {
            let prize = prizes::Prize::at(desk.cursor(), records.redeemed);
            (
                format!("SPEND {} COINS?", prize.cost),
                "A YES       B CANCEL",
            )
        }
        Status::Message(message) => (message.to_string(), "L/R PAGE  U/D PICK  B BACK"),
        Status::Collected(n) => (format!("COIN CASE +{n}"), "L/R PAGE  U/D PICK  B BACK"),
    };
    center(&mut lcd, 123, &message, WHITE);
    center(&mut lcd, 135, controls, accent);
    lcd
}

fn club(lcd: &mut Screen, desk: Desk, records: &ArcadeRecords, step: usize) -> String {
    let pot = ledger::pot(records);
    for x in [20, 140] {
        enamel::cup(lcd, x, 44, GOLD, step);
    }
    label(lcd, 36, 41, "JACKPOT", CREAM);
    lcd.scaled_text(85, 37, &format!("{pot:03}"), GOLD, 2)
        .expect("three-digit pot");
    for (i, s) in [
        "GROWS +3 EACH CLUB BET",
        "3 LOOBIT OR 5 IN A ROW",
        "3 BELLS AND CENTER GATE",
        "OR 7500 IN PINBALL",
    ]
    .into_iter()
    .enumerate()
    {
        center(lcd, 58 + 10 * i, s, if i == 0 { MINT } else { MUTED });
    }
    lcd.rect(3, 98, 154, 19, BLUE);
    if let Some(news) = desk.notice {
        center(
            lcd,
            99,
            &format!("{} +{} TO CLUB", news.headline(), news.award),
            GOLD,
        );
    } else {
        center(lcd, 99, "WEEKLY PINBALL CUPS  R", SKY);
    }
    center(lcd, 109, &format!("UNCLAIMED {}", records.reserve), CREAM);
    "A CLAIM TO COIN CASE".into()
}

fn cups(lcd: &mut Screen, table: usize, records: &ArcadeRecords, step: usize) -> String {
    let cup = ledger::Cup::new(records.week, table);
    let score = records.scores[table];
    let place = cup.rank(score);
    let table_name = ledger::TABLES[table];
    let color = [MUTED, [232, 145, 92], SKY, GOLD][place];
    enamel::cup(lcd, 17, 44, color, step);
    label(
        lcd,
        32,
        35,
        &format!("{table_name}  {}/3", table + 1),
        CREAM,
    );
    label(lcd, 32, 46, "NEW RIVALS SUNDAY", SKY);
    for (line, (i, &(name, target))) in cup.field.iter().enumerate().rev().enumerate() {
        let y = 57 + line * 12;
        let earned = place > i;
        lcd.rect(4, y, 152, 11, if earned { [26, 69, 89] } else { BLUE });
        let color = [[232, 145, 92], SKY, GOLD][i];
        label(lcd, 7, y + 2, ["3", "2", "1"][i], color);
        label(lcd, 19, y + 2, name, CREAM);
        label(lcd, 60, y + 2, &format!("{target:>5}"), WHITE);
        let prize = ledger::Cup::PAY[i + 1];
        label(lcd, 99, y + 2, &format!("+{prize:>3}"), color);
        label(lcd, 133, y + 2, if earned { "WON" } else { "---" }, MINT);
    }
    let title = ["UNRANKED", "BRONZE", "SILVER", "GOLD"][place];
    center(lcd, 96, &format!("YOU {score:05}   {title}"), color);
    center(lcd, 108, "HIGHER RANK PAYS THE GAP", MUTED);
    "A PLAY  1 COIN  3 BALLS".into()
}

fn medals(lcd: &mut Screen, index: usize, records: &ArcadeRecords, step: usize) -> String {
    for i in 0..ledger::MEDALS.len() {
        let lit = records.medals & (1 << i) != 0;
        let x = 26 + i % 4 * 36;
        let y = 44 + (i / 4) * 24;
        if i == index {
            enamel::brackets(lcd, x, y, MINT, step);
        }
        enamel::medal(lcd, x, y, i, lit);
    }
    let medal = &ledger::MEDALS[index];
    center(lcd, 83, medal.name, GOLD);
    center(lcd, 95, medal.goal, CREAM);
    let prefix = if records.medals & (1 << index) != 0 {
        "EARNED"
    } else {
        "REWARD"
    };
    center(lcd, 107, &format!("{prefix}  +{}", medal.coins), MINT);
    "A VIEW PRIZES".into()
}

fn booth(lcd: &mut Screen, index: usize, records: &ArcadeRecords, step: usize) -> String {
    for (col, cx) in [16, 48, 80, 112, 144].into_iter().enumerate() {
        let i = (index + prizes::COUNT + col - 2) % prizes::COUNT;
        let selected = col == 2;
        let y = if selected { 46 } else { 49 };
        lcd.rect(cx - 14, 35, 28, 27, if selected { VIOLET } else { BLUE });
        lcd.rect(cx - 14, 61, 28, 2, if selected { PINK } else { MUTED });
        if selected {
            enamel::brackets(lcd, cx, y, GOLD, step);
        }
        let lift = usize::from(selected && (step / 2) % 2 == 1);
        let y = y - lift;
        match i {
            0 | 4 | 5 => {
                portraits::CAST[[0, 0, 0, 0, 3, 4][i]].paint(lcd, cx, y as i32 - 8, 35..61)
            }
            1..=3 => pinball::creatures::paint(lcd, (i - 1) * 2, cx, y, lift != 0),
            _ => enamel::item(lcd, cx, y, i - prizes::PARTNERS.len()),
        }
    }
    let prize = prizes::Prize::at(index, records.redeemed);
    center(
        lcd,
        67,
        &format!("{}   {}/{}", prize.name, index + 1, prizes::COUNT),
        CREAM,
    );
    let info = if let Some(p) = prizes::PARTNERS.get(index) {
        format!("LV{}  {}", p.level, p.nickname)
    } else {
        "ONE ITEM   REPEATABLE".into()
    };
    center(lcd, 78, &info, MUTED);
    center(lcd, 90, &format!("{} COINS", prize.cost), GOLD);
    let unlocked = records.medals.count_ones() >= prize.medals;
    let status = if prize.taken {
        "ALREADY JOINED".into()
    } else if unlocked {
        "UNLOCKED".into()
    } else {
        format!("NEED {} MEDALS", prize.medals)
    };
    center(lcd, 105, &status, if unlocked { MINT } else { PINK });
    if prize.taken {
        "U/D OTHER PRIZES".into()
    } else if unlocked {
        "A REVIEW TRADE".into()
    } else {
        "LEFT FOR MEDAL GOALS".into()
    }
}

fn records_board(lcd: &mut Screen, index: usize, records: &ArcadeRecords) -> String {
    let start = index / 5 * 5;
    center(
        lcd,
        34,
        &format!("CLUB PAYOUTS   {}/2", start / 5 + 1),
        CREAM,
    );
    for line in 0..5 {
        let i = start + line;
        let y = 44 + line * 11;
        let active = i == index;
        let (panel, text) = if active { (MINT, BLACK) } else { (BLUE, CREAM) };
        lcd.rect(4, y, 152, 10, panel);
        label(lcd, 6, y + 1, if active { ">" } else { " " }, text);
        label(lcd, 15, y + 1, ledger::GAMES[i].name(), text);
        let best = if records.cabinets & (1 << i) == 0 {
            "----".into()
        } else {
            format!("{:04}", records.payouts[i])
        };
        label(lcd, 126, y + 1, &best, text);
    }
    let stat = match index % 5 {
        0 => format!("STAKES {}", records.plays),
        1 => format!("PAYOUTS {}", records.wins),
        2 => format!("JACKPOTS {}", records.jackpots),
        3 => format!("HIGH PAYOUT {}", records.biggest),
        _ => format!("GOLD CUPS {}", records.trophies[2]),
    };
    center(lcd, 104, &stat, GOLD);
    "U/D PICK   A CLUB".into()
}
