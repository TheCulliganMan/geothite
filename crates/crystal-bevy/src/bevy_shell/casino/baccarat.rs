//! Single-deck baccarat with even-money side bets and no commission.

mod art;
#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use crystal_core::input::GameButton;

use super::Wallet;
use super::deck::{self, Card};

#[cfg(test)]
pub(super) use tests::previews;

const SLIDE: usize = 10;
const STEP: usize = SLIDE + deck::CARD_TICKS;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Bet {
    Player,
    Banker,
    Tie,
}

impl Bet {
    const ALL: [Self; 3] = [Self::Player, Self::Banker, Self::Tie];

    fn name(self) -> &'static str {
        match self {
            Self::Player => "PLAYER",
            Self::Banker => "BANKER",
            Self::Tie => "TIE",
        }
    }

    // Gross credit includes the wager. A tie pushes either hand bet.
    fn credit(self, winner: Self, stake: u16) -> u16 {
        if self == winner {
            stake * if self == Self::Tie { 9 } else { 2 }
        } else if winner == Self::Tie {
            stake
        } else {
            0
        }
    }
}

fn points(card: Card) -> u8 {
    card.rank().min(10) % 10
}

fn score(cards: &[(Bet, Card)], side: Bet) -> u8 {
    cards
        .iter()
        .filter(|(owner, _)| *owner == side)
        .map(|(_, card)| points(*card))
        .sum::<u8>()
        % 10
}

fn banker_draws(total: u8, player_third: Option<u8>) -> bool {
    // A standing Player and a third card worth zero have different effects.
    let Some(third) = player_third else {
        return total <= 5;
    };
    match total {
        0..=2 => true,
        3 => third != 8,
        4 => (2..=7).contains(&third),
        5 => (4..=7).contains(&third),
        6 => matches!(third, 6 | 7),
        _ => false,
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Deal {
    cards: Vec<(Bet, Card)>,
    frame: usize,
    paid: u16,
}

impl Deal {
    fn draw(mut deck: Vec<Card>) -> Self {
        let mut take = || deck.pop().expect("a full deck covers at most six cards");
        let mut cards = Vec::with_capacity(6);
        for _ in 0..2 {
            cards.push((Bet::Player, take()));
            cards.push((Bet::Banker, take()));
        }
        let player = score(&cards, Bet::Player);
        let banker = score(&cards, Bet::Banker);
        if player < 8 && banker < 8 {
            let third = (player <= 5).then(&mut take);
            if let Some(card) = third {
                cards.push((Bet::Player, card));
            }
            if banker_draws(banker, third.map(points)) {
                cards.push((Bet::Banker, take()));
            }
        }
        Self {
            cards,
            frame: 0,
            paid: 0,
        }
    }

    fn winner(&self) -> Bet {
        match score(&self.cards, Bet::Player).cmp(&score(&self.cards, Bet::Banker)) {
            Ordering::Greater => Bet::Player,
            Ordering::Less => Bet::Banker,
            Ordering::Equal => Bet::Tie,
        }
    }

    fn finished(&self) -> bool {
        self.frame == self.cards.len() * STEP
    }

    fn visible(&self) -> &[(Bet, Card)] {
        &self.cards[..(self.frame + deck::CARD_TICKS / 2) / STEP]
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    bet: Bet,
    stake: u16,
    deal: Option<Deal>,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            bet: Bet::Player,
            stake: 1,
            deal: None,
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let Some(deal) = &mut self.deal else {
            return false;
        };
        let before = deal.frame;
        deal.frame = before.saturating_add(ticks).min(STEP * deal.cards.len());
        before != deal.frame
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if let Some(deal) = &self.deal {
            if !deal.finished() {
                if matches!(button, A | B) {
                    self.tick(usize::MAX);
                }
            } else if button == B {
                return true;
            } else if button == A {
                self.deal = None;
                self.stake = self.stake.min(wallet.coins().max(1));
            }
            return false;
        }
        match button {
            B => return true,
            Left | Right => {
                let step = if button == Left { 2 } else { 1 };
                self.bet = Bet::ALL[(self.bet as usize + step) % Bet::ALL.len()];
            }
            Up => self.stake = (self.stake + 1).min(wallet.coins().clamp(1, 5)),
            Down => self.stake = (self.stake - 1).max(1),
            A if wallet.bet(self.stake) => {
                let mut deal = Deal::draw(deck::shuffle(wallet));
                deal.paid = wallet.pay(self.bet.credit(deal.winner(), self.stake));
                self.deal = Some(deal);
            }
            _ => {}
        }
        false
    }

    fn status(&self, coins: u16) -> (String, &'static str) {
        let Some(deal) = &self.deal else {
            return if coins < self.stake {
                ("NEED COINS".into(), "B GAMES")
            } else {
                ("L/R PICK   UP/DOWN BET".into(), "A DEAL      B GAMES")
            };
        };
        if !deal.finished() {
            let index = deal.frame / STEP;
            let who = deal.cards[index].0.name();
            let card = match index {
                0 | 1 => "FIRST CARD",
                2 | 3 => "SECOND CARD",
                _ => "THIRD CARD",
            };
            return (format!("{who}   {card}"), "A SKIP");
        }
        let winner = deal.winner();
        let credit = self.bet.credit(winner, self.stake);
        let result = if winner == Bet::Tie {
            "TIE".to_owned()
        } else if deal.cards.len() == 4 && score(&deal.cards, winner) >= 8 {
            format!("{} NATURAL", winner.name())
        } else {
            format!("{} WINS", winner.name())
        };
        let outcome = if winner == Bet::Tie && self.bet != Bet::Tie {
            format!("TIE   {} RETURNED", deal.paid)
        } else if credit == 0 {
            format!("{result}   NO PAY")
        } else if deal.paid < credit {
            format!("{result}  +{} MAX", deal.paid)
        } else {
            format!("{result}  PAID {}", deal.paid)
        };
        (outcome, "A BETS      B GAMES")
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        use std::fmt::Write as _;

        let mut text = format!("BACCARAT   {}   Bet {}\n", self.bet.name(), self.stake);
        if self.deal.as_ref().is_none_or(Deal::finished) {
            writeln!(text, "Coins {coins}").expect("writing to String");
        }
        if let Some(deal) = &self.deal {
            for side in [Bet::Player, Bet::Banker] {
                let cards = deal.visible();
                let names = cards
                    .iter()
                    .filter(|(owner, _)| *owner == side)
                    .map(|(_, card)| card.short())
                    .collect::<Vec<_>>();
                if !names.is_empty() {
                    writeln!(
                        text,
                        "{} {} ({})",
                        side.name(),
                        names.join(" "),
                        score(cards, side)
                    )
                    .expect("writing to String");
                }
            }
        } else {
            text.push_str("Closest last digit to 9 wins.\nAce 1. Tens and faces 0.\nPlayer or Banker 1 to 1, no fee.\nTie 8 to 1. Ties refund hand bets.\n");
        }
        let (status, action) = self.status(coins);
        format!("{text}{status}\n{action}")
    }
}
