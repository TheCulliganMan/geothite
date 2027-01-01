//! A field step keeps its support point as the stride changes, then
//! releases the correction during swing. Coordinates are in the actor's
//! local XZ plane, in units of the reference character.

use std::f32::consts::{PI, TAU};

use bevy::math::{Vec2, Vec3};

use super::{STANCE_HALF_WIDTH, cycle_distance, stance_fraction, step};

// Midstance stays on the same beat as the walk blends into a run.
const MIDSTANCE: f32 = 0.27;

#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) phase: f32,
    pub(crate) arc: f32,
    pub(crate) run: f32,
    pub(crate) walk: f32,
    pub(crate) width: f32,
    pub(crate) stride: f32,
    pub(crate) compression: f32,
    pub(crate) travel: Vec2,
    pub(crate) turn: f32,
    pub(crate) lead: f32,
    pub(crate) stopping: bool,
    pub(crate) flight: Option<f32>,
}

#[derive(Default, Clone, Copy)]
struct Shoe {
    // Residual contact lock, independent of the direction of the swing.
    offset: Vec2,
    yaw: f32,
    // Forward placement and sole height can settle at different times.
    blend: Option<Vec2>,
    clearance: f32,
    // How much of the standing shoe's stagger and turnout to carry through push-off.
    from_rest: f32,
}

#[derive(Clone, Copy)]
struct Sweep {
    axis: Vec2,
    width: f32,
}

