//! Pixel-aligned phone, conversation and album at the native LCD resolution.
#[path = "keepsakes_start.rs"]
pub(super) mod start;
use anyhow::{Context, Result};

use super::super::northstar_lcd::{CINNAMON, CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::super::{PokegearPage, northstar_gear};
use super::{Line, Row, RuntimeShellSnapshot, View, directory, expand, keepsakes_album, service};

pub(super) fn draw(line: Line, s: &RuntimeShellSnapshot) -> Result<Screen> {
    compose(line, s, true)
}

pub(super) fn lines(line: Line, s: &RuntimeShellSnapshot) -> Result<Vec<String>> {
    Ok(compose(line, s, false)?.labels)
}

fn compose(line: Line, s: &RuntimeShellSnapshot, paint: bool) -> Result<Screen> {
    let mut lcd = Screen::new(paint);
    let rows = directory(s);
    let memories = keepsakes_album::unlocked(s);
    let cursor = line.cursor.min(rows.len() - 1);
    let signal = service(s);
    lcd.rect(0, 0, 160, 144, CREAM);
    match line.view {
        View::Incoming => {
            let Row::Person(c) = rows[cursor] else {
                anyhow::bail!("missing incoming caller")
            };
            let history = c.history(s);
            let topic = history.first().context("incoming call topic")?;
            lcd.header("INCOMING CALL", "OPTIONAL", true)?;
            lcd.photo(c.scene, 15, 68);
            lcd.rect(0, 83, 160, 15, LAKE);
            lcd.text(7, 87, &c.name.to_ascii_uppercase(), GOLD)?;
            let location = c.location(s).to_ascii_uppercase();
            lcd.text(153 - location.len() * 6, 87, &location, CREAM)?;
            lcd.text(7, 103, &topic.title.to_ascii_uppercase(), NIGHT)?;
            lcd.text(7, 116, "CALL BACK ANYTIME", CINNAMON)?;
            lcd.footer("A PICK UP", "B LATER")?;
        }
        View::Book => {
            let (scene, action) = match rows[cursor] {
                Row::Person(c) => (c.scene, "CALL"),
                Row::Prints => (memories.last().context("album cover")?.scene, "VIEW"),
                Row::Numbers | Row::Rematches | Row::Outings => (13, "OPEN"),
            };
            northstar_gear::tabs(&mut lcd, s, PokegearPage::Phone)?;
            let divider = 53 + 14 * 5_usize.saturating_sub(rows.len());
            lcd.photo(scene, 15, divider - 26);
            let count = format!("{:02}/{:02}", cursor + 1, rows.len());
            let status = if signal {
                "FIELD LINE OPTIONAL"
            } else {
                "NO SIGNAL"
            };
            if paint {
                lcd.rect(0, divider - 11, 160, 13, NIGHT);
                lcd.text(5, divider - 8, status, if signal { MINT } else { GOLD })?;
                lcd.text(125, divider - 8, &count, CREAM)?;
            } else {
                lcd.labels.push(format!("{status}  {count}"));
            }
            let top = cursor.saturating_sub(2).min(rows.len().saturating_sub(5));
            for (i, row) in rows.iter().enumerate().skip(top).take(5) {
                let (name, place) = match row {
                    Row::Person(c) => (
                        c.name.to_ascii_uppercase(),
                        c.location(s).to_ascii_uppercase(),
                    ),
                    Row::Prints => (
                        "PHOTO ALBUM".into(),
                        format!("{:02}/{:02}", memories.len(), keepsakes_album::total(s)),
                    ),
                    Row::Numbers => ("OTHER NUMBERS".into(), "GEAR".into()),
                    Row::Rematches => ("REMATCHES".into(), "ROUTES".into()),
                    Row::Outings => ("OUTINGS".into(), "LOCAL".into()),
                };
                let y = divider + 3 + (i - top) * 14;
                let picked = i == cursor;
                if !paint {
                    let prefix = if picked { ">" } else { " " };
                    lcd.labels.push(format!("{prefix}{name}  {place}"));
                    continue;
                }
                if picked {
                    lcd.rect(0, y, 160, 14, LAKE);
                    lcd.rect(0, y, 3, 14, GOLD);
                    lcd.text(6, y + 3, ">", GOLD)?;
                }
                lcd.text(16, y + 3, &name, if picked { CREAM } else { NIGHT })?;
                lcd.text(
                    153 - 6 * place.len(),
                    y + 3,
                    &place,
                    if picked { MINT } else { CINNAMON },
                )?;
            }
            northstar_gear::controls(&mut lcd, "PICK", action)?;
        }
        View::Call {
            age,
            choice,
            answered,
        } => {
            let Row::Person(c) = rows[cursor] else {
                anyhow::bail!("field line lost its contact")
            };
            let history = c.history(s);
            let call = history.get(age).context("field line entry")?;
            let title = c.name.to_ascii_uppercase();
            let count = history.len();
            let status = if age == 0 {
                format!("LIVE {count}/{count}")
            } else {
                format!("LOG {}/{count}", count - age)
            };
            lcd.header(&title, &status, signal)?;
            let h = if answered { 48 } else { 30 };
            lcd.photo(c.scene, 15, h);
            lcd.rect(0, 15 + h, 160, 12, LAKE);
            lcd.text(7, 17 + h, &call.title.to_ascii_uppercase(), GOLD)?;
            if answered {
                lcd.prose(79, 5, &expand(call.topics[choice][1], s))?;
            } else {
                lcd.prose(60, 4, &expand(call.hello, s))?;
                for (i, [question, _]) in call.topics.iter().enumerate() {
                    let y = 101 + i * 13;
                    if !paint {
                        let prefix = if i == choice { ">" } else { " " };
                        lcd.labels
                            .push(format!("{prefix}{}", question.to_ascii_uppercase()));
                        continue;
                    }
                    if i == choice {
                        lcd.rect(0, y, 160, 13, LAKE);
                        lcd.text(5, y + 3, ">", GOLD)?;
                    }
                    lcd.text(
                        15,
                        y + 3,
                        &question.to_ascii_uppercase(),
                        if i == choice { CREAM } else { LAKE },
                    )?;
                }
            }
            lcd.footer(
                if count > 1 && !answered {
                    "^v PICK <>LOG"
                } else if count > 1 {
                    "<> LOG"
                } else if answered {
                    "ON THE LINE"
                } else {
                    "^v PICK"
                },
                if answered { "A/B END" } else { "A ASK B END" },
            )?;
        }
        View::Album(i) => {
            let memory = memories.get(i).context("unlocked album entry")?;
            lcd.photo(memory.scene, 0, 96);
            lcd.rect(0, 96, 160, 12, LAKE);
            let [title, top, bottom] = memory.caption();
            lcd.text(6, 98, title, GOLD)?;
            lcd.text(
                124,
                98,
                &format!("{:02}/{:02}", i + 1, memories.len()),
                MINT,
            )?;
            if memory.scene == 22 && let Some(print) = &s.progression.fair_print {
                lcd.text(7, 110, &format!("{}  {}/100",print.species,print.score), NIGHT)?;
                lcd.text(7, 120, super::super::outings::show::prize(print.rank), NIGHT)?;
            } else {
                lcd.text(7, 110, top, NIGHT)?;
                lcd.text(7, 120, bottom, NIGHT)?;
            }
            lcd.footer("<> PHOTOS", "B BACK")?;
        }
        View::Offline => {
            lcd.header("FIELD LINE", "OFFLINE", false)?;
            lcd.photo(13, 15, 65);
            lcd.prose(
                85,
                4,
                "NO SIGNAL HERE. TRY OUTSIDE. YOUR PHOTO ALBUM STILL WORKS.",
            )?;
            lcd.footer("NO SERVICE", "B BACK")?;
        }
    }
    Ok(lcd)
}
