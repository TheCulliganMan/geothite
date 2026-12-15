//! Short single-zero wheel. Six pockets per color, one green zero.
//! A color returns 2× the stake, an exact number 12×, including the wager.

#[cfg(test)]
mod tests;
mod wheel;

use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::super::northstar_lcd::{CREAM, GOLD, MINT, NIGHT, Screen};
use super::{Wallet, center, label};

const SPIN: usize = 116;
const POCKETS: [u8; 13] = [0, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5, 12];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Bet {
    Red,
    Black,
    Low,
    High,
    Number(u8),
}

impl Bet {
    fn step(self, right: bool) -> Self {
        const GROUPS: [Bet; 4] = [Bet::Red, Bet::Black, Bet::Low, Bet::High];
        let index = match self {
            Self::Number(n) => GROUPS.len() + usize::from(n),
            group => GROUPS.iter().position(|&g| g == group).expect("group bet"),
        };
        let count = GROUPS.len() + POCKETS.len();
        let next = (index + if right { 1 } else { count - 1 }) % count;
        match GROUPS.get(next) {
            Some(group) => *group,
            None => Self::Number((next - GROUPS.len()) as u8),
        }
    }

    fn name(self) -> String {
        match self {
            Self::Red => "RED".into(),
            Self::Black => "BLACK".into(),
            Self::Low => "1-6".into(),
            Self::High => "7-12".into(),
            Self::Number(n) => format!("NO. {n}"),
        }
    }

    fn covers(self, number: u8) -> bool {
        match self {
            Self::Red => number % 2 == 1,
            Self::Black => number != 0 && number.is_multiple_of(2),
            Self::Low => (1..=6).contains(&number),
            Self::High => (7..=12).contains(&number),
            Self::Number(n) => n == number,
        }
    }

    fn multiplier(self) -> u16 {
        if matches!(self, Self::Number(_)) {
            12
        } else {
            2
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    bet: Bet,
    stake: u16,
    spin: Option<Spin>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Spin {
    pocket: usize,
    frame: usize,
    paid: u16,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            bet: Bet::Red,
            stake: 1,
            spin: None,
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let Some(spin) = &mut self.spin else {
            return false;
        };
        let previous = spin.frame;
        spin.frame = spin.frame.saturating_add(ticks).min(SPIN);
        previous != spin.frame
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if let Some(spin) = &mut self.spin {
            match button {
                A | B if spin.frame < SPIN => spin.frame = SPIN,
                B => return true,
                A => {
                    self.spin = None;
                    self.stake = self.stake.min(wallet.coins().max(1));
                }
                _ => {}
            }
            return false;
        }
        match button {
            B => return true,
            Left | Right => self.bet = self.bet.step(button == Right),
            Up => self.stake = (self.stake + 1).min(wallet.coins().clamp(1, 5)),
            Down => self.stake = (self.stake - 1).max(1),
            A if wallet.bet(self.stake) => {
                let pocket = wallet.draw(POCKETS.len());
                let paid = if self.bet.covers(POCKETS[pocket]) {
                    wallet.pay(self.stake * self.bet.multiplier())
                } else {
                    0
                };
                self.spin = Some(Spin {
                    pocket,
                    frame: 0,
                    paid,
                });
            }
            _ => {}
        }
        false
    }

    fn status(&self, coins: u16) -> (String, String, &'static str) {
        let Some(spin) = &self.spin else {
            if coins == 0 {
                return ("NO COINS".into(), "VISIT THE COUNTER".into(), "B GAMES");
            }
            return (
                format!(
                    "< {} > BET {} PAYS {}",
                    self.bet.name(),
                    self.stake,
                    (self.stake * self.bet.multiplier())
                        .min(GAME_CORNER_MAX_COINS - coins + self.stake)
                ),
                "L/R PICK   UP/DOWN BET".into(),
                "A SPIN      B GAMES",
            );
        };
        if spin.frame < SPIN {
            return (
                format!("{}   BET {}", self.bet.name(), self.stake),
                "BALL IN PLAY".into(),
                "A SKIP",
            );
        }
        let n = POCKETS[spin.pocket];
        let color = if n == 0 {
            "GREEN"
        } else if Bet::Red.covers(n) {
            "RED"
        } else {
            "BLACK"
        };
        let result = if spin.paid == 0 {
            "NO MATCH".into()
        } else if spin.paid < self.stake * self.bet.multiplier() {
            format!("PAID {} MAX", spin.paid)
        } else {
            format!("PAID {}", spin.paid)
        };
        (
            format!("{color} {n}   {result}"),
            format!("BET {} ON {}", self.stake, self.bet.name()),
            "A BETS      B GAMES",
        )
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        let (info, how, action) = self.status(coins);
        let covered = (0..=12)
            .filter(|&n| self.bet.covers(n))
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            "ROULETTE  Coins {coins}\nBet {} on {}.\nCover {covered}\nGreen 0 only pays on 0.\n{info}\n{how}\n{action}",
            self.stake,
            self.bet.name()
        )
    }

    pub(super) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        lcd.rect(0, 0, 160, 144, NIGHT);
        lcd.rect(7, 3, 1, 9, CREAM);
        lcd.rect(4, 7, 7, 1, CREAM);
        lcd.rect(6, 6, 3, 3, GOLD);
        label(&mut lcd, 16, 4, "ROULETTE", CREAM);
        if self.spin.as_ref().is_some_and(|spin| spin.frame < SPIN) {
            label(&mut lcd, 111, 4, &format!("BET {:02}", self.stake), GOLD);
        } else {
            label(&mut lcd, 94, 4, &format!("COINS {coins:04}"), GOLD);
        }
        wheel::paint(&mut lcd, self);
        let (info, how, action) = self.status(coins);
        center(&mut lcd, 107, &info, GOLD);
        center(&mut lcd, 119, &how, CREAM);
        center(&mut lcd, 132, action, MINT);
        lcd.pixels()
    }
}
