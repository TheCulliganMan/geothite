//! Two Minneapolis reel cabinets. A button commits the wager and its draws.
//! The LCD then reveals that same result whether the player waits or skips.

mod cascade;
mod lake;
mod party;
#[cfg(test)]
mod tests;

use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::club::Combo;
use super::trim::Finish;
use super::{Cue, Wallet, center, label};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};
use cascade::Cascade;
#[cfg(test)]
pub(super) use tests::previews;

const SYMBOLS: [&str; 7] = ["LOOBIT", "JIGLET", "MAPLE", "PINE", "BERRY", "CANOE", "MOON"];
const LOOBIT: u8 = 0;
const GLOW: usize = 24;

fn stop(column: usize) -> usize {
    26 + 9 * column
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Lake {
    before: [u8; 3],
    line: [u8; 3],
    held: [bool; 3],
    cursor: usize,
}

impl Lake {
    fn multiplier(&self) -> u16 {
        match self.line {
            [LOOBIT, LOOBIT, LOOBIT] => 18,
            [a, b, c] if a == b && b == c => 6,
            [LOOBIT, LOOBIT, _] | [LOOBIT, _, LOOBIT] | [_, LOOBIT, LOOBIT] => 2,
            _ => 0,
        }
    }

    fn spin(&mut self, wallet: &mut Wallet<'_>) -> usize {
        self.before = self.line;
        let mut last = 0;
        for (i, symbol) in self.line.iter_mut().enumerate() {
            if !self.held[i] {
                *symbol = wallet.draw(SYMBOLS.len()) as u8;
                last = stop(i);
            }
        }
        last
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Reels {
    Lake(Lake),
    Cascade(Cascade),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Phase {
    Betting,
    Hold,
    Settled(u16),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    reels: Reels,
    phase: Phase,
    bet: u16,
    frame: usize,
    end: usize,
    pending: Option<Cue>,
}

impl Game {
    pub(super) fn hold() -> Self {
        Self::new(Reels::Lake(Lake {
            before: [2, LOOBIT, 1],
            line: [2, LOOBIT, 1],
            held: [false; 3],
            cursor: 0,
        }))
    }

    pub(super) fn cascade() -> Self {
        Self::new(Reels::Cascade(Cascade::new()))
    }

    fn new(reels: Reels) -> Self {
        Self {
            reels,
            phase: Phase::Betting,
            bet: 1,
            frame: 0,
            end: 0,
            pending: None,
        }
    }

    pub(super) fn take_cue(&mut self) -> Option<Cue> {
        self.pending.take()
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let old = self.frame;
        self.frame = self.frame.saturating_add(ticks).min(self.end);
        if self.frame == old {
            return false;
        }
        let crossed = |t| old < t && self.frame >= t;
        let cue = if self.frame == self.end {
            Some(match self.phase {
                Phase::Settled(0) => Cue::Drain,
                Phase::Settled(_) => Cue::Win,
                _ => Cue::Stop,
            })
        } else {
            match &self.reels {
                Reels::Lake(lake) => (0..3)
                    .any(|i| !lake.held[i] && crossed(stop(i)))
                    .then_some(Cue::Stop),
                Reels::Cascade(cascade) => cascade.cue(crossed),
            }
        };
        if cue.is_some() {
            self.pending = cue;
        }
        true
    }

    fn spin(&mut self, wallet: &mut Wallet<'_>) {
        let free = self.phase == Phase::Hold;
        if !free && !wallet.bet(self.bet) {
            return;
        }
        self.frame = 0;
        self.pending = Some(Cue::Spin);
        let multiplier = match &mut self.reels {
            Reels::Lake(lake) => {
                self.end = lake.spin(wallet);
                let prize = lake.multiplier();
                if !free && prize < 6 {
                    self.phase = Phase::Hold;
                    return;
                }
                self.end += GLOW;
                if prize == 18 {
                    wallet.receipt.combo = Some(Combo::ThreeLoobit);
                }
                prize
            }
            Reels::Cascade(cascade) => {
                cascade.spin(wallet);
                if cascade.matched(5) {
                    wallet.receipt.combo = Some(Combo::PartyFive);
                } else if cascade.matched(4) {
                    wallet.receipt.combo = Some(Combo::PartyFour);
                }
                self.end = cascade.duration();
                cascade.multiplier()
            }
        };
        self.phase = Phase::Settled(wallet.pay(self.bet * multiplier));
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if self.frame < self.end {
            if matches!(button, A | B) {
                self.tick(usize::MAX);
            }
            return false;
        }
        let limit = wallet.coins().clamp(1, 5);
        match self.phase {
            Phase::Betting => match button {
                B => return true,
                Up | Down => {
                    self.bet = if button == Up {
                        self.bet % limit + 1
                    } else if self.bet == 1 {
                        limit
                    } else {
                        self.bet - 1
                    };
                    self.pending = Some(Cue::Select);
                }
                A => self.spin(wallet),
                _ => {}
            },
            Phase::Hold => {
                let Reels::Lake(lake) = &mut self.reels else {
                    unreachable!("only Loobit Lock offers a respin");
                };
                match button {
                    Left | Right => {
                        let step = if button == Right { 1 } else { 2 };
                        lake.cursor = (lake.cursor + step) % 3;
                        self.pending = Some(Cue::Select);
                    }
                    A => {
                        if lake.held[lake.cursor] || lake.held.iter().filter(|&&h| h).count() < 2 {
                            lake.held[lake.cursor] ^= true;
                            self.pending = Some(Cue::Stop);
                        }
                    }
                    Down => self.spin(wallet),
                    B => {
                        let paid = wallet.pay(self.bet * lake.multiplier());
                        self.phase = Phase::Settled(paid);
                        self.pending = Some(if paid > 0 { Cue::Win } else { Cue::Drain });
                    }
                    _ => {}
                }
            }
            Phase::Settled(_) => match button {
                B => return true,
                A if wallet.coins() > 0 => {
                    self.bet = self.bet.min(limit);
                    self.phase = Phase::Betting;
                    self.frame = 0;
                    self.end = 0;
                    if let Reels::Lake(lake) = &mut self.reels {
                        lake.held = [false; 3];
                        lake.cursor = 0;
                    }
                    self.pending = Some(Cue::Select);
                }
                _ => {}
            },
        }
        false
    }

    fn title(&self) -> &'static str {
        match self.reels {
            Reels::Lake(_) => "LOOBIT LOCK",
            Reels::Cascade(_) => "PARTY RUSH",
        }
    }

    fn prompts(&self, coins: u16) -> (String, String) {
        if self.frame < self.end {
            let status = match &self.reels {
                Reels::Lake(_) => "WATCH THE CENTER LINE".into(),
                Reels::Cascade(cascade) => cascade.status(self.frame),
            };
            return (status, "A OR B SKIP   START PACE".into());
        }
        match self.phase {
            Phase::Betting if coins == 0 => ("NEED 1 COIN".into(), "B GAMES".into()),
            Phase::Betting => {
                let bonus = match self.reels {
                    Reels::Lake(_) => "1 RESPIN",
                    Reels::Cascade(_) => "MAX 4 WAVES",
                };
                (
                    format!("UP/DOWN BET {}  {bonus}", self.bet),
                    "A SPIN  B OUT  START PACE".into(),
                )
            }
            Phase::Hold => {
                let Reels::Lake(lake) = &self.reels else {
                    unreachable!("hold prompt belongs to Loobit Lock");
                };
                let count = lake.held.iter().filter(|&&h| h).count();
                let action = if lake.held[lake.cursor] {
                    "A UNHOLD"
                } else if count == 2 {
                    "FULL"
                } else {
                    "A HOLD"
                };
                let bank = (self.bet * lake.multiplier())
                    .min(GAME_CORNER_MAX_COINS.saturating_sub(coins));
                (
                    format!("L/R MOVE   {action}   {count}/2"),
                    format!("DOWN FREE SPIN   B BANK {bank}"),
                )
            }
            Phase::Settled(paid) => {
                let status = if paid == 0 {
                    format!("NO MATCH    LOST {}", self.bet)
                } else if coins == GAME_CORNER_MAX_COINS {
                    format!("CASE FULL   PAID {paid}")
                } else {
                    let hit = match &self.reels {
                        Reels::Lake(lake) => match lake.multiplier() {
                            18 => "THREE LOOBIT".into(),
                            6 => "TRIPLE".into(),
                            _ => "TWO LOOBIT".into(),
                        },
                        Reels::Cascade(cascade) => cascade.summary(),
                    };
                    format!("{hit}   PAID {paid}")
                };
                let actions = if coins == 0 {
                    "B GAMES"
                } else {
                    "A BETS     B GAMES"
                };
                (status, actions.into())
            }
        }
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        let (status, controls) = self.prompts(coins);
        let mut text = format!("{}  COINS {coins}  BET {}\n", self.title(), self.bet);
        match &self.reels {
            Reels::Lake(lake) => {
                text.push_str("3 LOOBIT 18×  2 LOOBIT 2×\nOTHER TRIPLES 6×\n");
                if self.frame == self.end && self.phase != Phase::Betting {
                    for (i, &symbol) in lake.line.iter().enumerate() {
                        let cursor = self.phase == Phase::Hold && i == lake.cursor;
                        let mark = if cursor { ">" } else { " " };
                        let held = if lake.held[i] { " HELD" } else { "" };
                        text.push_str(&format!("{mark}{} {}{held}\n", i + 1, SYMBOLS[symbol as usize]));
                    }
                } else {
                    text.push_str("One line. Hold up to two reels for one free respin.\n");
                }
            }
            Reels::Cascade(cascade) => {
                text.push_str("MATCH HORIZONTALLY\n3 PAY 3×  4 PAY 6×  5 PAY 20×\nDrops pay double. Up to four waves.\n");
                if self.frame == self.end && self.phase != Phase::Betting {
                    text.push_str(&cascade.lines());
                }
            }
        }
        format!("{text}{status}\n{controls}")
    }

    pub(super) fn render(&self, coins: u16) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        lcd.rect(0, 0, 160, 144, NIGHT);
        let finish = match &self.reels {
            Reels::Lake(lake) => {
                lake::paint(&mut lcd, lake, self.phase, self.frame, self.end);
                Finish::Birch
            }
            Reels::Cascade(cascade) => {
                party::paint(&mut lcd, cascade, self.phase, self.frame, self.end);
                Finish::Party
            }
        };
        let stake = (self.frame < self.end).then_some(self.bet);
        finish.heading(&mut lcd, self.title(), coins, stake);
        let (status, controls) = self.prompts(coins);
        finish.console(&mut lcd, 113, &status, &controls);
        lcd.pixels()
    }
}

fn glint(lcd: &mut Screen, x: usize, y: usize, color: Ink) {
    lcd.rect(x - 2, y, 5, 1, color);
    lcd.rect(x, y - 3, 1, 7, color);
    lcd.rect(x, y, 1, 1, [255; 3]);
}
