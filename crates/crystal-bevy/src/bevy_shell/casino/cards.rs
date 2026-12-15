//! Minnesota Card Flip. The shuffled order stays hidden until the core reveals a card.

mod table;
#[cfg(test)]
mod tests;

use crystal_core::systems::special_routines;

use super::super::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};
use super::super::{
    VisibleCardFlip, VisibleCardFlipAnimation as Animation, VisibleCardFlipPhase as Phase,
};
use super::{center, label};

// Shared with Twenty-One. Red suits occupy the first two columns on the layout.
pub(super) const SUITS: [[u8; 7]; 4] = [
    [54, 127, 127, 127, 62, 28, 8],
    [8, 28, 62, 127, 62, 28, 8],
    [28, 28, 8, 107, 127, 107, 28],
    [8, 28, 62, 127, 127, 42, 28],
];
const NAMES: [&str; 4] = ["HEARTS", "DIAMONDS", "CLUBS", "SPADES"];

pub(super) fn pip(lcd: &mut Screen, x: usize, y: usize, suit: usize, color: Ink) {
    for (row, bits) in SUITS[suit].into_iter().enumerate() {
        for col in 0..7 {
            if bits & (64 >> col) != 0 {
                lcd.rect(x + col, y + row, 1, 1, color);
            }
        }
    }
}

fn name(face: u8) -> String {
    format!("{} OF {}", face / 4 + 1, NAMES[usize::from(face % 4)])
}

fn drawn(game: &VisibleCardFlip) -> Option<u8> {
    if !matches!(game.phase, Phase::Result | Phase::PlayAgain) {
        return None;
    }
    let (_, rank) = game.face_card.as_ref()?;
    let face: u8 = game
        .deck
        .get(game.round * 2 + game.which_card)?
        .parse()
        .ok()?;
    (face / 4 + 1 == *rank && discarded(game, face)).then_some(face)
}

fn discarded(game: &VisibleCardFlip, face: u8) -> bool {
    game.revealed.get(usize::from(face)) == Some(&true)
}

fn payout(game: &VisibleCardFlip, face: u8) -> u16 {
    special_routines::card_flip_payout(face, game.bet_x, game.bet_y)
}

pub(in crate::bevy_shell) fn available(game: &VisibleCardFlip) -> bool {
    (0..24).any(|face| !discarded(game, face) && payout(game, face) > 0)
}

struct Wager {
    title: String,
    hits: usize,
    unseen: usize,
    pays: u16,
}

impl Wager {
    fn inspect(game: &VisibleCardFlip) -> Self {
        let title = match (game.bet_x, game.bet_y) {
            (2 | 3, 0) => "RED".into(),
            (4 | 5, 0) => "BLACK".into(),
            (2..=5, 1) => NAMES[game.bet_x - 2].into(),
            (0, 2..=7) => {
                let high = game.bet_y & !1;
                format!("{}-{}", high - 1, high)
            }
            (1, 2..=7) => format!("RANK {}", game.bet_y - 1),
            (x @ 2..=5, y @ 2..=7) => name(((y - 2) * 4 + x - 2) as u8),
            _ => String::new(),
        };
        // Only seen cards can be eliminated. The other card in each pair
        // is still unknown, so the denominator isn't the undealt deck size.
        let mut hits = 0;
        let mut unseen = 0;
        let mut pays = 0;
        for face in 0..24 {
            let win = payout(game, face);
            pays = pays.max(win);
            if !discarded(game, face) {
                unseen += 1;
                hits += usize::from(win != 0);
            }
        }
        Self {
            title,
            hits,
            unseen,
            pays: pays.min(special_routines::GAME_CORNER_MAX_COINS.saturating_sub(game.coins)),
        }
    }
}

