//! The LED screen and its text view share one layout and one input model.
mod shaft;

use crystal_core::models::Pokemon;
use crystal_core::northstar::frontier::{FrontierRecords, Venue};

use super::super::northstar_lcd::{CREAM, GOLD, Ink, MINT, Screen};
use super::super::visible_pokemon_is_shiny;
use super::art::{self, CORAL, DEEP, DENIM, ICE, INK};
use super::session::{PRIZES, Page, Session};
use super::{league, mine};

fn short(text: &str, count: usize) -> String {
    text.replace('_', " ")
        .to_uppercase()
        .chars()
        .take(count)
        .collect()
}

fn compact_type(name: &str) -> &str {
    match name {
        "ELECTRIC" => "ELEC",
        "FIGHTING" => "FIGHT",
        "PSYCHIC" => "PSY",
        _ => name,
    }
}

fn label(lcd: &mut Screen, x: usize, y: usize, text: &str, ink: Ink) {
    let text = short(text, (160 - x) / 6);
    lcd.text(x, y, &text, ink).expect("bounded Frontier label");
}

fn center(lcd: &mut Screen, y: usize, text: &str, ink: Ink) {
    let text = short(text, 26);
    label(lcd, 80 - 3 * text.chars().count(), y, &text, ink);
}

fn header(lcd: &mut Screen, title: &str, right: &str, ink: Ink) {
    lcd.rect(0, 0, 160, 13, DEEP);
    lcd.rect(0, 12, 160, 1, ink);
    label(lcd, 4, 3, title, ink);
    label(lcd, 157 - 6 * right.chars().count(), 3, right, CREAM);
}

fn footer(lcd: &mut Screen, text: &str) {
    lcd.rect(0, 131, 160, 13, DEEP);
    lcd.rect(0, 131, 160, 1, DENIM);
    center(lcd, 135, text, CREAM);
}

