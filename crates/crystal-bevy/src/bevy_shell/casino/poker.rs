//! Five-card Jacks or Better. A hand costs one bet and allows one draw.

mod art;
#[cfg(test)]
mod tests;

use crystal_core::input::GameButton;

use super::Wallet;
use super::deck::{self, CARD_TICKS, Card};

#[cfg(test)]
pub(super) use tests::previews;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Hand {
    Royal,
    StraightFlush,
    Four,
    FullHouse,
    Flush,
    Straight,
    Three,
    TwoPair,
    HighPair,
    Nothing,
}

const PRIZES: [Hand; 9] = [
    Hand::Royal,
    Hand::StraightFlush,
    Hand::Four,
    Hand::FullHouse,
    Hand::Flush,
    Hand::Straight,
    Hand::Three,
    Hand::TwoPair,
    Hand::HighPair,
];

impl Hand {
    fn evaluate(cards: [Card; 5]) -> Self {
        let flush = cards.iter().all(|card| card.suit() == cards[0].suit());
        let mut ranks = cards.map(Card::rank);
        ranks.sort_unstable();
        // An ace may bookend either straight, but cannot connect king to two.
        let broadway = ranks == [1, 10, 11, 12, 13];
        if broadway || ranks.windows(2).all(|pair| pair[1] == pair[0] + 1) {
            return match (flush, broadway) {
                (true, true) => Self::Royal,
                (true, false) => Self::StraightFlush,
                (false, _) => Self::Straight,
            };
        }
        if flush {
            return Self::Flush;
        }
        let mut counts = [0u8; 14];
        for rank in ranks {
            counts[usize::from(rank)] += 1;
        }
        let pairs = counts.iter().filter(|&&count| count == 2).count();
        match pairs {
            _ if counts.contains(&4) => Self::Four,
            1 if counts.contains(&3) => Self::FullHouse,
            _ if counts.contains(&3) => Self::Three,
            2 => Self::TwoPair,
            1 if counts[1] == 2 || counts[11..].contains(&2) => Self::HighPair,
            _ => Self::Nothing,
        }
    }