fn prompt(game: &VisibleCardFlip) -> &'static str {
    match game.animation {
        Animation::QuitWaitBefore | Animation::QuitWaitAfter => return "LEAVING TABLE",
        Animation::Deal { .. } | Animation::WaitStake => return "DEALING",
        Animation::SelectFlash { .. } => return "CARD CHOSEN",
        Animation::Turn { .. } | Animation::WaitBeforeReveal | Animation::WaitReveal => {
            return "FLIPPING";
        }
        Animation::Payout { .. } => return "PAYING OUT",
        Animation::WaitResult { .. } => return "CARD REVEALED",
        _ => {}
    }
    match game.phase {
        Phase::AskPlay | Phase::PlayAgain => "A PICK B QUIT SELECT GAMES",
        Phase::NotEnoughCoins => "A EXIT   SELECT GAMES",
        Phase::Shuffled => "A DEAL FOR 3 COINS",
        Phase::ChooseCard => "L/R CHOOSE     A KEEP",
        Phase::PlaceBet if !available(game) => "OUT. PICK ANOTHER BET",
        Phase::PlaceBet => "MOVE TO BET      A FLIP",
        Phase::Result => "A CONTINUE",
    }
}

fn result(game: &VisibleCardFlip) -> String {
    let card = drawn(game).map_or_else(|| "CARD".into(), name);
    if game.payout == 0 {
        format!("{card}   NO MATCH")
    } else if game.coins == special_routines::GAME_CORNER_MAX_COINS {
        format!("{card}   MAX COINS")
    } else {
        // The core counts down the nominal award even when the case is full.
        let remaining = match game.animation {
            Animation::Payout { remaining, .. } => remaining,
            Animation::WaitResult { .. } | Animation::Turn { .. } => game.payout,
            _ => 0,
        };
        let room = special_routines::GAME_CORNER_MAX_COINS.saturating_sub(game.coins);
        let paid = game.payout - remaining.saturating_sub(room);
        format!("{card}   WIN {paid}")
    }
}

pub(super) fn lines(game: &VisibleCardFlip) -> String {
    let round = game.round + 1;
    let side = if game.which_card == 0 {
        "LEFT"
    } else {
        "RIGHT"
    };
    let info = match game.phase {
        Phase::AskPlay | Phase::PlayAgain => {
            let intro = if game.phase == Phase::AskPlay {
                "Match rank, suit or both.".to_owned()
            } else {
                result(game)
            };
            let menu = if game.yes_no_index == 0 {
                "> Deal 3 coins   Quit"
            } else {
                "  Deal 3 coins > Quit"
            };
            format!("{intro}\n{menu}")
        }
        Phase::ChooseCard => format!("Round {round}/12. Stake 3.\n{side} card."),
        Phase::PlaceBet => {
            let Wager {
                title,
                hits,
                unseen,
                pays,
            } = Wager::inspect(game);
            format!(
                "Round {round}/12. {side} card.\n{title} pays {pays}. {hits}/{unseen} unseen.\nUp to suit or color.\nLeft to rank or pair."
            )
        }
        Phase::Result => format!("Bet {}.\n{}", Wager::inspect(game).title, result(game)),
        Phase::NotEnoughCoins => "Need 3 coins to deal.".into(),
        Phase::Shuffled => "Deck reshuffled.".into(),
    };
    format!("Card Flip. {} coins.\n{info}\n{}", game.coins, prompt(game))
}

pub(super) fn render(game: &VisibleCardFlip) -> Vec<u8> {
    let mut lcd = Screen::new(true);
    table::felt(&mut lcd);
    label(&mut lcd, 17, 4, "CARD FLIP", CREAM);
    label(&mut lcd, 94, 4, &format!("COINS {:04}", game.coins), GOLD);
    match game.phase {
        Phase::AskPlay | Phase::NotEnoughCoins | Phase::Shuffled => {
            table::fan(&mut lcd);
            let caption = match game.phase {
                Phase::NotEnoughCoins => "NOT ENOUGH COINS",
                Phase::Shuffled => "DECK RESHUFFLED",
                _ => "MATCH RANK, SUIT OR BOTH",
            };
            center(&mut lcd, 99, caption, CREAM);
        }
        Phase::ChooseCard => {
            table::deal(&mut lcd, game);
            center(&mut lcd, 118, "TWO CARDS. KEEP ONE.", GOLD);
        }
        Phase::PlaceBet | Phase::Result | Phase::PlayAgain => {
            table::show(&mut lcd, game);
            layout(&mut lcd, game);
        }
    }
    match game.phase {
        Phase::AskPlay | Phase::PlayAgain => {
            for (index, (x, text)) in [(12, "DEAL 3 COINS"), (108, "QUIT")]
                .into_iter()
                .enumerate()
            {
                let chosen = game.yes_no_index == index;
                if chosen {
                    lcd.rect(x - 6, 116, 6 * text.len() + 11, 12, GOLD);
                }
                label(&mut lcd, x, 118, text, if chosen { NIGHT } else { CREAM });
            }
        }
        Phase::NotEnoughCoins => center(&mut lcd, 118, "DEAL COSTS 3 COINS", GOLD),
        Phase::Shuffled => center(&mut lcd, 118, "24 FRESH CARDS", GOLD),
        Phase::PlaceBet => {
            let Wager {
                title,
                hits,
                unseen,
                pays,
            } = Wager::inspect(game);
            label(&mut lcd, 4, 118, &title, GOLD);
            let count_x = (8 + 6 * title.len()).max(70);
            label(&mut lcd, count_x, 118, &format!("{hits}/{unseen}"), MINT);
            label(&mut lcd, 114, 118, &format!("PAYS {pays}"), CREAM);
        }
        Phase::Result => center(
            &mut lcd,
            118,
            &result(game),
            if game.payout > 0 { GOLD } else { CREAM },
        ),
        Phase::ChooseCard => {}
    }
    center(&mut lcd, 133, prompt(game), MINT);
    lcd.pixels()
}

