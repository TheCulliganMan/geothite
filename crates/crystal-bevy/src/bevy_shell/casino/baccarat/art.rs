//! The velvet table, engraved crest and alternating card deliveries.

use super::super::deck::{CARD_TICKS, art as card};
use super::super::{center, label};
use super::{Bet, Deal, Game, SLIDE, STEP, score};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};

const CLARET: Ink = [90, 24, 66];
const ROSE: Ink = [179, 46, 72];
const INDIGO: Ink = [51, 54, 124];

fn felt(lcd: &mut Screen) {
    lcd.rect(0, 0, 160, 144, NIGHT);
    for y in 15usize..113 {
        for x in 3usize..157 {
            let d = x.abs_diff(80).pow(2) + y.abs_diff(64).pow(2);
            let sheen = (45 - d / 210 + (x + y * 7 + x * y) % 5) as u8;
            lcd.rect(x, y, 1, 1, [65 + sheen, 21 + sheen / 3, 60 + sheen / 2]);
        }
    }
    for x in [1, 158] {
        lcd.rect(x, 15, 1, 98, card::BRASS);
    }
    for y in [14, 113] {
        lcd.rect(0, y, 160, 1, GOLD);
    }
}

fn crest(lcd: &mut Screen, bet: Bet) {
    for y in 16usize..55 {
        for x in 25usize..135 {
            let d = x.abs_diff(80).pow(2) + (y.abs_diff(35) * 2).pow(2);
            let ink = match d {
                0..=1210 => NIGHT,
                1211..=1296 | 1430..=1510 => card::BRASS,
                _ => continue,
            };
            lcd.rect(x, y, 1, 1, ink);
        }
    }
    // Three gilt points, each with a polished jewel.
    for i in 0..3 {
        let x = 66 + 14 * i;
        let y = if i == 1 { 23 } else { 28 };
        for row in y..42 {
            let width = ((row - y) / 2 + 1).min(8);
            lcd.rect(x - width, row, width * 2 + 1, 1, GOLD);
            lcd.rect(x - width, row, 1, 1, CREAM);
        }
        card::sparkle(lcd, x, y);
    }
    lcd.rect(60, 40, 41, 3, card::BRASS);
    lcd.rect(61, 44, 39, 3, GOLD);
    for x in [65, 80, 95] {
        lcd.rect(x - 2, 39, 5, 5, ROSE);
        lcd.rect(x - 1, 38, 3, 7, ROSE);
        lcd.rect(x - 1, 39, 2, 2, CREAM);
    }
    for x in [13, 122] {
        card::paint(lcd, x, 19, None);
    }
    center(lcd, 57, "LAST DIGIT CLOSEST TO 9", CREAM);
    center(
        lcd,
        68,
        if bet == Bet::Tie {
            "TIES REFUND HAND BETS"
        } else {
            "NO FEE   TIES PUSH"
        },
        GOLD,
    );
}

fn hands(lcd: &mut Screen, deal: &Deal) {
    let index = deal.frame / STEP;
    let phase = deal.frame % STEP;
    let mut destination = None;
    for (side, left, color) in [(Bet::Player, 7, INDIGO), (Bet::Banker, 87, ROSE)] {
        lcd.rect(left, 18, 66, 18, NIGHT);
        lcd.rect(left + 1, 19, 45, 16, color);
        label(lcd, left + 6, 24, side.name(), CREAM);
        let shown = deal.visible();
        if shown.iter().any(|(owner, _)| *owner == side) {
            lcd.scaled_text(left + 51, 20, &score(shown, side).to_string(), GOLD, 2)
                .expect("single digit in score window");
        }
        let mut x = left + 2;
        for &(owner, face) in &deal.cards[..index] {
            if owner == side {
                card::paint(lcd, x, 40, Some(face));
                x += 18;
            }
        }
        if let Some(&(owner, face)) = deal.cards.get(index)
            && owner == side
        {
            destination = Some((x, face));
        }
    }
    // The arriving card travels above both hands and their nameplates.
    if let Some((x, face)) = destination {
        if phase < SLIDE {
            let t = SLIDE - phase;
            let u = (68 * t * t + x * (SLIDE * SLIDE - t * t)) / (SLIDE * SLIDE);
            card::paint(lcd, u, 40 - 2 * t, None);
        } else {
            let step = phase - SLIDE;
            card::flip(lcd, x, 40, (step >= CARD_TICKS / 2).then_some(face), step);
        }
    }
}

impl Game {
    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        felt(&mut lcd);
        label(&mut lcd, 4, 4, "BACCARAT", CREAM);
        label(&mut lcd, 59, 4, &format!("BET {}", self.stake), MINT);
        if self.deal.as_ref().is_none_or(Deal::finished) {
            label(&mut lcd, 94, 4, &format!("COINS {coins:04}"), GOLD);
        } else {
            label(&mut lcd, 109, 4, "DEALING", GOLD);
        }
        if let Some(deal) = &self.deal {
            hands(&mut lcd, deal);
        } else {
            crest(&mut lcd, self.bet);
        }
        let winner = self
            .deal
            .as_ref()
            .filter(|d| d.finished())
            .map(Deal::winner);
        for (i, side) in Bet::ALL.into_iter().enumerate() {
            let x = 6 + 50 * i;
            let picked = self.bet == side;
            let edge = if picked { CREAM } else { card::BRASS };
            let fill = if picked {
                GOLD
            } else {
                [INDIGO, ROSE, CLARET][i]
            };
            let ink = if picked { NIGHT } else { CREAM };
            lcd.rect(x, 79, 48, 31, edge);
            lcd.rect(x + 1, 80, 46, 29, NIGHT);
            lcd.rect(x + 2, 81, 44, 27, fill);
            label(
                &mut lcd,
                x + 24 - 3 * side.name().len(),
                85,
                side.name(),
                ink,
            );
            label(
                &mut lcd,
                x + 6,
                98,
                if side == Bet::Tie { "8 TO 1" } else { "1 TO 1" },
                ink,
            );
            if winner == Some(side) {
                card::sparkle(&mut lcd, x + 2, 80);
                card::sparkle(&mut lcd, x + 45, 108);
            }
        }
        let (status, controls) = self.status(coins);
        center(&mut lcd, 118, &status, GOLD);
        center(&mut lcd, 132, controls, MINT);
        lcd.pixels()
    }
}
