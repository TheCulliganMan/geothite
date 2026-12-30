//! A short path between source ticks, and local momentum left by the blade.
//! Positions are in the retained terrain's source cells (+X east, +Y south).
use bevy::prelude::{Vec2, Vec3, Vec3Swizzles, Vec4};
use crystal_render_api::VisualWorldFrame;

use super::{Field, SAMPLES};
use crate::water_surface;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CanoeContact {
    pub center: Vec2,
    pub forward: Vec2,
    pub scale: f32,
    /// XY at the waterline, Z submerged length in character units.
    pub blade: Option<Vec3>,
}

impl CanoeContact {
    pub(crate) fn shift(&mut self, by: Vec2) {
        self.center += by;
        if let Some(blade) = &mut self.blade {
            *blade += by.extend(0.);
        }
    }

    fn between(self, next: Self, t: f32) -> Self {
        let blade = match (self.blade, next.blade) {
            (Some(a), Some(b)) => Some(a.lerp(b, t)),
            (a, b) => {
                if t < 0.5 {
                    a
                } else {
                    b
                }
            }
        };
        Self {
            center: self.center.lerp(next.center, t),
            forward: self.forward.lerp(next.forward, t).normalize_or_zero(),
            scale: next.scale,
            blade,
        }
    }
}

#[derive(Default)]
pub(super) struct Track {
    last: Option<CanoeContact>,
    path: Vec<(f32, CanoeContact)>,
    duration: f32,
}

impl Track {
    // Gather poses at display cadence, including brief intersections between
    // source callbacks. No displacement is integrated on the display clock.
    pub(super) fn observe(&mut self, pose: Option<CanoeContact>, dt: f32) {
        let old = self.last;
        self.last = pose;
        let Some((a, b)) = old.zip(pose) else {
            self.clear();
            return;
        };
        let jump = a.center.distance(b.center);
        if !dt.is_finite()
            || dt <= 0.
            || dt > 0.18
            || self.duration + dt > 0.45
            || !jump.is_finite()
            || jump > (dt * 34. + 0.35).min(3.5)
            || a.forward.dot(b.forward) < -0.25
            || self.path.len() >= 64
        {
            self.clear();
            return;
        }
        if self.path.is_empty() {
            self.path.push((0., a));
        }
        self.duration += dt;
        self.path.push((self.duration, b));
    }

    pub(super) fn clear(&mut self) {
        self.path.clear();
        self.duration = 0.;
    }

    pub(super) fn center(&self) -> Option<Vec2> {
        self.last.map(|pose| pose.center)
    }

    pub(super) fn blade(&self, field: &Field) -> Option<Vec4> {
        let pose = self.last?;
        let blade = pose.blade?;
        if !field.wet_at(blade.xy()) {
            return None;
        }
        // Negative W distinguishes the immediate wet edge from a swimmer.
        // The grid owns the entire trailing disturbance, including release.
        let direction = -pose.forward;
        Some(blade.extend(-5. - direction.y.atan2(direction.x)))
    }

    fn sample(&self, t: f32) -> CanoeContact {
        let i = self
            .path
            .partition_point(|(at, _)| *at < t)
            .clamp(1, self.path.len() - 1);
        let (start, a) = self.path[i - 1];
        let (end, b) = self.path[i];
        a.between(b, ((t - start) / (end - start)).clamp(0., 1.))
    }

