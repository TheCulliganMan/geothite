//! Four tables per floor. Neon runners mark the Midway at both banks.

mod hall;
mod midway;
mod tables;

use std::fmt::Write as _;

use crystal_core::input::GameButton;
pub(super) use crystal_core::northstar::arcade::Cabinet;
use crystal_core::northstar::arcade::{ArcadeRecords, COLUMNS};

use super::super::northstar_lcd::{CREAM, GOLD, MINT, NIGHT};
use super::{Ink, Screen, center, club, label};

const INK: Ink = [24, 16, 42];
const RUBY: Ink = [199, 44, 68];

#[derive(Clone, Copy, Eq, PartialEq)]
enum Floor {
    Starlight,
    Aurora,
    Midway,
}

impl Floor {
    const ALL: [Self; 3] = [Self::Starlight, Self::Aurora, Self::Midway];

    fn of(cabinet: Cabinet) -> Self {
        Self::ALL[cabinet.position().0 / 2]
    }

    fn title(self) -> &'static str {
        match self {
            Self::Starlight => "STARLIGHT CASINO",
            Self::Aurora => "AURORA CASINO",
            Self::Midway => "MIDWAY ARCADE",
        }
    }
}

fn guide(cabinet: Cabinet) -> &'static str {
    match cabinet {
        Cabinet::Slots => "STOP THREE MATCHING REELS",
        Cabinet::Blackjack => "BEAT THE DEALER UP TO 21",
        Cabinet::Roulette => "PICK A COLOR OR NUMBER",
        Cabinet::Dice => "BANK OR ROLL YOUR WIN",
        Cabinet::CardFlip => "PICK A RANK OR SUIT",
        Cabinet::Poker => "HOLD JACKS OR BETTER",
        Cabinet::Baccarat => "BET ON THE HAND NEARER 9",
        Cabinet::HighLow => "CALL THE NEXT CARD",
        Cabinet::LoobitLock => "HOLD REELS AND SPIN AGAIN",
        Cabinet::PartyRush => "MATCH 3+ PKMN IN A ROW",
        Cabinet::Pinball => "CATCH AND EVOLVE ON 3 MAPS",
        Cabinet::Pachinko => "HIT ALL THREE BELLS",
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Lobby {
    pub(super) choice: Cabinet,
    rules: bool,
    // A short chase around the marquee stops once the room is lit.
    frame: usize,
}

const OPENING: usize = 84;

impl Lobby {
    pub(super) fn new(choice: Cabinet) -> Self {
        Self {
            choice,
            rules: false,
            frame: 0,
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        if self.rules {
            return false;
        }
        let previous = self.frame / 4;
        self.frame = self.frame.saturating_add(ticks).min(OPENING);
        self.frame / 4 != previous
    }

    pub(super) fn showing_rules(&self) -> bool {
        self.rules
    }

    pub(super) fn opens_club(&self, button: GameButton) -> bool {
        if self.rules {
            button == GameButton::Right
        } else {
            button == GameButton::Start && Floor::of(self.choice) != Floor::Midway
        }
    }

    pub(super) fn navigate(&mut self, button: GameButton) {
        use GameButton::{Down, Left, Right, Select, Up};

        if self.rules {
            if matches!(button, GameButton::A | GameButton::B | GameButton::Start) {
                self.rules = false;
            }
            return;
        }
        if button == GameButton::Start && Floor::of(self.choice) == Floor::Midway {
            self.rules = true;
            return;
        }
        let (col, row) = self.choice.position();
        let next = match button {
            Up | Down => COLUMNS[col][1 - row],
            Left => COLUMNS[(col + COLUMNS.len() - 1) % COLUMNS.len()][row],
            Right => COLUMNS[(col + 1) % COLUMNS.len()][row],
            Select => COLUMNS[(col + 2) % COLUMNS.len()][row],
            _ => return,
        };
        if Floor::of(self.choice) != Floor::of(next) {
            self.frame = 0;
        }
        self.choice = next;
    }

    fn next_floor(&self) -> Floor {
        let index = self.choice.position().0 / 2;
        Floor::ALL[(index + 1) % Floor::ALL.len()]
    }

    fn floor(&self) -> &[[Cabinet; 2]] {
        let first = self.choice.position().0 / 2 * 2;
        &COLUMNS[first..first + 2]
    }

    fn prompt(&self, coins: u16) -> &'static str {
        if coins < self.choice.minimum() {
            "NEED MORE COINS  B EXIT"
        } else {
            "D-PAD PICK  A PLAY  B EXIT"
        }
    }

    pub(super) fn lines(
        &self,
        coins: u16,
        records: &ArcadeRecords,
        notice: Option<club::Notice>,
    ) -> String {
        if self.rules {
            return format!(
                "{} RULES\n{}\n{}",
                self.choice.name(),
                midway::rules(self.choice).join("\n"),
                midway::BACK,
            );
        }
        let mut text = format!("{}   {coins} coins.\n", Floor::of(self.choice).title());
        for row in 0..2 {
            for pair in self.floor() {
                let game = pair[row];
                let arrow = if self.choice == game { '>' } else { ' ' };
                writeln!(text, "{arrow} {:<11} Min {}", game.name(), game.minimum())
                    .expect("writing to String");
            }
        }
        if Floor::of(self.choice) == Floor::Midway {
            text.push_str("START RULES  RIGHT PRIZES\n");
        } else {
            text.push_str("START PRIZE CLUB\n");
        }
        if let Some(news) = notice {
            writeln!(text, "{} +{}", news.headline(), news.award).expect("writing to String");
        }
        writeln!(
            text,
            "JACKPOT {}  CLAIM {}",
            club::pot(records),
            records.reserve
        )
        .expect("writing to String");
        format!(
            "{text}{}\nSELECT TO {}\n{}",
            guide(self.choice),
            self.next_floor().title(),
            self.prompt(coins)
        )
    }

    pub(super) fn render(
        &self,
        coins: u16,
        records: &ArcadeRecords,
        notice: Option<club::Notice>,
    ) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        let floor = Floor::of(self.choice);
        let phase = self.frame / 4;
        if self.rules {
            midway::rule_card(&mut lcd, self.choice, phase);
            return lcd.pixels();
        }
        let accent = match floor {
            Floor::Starlight => GOLD,
            Floor::Aurora => MINT,
            Floor::Midway => midway::NEON,
        };
        if floor == Floor::Midway {
            midway::room(&mut lcd, phase, floor.title());
        } else {
            hall::room(&mut lcd, floor == Floor::Aurora, phase, floor.title());
        }
        for (column, pair) in self.floor().iter().enumerate() {
            for (row, &game) in pair.iter().enumerate() {
                let x = 7 + column * 77;
                let y = 34 + row * 37;
                tables::draw(&mut lcd, x, y, game, self.choice == game, accent, phase);
            }
        }
        let min = self.choice.minimum();
        let prompt = if let Some(news) = notice {
            format!("{} +{} START CLUB", news.headline(), news.award)
        } else if records.reserve > 0 {
            format!("START CLUB  CLAIM {}", records.reserve.min(999_999))
        } else {
            self.prompt(coins).to_string()
        };
        if floor == Floor::Midway {
            midway::controls(&mut lcd, coins, min, &prompt);
            return lcd.pixels();
        }
        lcd.rect(0, 108, 160, 36, INK);
        lcd.rect(0, 108, 160, 1, accent);
        label(&mut lcd, 4, 112, &format!("COINS {coins:04}"), GOLD);
        label(
            &mut lcd,
            101,
            112,
            &format!("MIN BET {min}"),
            if coins < min { RUBY } else { CREAM },
        );
        center(&mut lcd, 123, &prompt, CREAM);
        lcd.rect(0, 132, 160, 12, NIGHT);
        center(&mut lcd, 134, "START PRIZES   SELECT NEXT", accent);
        lcd.pixels()
    }
}