impl Sweep {
    // The outside shoe can reach along the cut. Keep the inside shoe
    // on its own side of the knee even on a full reversal.
    fn offset(self, sign: f32, length: f32) -> Vec2 {
        let lateral = (self.axis.x * length * sign).clamp(-0.042, 0.116);
        Vec2::new(sign * lateral, (self.axis.y - 1.) * length)
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Footwork {
    shoes: [Shoe; 2],
    sweep: Option<Sweep>,
    compression: f32,
    phase_offset: f32,
    pub(super) brisk_walk: f32,
    pub(super) coast: f32,
    pub(super) load: f32,
    pub(super) shift: f32,
    pub(super) steer: f32,
    pub(super) corner: f32,
    pub(super) backstep: f32,
}

pub(super) fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Keep the center of support at the same point in the stride as
// the run blend changes. Compress only the time on the ground, retaining
// the full anatomical sweep. The return meets both contacts at the exact
// speed of the planted sole without overshooting the original trajectory.
fn timing(phase: f32, run: f32, compression: f32) -> f32 {
    let half = 0.5 * stance_fraction(run);
    let center = (phase / TAU - MIDSTANCE + 0.5).rem_euclid(1.) - 0.5;
    let support = half / compression;
    let distance = center.abs();
    let offset = if distance <= support {
        distance * compression
    } else {
        let t = (distance - support) / (0.5 - support);
        let slope = compression * (0.5 - support) / (0.5 - half);
        let extra = slope - 1.;
        let progress = t + extra * t * (1. - t).powi(2) / (1. + 5. * extra * t);
        half + (0.5 - half) * progress
    };
    (half + offset.copysign(center)).rem_euclid(1.) * TAU
}

impl Footwork {
    pub(super) fn active(&self) -> bool {
        self.sweep.is_some()
    }

    pub(super) fn aligned_phase(&self, phase: f32) -> f32 {
        (phase + self.phase_offset).rem_euclid(TAU)
    }

    /// A very slow first step can outlast the upper body's blend from idle.
    pub(crate) fn needs_stance(&self) -> bool {
        self.shoes.iter().any(|shoe| shoe.from_rest > 0.)
    }

    // The contact tracker turns the neutral ankle about the root. Carry
    // the extra displacement of the character's idle stance through the
    // same turn in world proportions, including the model's width scale.
    pub(super) fn standing_anchor(&self, side: usize, units: f32, ankle: Vec3) -> Vec3 {
        let Some(sweep) = self.sweep else { return ankle };
        let sign = if side == 0 { 1. } else { -1. };
        let neutral = sign * STANCE_HALF_WIDTH * units;
        let shift = Vec2::new((ankle.x - neutral) * sweep.width, ankle.z);
        let turned = Vec2::from_angle(-self.shoes[side].yaw).rotate(shift);
        Vec3::new(neutral + turned.x / sweep.width, ankle.y, turned.y)
    }

    pub(super) fn torso_phase(self, phase: f32, run: f32) -> f32 {
        if !self.active() { return phase; }
        phase - 0.16 * TAU * run + self.coast
    }

    pub(super) fn phase(self, visual: f32, contact: f32, run: f32, side: usize) -> f32 {
        if !self.active() {
            return super::sole_phase(visual, contact, run, side);
        }
        let shift = side as f32 * PI;
        let current = timing(contact + shift, run, self.compression);
        if contact == visual || current <= TAU * stance_fraction(run) {
            return current;
        }
        let earlier = timing(visual + shift, run, self.compression);
        let lag = (current - earlier).rem_euclid(TAU);
        // Sparse publications can span an entire support interval. Never
        // reverse the swinging shoe into the previous stance.
        let remaining = current - TAU * stance_fraction(run);
        let t = remaining / (TAU * (1. - stance_fraction(run)));
        current - remaining.min(lag) * (PI * t).sin().powi(2)
    }

    /// A swinging shoe can still be between published steps. Redirect
    /// its actual reach, keeping the last planted correction separate.
    pub(super) fn placement(self, side: usize, units: f32, length: f32) -> (Vec3, f32) {
        let shoe = self.shoes[side];
        let mut offset = shoe.offset;
        if let Some(sweep) = self.sweep {
            let sign = if side == 0 { 1. } else { -1. };
            offset += sweep.offset(sign, length) / Vec2::new(sweep.width, 1.);
        }
        (Vec3::new(offset.x, 0., offset.y) * units, shoe.yaw)
    }

    /// At field speeds a whole contact can last under four frames.
    /// Let the heel start softening just before the plant and let the
    /// toe finish rolling after release. Keep the same ground velocity.
    pub(super) fn roll(
        self,
        contact: f32,
        side: usize,
        run: f32,
        lift: f32,
        pitch: f32,
    ) -> (f32, f32) {
        if self.compression <= 1. && self.backstep == 0. {
            return (lift, pitch);
        }
        let center = (contact / TAU + side as f32 * 0.5 - MIDSTANCE + 0.5).rem_euclid(1.) - 0.5;
        let half = 0.5 * stance_fraction(run) / self.compression.max(1.);
        let fast = ease((self.compression - 1.) / 1.8);
        let heel = 1. - ease((center + half + 0.017) / 0.053);
        let toe = ease((center + 0.016) / (half + 0.049));
        let rocking = -0.12 * heel + (0.42 + 0.12 * run) * toe;
        let influence = fast * (1. - ease((center.abs() - half) / 0.090));
        // A compressed plant ends well before the nominal toe-off.
        // Lift from that actual release and hold the heel clear until
        // the last part of the approach. A low sliding sole reads as a
        // second planted foot moving in the wrong direction.
        let swing = ((center.abs() - half) / (0.5 - half)).clamp(0., 1.);
        let up = ease(swing / if center > 0. { 0.43 } else { 0.68 });
        let clearance = lift + self.brisk_walk * (0.095 * up - lift);
        let roll = pitch + influence * (rocking - pitch);
        // A short backward step touches on the ball of the foot. Let
        // the heel take the load, then level the shoe before push-off.
        let brace = 0.23 * (1. - ease((center + half + 0.029) / (half + 0.045)));
        let near = 1. - ease((center.abs() - half) / 0.14);
        (clearance, roll + self.backstep * near * (brace - roll))
    }

    // The root starts at full speed. Get the shoes under it before
    // the slower blend of the shoulders and pack finishes.
    fn step_weight(self, weight: f32) -> f32 {
        weight + weight * (1. - weight) * self.brisk_walk
    }

    pub(super) fn landing(self, side: usize, weight: f32) -> (Vec2, f32, f32) {
        let shoe = self.shoes[side];
        let blend = shoe.blend.unwrap_or(Vec2::splat(self.step_weight(weight)));
        (blend, shoe.clearance, shoe.from_rest)
    }
}

#[derive(Default)]
struct Contact {
    planted: bool,
    from_rest: bool,
    position: Vec2,
    yaw: f32,
    release: Vec2,
    release_yaw: f32,
}

impl Contact {
    fn follow(
        &mut self,
        frame: &Frame,
        side: usize,
        phase: f32,
        steer: f32,
        corner: f32,
        sweep: Sweep,
    ) -> Shoe {
        let sign = if side == 0 { 1. } else { -1. };
        let (z, _, _) = step(phase, frame.run);
        let length = z * frame.stride;
        let stance = stance_fraction(frame.run);
        let t = phase / TAU;
        let planted = t <= stance && frame.flight.is_none();
        let open = Vec2::X * (sign * 0.033 * corner);
        let shift = sweep.offset(sign, length);
        let lateral = sign * (open.x + shift.x);
        let base = Vec2::new(sign * STANCE_HALF_WIDTH * frame.width, length);
        let goal = base + open + shift;
        let heading = 0.72 * steer;
        // Undo the actual root change, including turn, while the supporting
        // foot rolls. Drop the lock if a publication skipped a whole step.
        if planted && self.planted && frame.arc < PI * 0.96 {
            let fixed = Vec2::from_angle(frame.turn).rotate(self.position) - frame.travel;
            let delta = fixed - goal;
            // On a reversal the root can outrun the leg. Allow a small
            // release before the thigh crosses the opposite knee.
            self.release = delta.clamp_length_max(0.095);
            self.release.x = sign * (sign * self.release.x).max(-0.052 - lateral + 0.022 * corner);
            self.release_yaw = (self.yaw - frame.turn - heading).clamp(-0.45, 0.45);
        }
        if (planted && (!self.planted || frame.arc >= PI * 0.96))
            || frame.flight.is_some_and(|p| p >= 0.5)
        {
            self.from_rest = false;
            self.release = Vec2::ZERO;
            self.release_yaw = 0.;
        }
        // Fade any last correction from the push-off shoe by the apex.
        // Switching to the unwarped cycle here would shift torso phase
        // by nearly a sixth of a turn on both takeoff and landing.
        let push_off = frame.flight.map_or(1., |p| 1. - ease(2. * p));
        let hold = push_off * (1. - ease((t - stance) / ((1. - stance) * 0.66)));
        self.position = goal + self.release * hold;
        self.yaw = heading + self.release_yaw * hold;
        self.planted = planted;
        let offset = (open + self.release * hold) / Vec2::new(frame.width, 1.);
        Shoe {
            offset,
            yaw: self.yaw,
            from_rest: if self.from_rest { hold } else { 0. },
            ..Default::default()
        }
    }
}

#[derive(Default)]
pub(crate) struct Tracker {
    contact: [Contact; 2],
    pose: Footwork,
    weight: f32,
    stop_blend: [Vec2; 2],
    stop_time: f32,
    first: usize,
    rate: f32,
    steering: f32,
    direction: Option<Vec2>,
}

impl Tracker {
    /// The free leg that is already moving toward the next contact.
    pub(crate) fn next_landing(&self) -> usize {
        self.first
    }

    pub(crate) fn advance(&mut self, frame: Frame, dt: f32) -> Footwork {
        if frame.walk == 0. || dt > 0.18 {
            *self = Self::default();
            return self.pose;
        }
        if frame.stopping && self.weight > 0. {
            return self.land(&frame, dt);
        }
        self.stop_time = 0.;
        // Leave a settled stance over one shoe. The other is already
        // free to swing. Preserve the distance clock and the leading side
        // across short pauses, speed changes and connected maps.
        let starting = self.weight == 0. && frame.walk < 1. && frame.flight.is_none();
        if starting {
            self.pose.phase_offset = MIDSTANCE * TAU - (frame.phase - frame.arc).rem_euclid(PI);
        }
        // Use the room left in a quick walking stride before shortening
        // contact. Limit the fore/aft reach to 0.30 on either side of
        // the ankle. Length and time grow together so a plant stays put.
        let brisk = ease((frame.compression - 1.) / 2.);
        let span = cycle_distance(frame.run) * stance_fraction(frame.run);
        let extension = 1. + brisk * (1. - ease(frame.run)) * (0.60 / span - 1.);
        self.pose.compression = (frame.compression / extension).max(1.);
        self.pose.brisk_walk = ease((self.pose.compression - 1.) / 1.8) * (1. - ease(frame.run));
        self.weight = self.pose.step_weight(frame.walk);
        // The actor can be travelling sideways during a cut, or even
        // backwards on the first few frames of a reversal. Step shorter,
        // lower the hips and aim the free shoe into the new direction.
        let travel = frame.travel.normalize_or_zero();
        let corner = if travel == Vec2::ZERO {
            self.pose.corner
        } else {
            (1. - travel.y).clamp(0., 1.)
        };
        self.pose.corner += (corner - self.pose.corner) * (1. - (-20. * dt).exp());
        let turn = frame.lead * 0.84 + 0.34 * travel.x;
        self.steering += (turn - self.steering) * (1. - (-22. * dt).exp());
        self.pose.steer = self.steering;
        // Carry the last step into the new hip frame. When the input
        // reverses, let the stride shorten through zero, then open out
        // along the new path. Neither the knee nor the shoe turns 180°.
        let carry = Vec2::from_angle(frame.turn).rotate(self.direction.unwrap_or(Vec2::Y));
        let direction = if travel == Vec2::ZERO {
            carry
        } else if starting {
            travel
        } else {
            carry.lerp(travel, 1. - (-26. * dt).exp())
        };
        self.direction = Some(direction);
        self.pose.backstep = ease(-direction.y / 0.65);
        let sweep = Sweep {
            axis: Vec2::new(
                0.76 * direction.x + 0.24 * self.steering.sin(),
                direction.y.max(-0.65) * extension,
            ),
            width: frame.width,
        };
        self.pose.sweep = Some(sweep);
        self.pose.coast *= (-20. * dt).exp();
        self.pose.load *= (-22. * dt).exp();
        self.pose.shift *= (-18. * dt).exp();
        let mut priority = [0.; 2];
        let contact = self.pose.aligned_phase(frame.phase);
        for (side, pin) in self.contact.iter_mut().enumerate() {
            let beat = contact + side as f32 * PI;
            let phase = timing(beat, frame.run, self.pose.compression);
            // A departure can also turn. Supply the standing anchor so
            // the very first frame compensates for both yaw and travel.
            if starting && frame.arc < PI * 0.5 && phase <= TAU * stance_fraction(frame.run) {
                let sign = if side == 0 { 1. } else { -1. };
                pin.position = Vec2::X * (sign * STANCE_HALF_WIDTH * frame.width);
                pin.planted = true;
                pin.from_rest = true;
            }
            let mut next = pin.follow(
                &frame, side, phase, self.steering, self.pose.corner, sweep,
            );
            let previous = self.pose.shoes[side];
            // Blending a loaded ankle toward idle cancels part of its
            // backward travel. Only the free leg can ease into the stride.
            if pin.planted {
                next.blend = Some(Vec2::ONE);
            } else if let Some(blend) = previous.blend {
                let follow = 1. - (-28. * dt).exp();
                let stride = Vec2::splat(self.weight);
                let delta = (blend - stride) * (1. - follow);
                if delta.abs().max_element() > 0.001 {
                    next.blend = Some(stride + delta);
                    next.clearance = previous.clearance * (1. - follow);
                }
            }
            self.pose.shoes[side] = next;
            priority[side] = if pin.planted { -1. } else { phase };
        }
        // Land the airborne shoe first. In flight the leg further through
        // its return reaches the ground before the one trailing behind it.
        self.first = usize::from(priority[1] > priority[0]);
        if dt > 0. && frame.arc > 0. {
            self.rate = (frame.arc / dt).min(16.);
        }
        self.pose
    }

    fn land(&mut self, frame: &Frame, dt: f32) -> Footwork {
        if self.stop_time == 0. {
            self.stop_blend = self.pose.shoes.map(|shoe| {
                shoe.blend.unwrap_or(Vec2::splat(self.weight))
            });
        }
        self.stop_time += dt;
        let t = self.stop_time;
        // Let the upper body finish its arc. This never adds any travel
        // to the actor, the distance clock, or the supporting foot.
        self.pose.coast = self.rate * t * (-11. * t).exp();
        self.pose.load = ease(t / 0.11) * (1. - ease((t - 0.11) / 0.19)) * self.weight;
        let side = if self.first == 0 { 1. } else { -1. };
        self.pose.shift = side * 0.017 * self.pose.load;
        self.pose.corner *= (-14. * dt).exp();
        self.pose.backstep *= (-17. * dt).exp();
        self.direction = None;
        self.steering *= (-16. * dt).exp();
        self.pose.steer = self.steering;
        for (side, shoe) in self.pose.shoes.iter_mut().enumerate() {
            // A pivot can start while the weight is still coming off the
            // running leg. Hold that footprint until the standing pivot
            // controls the ankle, with the same limit as a running cut.
            let pin = &mut self.contact[side];
            let yaw = (shoe.yaw - frame.turn).clamp(-0.72, 0.72);
            let fixed = Vec2::from_angle(shoe.yaw - yaw).rotate(pin.position);
            shoe.offset += (fixed - pin.position) / Vec2::new(frame.width, 1.);
            shoe.yaw = yaw;
            pin.position = fixed;
            if t > 0.047 || side == self.first {
                pin.planted = false;
                pin.from_rest = false;
            }
            pin.release = Vec2::ZERO;
            pin.release_yaw = 0.;
            // Land the leading heel ahead of the hips. Accept weight on
            // that foot until the trailing leg catches up, then take the
            // short closing step back to the character's standing pose.
            let (placement, height, lift) = if side == self.first {
                let down = ease(t / 0.092);
                let close = ease((t - 0.176) / 0.125);
                (1. - 0.55 * down - 0.45 * close, 1. - down, 0.020 * 4. * close * (1. - close))
            } else {
                let step = ease((t - 0.047) / 0.138);
                (1. - step, 1. - step, 0.022 * 4. * step * (1. - step))
            };
            shoe.blend = Some(Vec2::new(placement, height) * self.stop_blend[side]);
            shoe.clearance = self.stop_blend[side].y * lift;
        }
        // Decaying sway must not retain an old gait after a long stop.
        if frame.walk < 0.001 {
            self.rate = 0.;
        }
        self.pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortening_support_preserves_the_speed_of_a_planted_shoe() {
        for run in [0., 0.35, 0.8, 1.] {
            for compression in [1., 2.5, 5.] {
                let stride = crate::human_locomotion::cycle_distance(run) * compression;
                let position = |t| step(timing(TAU * t, run, compression), run);
                let (before, height, _) = position(0.26);
                let (after, next_height, _) = position(0.28);
                assert_eq!(height, 0.);
                assert_eq!(next_height, 0.);
                assert!((before - after - 0.02 * stride).abs() < 1e-5);
            }
        }
    }

    fn walking_frame() -> Frame {
        Frame {
            phase: 0.24 * TAU,
            arc: 0.16,
            run: 0.,
            walk: 1.,
            width: 0.91,
            stride: 1.,
            compression: 1.,
            travel: Vec2::ZERO,
            turn: 0.,
            lead: 0.,
            stopping: false,
            flight: None,
        }
    }

    #[test]
    fn first_push_holds_through_a_turn_and_a_one_tick_stop() {
        let mut tracker = Tracker::default();
        let dt = 1. / 60.;
        let mut frame = Frame {
            phase: 0.24,
            arc: 0.24,
            walk: 0.10,
            travel: Vec2::new(0.015, 0.113),
            compression: 4.15,
            turn: 0.07,
            ..walking_frame()
        };
        let first = tracker.advance(frame, dt);
        let contact = tracker.contact[0].position;
        let anchored = Vec2::from_angle(-frame.turn).rotate(contact + frame.travel);
        let neutral = Vec2::X * (STANCE_HALF_WIDTH * frame.width);
        assert!(anchored.abs_diff_eq(neutral, 1e-5));
        let idle = Vec3::new(0.097, 0.07, -0.084);
        let scaled = |v: Vec3| Vec2::new(v.x * frame.width, v.z);
        let stagger = scaled(first.standing_anchor(0, 1., idle)) - neutral;
        let shoe = Vec2::from_angle(-frame.turn).rotate(contact + stagger + frame.travel);
        assert!(shoe.abs_diff_eq(scaled(idle), 1e-5));
        assert!((first.shoes[0].yaw + frame.turn).abs() < 1e-5);
        assert_eq!(first.landing(0, frame.walk), (Vec2::ONE, 0., 1.));
        assert_eq!(tracker.next_landing(), 1);

        frame.stopping = true;
        frame.arc = 0.;
        frame.travel = Vec2::ZERO;
        frame.turn = 0.;
        let stopped = tracker.advance(frame, dt);
        assert_eq!(stopped.landing(0, frame.walk), first.landing(0, frame.walk));
        assert!(tracker.contact[0].position.abs_diff_eq(contact, 1e-5));
    }

    #[test]
    fn brisk_walk_alternates_loaded_shoes_without_replaying_a_held_step() {
        let mut tracker = Tracker::default();
        let mut frame = Frame { compression: 4.18, arc: TAU / 26., ..walking_frame() };
        let distance = cycle_distance(0.) * frame.compression / 26.;
        frame.travel = Vec2::Y * distance;
        let mut contacts = [0; 2];
        for tick in 0..26 {
            frame.phase = (MIDSTANCE + tick as f32 / 26.) * TAU;
            let feet = tracker.advance(frame, 1. / 60.);
            let contact = feet.aligned_phase(frame.phase);
            for (side, count) in contacts.iter_mut().enumerate() {
                if !tracker.contact[side].planted {
                    continue;
                }
                *count += 1;
                let phase = feet.phase(contact - frame.arc, contact, frame.run, side);
                let (reach, lift, _) = step(phase, frame.run);
                let (offset, _) = feet.placement(side, 1., reach);
                let beat = (tick + 26 - 13 * side + 13) % 26;
                let expected = (13. - beat as f32) * distance;
                assert!((reach + offset.z - expected).abs() < 1e-5);
                assert_eq!(lift, 0.);
            }
        }
        assert!(contacts.iter().all(|&count| count >= 5), "{contacts:?}");
    }

    #[test]
    fn a_cut_keeps_the_footprint_then_releases_it_on_the_return() {
        let mut frame = walking_frame();
        let mut tracker = Tracker::default();
        tracker.advance(frame, 0.016);
        let first = tracker.contact[0].position;
        frame.phase += 0.026 * TAU;
        frame.turn = 0.077;
        frame.travel = Vec2::new(0.012, 0.024);
        let inverse = Vec2::from_angle(-frame.turn);
        let travel = frame.travel;
        let current = tracker.advance(frame, 0.016);
        let position = inverse.rotate(tracker.contact[0].position + travel);
        assert!(position.abs_diff_eq(first, 1e-5));
        assert!((current.shoes[0].yaw + 0.077).abs() < 1e-5);
        frame.turn = 0.;
        frame.phase = 0.91 * TAU;
        // A free shoe still opens into the turn. Compare it with the
        // same trajectory without a previous footprint to hold.
        let mut free = Tracker {
            pose: current,
            steering: tracker.steering,
            direction: tracker.direction,
            ..Default::default()
        };
        let desired = free.advance(frame, 0.016);
        let released = tracker.advance(frame, 0.016);
        assert!(!tracker.contact[0].planted);
        let reach = step(frame.phase, frame.run).0 * frame.stride;
        let (offset, yaw) = released.placement(0, 1., reach);
        assert!(yaw > 0.);
        assert_eq!((offset, yaw), desired.placement(0, 1., reach));
    }
}
