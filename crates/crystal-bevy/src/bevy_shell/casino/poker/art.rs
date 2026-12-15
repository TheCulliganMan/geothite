//! A brass and cherry video-poker cabinet with five independent hold keys.

use super::super::deck::art as card;
use super::super::{center, label};
use super::{Game, Hand, PRIZES, Phase};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};

const CHERRY: Ink = [184, 38, 72];
const WINE: Ink = [94, 23, 54];
const VELVET: Ink = [54, 32, 70];
const COPPER: Ink = [192, 105, 60];
const NEON: Ink = [255, 246, 134];

fn plate(lcd: &mut Screen) {
    lcd.rect(0, 0, 160, 144, NIGHT);
    lcd.rect(0, 13, 160, 102, WINE);
    lcd.rect(0, 14, 160, 98, CHERRY);
    lcd.rect(3, 15, 154, 98, VELVET);
    for row in 0usize..5 {
        for col in 0..2 {
            let x = 5 + 76 * col;
            let ink = if (row + col).is_multiple_of(2) {
                NIGHT
            } else {
                [44, 57, 88]
            };
            lcd.rect(x, 16 + row * 9, 74, 9, ink);
        }
    }
    for y in [13, 62, 114] {
        lcd.rect(0, y, 160, 1, COPPER);
        lcd.rect(4, y, 152, 1, GOLD);
    }
    for x in [0, 157] {
        for y in (17..111).step_by(7) {
            lcd.rect(x, y, 3, 3, WINE);
            lcd.rect(x + 1, y, 1, 2, NEON);
            lcd.rect(x + 1, y + 2, 1, 1, GOLD);
        }
    }
}

impl Game {
    fn board(&self, lcd: &mut Screen) {
        let current = if self.phase == Phase::Betting || self.remaining > 0 {
            Hand::Nothing
        } else {
            Hand::evaluate(self.cards)
        };
        for (i, prize) in PRIZES.into_iter().enumerate() {
            let title = match prize {
                Hand::Royal => "ROYAL",
                Hand::StraightFlush => "ST FLUSH",
                Hand::Four => "4 KIND",
                Hand::Three => "3 KIND",
                Hand::HighPair => "JACKS+",
                _ => prize.name(),
            };
            let x = 6 + i / 5 * 76;
            let y = 17 + i % 5 * 9;
            let (name, amount) = if current == prize {
                lcd.rect(x - 1, y - 1, 74, 9, NEON);
                (NIGHT, WINE)
            } else {
                (CREAM, GOLD)
            };
            // A narrower word space keeps the two-digit award legible.
            if prize == Hand::FullHouse {
                label(lcd, x, y, "FULL", name);
                label(lcd, x + 26, y, "HOUSE", name);
            } else {
                label(lcd, x, y, title, name);
            }
            let value = prize.payout(self.bet).to_string();
            label(lcd, x + 72 - 6 * value.len(), y, &value, amount);
        }
        lcd.rect(81, 52, 74, 9, WINE);
        label(lcd, 83, 53, "BET", GOLD);
        for chip in 0..5 {
            let x = 107 + chip * 10;
            let ink = if chip < usize::from(self.bet) {
                GOLD
            } else {
                VELVET
            };
            lcd.rect(x, 54, 7, 5, ink);
            lcd.rect(x + 1, 53, 5, 7, ink);
            lcd.rect(x + 2, 55, 3, 3, COPPER);
            if chip < usize::from(self.bet) {
                lcd.rect(x + 2, 53, 2, 2, CREAM);
            }
        }
    }

    fn cards(&self, lcd: &mut Screen) {
        let choosing = self.phase == Phase::Holding && self.remaining == 0;
        for i in 0..5 {
            let x = 7 + 30 * i;
            let selected = choosing && i == self.cursor;
            let y = if selected { 65 } else { 69 };
            let held = self.held[i];
            if selected || held {
                let edge = if selected { NEON } else { MINT };
                lcd.rect(x - 2, y - 2, 29, 37, edge);
            }
            let face = self.visible_card(i);
            match self.turn(i) {
                Some(n) if n > 0 => card::flip(lcd, x, y, face, n),
                _ => card::paint(lcd, x, y, face),
            }
            if choosing {
                let (paper, ink) = match (selected, held) {
                    (true, _) => (NEON, NIGHT),
                    (_, true) => (MINT, NIGHT),
                    _ => (WINE, CREAM),
                };
                lcd.rect(x - 1, 104, 27, 9, paper);
                if selected {
                    for k in 0..4 {
                        lcd.rect(x + 12 - k, 100 + k, 2 * k + 1, 1, NEON);
                    }
                }
                label(lcd, x + 1, 105, if held { "HELD" } else { "DRAW" }, ink);
            }
        }
        if self.phase == Phase::Betting {
            lcd.rect(25, 102, 110, 11, CHERRY);
            center(lcd, 104, "JACKS OR BETTER", NEON);
            for x in [17, 142] {
                card::sparkle(lcd, x, 108);
            }
        } else if !choosing {
            let banner = match self.phase {
                Phase::Holding => "HOLD TO KEEP",
                _ if self.remaining > 0 => "ONE DRAW",
                _ => "FINAL HAND",
            };
            center(lcd, 105, banner, CREAM);
        }
    }

    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        plate(&mut lcd);
        card::sparkle(&mut lcd, 8, 6);
        label(&mut lcd, 17, 3, "DRAW POKER", CREAM);
        if self.remaining > 0 {
            label(&mut lcd, 124, 3, &format!("BET {}", self.bet), GOLD);
        } else {
            label(&mut lcd, 94, 3, &format!("COINS {coins:04}"), GOLD);
        }
        self.board(&mut lcd);
        self.cards(&mut lcd);
        let (status, actions) = self.prompts(coins);
        center(&mut lcd, 118, &status, GOLD);
        center(&mut lcd, 132, &actions, MINT);
        lcd.pixels()
    }
}
