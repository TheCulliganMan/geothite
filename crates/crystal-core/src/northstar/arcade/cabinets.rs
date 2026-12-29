//! Seat assignments shared by the lobby and the physical Minneapolis room.

/// One activity on the game floor.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Cabinet {
    /// Three reels.
    Slots,
    /// Twenty-one.
    Blackjack,
    /// Wheel.
    Roulette,
    /// Lucky Dice.
    Dice,
    /// Rank and suit grid.
    CardFlip,
    /// Draw Poker.
    Poker,
    /// Two hands.
    Baccarat,
    /// High Low.
    HighLow,
    /// Reels with holds.
    LoobitLock,
    /// Party reel matches.
    PartyRush,
    /// Lake, Foundry and Garden tables.
    Pinball,
    /// Bell board.
    Pachinko,
}

/// Two adjacent columns share a floor. Select keeps both local coordinates.
pub const COLUMNS: [[Cabinet; 2]; 6] = [
    [Cabinet::Slots, Cabinet::Blackjack],
    [Cabinet::Roulette, Cabinet::Dice],
    [Cabinet::CardFlip, Cabinet::Poker],
    [Cabinet::Baccarat, Cabinet::HighLow],
    [Cabinet::LoobitLock, Cabinet::Pinball],
    [Cabinet::PartyRush, Cabinet::Pachinko],
];

impl Cabinet {
    /// Maps a physical bank and seat row to the game opened by the lobby.
    /// Row six and out-of-range rows use the bank's first game.
    pub fn seat(cards: bool, row: i16) -> Self {
        let base = if cards { 2 } else { 0 };
        match row {
            7 => COLUMNS[base][1],
            8 => COLUMNS[base + 1][0],
            9 => COLUMNS[base + 1][1],
            10 => COLUMNS[4 + usize::from(cards)][0],
            11 => COLUMNS[4 + usize::from(cards)][1],
            _ => COLUMNS[base][0],
        }
    }

    /// Column and row in the three linked lobby pages.
    pub fn position(self) -> (usize, usize) {
        let col = COLUMNS
            .iter()
            .position(|pair| pair.contains(&self))
            .expect("seat on a casino floor");
        (col, usize::from(COLUMNS[col][1] == self))
    }

    /// Printed name on the cabinet and lobby.
    pub fn name(self) -> &'static str {
        match self {
            Self::Slots => "SLOTS",
            Self::Blackjack => "BLACKJACK",
            Self::Roulette => "ROULETTE",
            Self::Dice => "LUCKY DICE",
            Self::CardFlip => "CARD FLIP",
            Self::Poker => "DRAW POKER",
            Self::Baccarat => "BACCARAT",
            Self::HighLow => "HIGH LOW",
            Self::LoobitLock => "LOOBIT LOCK",
            Self::PartyRush => "PARTY RUSH",
            Self::Pinball => "PINBALL",
            Self::Pachinko => "PACHINKO",
        }
    }

    /// Minimum Coin Case balance for entry.
    pub fn minimum(self) -> u16 {
        match self {
            Self::Blackjack => 2,
            Self::CardFlip => 3,
            _ => 1,
        }
    }
}
