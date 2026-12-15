//! High Low. Each revealed card becomes the next reference in a short run.

mod art;
#[cfg(test)]
mod tests;

use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::Wallet;
use super::deck::{self, Card};
#[cfg(test)]
pub(super) use tests::previews;

const FLIP: usize = 26;
const LIMIT: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Call {
    Higher,
    Lower,
}

impl Call {
    fn name(self) -> &'static str {
        match self {
            Self::Higher => "HIGHER",
            Self::Lower => "LOWER",
        }
    }

    fn wins(self, base: Card, next: Card) -> bool {
        match self {
            Self::Higher => next.rank() > base.rank(),
            Self::Lower => next.rank() < base.rank(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct ResultCard {
    card: Card,
    paid: u16,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Hand {
    base: Card,
    call: Call,
    stake: u16,
    number: u8,
    result: Option<ResultCard>,
}

impl Hand {
    fn new(base: Card, stake: u16, number: u8) -> Self {
        let call = if base.rank() <= 7 {
            Call::Higher
        } else {
            Call::Lower
        };
        Self {
            base,
            call,
            stake,
            number,
            result: None,
        }
    }

    fn can_continue(&self, result: ResultCard, coins: u16) -> bool {
        self.number < LIMIT
            && result.paid > 0
            && (2..=12).contains(&result.card.rank())
            && coins < GAME_CORNER_MAX_COINS
    }

    // With ties refunded, a fair gross return is stake × non-ties / hits.
    // Pay the remainder as the corresponding chance of one extra coin so
    // even a one-coin favorite can win something without a rounding edge.
    fn odds(&self, deck: &[Card]) -> Odds {
        let hits = deck
            .iter()
            .filter(|&&card| self.call.wins(self.base, card))
            .count() as u32;
        let ties = deck
            .iter()
            .filter(|card| card.rank() == self.base.rank())
            .count() as u32;
        let numerator = u32::from(self.stake) * (deck.len() as u32 - ties);
        // Only ranks 2..Q are playable and fewer than four cards have been
        // exposed. At least one ace and one king are always still in play.
        Odds {
            hits,
            ties,
            whole: numerator / hits,
            remainder: numerator % hits,
        }
    }
}

struct Odds {
    hits: u32,
    ties: u32,
    whole: u32,
    remainder: u32,
}

impl Odds {
    fn range(&self, room: u16) -> String {
        let low = self.whole.min(u32::from(room));
        if self.remainder != 0 && low < u32::from(room) {
            format!("{low}-{}", low + 1)
        } else {
            low.to_string()
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    bet: u16,
    hand: Option<Hand>,
    deck: Vec<Card>,
    frame: usize,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            bet: 1,
            hand: None,
            deck: Vec::new(),
            frame: FLIP,
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let old = self.frame;
        self.frame = old.saturating_add(ticks).min(FLIP);
        self.frame != old
    }

    fn deal(&mut self, wallet: &mut Wallet<'_>) {
        // Choose uniformly among all non-extreme starters. Removing that card
        // from a uniform shuffle leaves the other 51 in random order.
        self.deck = deck::shuffle(wallet);
        let index = self
            .deck
            .iter()
            .enumerate()
            .filter(|(_, card)| (2..=12).contains(&card.rank()))
            .nth(wallet.draw(44))
            .expect("four suits with eleven playable ranks")
            .0;
        self.hand = Some(Hand::new(self.deck.swap_remove(index), self.bet, 1));
    }

    fn reveal(&mut self, wallet: &mut Wallet<'_>) {
        let hand = self.hand.as_mut().expect("a revealed hand has a starter");
        if !wallet.bet(hand.stake) {
            return;
        }
        let odds = hand.odds(&self.deck);
        let card = self.deck.pop().expect("three calls use at most four cards");
        let amount = if card.rank() == hand.base.rank() {
            hand.stake
        } else if hand.call.wins(hand.base, card) {
            let extra =
                odds.remainder != 0 && wallet.draw(odds.hits as usize) < odds.remainder as usize;
            (odds.whole + u32::from(extra)).min(u32::from(GAME_CORNER_MAX_COINS)) as u16
        } else {
            0
        };
        hand.result = Some(ResultCard {
            card,
            paid: wallet.pay(amount),
        });
        self.frame = 0;
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if self.frame < FLIP {
            if matches!(button, A | B) {
                self.frame = FLIP;
            }
            return false;
        }
        let coins = wallet.coins();
        let limit = coins.clamp(1, 5);
        if let Some(hand) = &mut self.hand {
            if button == B {
                self.hand = None;
                self.bet = self.bet.min(limit);
            } else if let Some(result) = hand.result {
                if button == A {
                    self.hand = hand
                        .can_continue(result, coins)
                        .then(|| Hand::new(result.card, result.paid, hand.number + 1));
                    self.bet = self.bet.min(limit);
                }
            } else {
                match button {
                    Up | Right => hand.call = Call::Higher,
                    Down | Left => hand.call = Call::Lower,
                    A => self.reveal(wallet),
                    _ => {}
                }
            }
        } else {
            match button {
                B => return true,
                Up | Right => self.bet = (self.bet + 1).min(limit),
                Down | Left => self.bet = (self.bet - 1).max(1),
                A if coins >= self.bet => self.deal(wallet),
                _ => {}
            }
        }
        false
    }

    fn captions(&self, coins: u16) -> (String, String, &'static str) {
        let Some(hand) = &self.hand else {
            return if coins == 0 {
                ("NO COINS".into(), "VISIT THE COUNTER".into(), "B GAMES")
            } else {
                (
                    "ACE LOW K HIGH TIES RETURN".into(),
                    format!("UP/DOWN BET {}", self.bet),
                    "A DEAL    B GAMES",
                )
            };
        };
        let count = format!("CALL {}/{LIMIT}   BET {}", hand.number, hand.stake);
        let call = hand.call.name();
        if self.frame < FLIP {
            return (count, format!("CALLED {call}"), "A SKIP");
        }
        if let Some(result) = hand.result {
            let status = if result.paid == 0 {
                format!("{call} MISSED   LOST {}", hand.stake)
            } else if result.card.rank() == hand.base.rank() {
                format!("TIE   RETURNED {}", result.paid)
            } else {
                format!("{call}!   PAID {}", result.paid)
            };
            return if hand.can_continue(result, coins) {
                (
                    status,
                    format!("NEXT STAKE {}", result.paid),
                    "A NEXT CALL    B BANK",
                )
            } else {
                (status, count, "A/B BACK TO BETS")
            };
        }
        let odds = hand.odds(&self.deck);
        let room = GAME_CORNER_MAX_COINS - coins + hand.stake;
        let pay = odds.range(room);
        let info = format!("{call} {}/{} PAY {pay}", odds.hits, self.deck.len());
        let stake = if odds.remainder > 0 && odds.whole < u32::from(room) {
            format!(
                "BET {}  +1 ODDS {}/{}",
                hand.stake, odds.remainder, odds.hits
            )
        } else {
            count
        };
        (stake, info, "UP/DOWN   A FLIP   B BACK")
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        let (first, second, controls) = self.captions(coins);
        let mut text = format!("HIGH LOW   COINS {coins}\n");
        if let Some(hand) = &self.hand {
            let next = match hand.result {
                Some(result) if self.frame == FLIP => result.card.short(),
                _ => "hidden".to_owned(),
            };
            text.push_str(&format!("{} then {next}\n", hand.base.short()));
            if hand.result.is_none() {
                let odds = hand.odds(&self.deck);
                text.push_str(&format!("{} ties return the bet.\n", odds.ties));
                if odds.remainder > 0
                    && odds.whole < u32::from(GAME_CORNER_MAX_COINS - coins + hand.stake)
                {
                    text.push_str(&format!(
                        "Extra coin on a hit {}/{}.\n",
                        odds.remainder, odds.hits
                    ));
                }
            }
        }
        format!("{text}{first}\n{second}\n{controls}")
    }
}
