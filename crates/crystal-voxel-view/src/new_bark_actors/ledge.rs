//! Shared timing for the trainer and bicycle crossing a ledge.

use super::turn_steps::ease;

/// The terrain presenter owns flight time. Only the short settling motion
/// after contact uses the render clock.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Jump {
    #[default]
    Grounded,
    Airborne(f32),
    Landing(f32),
}

impl Jump {
    pub(crate) fn airborne(self) -> Option<f32> {
        match self {
            Self::Airborne(progress) => Some(progress),
            _ => None,
        }
    }

    pub(crate) fn advance(&mut self, progress: Option<f32>, dt: f32) {
        *self = if let Some(p) = progress {
            Self::Airborne(p.clamp(0., 1.))
        } else {
            let age = match *self {
                Self::Grounded => return,
                Self::Airborne(_) => 0.,
                Self::Landing(age) => age,
            } + dt.max(0.);
            if age < 0.24 { Self::Landing(age) } else { Self::Grounded }
        };
    }

    /// Quick compression with a slower release after touching down.
    pub(crate) fn load(self) -> f32 {
        match self {
            Self::Landing(age) => ease(age / 0.075) * ease((0.24 - age) / 0.165),
            _ => 0.,
        }
    }
}
