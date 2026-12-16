//! The host supplies real elapsed time. Only the rate at which the cabinet
//! consumes its original fixed steps changes. The same shot, input sequence
//! and number of steps therefore reach the same contacts at any pace.
use std::hash::{Hash, Hasher};
use std::time::Duration;

use crystal_core::input::GameButton;

use super::{Session, Table, center};
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, MINT, NIGHT, Screen};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) enum Pace {
    Relaxed,
    #[default]
    Steady,
    Classic,
}

impl Pace {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Relaxed => "RELAXED",
            Self::Steady => "STEADY",
            Self::Classic => "CLASSIC",
        }
    }

    fn cycle(self, left: bool) -> Self {
        match (self, left) {
            (Self::Steady, true) | (Self::Classic, false) => Self::Relaxed,
            (Self::Relaxed, false) | (Self::Classic, true) => Self::Steady,
            (Self::Relaxed, true) | (Self::Steady, false) => Self::Classic,
        }
    }

    fn pin_hz(self) -> u16 {
        match self {
            Self::Relaxed => 20,
            Self::Steady => 30,
            Self::Classic => 60,
        }
    }

    pub(super) fn pin_seconds(self, ticks: u16) -> u16 {
        ticks.div_ceil(self.pin_hz())
    }

    fn hz(self, table: &Table) -> u16 {
        match table {
            Table::Lobby(_) => 60,
            Table::Pinball(_) => self.pin_hz(),
            Table::Pachinko(_) => match self {
                Self::Relaxed => 25,
                Self::Steady => 40,
                Self::Classic => 60,
            },
            _ => match self {
                Self::Relaxed => 30,
                Self::Steady => 48,
                Self::Classic => 60,
            },
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Clock {
    pub(super) pace: Pace,
    pub(super) menu: bool,
    fraction: u64,
}

// The retained LCD depends on whole physics steps and visible choices only.
// A fractional remainder alone must not trigger a new screen or texture upload.
impl Hash for Clock {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.pace.hash(state);
        self.menu.hash(state);
    }
}

impl Clock {
    fn steps(&mut self, elapsed: Duration, hz: u16) -> usize {
        // Drop suspension gaps entirely. Keep at most two steps even on an
        // uneven display. Discard excess whole ticks without queuing a burst.
        if elapsed > Duration::from_millis(100) {
            self.fraction = 0;
            // A slow display can still walk one step at a time. A suspended
            // tab gets a stationary frame on return, even with a live shot.
            return usize::from(elapsed < Duration::from_millis(250));
        }
        const SECOND: u64 = 1_000_000_000;
        self.fraction += elapsed.as_nanos() as u64 * u64::from(hz);
        let whole = self.fraction / SECOND;
        self.fraction %= SECOND;
        whole.min(2) as usize
    }

    pub(super) fn lines(&self) -> String {
        format!(
            "GAME PAUSED\nPACE  < {} >\nLEFT / RIGHT CHANGE PACE\nSAME PRIZES\nA OR B RESUME",
            self.pace.name()
        )
    }

    pub(super) fn render(&self) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        let brass = [185, 102, 57];
        let blue = [34, 55, 101];
        lcd.rect(0, 0, 160, 144, NIGHT);
        for n in 0..11 {
            let x = 4 + 14 * n;
            let color = if n % 2 == 0 { GOLD } else { MINT };
            for y in [9, 132] {
                lcd.rect(x, y, 10, 3, brass);
                lcd.rect(x + 1, y, 8, 2, color);
                lcd.rect(x + 2, y, 3, 1, CREAM);
            }
        }
        for (i, color) in [brass, GOLD, blue, NIGHT].into_iter().enumerate() {
            lcd.rect(8 + i, 20 + i, 144 - 2 * i, 104 - 2 * i, color);
        }
        center(&mut lcd, 29, "CABINET PAUSED", GOLD);
        for (i, mode) in [Pace::Relaxed, Pace::Steady, Pace::Classic].into_iter().enumerate() {
            let on = self.pace == mode;
            let y = 43 + 16 * i;
            lcd.rect(24, y, 112, 13, if on { MINT } else { blue });
            let name = if on {
                format!("< {} >", mode.name())
            } else {
                mode.name().to_owned()
            };
            center(&mut lcd, y + 3, &name, if on { NIGHT } else { CREAM });
        }
        center(&mut lcd, 95, "L/R CHANGE PACE", MINT);
        center(&mut lcd, 107, "A/B RESUME", CREAM);
        lcd.pixels()
    }
}

impl Session {
    /// Consume the current host frame once. No elapsed time is banked while
    /// a player studies a pin book or changes the clock.
    pub(super) fn paced_ticks(&mut self, elapsed: Duration) -> usize {
        if self.clock.menu || matches!(&self.table, Table::Pinball(g) if !g.flippers_active()) {
            return 0;
        }
        let hz = self.clock.pace.hz(&self.table);
        self.clock.steps(elapsed, hz)
    }

    // The pinball pause card owns its existing book, resume and cash-out
    // controls. Other tables share a pause card with no wager actions.
    pub(super) fn pace_input(&mut self, button: GameButton) -> bool {
        use GameButton::{A, B, Down, Left, Right, Start, Up};

        match &self.table {
            Table::Lobby(_) => return false,
            Table::Pinball(game) if !game.pace_controls() => return false,
            Table::Pinball(_) => {}
            _ if !self.clock.menu => {
                if button != Start {
                    return false;
                }
                self.clock.menu = true;
                return true;
            }
            _ => {}
        }
        match button {
            Left | Right | Up | Down => {
                self.clock.pace = self.clock.pace.cycle(matches!(button, Left | Up));
                true
            }
            A | B | Start if self.clock.menu => {
                self.clock.menu = false;
                true
            }
            _ => self.clock.menu,
        }
    }
}