    pub(super) fn drive(
        &self,
        field: &mut Field,
        frame: &VisualWorldFrame,
        tick: usize,
        count: usize,
    ) {
        if self.path.len() < 2 {
            return;
        }
        let dt = self.duration / count as f32;
        let start = tick as f32 * dt;
        let end = start + dt;
        let a = self.sample(start);
        let b = self.sample(end);
        let travel = b.center - a.center;
        let current = water_surface::current(frame, b.center) * 1.35;
        // Swept footprints avoid a row of dots at fast paddling speeds.
        let speed = (travel / dt - current).length();
        let distance = travel.length();
        if distance > 0.001 && speed > 0.08 {
            let steps = (distance / 0.38).ceil().clamp(1., 10.) as usize;
            let load = (speed / 13.).min(1.) * (distance / steps as f32 / 0.38).min(1.);
            for i in 1..=steps {
                let pose = a.between(b, i as f32 / steps as f32);
                let axis = pose.forward * pose.scale;
                let side = axis.perp();
                let bow = pose.center + axis * 0.88;
                let stern = pose.center - axis * 0.86;
                // A raised pressure face and the return flow down each
                // shoulder. The narrower stern closes toward the keel.
                for s in [-1., 1.] {
                    field.push(
                        bow + side * (s * 0.125),
                        side * s - axis * 0.24,
                        0.50,
                        load * 0.017,
                    );
                    field.push(
                        stern + side * (s * 0.105),
                        -side * s - axis * 0.52,
                        0.47,
                        load * 0.014,
                    );
                }
            }
        }

        // A whole pull can fit between two callbacks. Use the deepest
        // intersection for force and the last wet one for the release.
        // Keeping just the deepest point pins the curl midway up the blade path.
        let mut contacts = a
            .blade
            .into_iter()
            .chain(
                self.path
                    .iter()
                    .filter(|(t, _)| *t > start && *t < end)
                    .filter_map(|(_, pose)| pose.blade),
            )
            .chain(b.blade)
            .filter(|point| field.wet_at(point.xy()));
        let Some(from) = contacts.next() else {
            return;
        };
        let (blade, immersion) = contacts.fold((from, from.z), |(_, depth), point| {
            (point, depth.max(point.z))
        });
        let depth = (immersion / 0.115).clamp(0., 1.);
        // Transfer the sweep relative to the hull as well as the blade's
        // slip through the current. A planted blade can have little slip.
        let slip = (blade.xy() - from.xy()) / dt - current;
        let sweep = slip - travel / dt;
        let catch = a.blade.is_none();
        let load = (sweep.length() * 0.13 + slip.length() * 0.045 + if catch { 0.7 } else { 0. })
            .min(1.)
            * depth.sqrt();
        let push = (sweep + slip * 0.26 - b.forward * 2.8).normalize_or_zero();
        let stride = from.xy().distance(blade.xy());
        let samples = (stride / 0.32).ceil().clamp(1., 8.) as usize;
        for i in 1..=samples {
            let point = from.xy().lerp(blade.xy(), i as f32 / samples as f32);
            field.push(point, push, 0.47, load * 0.044);
        }
        if b.blade.is_none() {
            let side = (blade.xy() - b.center).perp_dot(b.forward).signum();
            field.wake.release(blade.xy(), push, current, side, depth);
        }
    }
}

// At most four recent blade releases carry horizontal momentum. The
// full grid only needs the existing vertical velocity and two heights.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Curl {
    center: Vec2,
    velocity: Vec2,
    arm: Vec2,
    turn: f32,
    energy: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Wake {
    curls: [Curl; 4],
    cursor: usize,
}

impl Wake {
    fn release(&mut self, point: Vec2, push: Vec2, current: Vec2, side: f32, depth: f32) {
        self.curls[self.cursor] = Curl {
            center: point,
            velocity: push * 0.105 + current * 0.038,
            arm: push * 0.22,
            turn: side * 0.66,
            energy: 0.016 + 0.012 * depth,
        };
        self.cursor = (self.cursor + 1) % self.curls.len();
    }

    pub(super) fn shift(&mut self, by: Vec2) {
        for curl in &mut self.curls {
            curl.center += by;
        }
    }
}

impl Field {
    fn wet_at(&self, point: Vec2) -> bool {
        let p = ((point - self.origin.as_vec2()) * SAMPLES as f32).floor();
        p.min_element() >= 0.
            && p.x < self.width as f32
            && p.y < self.height as f32
            && self.wet[p.y as usize * self.width + p.x as usize]
    }

    // Move water between two neighboring patches, rather than continuously
    // adding volume. The application point itself must be in the wet domain.
    fn push(&mut self, point: Vec2, direction: Vec2, radius: f32, strength: f32) {
        if strength <= 0.0001 || !self.wet_at(point) {
            return;
        }
        let offset = direction.normalize_or_zero() * (radius * 0.52);
        if self.wet_at(point + offset) && self.wet_at(point - offset) {
            self.add_drop(point + offset, radius, strength);
            self.add_drop(point - offset, radius, -strength);
            self.active = self.lifetime;
        }
    }

    pub(super) fn drift(&mut self) {
        for i in 0..self.wake.curls.len() {
            let mut curl = self.wake.curls[i];
            if curl.energy < 0.001 {
                continue;
            }
            curl.center += curl.velocity;
            curl.arm = Vec2::from_angle(curl.turn).rotate(curl.arm);
            if self.wet_at(curl.center) {
                self.push(
                    curl.center + curl.arm,
                    curl.arm.perp() * curl.turn,
                    0.38,
                    curl.energy,
                );
                curl.velocity *= 0.84;
                curl.energy *= 0.73;
            } else {
                curl.energy = 0.;
            }
            self.wake.curls[i] = curl;
        }
    }
}
