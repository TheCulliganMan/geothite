//! A single shuffled pack shared by the card tables.

pub(super) mod art;

use super::Wallet;

pub(super) const CARD_TICKS: usize = 14;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Card(pub(super) u8);

impl Card {
    pub(super) fn rank(self) -> u8 {
        self.0 % 13 + 1
    }

    pub(super) fn suit(self) -> usize {
        usize::from(self.0 / 13)
    }

    pub(super) fn name(self) -> &'static str {
        const NAMES: [&str; 13] = [
            "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
        ];
        NAMES[usize::from(self.rank() - 1)]
    }

    pub(super) fn short(self) -> String {
        let suit = ["H", "D", "C", "S"][self.suit()];
        format!("{}{suit}", self.name())
    }
}

pub(super) fn shuffle(wallet: &mut Wallet<'_>) -> Vec<Card> {
    let mut deck: Vec<_> = (0..52).map(Card).collect();
    for i in (1..deck.len()).rev() {
        deck.swap(i, wallet.draw(i + 1));
    }
    deck
}

#[test]
fn a_deck_has_four_distinct_suits_and_thirteen_ranks() {
    let mut coins = 1;
    let mut seed = 12;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut deck = shuffle(&mut wallet);
    deck.sort_unstable_by_key(|card| card.0);
    for (i, &suit) in ["H", "D", "C", "S"].iter().enumerate() {
        let group = &deck[i * 13..i * 13 + 13];
        assert_eq!(group[0].short(), format!("A{suit}"));
        assert_eq!(group[12].short(), format!("K{suit}"));
        for (rank, card) in group.iter().enumerate() {
            assert_eq!((card.suit(), card.rank()), (i, rank as u8 + 1));
        }
    }
    assert_eq!(wallet.coins(), 1);
}
