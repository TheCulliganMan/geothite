//! Bicycle dynamics in the unscaled space of the frame. Wheel travel is
//! measured, while the freewheel lets cadence and load settle separately.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Quat, Vec2, Vec3};
use bevy::prelude::Transform;

use super::{WHEEL_HEIGHT, pedal_center};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Ride {
    pub(crate) crank: f32,
    pub(super) wheel: f32,
    pub(super) steer: f32,
    pub(crate) bank: f32,
    rate: f32,
    pub(super) effort: f32,
    brake: f32,
    lead: f32,
    seated: f32,
    left_down: bool,
}

fn response(value: f32, goal: f32, speed: f32, dt: f32) -> f32 {
    let next = goal + (value - goal) * (-speed * dt).exp();
    if (next - goal).abs() < 0.0001 { goal } else { next }
}

impl Ride {
    pub(crate) const TRANSFER_TIME: f32 = 0.216;

    /// Bring the step-through frame up under the hands before the
    /// push off. Retain it until the free shoe leaves the pedal.
    pub(crate) fn opacity(seconds: f32, boarding: bool) -> f32 {
        let t = seconds / Self::TRANSFER_TIME;
        let amount = if boarding { t / 0.43 } else { (0.76 - t) / 0.54 };
        let f = amount.clamp(0., 1.);
        f * f * (3. - 2. * f)
    }

    pub(crate) fn at_phase(crank: f32) -> Self {
        Self { crank, wheel: crank * 3.5, seated: 1., ..Self::default() }
    }

    /// Advance from the distance actually published by the field. Renders
    /// between publications carry the pedal stroke and steering through.
    pub(crate) fn advance(
        &mut self,
        distance: f32,
        speed: f32,
        traveling: bool,
        turn: f32,
        dt: f32,
        reduced: bool,
    ) {
        self.wheel = (self.wheel + distance / WHEEL_HEIGHT).rem_euclid(TAU);
        let pace = (speed / 8.).min(1.);
        let turn = if reduced { 0. } else { turn };
        let corner = (turn.abs() / 0.43).min(1.);
        self.lead = turn;
        self.steer = response(self.steer, turn * (0.55 - 0.20 * pace), 24., dt);
        let lean = if traveling { turn * 0.46 * pace } else { 0. };
        self.bank = response(self.bank, lean, 14., dt);
        // On release leave the lower foot on its pedal. Keep the same
        // supporting side through short taps, including interrupted starts.
        if self.seated == 1. {
            self.left_down = (self.crank + self.rate / 32.).sin() < 0.;
        }
        self.seated = if reduced {
            if traveling { 1. } else { 0. }
        } else if traveling {
            (self.seated + 5.5 * dt).min(1.)
        } else {
            (self.seated - 3.7 * dt).max(0.)
        };

        // Use a higher gear as speed rises. A stationary turn moves the
        // bar but never pushes a stopped rider around the crank.
        let cadence = (speed * 1.58).min(10.45);
        let target = if traveling {
            // On a hard corner, ease off on approach to the low outside
            // pedal. A missed window is preferable to reversing a stroke.
            let bottom = if turn > 0. { 3. * FRAC_PI_2 } else { FRAC_PI_2 };
            let ahead = (bottom - self.crank).rem_euclid(TAU);
            let approach = if ahead > 4.8 { 0. } else { (ahead * 1.85).min(1.) };
            cadence * (1. - corner * (1. - 0.62 * approach))
        } else {
            0.
        };
        // Integrate the exponential response exactly, including a short
        // follow-through on release. No large angular step on a restart.
        let frequency = if traveling { 14. } else { 32. };
        let next = response(self.rate, target, frequency, dt);
        let advance = target * dt + (self.rate - next) / frequency;
        self.crank = (self.crank + advance.max(0.)).rem_euclid(TAU);
        self.rate = next;

        let load = if traveling { (self.rate / 9.).min(1.) } else { 0. };
        let braking = if traveling { 0. } else { self.effort };
        self.brake = response(self.brake, braking, 16., dt);
        self.effort = response(self.effort, load, 10., dt);
        if reduced {
            self.bank = 0.;
            self.steer = 0.;
            self.brake = 0.;
            self.effort = 0.;
        }
    }

    pub(super) fn handlebar(self) -> Quat {
        Quat::from_rotation_y(self.steer)
    }

    /// Roll around the ball of the foot. The heel drops as the rider
    /// loads the forward pedal, then lifts through the return. A freewheel
    /// or a stop settles both platforms back to level.
    pub(super) fn platform(self, side: usize) -> Transform {
        let sign = if side == 0 { 1. } else { -1. };
        let (sin, cos) = self.crank.sin_cos();
        let pitch = self.effort * (0.04 + sign * (0.064 * sin - 0.103 * cos));
        Transform::from_translation(pedal_center(self.crank, side))
            .with_rotation(Quat::from_rotation_x(pitch))
    }

    fn standing(self) -> f32 {
        let t = 1. - self.seated;
        t * t * (3. - 2. * t)
    }

    fn support(self) -> f32 {
        if self.left_down { 1. } else { -1. }
    }

    /// Swing one shoe out past the pedal, then plant its toe on the road.
    /// The rear of the sole rises about that contact as the rider pushes off.
    pub(crate) fn brace(self, side: usize) -> f32 {
        if side == usize::from(!self.left_down) { self.standing() } else { 0. }
    }

    pub(super) fn hips(self) -> Vec3 {
        let power = self.crank - 0.43;
        let seat = super::SADDLE + Vec3::new(
            0.009 * self.effort * power.cos() - 0.035 * self.bank,
            0.038 + 0.009 * self.effort * power.cos().powi(2),
            0.012 * self.effort - 0.027 * self.brake,
        );
        let weight = self.standing();
        // Clear the nose of the saddle before settling over a foot.
        let mut hips = seat.lerp(Vec3::new(0.048 * self.support(), 0.466, 0.020), weight);
        hips.y += 0.034 * (4. * weight * (1. - weight));
        hips
    }

    /// Counterbalance each downstroke at the shoulders. Keep the horizon
    /// level as the rider looks into the bend ahead of the steering column.
    pub(super) fn upper_body(self) -> (Quat, Quat, Quat) {
        let push = self.effort * (self.crank - 0.6).cos();
        let load = self.standing() * self.support();
        let lean = 0.50 + 0.085 * self.effort - 0.060 * self.brake - 0.293 * self.standing();
        let spine = Quat::from_rotation_x(0.31 * lean);
        let chest = Quat::from_rotation_y(0.38 * self.lead - 0.044 * push - 0.074 * load)
            * Quat::from_rotation_z(0.19 * self.bank + 0.037 * push + 0.072 * load)
            * Quat::from_rotation_x(lean);
        let gaze = Quat::from_rotation_z(0.86 * self.bank)
            * Quat::from_rotation_y(0.94 * self.lead)
            * Quat::from_rotation_x(-0.045 * self.effort + 0.052 * self.brake);
        (spine, chest, gaze * chest.inverse())
    }

    pub(crate) fn follow_through(self) -> (Vec2, Vec2) {
        let sway = |lag: f32| self.effort * (self.crank - lag).cos();
        let pack = Vec2::new(
            0.024 * sway(0.78).powi(2) - 0.055 * self.brake,
            0.031 * sway(1.04) - 0.12 * self.bank,
        );
        let hair = Vec2::new(
            0.21 * self.effort + 0.082 * sway(1.34).powi(2) - 0.14 * self.brake,
            0.068 * sway(1.45) - 0.46 * self.lead,
        );
        (pack, hair)
    }
}
