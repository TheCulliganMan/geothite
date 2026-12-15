//! Two four-table casino floors share the room's existing machine banks.

mod hall;
mod tables;

use std::fmt::Write as _;

use crystal_core::input::GameButton;

use super::super::northstar_lcd::{CREAM, GOLD, MINT, NIGHT};
use super::{Ink, Screen, center, label};

const INK: Ink = [24, 16, 42];
const RUBY: Ink = [199, 44, 68];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Cabinet {
    Slots,
    Blackjack,
    Roulette,
    Dice,
    CardFlip,
    Poker,
    Baccarat,
    HighLow,
}

// Left and right move across four columns. Each column has two seats.
const COLUMNS: [[Cabinet; 2]; 4] = [
    [Cabinet::Slots, Cabinet::Blackjack],
    [Cabinet::Roulette, Cabinet::Dice],
    [Cabinet::CardFlip, Cabinet::Poker],
    [Cabinet::Baccarat, Cabinet::HighLow],
];

impl Cabinet {
    pub(super) fn seat(cards: bool, row: i16) -> Self {
        let base = if cards { 2 } else { 0 };
        match row {
            7 => COLUMNS[base][1],
            8 => COLUMNS[base + 1][0],
            9 => COLUMNS[base + 1][1],
            _ => COLUMNS[base][0],
        }
    }

    fn position(self) -> (usize, usize) {
        let col = COLUMNS
            .iter()
            .position(|pair| pair.contains(&self))
            .expect("seat on a casino floor");
        (col, usize::from(COLUMNS[col][1] == self))
    }

    fn aurora(self) -> bool {
        self.position().0 >= 2
    }

    fn name(self) -> &'static str {
        match self {
            Self::Slots => "SLOTS",
            Self::Blackjack => "BLACKJACK",
            Self::Roulette => "ROULETTE",
            Self::Dice => "LUCKY DICE",
            Self::CardFlip => "CARD FLIP",
            Self::Poker => "DRAW POKER",
            Self::Baccarat => "BACCARAT",
            Self::HighLow => "HIGH LOW",
        }
    }

    fn guide(self) -> &'static str {
        match self {
            Self::Slots => "STOP THREE MATCHING REELS",
            Self::Blackjack => "BEAT THE DEALER UP TO 21",
            Self::Roulette => "PICK A COLOR OR NUMBER",
            Self::Dice => "BANK OR ROLL YOUR WIN",
            Self::CardFlip => "PICK A RANK OR SUIT",
            Self::Poker => "HOLD JACKS OR BETTER",
            Self::Baccarat => "BET ON THE HAND NEARER 9",
            Self::HighLow => "CALL THE NEXT CARD",
        }
    }

    pub(super) fn minimum(self) -> u16 {
        match self {
            Self::Blackjack => 2,
            Self::CardFlip => 3,
            _ => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Lobby {
    pub(super) choice: Cabinet,
    // A short chase around the marquee stops once the room is lit.
    frame: usize,
}

const OPENING: usize = 84;

impl Lobby {
    pub(super) fn new(choice: Cabinet) -> Self {
        Self { choice, frame: 0 }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let previous = self.frame / 4;
        self.frame = self.frame.saturating_add(ticks).min(OPENING);
        self.frame / 4 != previous
    }

    pub(super) fn navigate(&mut self, button: GameButton) {
        use GameButton::{Down, Left, Right, Select, Up};

        let (col, row) = self.choice.position();
        let next = match button {
            Up | Down => COLUMNS[col][1 - row],
            Left => COLUMNS[(col + 3) % 4][row],
            Right => COLUMNS[(col + 1) % 4][row],
            Select => COLUMNS[(col + 2) % 4][row],
            _ => return,
        };
        if self.choice.aurora() != next.aurora() {
            self.frame = 0;
        }
        self.choice = next;
    }

    fn title(&self) -> &'static str {
        if self.choice.aurora() {
            "AURORA CASINO"
        } else {
            "STARLIGHT CASINO"
        }
    }

    fn other(&self) -> &'static str {
        if self.choice.aurora() {
            "STARLIGHT"
        } else {
            "AURORA"
        }
    }

    fn floor(&self) -> &[[Cabinet; 2]] {
        if self.choice.aurora() {
            &COLUMNS[2..]
        } else {
            &COLUMNS[..2]
        }
    }

    fn prompt(&self, coins: u16) -> &'static str {
        if coins < self.choice.minimum() {
            "NEED MORE COINS  B EXIT"
        } else {
            "D-PAD PICK  A PLAY  B EXIT"
        }
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        let mut text = format!("{}   {coins} coins.\n", self.title());
        for row in 0..2 {
            for pair in self.floor() {
                let game = pair[row];
                let arrow = if self.choice == game { '>' } else { ' ' };
                writeln!(text, "{arrow} {:<10}  Min {}", game.name(), game.minimum())
                    .expect("writing to String");
            }
        }
        format!(
            "{text}{}\nSELECT TO {}\n{}",
            self.choice.guide(),
            self.other(),
            self.prompt(coins)
        )
    }

    pub(super) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        let aurora = self.choice.aurora();
        let phase = self.frame / 4;
        let accent = if aurora { MINT } else { GOLD };
        hall::room(&mut lcd, aurora, phase, self.title());
        for (column, pair) in self.floor().iter().enumerate() {
            for (row, &game) in pair.iter().enumerate() {
                let x = 7 + column * 77;
                let y = 34 + row * 37;
                tables::draw(&mut lcd, x, y, game, self.choice == game, accent);
            }
        }
        lcd.rect(0, 108, 160, 36, INK);
        lcd.rect(0, 108, 160, 1, accent);
        label(&mut lcd, 4, 112, &format!("COINS {coins:04}"), GOLD);
        let min = self.choice.minimum();
        label(
            &mut lcd,
            101,
            112,
            &format!("MIN BET {min}"),
            if coins < min { RUBY } else { CREAM },
        );
        center(&mut lcd, 123, self.prompt(coins), CREAM);
        lcd.rect(0, 132, 160, 12, NIGHT);
        center(
            &mut lcd,
            134,
            &format!("SELECT → {} CASINO", self.other()),
            accent,
        );
        lcd.pixels()
    }
}
