//! Brass rails, green baize and a moving shoe on the 160 by 144 LCD.

use super::super::deck::art::{self as card, BRASS, PINE, sparkle};
use super::super::{center, label};
use super::{CARD_TICKS, Card, Game, Motion, Phase, minimum, score};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};

const WOOD: Ink = [104, 43, 48];
const SCARLET: Ink = [225, 54, 73];
const BLUE: Ink = [42, 119, 196];
const HOUSE: usize = 19;
const PLAYER: usize = 74;
const SHOE: usize = 124;

fn felt(lcd: &mut Screen) {
    lcd.rect(0, 0, 160, 144, NIGHT);
    lcd.rect(0, 14, 160, 100, WOOD);
    for y in 14usize..114 {
        let edge = (y - 14).min(113 - y);
        let inset = (10usize.saturating_sub(edge)).pow(2) / 8;
        for x in inset..160 - inset {
            let rim = ((x - inset).min(159 - x - inset)).min(edge);
            let ink = match rim {
                0 => BRASS,
                1 => GOLD,
                2 => WOOD,
                3 => PINE,
                _ => {
                    let radius = x.abs_diff(80).pow(2) + y.abs_diff(64).pow(2) * 2;
                    let nap = (17 * x + 43 * y + x * y) % 7;
                    let light = (40 - radius / 320 + nap) as u8;
                    [11, 49 + light * 2, 58 + light]
                }
            };
            lcd.rect(x, y, 1, 1, ink);
        }
    }
}

fn chips(lcd: &mut Screen, x: usize, y: usize, count: usize, ink: Ink) {
    lcd.rect(x - 9, y + 4, 21, 5, PINE);
    for chip in 0..count {
        let y = y - 4 * chip;
        lcd.rect(x - 10, y, 21, 5, NIGHT);
        lcd.rect(x - 7, y + 4, 15, 3, NIGHT);
        lcd.rect(x - 9, y, 19, 4, ink);
        lcd.rect(x - 6, y + 2, 13, 4, ink);
        for offset in [0, 1, 2] {
            lcd.rect(x - 1, y + 3 + offset, 3, 1, CREAM);
            lcd.rect(x - 8, y + 1 + offset, 2, 1, CREAM);
            lcd.rect(x + 7, y + 1 + offset, 2, 1, CREAM);
        }
    }
    let top = y - 4 * (count - 1);
    for (row, w) in [5, 7, 8, 9, 9, 9, 8, 7, 5].into_iter().enumerate() {
        lcd.rect(x - w, top + row - 4, 2 * w + 1, 1, NIGHT);
        lcd.rect(x - w + 1, top + row - 4, 2 * w - 1, 1, ink);
    }
    lcd.rect(x - 5, top - 1, 11, 3, CREAM);
    lcd.rect(x - 3, top - 2, 7, 5, CREAM);
    lcd.rect(x - 3, top, 7, 1, ink);
    lcd.rect(x - 1, top - 1, 3, 3, ink);
    for dx in [0, 8, 16] {
        lcd.rect(
            x + dx - 9,
            if dx == 8 { top - 4 } else { top - 2 },
            3,
            2,
            CREAM,
        );
    }
}

fn marquee(lcd: &mut Screen) {
    // A pair of sample cards on the embroidered medallion above the rules.
    for y in 18usize..73 {
        for x in 27usize..134 {
            let d = x.abs_diff(80).pow(2) + 4 * y.abs_diff(45).pow(2);
            let ink = match d {
                0..2080 => PINE,
                2080..2280 | 2520..2720 => BRASS,
                2280..2520 => WOOD,
                _ => continue,
            };
            lcd.rect(x, y, 1, 1, ink);
        }
    }
    chips(lcd, 27, 57, 4, BLUE);
    chips(lcd, 40, 60, 2, SCARLET);
    chips(lcd, 133, 57, 4, SCARLET);
    chips(lcd, 120, 60, 2, GOLD);
    card::paint(lcd, 55, 24, Some(Card(0)));
    card::paint(lcd, 79, 31, Some(Card(49)));
    for (x, y) in [(41, 32), (112, 38), (62, 64), (96, 24)] {
        sparkle(lcd, x, y);
    }
    center(lcd, 74, "BEAT THE DEALER UP TO 21", CREAM);
    center(lcd, 85, "DEALER STANDS ON 17", CREAM);
    lcd.rect(11, 95, 138, 13, PINE);
    center(lcd, 98, "BLACKJACK PAYS 3 TO 2", GOLD);
}

// Compress the fan only when a hand grows. Even eleven cards leave room
// for a complete rank and suit down the exposed edge of every card.
fn position(count: usize, index: usize) -> usize {
    let gaps = count - 1;
    let spacing = match count {
        1..=7 => 28.min(48 / gaps.max(1)),
        _ => 8,
    };
    let width = card::WIDTH + spacing * gaps;
    47 + 74usize.saturating_sub(width) / 2 + index * spacing
}

