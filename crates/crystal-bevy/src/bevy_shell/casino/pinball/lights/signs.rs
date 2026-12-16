//! Launch cards and the six-stamp collection, separate from campaign catches.
use super::{
    BLACK, BLUE, BRASS, CREAM, GOLD, Game, ICE, MINT, OXIDE, PEARL, SHADOW, SILVER, Screen,
    VIOLET, Pace, creatures, label, star,
};

fn centered(lcd: &mut Screen, x: usize, y: usize, text: &str, ink: [u8; 3]) {
    label(lcd, x - 3 * text.chars().count(), y, text, ink);
}

pub(super) fn launch(lcd: &mut Screen, game: &Game, coins: u16, pace: Pace) -> &'static str {
    let accent = [ICE, GOLD, MINT][game.table];
    let selectable = game.bonus.is_some() || game.number == 1;
    for (i, color) in [BLACK, accent, BLUE, SHADOW].into_iter().enumerate() {
        lcd.rect(4 + i, 75 + i, 105 - 2 * i, 51 - 2 * i, color);
        lcd.rect(8 + i, 71 + i, 97 - 2 * i, 59 - 2 * i, color);
    }
    lcd.rect(8, 75, 97, 12, BLUE);
    lcd.rect(10, 88, 93, 1, BRASS);
    let title = if selectable {
        format!("UP/DN  {}", game.title())
    } else {
        format!("{}  BALL {}", game.title(), game.number)
    };
    centered(lcd, 57, 77, &title, accent);
    for x in [12, 100] {
        star(lcd, (x, 80), 2, GOLD);
    }
    let n = game.species();
    creatures::paint(lcd, n, 22, 99, game.bonus.is_some());
    centered(lcd, 70, 91, creatures::NAMES[n], CREAM);
    let task = if game.bonus.is_some() { "EVOLVED!".to_string() } else { game.goal() };
    centered(lcd, 70, 101, &task, MINT);
    let info = if let Some(stage) = game.bonus {
        format!("FREE BALL   {}S", pace.pin_seconds(stage.time))
    } else if let Some(paid) = game.paid {
        format!("PAID {paid}   BET 1")
    } else if game.number > 1 {
        "NO EXTRA BET".into()
    } else {
        "1 COIN  3 BALLS".into()
    };
    centered(lcd, 57, 111, &info, GOLD);
    centered(lcd, 57, 120, &format!("L/R POWER {}/3", game.power), SILVER);
    if game.bonus.is_some() {
        "A FIRE   B SKIP"
    } else if game.number == 1 && coins == 0 {
        "NEED 1 COIN  B GAMES"
    } else if game.number > 1 {
        "A FIRE    B CASH OUT"
    } else {
        "A FIRE B OUT SEL BOOK"
    }
}

pub(super) fn book(lcd: &mut Screen, game: &Game) {
    lcd.rect(0, 0, 160, 144, BLACK);
    lcd.rect(0, 0, 160, 16, BLUE);
    lcd.rect(0, 15, 160, 1, GOLD);
    star(lcd, (8, 7), 4, GOLD);
    label(lcd, 16, 4, "PIN BOOK", CREAM);
    let count = game.book.caught.count_ones();
    label(lcd, 83, 4, &format!("STAMPS {count}/6"), MINT);
    for (row, (title, ink)) in [("LAKE", ICE), ("IRON", GOLD), ("BLOOM", MINT)].into_iter().enumerate() {
        let y = 19 + row * 33;
        lcd.rect(2, y, 156, 31, SHADOW);
        lcd.rect(2, y, 2, 31, ink);
        centered(lcd, 22, y + 2, title, ink);
        centered(lcd, 22, y + 12, "BEST", SILVER);
        centered(lcd, 22, y + 21, &format!("{:05}", game.book.best[row]), CREAM);
        for col in 0..2 {
            let id = 2 * row + col;
            let x = 69 + 59 * col;
            let stamped = game.book.caught & (1 << id) != 0;
            lcd.rect(x - 28, y, 57, 21, if stamped { BLUE } else { BLACK });
            if stamped {
                creatures::paint(lcd, id, x, y + 10, true);
                star(lcd, (x as i32 - 19, y as i32 + 6), 2, GOLD);
                star(lcd, (x as i32 + 19, y as i32 + 14), 2, ink);
            } else {
                centered(lcd, x, y + 7, "?", VIOLET);
            }
            let name = if stamped { creatures::NAMES[id] } else { "-----" };
            centered(lcd, x, y + 22, name, if stamped { PEARL } else { SILVER });
        }
    }
    for (i, stage) in ["RAPIDS", "FORGE"].into_iter().enumerate() {
        let filled = game.book.cleared & (1 << i) != 0;
        let x = 15 + i * 82;
        star(lcd, (x as i32, 124), 4, if filled { GOLD } else { OXIDE });
        label(lcd, x + 8, 121, stage, if filled { GOLD } else { SILVER });
    }
    centered(lcd, 80, 134, "ALL TIME   A/B BACK", MINT);
}