// The core cursor uses merged cells. Every pair of suits shares a color
// button and every two ranks share a range button.
fn layout(lcd: &mut Screen, game: &VisibleCardFlip) {
    let (x, y) = (game.bet_x, game.bet_y);
    let drawn = drawn(game);
    lcd.rect(57, 16, 100, 97, NIGHT);
    label(lcd, 66, 20, "BET", GOLD);
    label(lcd, 63, 30, "v →", CREAM);
    for (side, color) in ["RED", "BLACK"].into_iter().enumerate() {
        let left = 92 + side * 32;
        let active = y == 0 && x / 2 == side + 1;
        let ink = if side == 0 { table::RUBY } else { NIGHT };
        lcd.rect(left, 17, 31, 11, if active { GOLD } else { ink });
        label(
            lcd,
            left + 16 - color.len() * 3,
            19,
            color,
            if active { NIGHT } else { CREAM },
        );
    }
    for suit in 0..4 {
        let left = 92 + suit * 16;
        let active = y == 1 && x == suit + 2;
        lcd.rect(left, 29, 15, 11, if active { GOLD } else { MINT });
        pip(lcd, left + 4, 31, suit, table::ink(suit));
    }
    for row in 0_usize..6 {
        let top = 41 + row * 12;
        if row.is_multiple_of(2) {
            let active = x == 0 && y / 2 == row / 2 + 1;
            lcd.rect(58, top, 20, 23, if active { GOLD } else { MINT });
            label(lcd, 59, top + 8, &format!("{}-{}", row + 1, row + 2), NIGHT);
        }
        let active = x == 1 && y == row + 2;
        lcd.rect(79, top, 12, 11, if active { GOLD } else { MINT });
        label(lcd, 83, top + 2, &(row + 1).to_string(), NIGHT);
        for suit in 0..4 {
            let face = (row * 4 + suit) as u8;
            let left = 92 + suit * 16;
            let covered = payout(game, face) > 0;
            let flipped = drawn == Some(face);
            if !flipped && discarded(game, face) {
                // A spent card can be reached by the cursor but never paid.
                let active = x == suit + 2 && y == row + 2;
                if active {
                    lcd.rect(left, top, 15, 11, GOLD);
                }
                label(
                    lcd,
                    left + 5,
                    top + 2,
                    "X",
                    if active { NIGHT } else { MINT },
                );
                continue;
            }
            let fill = match (flipped, covered) {
                (true, true) => MINT,
                (true, false) => [255, 140, 123],
                (false, true) => GOLD,
                _ => CREAM,
            };
            lcd.rect(left, top, 15, 11, fill);
            let ink = table::ink(suit);
            label(lcd, left + 1, top + 2, &(row + 1).to_string(), ink);
            pip(lcd, left + 7, top + 2, suit, ink);
            if flipped {
                for i in [left, left + 12] {
                    lcd.rect(i, top, 3, 1, NIGHT);
                    lcd.rect(i, top + 10, 3, 1, NIGHT);
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    tests::frames()
}