fn prose(lcd: &mut Screen, y: usize, lines: usize, text: &str) {
    let mut row = 0;
    let mut line = String::new();
    for word in text.split_ascii_whitespace() {
        if line.len() + word.len() + 1 > 25 {
            center(lcd, y + row * 10, &line, CREAM);
            line.clear();
            row += 1;
            if row >= lines {
                return;
            }
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    center(lcd, y + row * 10, &line, CREAM);
}

fn balance(points: u32) -> String {
    if points > 99999 {
        "99999+ BP".into()
    } else {
        format!("{points} BP")
    }
}

pub(super) fn draw(ui: &Session, desk: &FrontierRecords, frame: u64, paint: bool) -> Screen {
    let mut lcd = Screen::new(paint);
    let s = &mut lcd;
    s.rect(0, 0, 160, 144, INK);
    let color = art::accent(ui.venue);
    let site = league::site(ui.venue);
    let record = &desk.results[ui.venue as usize];
    let bp = balance(desk.points);
    let suspended = desk.tour.as_ref().filter(|t| t.venue == ui.venue);
    match ui.page {
        Page::Closed => {
            art::coast(s, frame);
            art::building(s, Venue::Grandstand, 58, 25, frame);
            header(s, "BATTLE FRONTIER", "ELY", GOLD);
            s.rect(0, 68, 160, 63, DEEP);
            center(s, 75, "CHAMPION PASS", GOLD);
            prose(
                s,
                88,
                4,
                "Enter the Hall of Fame in Ely. Come back in solo play to claim your berth.",
            );
            footer(s, "A OR B RETURN");
        }
        Page::Map | Page::Case => {
            let map = ui.page == Page::Map;
            if map {
                art::coast(s, frame);
            }
            header(
                s,
                if map { "BATTLE FRONTIER" } else { "MEDAL CASE" },
                &bp,
                GOLD,
            );
            for (i, venue) in Venue::ALL.into_iter().enumerate() {
                let x = 5 + i % 3 * 53;
                let y = 17 + (i / 3) * 42;
                let owned = desk.results[i].medals > 0;
                if map {
                    art::building(s, venue, x as i32, y as i32, frame);
                    if owned {
                        label(s, x + 35, y, "*", GOLD);
                    }
                    if desk.tour.as_ref().is_some_and(|t| t.venue == venue) {
                        label(s, x + 4, y, "!", MINT);
                    }
                } else {
                    let best = desk.results[i].best;
                    let enamel = owned.then(|| shaft::enamel(venue, best));
                    medal(s, venue, x + 14, y + 2, 1, enamel, frame);
                    let badge = if venue == Venue::Mine && owned {
                        mine::grade(best)
                    } else {
                        league::site(venue).badge
                    };
                    label(
                        s,
                        x + 22 - badge.len() * 3,
                        y + 28,
                        badge,
                        enamel.unwrap_or(ICE),
                    );
                }
                if venue == ui.venue {
                    art::marker(s, x as i32, y as i32, color, frame);
                }
            }
            s.rect(0, 100, 160, 31, DEEP);
            center(s, 102, site.name, color);
            if map {
                let status = if let Some(t) = suspended {
                    if t.venue == Venue::Mine {
                        let level = mine::depths(t.seed)[usize::from(t.wins)];
                        format!("RESUME DOWN TO LEVEL {level}")
                    } else {
                        format!("RESUME ROUND {}/{}", t.wins + 1, ui.venue.rounds())
                    }
                } else if ui.venue == Venue::Mine {
                    format!("WEST OF ELY   {} BP", desk.mine_prize())
                } else {
                    format!("{} MEDAL   {}/6", site.badge, desk.medals())
                };
                center(s, 112, &status, CREAM);
                center(s, 122, "START CASE   SELECT SHOP", GOLD);
                footer(s, "ARROWS MOVE  A IN  B BACK");
            } else {
                center(
                    s,
                    112,
                    &format!("WINS {}   MEDALS {}", record.wins, record.medals),
                    CREAM,
                );
                center(
                    s,
                    122,
                    &format!("STREAK {}   BEST {}", record.streak, record.best),
                    GOLD,
                );
                footer(s, "A ENTER SELECT SHOP B MAP");
            }
        }
        Page::Guide => {
            header(s, site.name, "RULES", color);
            art::building(s, ui.venue, 4, 15, frame);
            let badge = if ui.venue == Venue::Mine {
                format!("CLEAR FOR {} BP", desk.mine_prize())
            } else {
                format!("{} MEDAL", site.badge)
            };
            label(s, 56, 17, &badge, GOLD);
            label(s, 56, 29, "LV50  NO PACK", ICE);
            label(s, 56, 41, &format!("BEST {}", record.best), CREAM);
            for (i, line) in site.guide.iter().enumerate() {
                center(s, 56 + i * 10, line, if i == 0 { color } else { CREAM });
            }
            s.rect(3, 96, 154, 33, DEEP);
            if let Some(tour) = &desk.tour {
                let here = league::site(tour.venue).name;
                center(s, 99, &format!("ACTIVE {here}"), MINT);
                let progress = if tour.venue == Venue::Mine {
                    let level = mine::depths(tour.seed)[usize::from(tour.wins)];
                    format!("BOUT {}/7  DOWN TO LEVEL {level}", tour.wins + 1)
                } else {
                    format!("ROUND {}/{}", tour.wins + 1, tour.venue.rounds())
                };
                center(s, 109, &progress, CREAM);
                center(s, 119, "SELECT RETIRE COURSE", CORAL);
                let action = if ui.venue == Venue::Mine {
                    "A RESUME START BOOK B MAP"
                } else {
                    "A RESUME            B MAP"
                };
                footer(s, action);
            } else {
                prose(s, 99, 3, site.welcome);
                let action = if ui.venue == Venue::Mine {
                    "A ENTER  START BOOK  B MAP"
                } else {
                    "A REGISTER          B MAP"
                };
                footer(s, action);
            }
        }
        Page::ShiftBook => shaft::book(s, desk, frame),
        Page::Retire => {
            if let Some(tour) = &desk.tour {
                header(s, league::site(tour.venue).name, "RETIRE", CORAL);
                art::building(s, tour.venue, 58, 20, frame);
                center(s, 62, "RETIRE THIS TEAM?", CORAL);
                prose(
                    s,
                    77,
                    5,
                    "This ends your streak. Keep all your points and medals. Your field team stays safe.",
                );
                footer(s, "A RETIRE         B CANCEL");
            }
        }
        Page::Shop | Page::Confirm => {
            let prize = &PRIZES[ui.cursor];
            header(s, "BP EXCHANGE", &bp, GOLD);
            if ui.page == Page::Confirm {
                medal(s, ui.venue, 63, 18, 2, Some(color), frame);
                center(s, 70, prize.label, CREAM);
                center(s, 82, &format!("SPEND {} BP?", prize.price), GOLD);
                center(
                    s,
                    101,
                    &format!("LEFT {} BP", desk.points.saturating_sub(prize.price)),
                    MINT,
                );
                footer(s, "A BUY            B CANCEL");
            } else {
                for (i, row) in PRIZES.iter().enumerate() {
                    let y = 16 + i * 10;
                    let locked = row.medals > desk.medals();
                    let ink = if i == ui.cursor {
                        GOLD
                    } else if locked {
                        ICE
                    } else {
                        CREAM
                    };
                    if i == ui.cursor {
                        s.rect(2, y - 1, 156, 9, DENIM);
                    }
                    label(s, 4, y, if i == ui.cursor { ">" } else { " " }, ink);
                    label(s, 14, y, row.label, ink);
                    label(s, 121, y, &format!("{:>3} BP", row.price), ink);
                    if locked {
                        label(s, 98, y, &format!("{}M", row.medals), CORAL);
                    }
                }
                center(s, 109, prize.hint, MINT);
                center(s, 120, &format!("MEDALS {} OF 6", desk.medals()), GOLD);
                footer(s, "A PICK   START CASE B MAP");
            }
        }
        Page::Shaft => shaft::draw(s, ui, desk, frame),
        Page::Draft | Page::Lineup | Page::Swap | Page::Scout => {
            roster(s, ui, desk, frame);
        }
        Page::Bracket => {
            header(s, "GRANDSTAND", "CUP", GOLD);
            let seed = suspended.map_or(0, |t| t.seed);
            let semi = league::semifinal(seed) + 1;
            let wins = suspended.map_or(0, |t| t.wins);
            for (i, entry) in ui.bracket.iter().enumerate() {
                let y = 17 + 12 * i;
                let alive = wins == 0 || i == 0 || i == 7 || wins == 1 && (i == semi || i == 4);
                let ink = if i == 0 {
                    MINT
                } else if alive {
                    CREAM
                } else {
                    DENIM
                };
                label(s, 3, y, &format!("{} {}", i + 1, short(entry, 10)), ink);
                s.rect(78, y + 3, 6, 1, ink);
                if i % 2 == 0 {
                    s.rect(84, y + 3, 1, 13, ICE);
                    s.rect(85, y + 9, 16, 1, ICE);
                    if wins >= 1 {
                        let winner = [1, semi + 1, 5, 8][i / 2];
                        label(s, 88, y + 1, &winner.to_string(), GOLD);
                    }
                }
                if i % 4 == 0 {
                    s.rect(101, y + 9, 1, 25, ICE);
                    s.rect(102, y + 21, 19, 1, ICE);
                    if wins >= 2 {
                        label(s, 110, y + 13, if i == 0 { "1" } else { "8" }, GOLD);
                    }
                }
            }
            s.rect(121, 38, 1, 49, ICE);
            s.rect(122, 62, 11, 1, GOLD);
            medal(s, ui.venue, 135, 50, 1, Some(color), frame);
            center(
                s,
                118,
                ["QUARTERFINAL", "SEMIFINAL", "FINAL"][wins as usize],
                GOLD,
            );
            footer(s, "A CHOOSE TEAM       B MAP");
        }
        Page::Result if ui.venue == Venue::Mine => shaft::result(s, ui, desk, frame),
        Page::Result => {
            if let Some(card) = &ui.result {
                let cleared = card.win && card.boss;
                let title = if card.champion {
                    "SIX MEDALS!"
                } else if cleared && card.first {
                    "NEW MEDAL!"
                } else if cleared {
                    "COURSE CLEAR"
                } else if card.win {
                    "VICTORY"
                } else {
                    "DEFEAT"
                };
                header(s, title, &bp, color);
                if cleared {
                    medal(s, ui.venue, 63, 15, 2, Some(color), frame);
                } else {
                    art::building(s, ui.venue, 58, 22, frame);
                }
                let sub = if cleared {
                    format!("{} MEDAL", site.badge)
                } else {
                    site.name.into()
                };
                center(s, 65, &sub, color);
                center(
                    s,
                    76,
                    &format!("+{} BP    STREAK {}", card.payout, card.streak),
                    GOLD,
                );
                let text = if !card.win {
                    site.defeat
                } else if cleared {
                    site.victory
                } else if ui.venue == Venue::Lab {
                    "Swap a rental with your opponent before the next match."
                } else {
                    "Your team is rested. Step up for the next round or save in the field."
                };
                prose(s, 91, 4, text);
                footer(
                    s,
                    if suspended.is_some() {
                        "A NEXT START CASE B MAP"
                    } else {
                        "A MAP          START CASE"
                    },
                );
            }
        }
    }
    if let Some(notice) = ui.notice {
        s.rect(1, 102, 158, 29, GOLD);
        s.rect(2, 103, 156, 27, DEEP);
        center(s, 113, notice, CREAM);
        footer(s, "A OR B OK");
    }
    lcd
}

fn sprite(s: &mut Screen, ui: &Session, mon: &Pokemon, x: usize, y: usize, frame: u64) {
    if s.pixels.is_empty() {
        return;
    }
    let shiny = visible_pokemon_is_shiny(mon);
    let key = (mon.species.id.clone(), shiny);
    let Some(sheet) = ui
        .art
        .get(&key)
        .filter(|image| image.width() >= 16 && image.height() >= 16)
    else {
        s.rect(x + 3, y + 5, 10, 6, CORAL);
        s.rect(x + 5, y + 3, 6, 10, CREAM);
        s.rect(x + 4, y + 4, 8, 4, CORAL);
        s.rect(x + 3, y + 8, 10, 1, INK);
        return;
    };
    let pose = crystal_assets::minnesota_small_sprite::FieldPose::cycle((frame / 12 % 4) as i32);
    let offset = (pose.frame(0) * 16) as u32;
    let offset = if offset + 16 <= sheet.height() {
        offset
    } else {
        0
    };
    for dy in 0..16 {
        for dx in 0..16 {
            let [r, g, b, a] = sheet.get_pixel(dx, offset + dy).0;
            if a > 0 {
                s.rect(x + dx as usize, y + dy as usize, 1, 1, [r, g, b]);
            }
        }
    }
}

fn roster(s: &mut Screen, ui: &Session, desk: &FrontierRecords, frame: u64) {
    let venue = ui.venue;
    let color = art::accent(venue);
    let n = desk.tour.as_ref().map_or(0, |tour| tour.wins);
    let round = ui.opponent.as_ref();
    let selected = ui.cursor;
    let (team, index) = match ui.page {
        Page::Draft => {
            header(
                s,
                if venue == Venue::Lab {
                    "RENTALS"
                } else {
                    "REGISTER"
                },
                &format!("{}/{} PICKED", ui.order.len(), venue.party_size()),
                color,
            );
            center(s, 17, "A PICK/UNDO  SELECT CLEAR", CREAM);
            (&ui.team, selected)
        }
        Page::Scout => {
            let Some(round) = round else { return };
            let title = if venue == Venue::Mine { "MATCH LOG" } else { "SCOUT" };
            header(s, title, &format!("LV{}", round.level), CORAL);
            center(
                s,
                17,
                &format!("{} {}", if round.boss { "BOSS" } else { "VS" }, round.name),
                CREAM,
            );
            (&round.team, ui.offer)
        }
        Page::Swap => {
            header(s, "RENTAL SWAP", "1 TRADE", color);
            center(s, 17, &format!("OUT {}", ui.team[selected].nickname), CORAL);
            (&ui.trade, ui.offer)
        }
        _ => {
            let Some(round) = round else { return };
            header(
                s,
                league::site(venue).name,
                &format!("{}/{}", n + 1, venue.rounds()),
                color,
            );
            center(
                s,
                17,
                &format!(
                    "{} {} LV{}",
                    if round.boss { "BOSS" } else { "VS" },
                    short(&round.name, 12),
                    round.level
                ),
                if round.boss { GOLD } else { CREAM },
            );
            (&ui.team, selected)
        }
    };
    for (i, mon) in team.iter().enumerate() {
        let x = 80 - team.len() * 13 + 26 * i;
        let here = index == i;
        let rim = if here { color } else { DENIM };
        s.rect(x + 1, 28, 24, 27, rim);
        s.rect(x + 2, 29, 22, 25, if here { DENIM } else { DEEP });
        sprite(s, ui, mon, x + 5, 31, if here { frame } else { 0 });
        let hp = usize::from(mon.hp) * 18 / usize::from(mon.max_hp.max(1));
        s.rect(x + 4, 50, 18, 2, INK);
        s.rect(x + 4, 50, hp, 2, if hp > 5 { MINT } else { CORAL });
        if matches!(ui.page, Page::Lineup | Page::Draft)
            && let Some(rank) = ui.order.iter().position(|&idx| idx == i)
        {
            s.rect(x + 1, 27, 7, 9, GOLD);
            label(s, x + 2, 28, &(rank + 1).to_string(), INK);
        }
        if here {
            s.rect(x + 8, 56, 10, 1, color);
        }
    }
    let Some(mon) = team.get(index) else { return };
    let species = &mon.species;
    let first = species.type1.trim_end_matches("_TYPE");
    let second = species.type2.trim_end_matches("_TYPE");
    let kind = if first == second {
        first.to_owned()
    } else if first.len() + second.len() > 12 {
        format!("{}/{}", compact_type(first), compact_type(second))
    } else {
        format!("{first}/{second}")
    };
    label(s, 4, 60, &short(&mon.nickname, 11), color);
    label(s, 77, 60, &short(&kind, 13), ICE);
    label(s, 4, 70, &format!("HP {}/{}", mon.hp, mon.max_hp), CREAM);
    label(s, 77, 70, mon.item.as_deref().unwrap_or("NO ITEM"), GOLD);
    for (i, m) in mon.moves.iter().take(4).enumerate() {
        let x = 4 + (i % 2) * 78;
        let y = 81 + (i / 2) * 12;
        s.rect(x - 1, y - 1, 76, 10, DEEP);
        label(
            s,
            x,
            y,
            &short(&m.name, 12),
            if m.current_pp > 0 { CREAM } else { CORAL },
        );
    }
    match ui.page {
        Page::Draft => {
            let rule = if venue == Venue::Mine {
                "NO LEGENDARIES OR MAIL"
            } else {
                "CHOOSE IN LEAD ORDER"
            };
            center(s, 108, rule, ICE);
            center(s, 119, "LV50   FIELD TEAM SAFE", MINT);
            footer(s, "START REGISTER     B BACK");
        }
        Page::Scout if venue == Venue::Mine => {
            center(s, 108, &format!("{} OF 3   {}", index + 1, mon.species.id), ICE);
            center(s, 119, "L/R REVIEW THEIR TEAM", MINT);
            footer(s, "A OR B RETURN TO RESULT");
        }
        Page::Scout => {
            center(s, 110, "L/R CHECK THEIR TEAM", CORAL);
            footer(s, "B RETURN TO LINEUP");
        }
        Page::Swap => {
            center(s, 107, "UP/DOWN WHO LEAVES", CORAL);
            center(s, 119, "LEFT/RIGHT NEW PARTNER", MINT);
            footer(s, "A TRADE          B CANCEL");
        }
        Page::Lineup if venue == Venue::Mine => {
            center(s, 108, &format!("LEAD {}", ui.team[0].nickname), MINT);
            center(s, 119, "A LEAD     SELECT SHAFT", ICE);
            footer(s, "START BATTLE      B SHAFT");
        }
        _ => {
            let hint = match venue {
                Venue::Lab if !ui.trade.is_empty() => "L/R SWAP ONE RENTAL",
                Venue::Lighthouse => league::forecast(venue, n),
                Venue::Grandstand => "A PICK FOUR   L/R BRACKET",
                Venue::Arena => "A LEAD   FIRST TWO OPEN",
                _ => "A MOVE TO LEAD",
            };
            center(s, 108, hint, color);
            center(
                s,
                119,
                if venue == Venue::Grandstand {
                    "UP/DOWN     SELECT SCOUT"
                } else {
                    "A LEAD      SELECT SCOUT"
                },
                ICE,
            );
            footer(s, "START BATTLE        B MAP");
        }
    }
}

fn medal(
    s: &mut Screen,
    venue: Venue,
    x: usize,
    y: usize,
    scale: usize,
    enamel: Option<Ink>,
    frame: u64,
) {
    if s.pixels.is_empty() {
        return;
    }
    let motif = match venue {
        Venue::Lodge => [
            "...#...", "..###..", ".#####.", "..###..", "#######", "...#...", "..###..",
        ],
        Venue::Mine => [
            ".####..", "#..###.", "...##.#", "..##..#", ".##....", "##.....", "#......",
        ],
        Venue::Lab => [
            "#.....#", ".#####.", "..#.#..", "...#...", "..#.#..", ".#####.", "#.....#",
        ],
        Venue::Arena => [
            ".##....", "#..#...", "#..###.", ".##.##.", ".###..#", "...#..#", "....##.",
        ],
        Venue::Lighthouse => [
            "...#...", "#.###.#", "..###..", "...#...", "..###..", "..#.#..", ".#####.",
        ],
        Venue::Grandstand => [
            "#..#..#", "##.#.##", "#######", ".#####.", ".#.#.#.", ".#####.", ".......",
        ],
    };
    for row in 0..23 {
        for col in 0..17 {
            let dx = col as i32 - 8;
            let dy = row as i32 - 14;
            let d = dx * dx + dy * dy;
            let c = match d {
                0..=20 => enamel.unwrap_or(DENIM),
                21..=29 => DEEP,
                30..=44 if dy < 0 => CREAM,
                30..=44 => GOLD,
                45..=57 => {
                    if dx < 0 {
                        GOLD
                    } else {
                        [188, 102, 38]
                    }
                }
                58..=64 => INK,
                _ if row < 8 && (2..=14).contains(&col) => {
                    if col == 5 || col == 11 {
                        CREAM
                    } else {
                        enamel.unwrap_or(DEEP)
                    }
                }
                _ => continue,
            };
            let stamp = (5..=11).contains(&col)
                && (11..=17).contains(&row)
                && motif[row - 11].as_bytes()[col - 5] == b'#';
            let ink = if stamp {
                INK
            } else if enamel.is_none() {
                if d <= 29 { DENIM } else { DEEP }
            } else if d < 58 && (frame / 6 % 30) as usize == col + row / 3 {
                CREAM
            } else {
                c
            };
            s.rect(x + col * scale, y + row * scale, scale, scale, ink);
        }
    }
}
