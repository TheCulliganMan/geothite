//! The State Fair midway. One simulation drives the LCD and text controllers.

mod art;
mod booth;
#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use anyhow::{Context, Result};
use crystal_core::input::GameButton;

use super::{BevyRuntimeShell, continue_visible_script_after_prompt, mark_runtime_snapshot_dirty};

/// Time from release to the descending crossing of the peg tip, then the board.
const CROSSING: u8 = 42;
const TOUCHDOWN: u8 = CROSSING + 5;
const REST: u8 = TOUCHDOWN + 21;
const TARGET: i16 = 50;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Phase {
    Aim,
    Swing { rising: bool },
    Set,
    Flight(u8),
    Rest,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    phase: Phase,
    // A scored first ring stays on the post until the player leaves.
    first_on: bool,
    throws: u16,
    aim: i16,
    power: i16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Landing {
    On,
    Left,
    Right,
    Short,
    Long,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            phase: Phase::Aim,
            first_on: false,
            throws: 0,
            aim: 0,
            power: 0,
        }
    }

    fn wind(&self) -> i16 {
        if self.first_on { -4 } else { 3 }
    }

    // Horizontal and depth offsets in board pixels at the peg tip. Project
    // the depth only when drawing, so a glancing diagonal throw clips the rim.
    fn offset(&self) -> (i16, i16) {
        (5 * (self.aim + self.wind()), TARGET - self.power)
    }

    // The ring's inner radius is 10 and the peg has radius 3. Slice that
    // circle at the predicted lateral offset for both the meter and the hit.
    fn power_band(&self) -> Option<RangeInclusive<i16>> {
        let (x, _) = self.offset();
        let margin = (7 * 7 - x * x).checked_isqrt()?;
        Some(TARGET - margin..=TARGET + margin)
    }

    fn landing(&self) -> Landing {
        let (x, z) = self.offset();
        if self
            .power_band()
            .is_some_and(|band| band.contains(&self.power))
        {
            Landing::On
        } else if x.abs() >= z.abs() {
            if x < 0 { Landing::Left } else { Landing::Right }
        } else if z > 0 {
            Landing::Short
        } else {
            Landing::Long
        }
    }

    fn score(&self) -> u8 {
        u8::from(self.first_on)
            + u8::from(self.phase == Phase::Rest && self.landing() == Landing::On)
    }

    fn perfect(&self) -> bool {
        self.throws == 2 && self.score() == 2
    }

    pub(super) fn tick(&mut self, ticks: usize) {
        match self.phase {
            Phase::Swing { rising } => {
                // One point per input frame. Reflect at each end even if the
                // renderer missed a frame or several complete oscillations.
                let start = if rising { self.power } else { 200 - self.power };
                let t = (start + (ticks % 200) as i16) % 200;
                self.power = t.min(200 - t);
                self.phase = Phase::Swing { rising: t < 100 };
            }
            Phase::Flight(frame) => {
                self.phase = if ticks >= usize::from(REST - frame) {
                    Phase::Rest
                } else {
                    Phase::Flight(frame + ticks as u8)
                };
            }
            _ => {}
        }
    }

    // A returns the result only after the player has read the landing.
    // A throw is locked at release. B resolves it even before touchdown.
    fn input(&mut self, button: GameButton) -> Option<bool> {
        use GameButton::{A, B, Down, Left, Right, Up};

        match (self.phase, button) {
            (_, B) => {
                if matches!(self.phase, Phase::Flight(_)) {
                    self.phase = Phase::Rest;
                }
                return Some(self.score() == 2);
            }
            (Phase::Flight(_), A) => self.phase = Phase::Rest,
            (Phase::Flight(_), _) => {}
            (Phase::Rest, A) => {
                if self.score() == 2 {
                    return Some(true);
                }
                if self.score() == 1 && !self.first_on {
                    self.first_on = true;
                    self.aim = 0;
                }
                self.power = 0;
                self.phase = Phase::Aim;
            }
            (Phase::Rest, _) => {}
            (_, Left) => self.aim = (self.aim - 1).max(-8),
            (_, Right) => self.aim = (self.aim + 1).min(8),
            (_, Up | Down) => {
                // Untimed adjustment uses the very same launch and hit test.
                let step = if button == Up { 10 } else { -10 };
                self.power = (self.power + step).clamp(0, 100);
                self.phase = Phase::Set;
            }
            (Phase::Aim, A) => self.phase = Phase::Swing { rising: true },
            (Phase::Swing { .. } | Phase::Set, A) => {
                self.throws = self.throws.saturating_add(1);
                self.phase = Phase::Flight(0);
            }
            _ => {}
        }
        None
    }

    fn feedback(&self) -> &'static str {
        match self.landing() {
            Landing::On if self.first_on => "BOTH RINGS ON THE PEG!",
            Landing::On => "ON THE PEG! WIND REVERSES",
            Landing::Left => "MISSED LEFT. AIM RIGHT.",
            Landing::Right => "MISSED RIGHT. AIM LEFT.",
            Landing::Short => "TOO SHORT. MORE POWER.",
            Landing::Long => "TOO FAR. LESS POWER.",
        }
    }

    fn direction(value: i16) -> String {
        match value {
            0 => "CENTER".into(),
            v if v < 0 => format!("LEFT {}", -v),
            v => format!("RIGHT {v}"),
        }
    }

    fn prompt(&self) -> &'static str {
        match self.phase {
            Phase::Aim => "L/R AIM   A POWER  B QUIT",
            Phase::Swing { .. } | Phase::Set => "A THROW   UP/DOWN ADJUST",
            Phase::Flight(_) => "IN FLIGHT     A LAND",
            Phase::Rest if self.score() == 2 => "A FINISH",
            Phase::Rest if self.landing() == Landing::On => "A NEXT RING   B QUIT",
            Phase::Rest => "A RETRY    B QUIT",
        }
    }

    pub(super) fn lines(&self) -> String {
        let info = if self.phase == Phase::Rest {
            let award = if self.perfect() { "\nPERFECT!" } else { "" };
            format!("{}\nThrows {}.{award}", self.feedback(), self.throws)
        } else {
            let mut info = format!(
                "Wind {}. Aim {}.\nPower {} of 100. Target {TARGET}.",
                Self::direction(self.wind()),
                Self::direction(self.aim),
                self.power
            );
            if !matches!(self.phase, Phase::Flight(_)) {
                if let Some(range) = self.power_band() {
                    use std::fmt::Write as _;
                    write!(info, "\nPower range {}-{}.", range.start(), range.end())
                        .expect("writing to String");
                } else if self.offset().0 > 0 {
                    info.push_str("\nAim farther left.");
                } else {
                    info.push_str("\nAim farther right.");
                }
                if self.phase == Phase::Aim {
                    info.push_str("\nUp/Down sets power directly.");
                }
            }
            info
        };
        format!(
            "Ring toss. {} of 2 on peg.\n{info}\n{}",
            self.score(),
            self.prompt()
        )
    }
}

#[cfg(test)]
pub(in crate::bevy_shell) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    tests::frames()
}

pub(super) fn press(shell: &mut BevyRuntimeShell, button: GameButton) -> Result<()> {
    let game = shell.ring_toss.as_mut().context("ring toss is closed")?;
    let outcome = game.input(button);
    mark_runtime_snapshot_dirty(shell);
    if let Some(won) = outcome {
        shell
            .shell
            .set_script_runtime_accumulator(if won { "1" } else { "0" })?;
        shell.ring_toss = None;
        continue_visible_script_after_prompt(shell)?;
    }
    Ok(())
}
