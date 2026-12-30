//! Inputs for a single presentation update. The visible heading carries
//! angular velocity across steering changes and mount transitions.

use std::f32::consts::PI;

use crystal_render_api::VisualGroundGait;

use crate::bicycle::Ride;

pub(super) enum Travel<'a> {
    Other,
    Foot {
        gait: Option<VisualGroundGait>,
        width: f32,
    },
    Bike {
        gait: Option<VisualGroundGait>,
        ride: &'a mut Ride,
        reduced: bool,
    },
    Canoe {
        gait: Option<VisualGroundGait>,
    },
}

impl Travel<'_> {
    pub(super) fn gait(&self) -> Option<VisualGroundGait> {
        match self {
            Self::Other => None,
            Self::Foot { gait, .. } | Self::Bike { gait, .. } | Self::Canoe { gait } => *gait,
        }
    }

    pub(super) fn mounted(&self) -> bool {
        matches!(self, Self::Bike { .. } | Self::Canoe { .. })
    }

    /// Use a smaller steering arc on foot at speed. The canoe carries
    /// through a longer arc, giving the blade time to load and release.
    pub(super) fn turn(
        &self,
        rate: &mut f32,
        mut error: f32,
        walk: f32,
        run: f32,
        dt: f32,
    ) -> (f32, f32) {
        let (limit, frequency) = match self {
            Self::Foot { .. } => (6. + walk * (4. + 3. * run), 20. + 10. * walk),
            Self::Bike { .. } => (6.4 + 3.8 * walk, 21. + 7. * walk),
            Self::Canoe { .. } => (5.8 + 0.9 * walk, 19. + 3. * walk),
            Self::Other => {
                *rate = 0.;
                let step = (error * (1. - (-12. * dt).exp())).clamp(-6. * dt, 6. * dt);
                return (step, error);
            }
        };
        if error.abs() > PI - 0.025 && rate.abs() > 0.1 {
            error = error.abs().copysign(*rate);
        }
        // Limit look-ahead so a long turn doesn't build up momentum
        // that would overshoot its final heading.
        let range = 2. * limit / frequency;
        let step = approach(0., rate, error.clamp(-range, range), frequency, dt)
            .clamp(-limit * dt, limit * dt);
        *rate = rate.clamp(-limit, limit);
        if error.abs() < 0.0004 && rate.abs() < 0.008 {
            *rate = 0.;
            (error, error)
        } else {
            (step, error)
        }
    }
}

/// Exact critically damped step, including any speed carried from the
/// preceding input. The same response drives steering and gait weights.
pub(super) fn approach(value: f32, rate: &mut f32, goal: f32, frequency: f32, dt: f32) -> f32 {
    let offset = value - goal;
    let slope = *rate + frequency * offset;
    let decay = (-frequency * dt).exp();
    *rate = (*rate - frequency * slope * dt) * decay;
    goal + (offset + slope * dt) * decay
}