    // The paytable and award use the same gross return, including the wager.
    fn payout(self, bet: u16) -> u16 {
        bet * match self {
            Self::Royal => 250,
            Self::StraightFlush => 50,
            Self::Four => 25,
            Self::FullHouse => 9,
            Self::Flush => 6,
            Self::Straight => 4,
            Self::Three => 3,
            Self::TwoPair => 2,
            Self::HighPair => 1,
            Self::Nothing => 0,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Royal => "ROYAL FLUSH",
            Self::StraightFlush => "STRAIGHT FLUSH",
            Self::Four => "FOUR OF A KIND",
            Self::FullHouse => "FULL HOUSE",
            Self::Flush => "FLUSH",
            Self::Straight => "STRAIGHT",
            Self::Three => "THREE OF A KIND",
            Self::TwoPair => "TWO PAIR",
            Self::HighPair => "JACKS OR BETTER",
            Self::Nothing => "NO PAYING HAND",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Phase {
    Betting,
    Holding,
    Result { paid: u16 },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    phase: Phase,
    bet: u16,
    cursor: usize,
    cards: [Card; 5],
    held: [bool; 5],
    deck: Vec<Card>,
    remaining: usize,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            phase: Phase::Betting,
            bet: 1,
            cursor: 0,
            cards: [Card(9), Card(10), Card(11), Card(12), Card(0)],
            held: [false; 5],
            deck: Vec::new(),
            remaining: 0,
        }
    }

    fn draw(&mut self) {
        for (card, &held) in self.cards.iter_mut().zip(&self.held) {
            if !held {
                *card = self
                    .deck
                    .pop()
                    .expect("a single draw takes at most ten cards");
                self.remaining += CARD_TICKS;
            }
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let before = self.remaining;
        self.remaining = self.remaining.saturating_sub(ticks);
        self.remaining != before
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if self.remaining > 0 {
            if matches!(button, A | B) {
                self.remaining = 0;
            }
            return false;
        }
        let limit = wallet.coins().clamp(1, 5);
        match (self.phase, button) {
            (Phase::Betting | Phase::Result { .. }, B) => return true,
            (Phase::Betting, Up | Right) => self.bet = self.bet % limit + 1,
            (Phase::Betting, Down | Left) => {
                self.bet = if self.bet == 1 { limit } else { self.bet - 1 };
            }
            (Phase::Betting, A) if wallet.bet(self.bet) => {
                self.deck = deck::shuffle(wallet);
                self.draw();
                self.phase = Phase::Holding;
            }
            (Phase::Holding, Left) => self.cursor = (self.cursor + 4) % 5,
            (Phase::Holding, Right) => self.cursor = (self.cursor + 1) % 5,
            (Phase::Holding, A) => self.held[self.cursor] = !self.held[self.cursor],
            (Phase::Holding, B) => {
                self.draw();
                let paid = wallet.pay(Hand::evaluate(self.cards).payout(self.bet));
                self.phase = Phase::Result { paid };
            }
            (Phase::Result { .. }, A) => {
                *self = Self {
                    bet: self.bet.min(limit),
                    ..Self::new()
                };
            }
            _ => {}
        }
        false
    }

    // Only replacements turn. Held faces stay visible throughout the draw.
    fn turn(&self, index: usize) -> Option<usize> {
        if self.remaining == 0 || self.held[index] {
            return None;
        }
        let later = self.held[index + 1..].iter().filter(|&&held| !held).count();
        let ticks = self.remaining.saturating_sub(later * CARD_TICKS);
        (ticks > 0).then_some(CARD_TICKS.saturating_sub(ticks))
    }

    fn visible_card(&self, index: usize) -> Option<Card> {
        self.turn(index)
            .is_none_or(|frame| frame >= CARD_TICKS / 2)
            .then_some(self.cards[index])
    }

    fn prompts(&self, coins: u16) -> (String, String) {
        if self.remaining > 0 {
            let action = if self.phase == Phase::Holding {
                "DEALING"
            } else {
                "DRAWING"
            };
            return (action.into(), "A SKIP".into());
        }
        match self.phase {
            Phase::Betting if coins == 0 => ("NEED 1 COIN".into(), "B GAMES".into()),
            Phase::Betting => (
                format!("UP/DOWN BET {}", self.bet),
                "A DEAL    B GAMES".into(),
            ),
            Phase::Holding => {
                let total = Hand::evaluate(self.cards).payout(self.bet);
                let draw = self.held.iter().filter(|&&hold| !hold).count();
                let action = if self.held[self.cursor] {
                    "DROP"
                } else {
                    "HOLD"
                };
                let commit = if draw == 0 {
                    "KEEP 5".to_owned()
                } else {
                    format!("DRAW {draw}")
                };
                (
                    format!("BET {}   HAND PAYS {total}", self.bet),
                    format!("L/R  A {action}  B {commit}"),
                )
            }
            Phase::Result { paid } => {
                let hand = Hand::evaluate(self.cards);
                let result = if paid == 0 {
                    format!("NO WIN   LOST {}", self.bet)
                } else if paid < hand.payout(self.bet) {
                    format!("CASE FULL   PAID {paid}")
                } else {
                    format!("{}  PAID {paid}", hand.name())
                };
                (result, "A BETS    B GAMES".into())
            }
        }
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        use std::fmt::Write as _;

        let mut text = format!("DRAW POKER  COINS {coins}  BET {}\n", self.bet);
        if self.phase == Phase::Betting {
            text.push_str("Hold any cards, draw once.\n");
            for prize in PRIZES {
                writeln!(text, "{} {}", prize.name(), prize.payout(self.bet))
                    .expect("writing to String");
            }
        } else {
            for i in 0..5 {
                let card = self
                    .visible_card(i)
                    .map_or_else(|| "??".into(), Card::short);
                let cursor = if self.phase == Phase::Holding && self.cursor == i {
                    ">"
                } else {
                    " "
                };
                let hold = if self.held[i] { " HELD" } else { "" };
                writeln!(text, "{cursor}{} {card}{hold}", i + 1).expect("writing to String");
            }
            if self.remaining == 0 {
                writeln!(text, "{}", Hand::evaluate(self.cards).name()).expect("writing to String");
            }
        }
        let (status, controls) = self.prompts(coins);
        format!("{text}{status}\n{controls}")
    }
}
