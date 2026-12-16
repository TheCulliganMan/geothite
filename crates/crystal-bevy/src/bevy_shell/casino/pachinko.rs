//! Lake Superior pachinko. A single launch determines a complete physical path.
//! Skipping its replay never alters the Coin Case or the lit bells.

mod board;
mod cabinet;
#[cfg(test)]
mod tests;

use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::club::Combo;
use super::{Cue, Wallet};
#[cfg(test)]
pub(super) use tests::previews;

const BONUS: u16 = 9;
const LIGHTS: usize = 24;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Shot {
    track: board::Track,
    elapsed: usize,
    bonus: bool,
    paid: u16,
}

impl Shot {
    fn duration(&self) -> usize {
        self.track.frames.len() - 1 + LIGHTS
    }

    fn running(&self) -> bool {
        self.elapsed < self.duration()
    }

    fn index(&self) -> usize {
        self.elapsed.min(self.track.frames.len() - 1)
    }

    fn current(&self) -> board::Frame {
        self.track.frames[self.index()]
    }

    fn cue(&self) -> Cue {
        if self.bonus {
            Cue::Bonus
        } else if self.paid == 0 {
            Cue::Drain
        } else if self.track.gate.is_none() {
            Cue::Stop
        } else {
            Cue::Win
        }
    }

    fn result(&self) -> String {
        let Some(gate) = self.track.gate else {
            return "BALL STUCK   REFUND 1".into();
        };
        let value = board::GATES[gate];
        if self.bonus && self.paid < BONUS + value {
            format!("3 BELLS   PAID {}", self.paid)
        } else if self.bonus {
            format!("3 BELLS +{BONUS}  PAID {}", self.paid)
        } else if value == 0 {
            "DRAIN   LOST 1".into()
        } else {
            format!("GATE {value}   PAID {}", self.paid)
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    aim: i8,
    power: u8,
    bells: u8,
    shot: Option<Shot>,
    pending: Option<Cue>,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            aim: 0,
            power: 3,
            bells: 0,
            shot: None,
            pending: None,
        }
    }

    pub(super) fn take_cue(&mut self) -> Option<Cue> {
        self.pending.take()
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let Some(shot) = self.shot.as_mut().filter(|shot| shot.running()) else {
            return false;
        };
        if ticks == 0 {
            return false;
        }
        let before = shot.current().lit;
        shot.elapsed = shot.elapsed.saturating_add(ticks).min(shot.duration());
        if !shot.running() {
            self.pending = Some(shot.cue());
        } else if shot.current().lit != before {
            self.pending = Some(Cue::Bumper);
        }
        true
    }

    pub(super) fn text_turn(&mut self) -> bool {
        self.tick(usize::MAX)
    }

    fn launch(&mut self, wallet: &mut Wallet<'_>) {
        if wallet.coins() >= GAME_CORNER_MAX_COINS || !wallet.bet(1) {
            return;
        }
        let offset = wallet.draw(121) as i8 - 60;
        let track = board::release(self.aim, self.power, offset, self.bells);
        let mut bonus = false;
        let award = if let Some(gate) = track.gate {
            let lit = track
                .frames
                .last()
                .expect("the launch always has a frame")
                .lit;
            bonus = lit == board::ALL;
            if bonus {
                wallet.receipt.combo = Some(if gate == 4 { Combo::CenterBells } else { Combo::Bells });
            }
            self.bells = if bonus { 0 } else { lit };
            board::GATES[gate] + if bonus { BONUS } else { 0 }
        } else {
            1
        };
        self.shot = Some(Shot {
            track,
            elapsed: 0,
            bonus,
            paid: wallet.pay(award),
        });
        self.pending = Some(Cue::Launch);
    }

    pub(super) fn input(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> bool {
        use GameButton::{A, B, Down, Left, Right, Up};

        if self.shot.as_ref().is_some_and(Shot::running) {
            if matches!(button, A | B) {
                self.tick(usize::MAX);
            }
            return false;
        }
        if button == B {
            return true;
        }
        if !(1..GAME_CORNER_MAX_COINS).contains(&wallet.coins()) {
            return false;
        }
        let previous = (self.aim, self.power);
        match button {
            Left => self.aim = (self.aim - 1).max(-4),
            Right => self.aim = (self.aim + 1).min(4),
            Up => self.power = (self.power + 1).min(5),
            Down => self.power = (self.power - 1).max(1),
            A => self.launch(wallet),
            _ => {}
        }
        if previous != (self.aim, self.power) {
            self.shot = None;
            self.pending = Some(Cue::Select);
        }
        false
    }

    fn aim_label(&self) -> String {
        match self.aim {
            0 => "MID".into(),
            n if n < 0 => format!("L{}", -n),
            n => format!("R{n}"),
        }
    }

    fn visible_bells(&self) -> u8 {
        match &self.shot {
            Some(shot) if shot.running() => shot.current().lit,
            _ => self.bells,
        }
    }

    fn prompts(&self, coins: u16) -> (String, &'static str) {
        if self.shot.as_ref().is_some_and(Shot::running) {
            let lit = self.visible_bells();
            let status = if lit == board::ALL {
                format!("3 BELLS   BONUS +{BONUS}")
            } else {
                format!("BELLS {}/3   ALL 3 WIN +{BONUS}", lit.count_ones())
            };
            return (status, "BALL IN PLAY   A/B SKIP");
        }
        let status = self.shot.as_ref().map(Shot::result);
        if coins == 0 || coins >= GAME_CORNER_MAX_COINS {
            let notice = if coins == 0 {
                "NEED 1 COIN   B GAMES"
            } else {
                "CASE FULL   B GAMES"
            };
            return (status.unwrap_or_else(|| "PACHINKO".into()), notice);
        }
        (
            status.unwrap_or_else(|| "L/R AIM   UP/DOWN POWER".into()),
            "A FIRE 1 COIN    B GAMES",
        )
    }

    pub(super) fn lines(&self, coins: u16) -> String {
        let balance = if self.shot.as_ref().is_some_and(Shot::running) {
            "STAKE 1".into()
        } else {
            format!("COINS {coins}")
        };
        let bells = ["Left", "Middle", "Right"]
            .into_iter()
            .enumerate()
            .filter_map(|(index, name)| (self.visible_bells() & (1 << index) != 0).then_some(name))
            .collect::<Vec<_>>();
        let lights = if bells.is_empty() {
            "none".into()
        } else {
            bells.join(", ")
        };
        let (status, buttons) = self.prompts(coins);
        let aim = self.aim_label();
        let power = self.power;
        format!(
            "PACHINKO  {balance}\nLake Superior\nAim {aim}   Power {power}/5\n\
             Gates  X 2 X 1 5 1 X 2 X\nX drains. Numbers pay coins.\n\
             Light all 3 bells for +{BONUS}.\nBells stay lit until the bonus.\n\
             Lit bells  {lights}\n{status}\n{buttons}"
        )
    }
}
