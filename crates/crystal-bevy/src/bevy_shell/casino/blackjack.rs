//! Single-deck blackjack. Only player decisions change the deck or the wallet.

mod art;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use crystal_core::input::GameButton;

use super::Wallet;
use super::deck::{self, CARD_TICKS, Card};

#[cfg(test)]
pub(super) use tests::previews;

const MINIMUM: u16 = 2;
const MAXIMUM: u16 = 10;

fn minimum(cards: &[Card]) -> u8 {
    cards.iter().map(|c| c.rank().min(10)).sum()
}

fn score(cards: &[Card]) -> u8 {
    let base = minimum(cards);
    if base <= 11 && cards.iter().any(|c| c.rank() == 1) {
        base + 10
    } else {
        base
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Outcome {
    Blackjack,
    DealerBlackjack,
    Win,
    Push,
    Loss,
    Bust,
    DealerBust,
}

impl Outcome {
    fn label(self) -> &'static str {
        match self {
            Self::Blackjack => "BLACKJACK!",
            Self::DealerBlackjack => "DEALER BLACKJACK",
            Self::Win => "YOU WIN!",
            Self::Push => "PUSH",
            Self::Loss => "DEALER WINS",
            Self::Bust => "YOU BUST",
            Self::DealerBust => "DEALER BUST",
        }
    }

    // Gross return. Stakes are even, so the 3-to-2 bonus is always exact.
    fn payout(self, stake: u16) -> u16 {
        match self {
            Self::Blackjack => stake * 5 / 2,
            Self::Win | Self::DealerBust => stake * 2,
            Self::Push => stake,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Phase {
    Betting,
    Playing,
    Settled { outcome: Outcome, paid: u16 },
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Motion {
    Player(usize),
    Dealer(usize),
    Flip,
}

/// A shared cut of the hand for the LCD and text clients. The dealer's
/// second card remains outside the visible slice until the turn.
struct Table<'a> {
    player: &'a [Card],
    dealer: &'a [Card],
    hidden: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    bet: u16,
    doubled: bool,
    deck: Vec<Card>,
    player: Vec<Card>,
    dealer: Vec<Card>,
    phase: Phase,
    motions: VecDeque<Motion>,
    frame: usize,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            bet: MINIMUM,
            doubled: false,
            deck: Vec::new(),
            player: Vec::new(),
            dealer: Vec::new(),
            phase: Phase::Betting,
            motions: VecDeque::new(),
            frame: 0,
        }
    }

    fn stake(&self) -> u16 {
        if self.doubled { 2 * self.bet } else { self.bet }
    }

    fn can_double(&self, coins: u16) -> bool {
        self.phase == Phase::Playing && self.player.len() == 2 && coins >= self.bet
    }

    fn draw_player(&mut self) {
        self.motions.push_back(Motion::Player(self.player.len()));
        self.player
            .push(self.deck.pop().expect("one deck covers a single hand"));
    }

    fn draw_dealer(&mut self) {
        self.motions.push_back(Motion::Dealer(self.dealer.len()));
        self.dealer
            .push(self.deck.pop().expect("one deck covers a single hand"));
    }

    fn deal(&mut self, wallet: &mut Wallet<'_>) {
        for _ in 0..2 {
            self.draw_player();
            self.draw_dealer();
        }
        self.phase = Phase::Playing;
        if score(&self.player) == 21 || score(&self.dealer) == 21 {
            self.settle(wallet);
        }
    }

    fn settle(&mut self, wallet: &mut Wallet<'_>) {
        self.motions.push_back(Motion::Flip);
        let player = score(&self.player);
        let natural = player == 21 && self.player.len() == 2;
        let outcome = if player > 21 {
            Outcome::Bust
        } else if score(&self.dealer) == 21 {
            if natural {
                Outcome::Push
            } else {
                Outcome::DealerBlackjack
            }
        } else if natural {
            Outcome::Blackjack
        } else {
            // The house stands on all 17s, including an ace counted as 11.
            while score(&self.dealer) < 17 {
                self.draw_dealer();
            }
            match score(&self.dealer) {
                22.. => Outcome::DealerBust,
                n if player > n => Outcome::Win,
                n if player == n => Outcome::Push,
                _ => Outcome::Loss,
            }
        };
        let paid = wallet.pay(outcome.payout(self.stake()));
        self.phase = Phase::Settled { outcome, paid };
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        if self.motions.is_empty() {
            return false;
        }
        let elapsed = self.frame.saturating_add(ticks);
        self.motions
            .drain(..(elapsed / CARD_TICKS).min(self.motions.len()));
        self.frame = if self.motions.is_empty() {
            0
        } else {
            elapsed % CARD_TICKS
        };
        true
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if !self.motions.is_empty() {
            if matches!(button, A | B) {
                self.tick(usize::MAX);
            }
            return false;
        }
        let max_bet = (wallet.coins() / 2 * 2).clamp(MINIMUM, MAXIMUM);
        match (self.phase, button) {
            (Phase::Betting | Phase::Settled { .. }, B) => return true,
            (Phase::Betting, Right | Up) => {
                self.bet = if self.bet >= max_bet {
                    MINIMUM
                } else {
                    self.bet + 2
                };
            }
            (Phase::Betting, Left | Down) => {
                self.bet = if self.bet <= MINIMUM {
                    max_bet
                } else {
                    self.bet - 2
                };
            }
            (Phase::Betting, A) if wallet.bet(self.bet) => {
                self.deck = deck::shuffle(wallet);
                self.deal(wallet);
            }
            (Phase::Playing, B) => self.settle(wallet),
            (Phase::Playing, A) => {
                self.draw_player();
                if score(&self.player) >= 21 {
                    self.settle(wallet);
                }
            }
            (Phase::Playing, Up) if self.can_double(wallet.coins()) && wallet.bet(self.bet) => {
                self.doubled = true;
                self.draw_player();
                self.settle(wallet);
            }
            (Phase::Settled { .. }, A) => {
                self.bet = self.bet.min(max_bet);
                self.doubled = false;
                self.player.clear();
                self.dealer.clear();
                self.phase = Phase::Betting;
            }
            _ => {}
        }
        false
    }

    fn table(&self) -> Table<'_> {
        let (player, dealer, hidden) = match self.motions.front().copied() {
            Some(Motion::Player(n)) => (n, usize::from(n > 0), n >= 2),
            Some(Motion::Dealer(n)) if n < 2 => (n + 1, n, false),
            Some(Motion::Dealer(n)) => (self.player.len(), n, false),
            Some(Motion::Flip) if self.frame < CARD_TICKS / 2 => (self.player.len(), 1, true),
            Some(Motion::Flip) => (self.player.len(), 2, false),
            None if self.phase == Phase::Playing => (self.player.len(), 1, true),
            None => (self.player.len(), self.dealer.len(), false),
        };
        Table {
            player: &self.player[..player],
            dealer: &self.dealer[..dealer],
            hidden,
        }
    }

    fn status(&self, coins: u16) -> String {
        if let Some(motion) = self.motions.front() {
            return match motion {
                Motion::Flip => "DEALER REVEALS".into(),
                Motion::Dealer(n) if *n >= 2 => "DEALER DRAWS".into(),
                _ => "DEALING".into(),
            };
        }
        match self.phase {
            Phase::Betting if coins < MINIMUM => "NEED 2 COINS".into(),
            Phase::Betting if coins < 4 => "BET 2".into(),
            Phase::Betting => format!("<  BET {}  >", self.bet),
            Phase::Playing if self.can_double(coins) => format!("UP DOUBLE +{}", self.bet),
            Phase::Playing => "OVER 21 BUSTS".into(),
            Phase::Settled {
                outcome: Outcome::Push,
                paid,
            } => {
                format!("PUSH  {paid} RETURNED")
            }
            Phase::Settled { outcome, paid } => {
                let label = outcome.label();
                if paid < outcome.payout(self.stake()) {
                    format!("{label}  PAID {paid} MAX")
                } else if paid > 0 {
                    format!("{label}  PAID {paid}")
                } else {
                    label.into()
                }
            }
        }
    }

    fn controls(&self, coins: u16) -> &'static str {
        if !self.motions.is_empty() {
            return "A SKIP";
        }
        match self.phase {
            Phase::Betting if coins < MINIMUM => "B GAMES",
            Phase::Betting => "A DEAL    B GAMES",
            Phase::Playing => "A HIT    B STAND",
            Phase::Settled { .. } => "A BETS    B GAMES",
        }
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        fn hand(cards: &[Card]) -> String {
            if cards.is_empty() {
                return "...".into();
            }
            let mut names = Vec::new();
            for card in cards {
                names.push(card.short());
            }
            let low = minimum(cards);
            let high = score(cards);
            if low < high {
                format!("{} ({high} or {low})", names.join(" "))
            } else {
                format!("{} ({high})", names.join(" "))
            }
        }

        let info = if self.phase == Phase::Betting {
            let mut rules =
                "Beat the dealer up to 21.\nDealer stands on all 17s.\nBlackjack pays 3 to 2."
                    .to_owned();
            if coins >= 4 {
                rules.push_str("\nLeft/Right changes bet.");
            }
            rules
        } else {
            let table = self.table();
            let dealer = hand(table.dealer);
            let hidden = if table.hidden { " + hidden" } else { "" };
            let player = hand(table.player);
            format!("Dealer {dealer}{hidden}\nYou {player}")
        };
        format!(
            "BLACKJACK  Coins {coins}  Bet {}\n{info}\n{}\n{}",
            self.stake(),
            self.status(coins),
            self.controls(coins)
        )
    }
}
