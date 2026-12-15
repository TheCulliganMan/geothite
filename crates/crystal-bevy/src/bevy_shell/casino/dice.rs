//! Lucky Dice. Each roll settles at the button press. The tray animation can
//! be skipped without drawing again, changing the stake or crediting twice.

#[cfg(test)]
mod tests;
mod tray;

use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::Wallet;
#[cfg(test)]
pub(super) use tests::previews;

const THROW: usize = 54;
const LIMIT: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Pick {
    Under,
    Seven,
    Over,
}

impl Pick {
    const ALL: [Self; 3] = [Self::Under, Self::Seven, Self::Over];

    fn name(self) -> &'static str {
        match self {
            Self::Under => "UNDER 7",
            Self::Seven => "SEVEN",
            Self::Over => "OVER 7",
        }
    }

    fn multiplier(self) -> u16 {
        if self == Self::Seven { 6 } else { 2 }
    }

    fn for_sum(sum: u8) -> Self {
        match sum {
            2..=6 => Self::Under,
            7 => Self::Seven,
            8..=12 => Self::Over,
            _ => unreachable!("two six-sided dice"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Roll {
    faces: [u8; 2],
    number: u8,
    stake: u16,
    paid: u16,
}

impl Roll {
    fn sum(self) -> u8 {
        self.faces[0] + self.faces[1]
    }

    fn can_parlay(self, coins: u16) -> bool {
        self.paid > 0 && self.number < LIMIT && coins < GAME_CORNER_MAX_COINS
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    pick: Pick,
    bet: u16,
    last: Option<Roll>,
    frame: usize,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            pick: Pick::Under,
            bet: 1,
            last: None,
            frame: THROW,
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let previous = self.frame;
        self.frame = self.frame.saturating_add(ticks).min(THROW);
        previous != self.frame
    }

    fn throw(&mut self, wallet: &mut Wallet<'_>) {
        let (stake, number) = match self.last {
            Some(roll) => (roll.paid, roll.number + 1),
            None => (self.bet, 1),
        };
        if !wallet.bet(stake) {
            return;
        }
        let faces = [1 + wallet.draw(6) as u8, 1 + wallet.draw(6) as u8];
        let mut roll = Roll {
            faces,
            stake,
            number,
            paid: 0,
        };
        if Pick::for_sum(roll.sum()) == self.pick {
            // The largest possible return is five coins times six cubed.
            roll.paid = wallet.pay(stake * self.pick.multiplier());
        }
        self.last = Some(roll);
        self.frame = 0;
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if self.frame < THROW {
            if matches!(button, A | B) {
                self.frame = THROW;
            }
            return false;
        }
        let coins = wallet.coins();
        let limit = coins.clamp(1, 5);
        if let Some(roll) = self.last {
            // B banks a live streak. Nothing is owed at the end of a hand.
            match (roll.can_parlay(coins), button) {
                (false, B) => return true,
                (true, B) | (false, A) if coins > 0 => {
                    self.last = None;
                    self.bet = self.bet.min(limit);
                    return false;
                }
                (false, _) => return false,
                (true, _) => {}
            }
        }
        match button {
            B => return true,
            Left | Right => {
                let offset = if button == Right { 1 } else { 2 };
                self.pick = Pick::ALL[(self.pick as usize + offset) % Pick::ALL.len()];
            }
            Up if self.last.is_none() => self.bet = self.bet % limit + 1,
            Down if self.last.is_none() => {
                self.bet = if self.bet == 1 { limit } else { self.bet - 1 }
            }
            A => self.throw(wallet),
            _ => {}
        }
        false
    }

    fn prompts(&self, coins: u16) -> (String, String) {
        let Some(roll) = self.last else {
            return if coins == 0 {
                ("NEED 1 COIN".into(), "B GAMES".into())
            } else {
                (
                    format!("L/R PICK   UP/DOWN BET {}", self.bet),
                    "A ROLL       B GAMES".into(),
                )
            };
        };
        let count = format!("ROLL {}/{LIMIT}", roll.number);
        if self.frame < THROW {
            return (format!("{count}   {}", self.pick.name()), "A SKIP".into());
        }
        if roll.can_parlay(coins) {
            return (
                format!("{count}   PAID {}", roll.paid),
                format!("L/R PICK A RISK {} B BANK", roll.paid),
            );
        }
        let status = if roll.paid == 0 {
            format!("{count}   LOST {}", roll.stake)
        } else if coins == GAME_CORNER_MAX_COINS {
            format!("CASE FULL   PAID {}", roll.paid)
        } else {
            format!("{LIMIT} WINS!   PAID {}", roll.paid)
        };
        let actions = if coins == 0 {
            "B GAMES"
        } else {
            "A BETS    B GAMES"
        };
        (status, actions.into())
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        let (status, controls) = self.prompts(coins);
        let pick = self.pick.name();
        let info = match self.last {
            None => format!(
                "Under 7 or over 7 pays {}×.\nSeven pays {}×.\nPick {pick}.",
                Pick::Under.multiplier(),
                Pick::Seven.multiplier()
            ),
            Some(roll) if self.frame < THROW => format!("Stake {}.", roll.stake),
            Some(roll) => {
                let [left, right] = roll.faces;
                let sum = roll.sum();
                if roll.can_parlay(coins) {
                    format!("{left} + {right} = {sum}\nNext pick {pick}.")
                } else {
                    format!("{left} + {right} = {sum}\nBet {} on {pick}.", roll.stake)
                }
            }
        };
        format!("LUCKY DICE  COINS {coins}\n{info}\n{status}\n{controls}")
    }
}