fn hand(
    lcd: &mut Screen,
    cards: &[Card],
    top: usize,
    hidden: bool,
    motion: Option<Motion>,
    frame: usize,
) {
    let player = top == PLAYER;
    let title = if player { "YOU" } else { "DEALER" };
    label(
        lcd,
        26 - 3 * title.len(),
        top + 3,
        title,
        if player { GOLD } else { CREAM },
    );
    if !cards.is_empty() {
        let total = score(cards);
        let color = match total {
            21 => GOLD,
            22.. => [255, 166, 126],
            _ => CREAM,
        };
        let digits = total.to_string();
        lcd.scaled_text(26 - 6 * digits.len(), top + 15, &digits, color, 2)
            .expect("hand total has at most two digits");
    }

    let count = cards.len() + usize::from(hidden);
    let turning = !player && motion == Some(Motion::Flip);
    let flying = matches!(motion, Some(Motion::Player(_)) if player)
        || matches!(motion, Some(Motion::Dealer(_)) if !player);
    for i in 0..count {
        let mut x = position(count, i);
        if flying {
            x = slide(x, position(count + 1, i), frame);
        }
        let face = cards.get(i).copied();
        if i == 1 && turning {
            card::flip(lcd, x, top, face, frame);
        } else {
            card::paint(lcd, x, top, face);
        }
    }
}

fn slide(from: usize, to: usize, frame: usize) -> usize {
    let remaining = (CARD_TICKS - frame).pow(2);
    let full = CARD_TICKS.pow(2);
    (from * remaining + to * (full - remaining)) / full
}

impl Game {
    fn playfield(&self, lcd: &mut Screen) {
        let motion = self.motions.front().copied();
        let table = self.table();
        lcd.rect(4, 56, 152, 14, PINE);
        lcd.rect(4, 56, 152, 1, BRASS);
        lcd.rect(4, 69, 152, 1, BRASS);
        if motion.is_some() {
            // The moving card crosses this band on its way to the player.
            for x in (11..150).step_by(10) {
                lcd.rect(x, 63, 8, 1, BRASS);
            }
            for x in [20, 50, 80, 110, 140] {
                sparkle(lcd, x, 63);
            }
        } else {
            label(lcd, 10, 60, &format!("BET {}", self.stake()), GOLD);
            let low = minimum(table.player);
            let high = score(table.player);
            if self.phase == Phase::Playing && low < high {
                label(lcd, 61, 60, &format!("SOFT {high} OR {low}"), MINT);
            } else {
                label(lcd, 55, 60, "DEALER HOLDS 17+", MINT);
            }
        }

        for dy in (0..=2).rev() {
            card::paint(lcd, SHOE + dy, HOUSE + dy, None);
        }
        chips(lcd, 136, 98, usize::from(self.bet / 2), SCARLET);
        if self.doubled {
            chips(lcd, 143, 101, usize::from(self.bet / 2), BLUE);
        }
        hand(lcd, table.dealer, HOUSE, table.hidden, motion, self.frame);
        hand(lcd, table.player, PLAYER, false, motion, self.frame);
        let destination = match motion {
            Some(Motion::Player(i)) => Some((position(i + 1, i), PLAYER)),
            Some(Motion::Dealer(i)) => Some((position(i + 1, i), HOUSE)),
            _ => None,
        };
        if let Some((x, y)) = destination {
            let lift = self.frame * (CARD_TICKS - self.frame) / 16;
            let x = slide(SHOE, x, self.frame);
            let y = slide(HOUSE, y, self.frame) - lift;
            card::paint(lcd, x, y, None);
        } else if motion.is_none()
            && let Phase::Settled { paid, .. } = self.phase
            && paid > self.stake()
            && table.player.len() <= 7
        {
            sparkle(lcd, 121, 81);
            sparkle(lcd, 146, 77);
        }
    }

    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        felt(&mut lcd);
        sparkle(&mut lcd, 8, 7);
        label(&mut lcd, 17, 4, "BLACKJACK", CREAM);
        // Settlement already happened. Keep the return a surprise until the
        // dealer turns the hole card and the last card lands.
        let balance = if self.motions.is_empty() {
            format!("COINS {coins:04}")
        } else {
            format!("BET {:2}", self.stake())
        };
        label(&mut lcd, 154 - balance.len() * 6, 4, &balance, GOLD);
        if self.phase == Phase::Betting {
            marquee(&mut lcd);
        } else {
            self.playfield(&mut lcd);
        }
        center(&mut lcd, 117, &self.status(coins), GOLD);
        center(&mut lcd, 132, self.controls(coins), MINT);
        lcd.pixels()
    }
}
