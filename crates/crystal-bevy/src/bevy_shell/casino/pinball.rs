//! North Star Pinball. A single wager covers all three balls. Only a button
//! that ends the game can transfer the score into the Coin Case.

pub(super) mod creatures;
mod field;
mod lights;
mod missions;
#[cfg(test)]
mod tests;

use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::pace::Pace;
use super::{Cue, Wallet, club};
use field::Ball;
pub(super) use missions::Book;
use missions::{Bonus, Hunt};
#[cfg(test)]
pub(super) use tests::previews;

const BALLS: u8 = 3;
const POINTS_PER_COIN: u32 = 50;
const PRIZE_LIMIT: u16 = 200;
const AURORA: u16 = 600;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Phase {
    Launch,
    Live,
    Return(bool),
    Finish,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    pub(super) book: Book,
    reading: bool,
    table: usize,
    hunt: Hunt,
    celebrate: u8,
    bonus: Option<Bonus>,
    phase: Phase,
    paused: bool,
    power: u8,
    number: u8,
    score: u32,
    stars: u8,
    aurora: u16,
    flashes: [u8; 8],
    clock: u16,
    flippers: [u8; 2],
    queued: [bool; 2],
    ball: Ball,
    paid: Option<u16>,
    cue: Option<Cue>,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            book: Book::default(),
            reading: false,
            table: 0,
            hunt: Hunt::Catch(0),
            celebrate: 0,
            bonus: None,
            phase: Phase::Launch,
            paused: false,
            power: 2,
            number: 1,
            score: 0,
            stars: 0,
            aurora: 0,
            flashes: [0; 8],
            clock: 0,
            flippers: [0; 2],
            queued: [false; 2],
            ball: Ball::default(),
            paid: None,
            cue: None,
        }
    }

    pub(super) fn with_book(book: Book, table: usize) -> Self {
        Self { book, table, ..Self::new() }
    }

    fn add_points(&mut self, points: u32) {
        self.score = (self.score + points).min(99_999);
        self.book.best[self.table] = self.book.best[self.table].max(self.score);
    }

    pub(super) fn take_cue(&mut self) -> Option<Cue> {
        self.cue.take()
    }

    pub(super) fn flippers_active(&self) -> bool {
        self.phase == Phase::Live && !self.paused && !self.reading
    }

    pub(super) fn pace_controls(&self) -> bool {
        self.paused && !self.reading
    }

    fn due(&self, coins: u16) -> u16 {
        let earned = (self.score / POINTS_PER_COIN) as u16;
        earned.min(PRIZE_LIMIT).min(GAME_CORNER_MAX_COINS.saturating_sub(coins))
    }

    fn collect(&mut self, wallet: &mut Wallet<'_>) {
        let paid = wallet.pay(self.due(wallet.coins()));
        if self.score != 0 {
            wallet.receipt.pin = Some(club::Run {
                book: self.book,
                table: self.table,
                score: self.score,
            });
        }
        *self = Self::with_book(self.book, self.table);
        self.paid = Some(paid);
        self.cue = Some(if paid == 0 { Cue::Stop } else { Cue::Win });
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};

        if self.reading || button == Select {
            if matches!(button, A | B | Start | Select) {
                self.reading = !self.reading;
                self.cue = Some(Cue::Select);
            }
            return false;
        }
        if self.paused {
            match button {
                A | Start | Select => {
                    self.paused = false;
                    self.cue = Some(Cue::Select);
                }
                B => {
                    self.collect(wallet);
                    return true;
                }
                _ => {}
            }
            return false;
        }
        match self.phase {
            Phase::Return(_) => match button {
                A => self.phase = Phase::Live,
                B => {
                    self.collect(wallet);
                    return true;
                }
                _ => {}
            },
            Phase::Finish => {
                if matches!(button, A | B) {
                    self.collect(wallet);
                    return button == B;
                }
            }
            Phase::Launch => match button {
                A if self.bonus.is_some() || self.number > 1 || wallet.bet(1) => {
                    self.paid = None;
                    self.phase = Phase::Live;
                    self.ball = Ball::launch(self.power, wallet.draw(17));
                    self.cue = Some(Cue::Launch);
                }
                B if self.bonus.is_some() => self.return_from_bonus(false),
                B => {
                    self.collect(wallet);
                    return true;
                }
                Up | Down => {
                    if let Some(stage) = &mut self.bonus {
                        stage.forge = !stage.forge;
                    } else if self.number == 1 {
                        self.table = (self.table + if button == Up { 2 } else { 1 }) % 3;
                    }
                    self.cue = Some(Cue::Select);
                }
                Left | Right => {
                    self.power = (self.power + u8::from(button == Left)) % 3 + 1;
                    self.cue = Some(Cue::Select);
                }
                Start | Select => self.paused = true,
                A => {}
            },
            Phase::Live => match button {
                Start | Select => {
                    self.paused = true;
                    self.cue = Some(Cue::Select);
                }
                B | Left => self.tap(0),
                A | Right => self.tap(1),
                Down => {
                    self.tap(0);
                    self.tap(1);
                }
                Up => {}
            },
        }
        false
    }

    fn tap(&mut self, side: usize) {
        if self.flippers[side] == 0 {
            self.flippers[side] = 1;
        } else if field::returning(self.flippers[side]) {
            // Accept a single early tap as the spring returns. It starts
            // at rest, without skipping through the ball or adding a kick.
            self.queued[side] = true;
        }
    }

    fn hit(&mut self, index: usize) {
        if self.flashes[index] != 0 {
            return;
        }
        self.flashes[index] = 10;
        if self.bonus.is_some() {
            self.bonus_hit(index);
            return;
        }
        let points = match index {
            0..=2 if self.aurora > 0 => 100,
            0..=2 if self.stars & (1 << index) != 0 => 25,
            0..=2 => {
                self.stars |= 1 << index;
                100
            }
            3..=5 => 50,
            _ => 10,
        };
        let multiplier = if self.aurora > 0 { 2 } else { 1 };
        self.add_points(points * multiplier);
        if self.stars == 7 {
            self.stars = 0;
            self.aurora = AURORA;
            self.add_points(250);
            self.cue = Some(Cue::Bonus);
        } else if self.cue.is_none() {
            self.cue = Some(Cue::Bumper);
        }
        self.mission_hit(index);
    }

    fn drain(&mut self) {
        self.flippers = [0; 2];
        self.queued = [false; 2];
        self.flashes = [0; 8];
        self.cue = Some(Cue::Drain);
        self.phase = if self.number == BALLS {
            Phase::Finish
        } else {
            self.number += 1;
            Phase::Launch
        };
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        if !self.flippers_active() || ticks == 0 {
            return false;
        }
        for _ in 0..ticks {
            self.clock = self.clock.wrapping_add(1);
            if let Some(stage) = &mut self.bonus {
                stage.time = stage.time.saturating_sub(1);
            } else {
                self.aurora = self.aurora.saturating_sub(1);
                self.celebrate = self.celebrate.saturating_sub(1);
            }
            for flash in &mut self.flashes {
                *flash = flash.saturating_sub(1);
            }
            let next = self.flippers.map(field::advance);
            let contacts = self.ball.step(self.flippers, next, self.layout());
            self.flippers = next;
            for (frame, queued) in self.flippers.iter_mut().zip(&mut self.queued) {
                if *frame == 0 && *queued {
                    *frame = 1;
                    *queued = false;
                }
            }
            for i in 0..self.flashes.len() {
                if contacts & (1 << i) != 0 {
                    self.hit(i);
                    if self.phase != Phase::Live {
                        return true;
                    }
                }
            }
            if self.bonus.is_some_and(|stage| stage.time == 0 || self.ball.drained()) {
                self.return_from_bonus(false);
                break;
            } else if self.ball.drained() {
                self.drain();
                break;
            }
        }
        true
    }

    // Text players spend fewer turns on the shooter lane and have individual
    // frames to line up a fast return at the bats. The input frame already
    // moved the ball one tick. UP lets a turn pass without a flipper tap.
    pub(super) fn text_turn(&mut self) -> bool {
        let p = self.ball.position();
        let ticks = if self.ball.in_lane() {
            24
        } else if p.y > 105.0 {
            1
        } else if p.y > 85.0 {
            3
        } else {
            6
        };
        self.tick(ticks - 1)
    }

    pub(super) fn lines(&self, coins: u16, pace: Pace) -> String {
        if self.reading {
            return self.book_lines();
        }
        let due = self.due(coins);
        let mut text = format!(
            "PINBALL  COINS {coins}\nBALL {}/3  SCORE {}\nPRIZE +{due}  50 PTS/COIN\n{}  {}\n",
            self.number, self.score, self.title(), creatures::NAMES[self.species()]
        );
        if let Some(stage) = self.bonus {
            text.push_str(&format!(
                "EVOLVED  FREE BONUS  {}S\n{}  {}/3\n",
                pace.pin_seconds(stage.time), stage.goal(), stage.targets.count_ones()
            ));
            for (i, (x, y)) in self.layout().bumpers().into_iter().enumerate() {
                if stage.wanted(i) {
                    text.push_str(&format!("LIT X{x} Y{y}\n"));
                }
            }
        } else {
            match self.hunt {
                Hunt::Catch(n) => text.push_str(&format!("CATCH  BUMPERS {n}/3\n")),
                Hunt::Evolve { pops, star } => {
                    let num = pops.count_ones().min(2);
                    let star = u8::from(star);
                    text.push_str(&format!("CAUGHT  EVOLVE\nDISTINCT POPS {num}/2  STAR {star}/1\n"));
                }
                Hunt::Complete => text.push_str("EVOLVED\n"),
            }
        }
        if self.paused {
            text.push_str(&format!(
                "PAUSED  3 STARS = 2X\nL/R PACE  < {} >\nMAX 200 COINS\n7500 CLUB JACKPOT\nA RESUME  B CASH OUT",
                pace.name()
            ));
            return text;
        }
        match self.phase {
            Phase::Launch => {
                if let Some(paid) = self.paid {
                    text.push_str(&format!("PAID {paid}\n"));
                }
                if self.bonus.is_some() {
                    text.push_str("UP/DOWN CHALLENGE\nA FIRE  B SKIP");
                } else if self.number == 1 && coins == 0 {
                    text.push_str("NEED 1 COIN\nB GAMES");
                } else if self.number == 1 {
                    text.push_str("1 COIN  3 BALLS\nUP/DOWN TABLE\nA FIRE  B GAMES");
                } else {
                    text.push_str("NEXT BALL\nA FIRE  B CASH OUT");
                }
                text.push_str(&format!("\nL/R POWER {}/3", self.power));
                text.push_str(&format!("\nSTART PACE  {}", pace.name()));
            }
            Phase::Live => {
                let p = self.ball.position();
                let v = self.ball.velocity();
                let side = if p.x < 56.5 { "LEFT" } else { "RIGHT" };
                if self.bonus.is_none() {
                    if self.aurora != 0 {
                        text.push_str(&format!("2X {}S\n", pace.pin_seconds(self.aurora)));
                    } else {
                        text.push_str(&format!("STARS {}/3\n", self.stars.count_ones()));
                    }
                }
                text.push_str(&format!(
                    "{side}  X{:.0} Y{:.0}  {:+.1} {:+.1}\nB LEFT  A RIGHT  Y117\nDOWN BOTH  UP WAIT\nSTART PAUSE",
                    p.x, p.y, v.x, v.y
                ));
            }
            Phase::Return(won) => {
                text.push_str(if won { "CLEAR +2000" } else { "BONUS OVER" });
                text.push_str("\nA RETURN  B CASH OUT");
            }
            Phase::Finish => text.push_str("GAME OVER\nA COLLECT  B CASH OUT"),
        }
        text.push_str("\nSELECT BOOK");
        text
    }
}
