//! LCD pixel coordinates, positive Y down. The artwork shares every collider.

use std::f32::consts::TAU;

use bevy::math::Vec2;

const SCALE: f32 = 1024.0;
const RADIUS: f32 = 2.6;
const SUBSTEPS: usize = 4;

pub(super) type Point = (i32, i32);
pub(super) type Segment = (Point, Point);
pub(super) const SLINGS: [[Point; 3]; 2] = [
    [(18, 76), (31, 100), (18, 92)],
    [(95, 76), (82, 100), (95, 92)],
];
const PERIMETER: [Segment; 10] = [
    ((3, 84), (3, 24)),
    ((3, 24), (23, 4)),
    ((23, 4), (104, 4)),
    ((104, 4), (122, 32)),
    ((122, 32), (122, 131)),
    ((110, 36), (110, 131)),
    ((3, 84), (7, 101)),
    ((7, 101), (25, 117)),
    ((110, 84), (106, 101)),
    ((106, 101), (88, 117)),
];

const fn banked(banks: [Segment; 2]) -> [Segment; PERIMETER.len() + 2] {
    let mut rails = [banks[0]; PERIMETER.len() + 2];
    let (outside, inside) = rails.split_at_mut(PERIMETER.len());
    outside.copy_from_slice(&PERIMETER);
    inside.copy_from_slice(&banks);
    rails
}

// The launch gate and inlanes are common to all five playfields. A shot up
// the outside of Garden's freestanding left guide can loop behind the pops.
const FOUNDRY: [Segment; 12] = banked([((3, 29), (17, 40)), ((110, 36), (96, 43))]);
const GARDEN: [Segment; 12] = banked([((14, 28), (24, 40)), ((110, 61), (90, 68))]);
const RAPIDS: [Segment; 12] = banked([((3, 47), (25, 61)), ((110, 36), (91, 42))]);
const FORGE: [Segment; 12] = banked([((3, 45), (22, 62)), ((110, 45), (91, 62))]);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Layout {
    Lake,
    Foundry,
    Garden,
    Rapids,
    Forge,
}

impl Layout {
    pub(super) fn stars(self) -> [Point; 3] {
        match self {
            Self::Lake => [(33, 8), (56, 8), (79, 8)],
            Self::Foundry => [(25, 18), (56, 8), (88, 18)],
            Self::Garden => [(33, 19), (59, 9), (84, 18)],
            Self::Rapids => [(29, 9), (54, 18), (82, 10)],
            Self::Forge => [(22, 27), (56, 8), (91, 27)],
        }
    }

    pub(super) fn bumpers(self) -> [Point; 3] {
        match self {
            Self::Lake => [(29, 40), (84, 40), (56, 58)],
            Self::Foundry => [(29, 55), (84, 55), (56, 34)],
            Self::Garden => [(25, 58), (48, 36), (86, 50)],
            Self::Rapids => [(24, 35), (52, 47), (83, 59)],
            Self::Forge => [(39, 38), (74, 38), (56, 60)],
        }
    }

    pub(super) fn rails(self) -> &'static [Segment] {
        match self {
            Self::Lake => &PERIMETER,
            Self::Foundry => &FOUNDRY,
            Self::Garden => &GARDEN,
            Self::Rapids => &RAPIDS,
            Self::Forge => &FORGE,
        }
    }
}

fn point((x, y): Point) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

// Four ticks up, four at the stop and a damped spring return.
const LIFT: [f32; 16] = [
    0.0, 0.0, 0.24, 0.63, 0.91, 1.0, 1.0, 1.0, 1.0, 1.0, 0.91, 0.74, 0.52, 0.30, 0.13, 0.04,
];

pub(super) fn advance(frame: u8) -> u8 {
    if frame == 0 || usize::from(frame) + 1 == LIFT.len() {
        0
    } else {
        frame + 1
    }
}

/// Last four ticks before rest. The current swing must always finish.
pub(super) fn returning(frame: u8) -> bool {
    usize::from(frame) >= LIFT.len() - 4
}

pub(super) fn bat(side: usize, frame: u8) -> (Vec2, Vec2) {
    let sign = if side == 0 { 1.0 } else { -1.0 };
    let base = Vec2::new(56.5 - 31.5 * sign, 117.0);
    let y = 10.0 - 21.0 * LIFT[usize::from(frame)];
    (base, base + Vec2::new(sign * (625.0 - y * y).sqrt(), y))
}

// Quantize once per frame so clones, text turns and live LCD updates all use
// the same hashable state. Intermediate collision distances retain subpixels.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) struct Ball {
    position: [i32; 2],
    velocity: [i32; 2],
    gate_open: bool,
    quiet: u8,
    rally: u16,
    roll: u16,
}

impl Ball {
    pub(super) fn launch(power: u8, variation: usize) -> Self {
        let speed = 2.95 + f32::from(power) * 0.74 + (variation as f32 - 8.0) * 0.012;
        Self {
            position: fixed(point(plunger(power))),
            velocity: fixed(Vec2::new(0.0, -speed)),
            gate_open: true,
            ..Self::default()
        }
    }

    pub(super) fn position(&self) -> Vec2 {
        vector(self.position)
    }

    pub(super) fn velocity(&self) -> Vec2 {
        vector(self.velocity)
    }

    /// Projected rolling angle, in 256ths of a turn.
    pub(super) fn angle(&self) -> u8 {
        (self.roll >> 8) as u8
    }

    pub(super) fn in_lane(&self) -> bool {
        self.gate_open
    }

    pub(super) fn drained(&self) -> bool {
        self.position().y > 133.0
    }

    pub(super) fn step(&mut self, before: [u8; 2], after: [u8; 2], layout: Layout) -> u8 {
        let mut shot = Shot {
            p: self.position(),
            v: self.velocity(),
        };
        let mut contacts = 0;
        let dt = 1.0 / SUBSTEPS as f32;
        let mut returned = false;
        // An unattended rally gradually loses pop and sling power over
        // steps 480–900. Gravity and the actual guide rails deliver the ball
        // back to the bats. A successful stroke restores full power.
        let power = ((900.0 - f32::from(self.rally)) / 420.0).clamp(0.0, 1.0);
        let stars = layout.stars();
        let bumpers = layout.bumpers();
        let rails = layout.rails();
        for step in 1..=SUBSTEPS {
            shot.v.y += 0.043 * dt;
            shot.p += shot.v * dt;
            if shot.p.y < 32.0 {
                self.gate_open = false;
            }
            if !self.gate_open {
                shot.rail((110, 36), (122, 36), 0.72);
            }
            for &(a, b) in rails {
                shot.rail(a, b, 0.78);
            }
            for (i, star) in stars.into_iter().enumerate() {
                if shot.post(star, 5.0, 0.85, 1.8 * power) {
                    contacts |= 1 << i;
                }
            }
            for (i, bumper) in bumpers.into_iter().enumerate() {
                if shot.post(bumper, 7.5, 0.65 + 0.3 * power, 3.35 * power) {
                    contacts |= 1 << (3 + i);
                }
            }
            for (i, [a, b, c]) in SLINGS.into_iter().enumerate() {
                if shot.rail(a, b, 0.76 + 0.4 * power) {
                    contacts |= 1 << (6 + i);
                }
                shot.rail(b, c, 0.65);
                shot.rail(c, a, 0.65);
                let (pivot, from) = bat(i, before[i]);
                let (_, to) = bat(i, after[i]);
                let tip = from.lerp(to, step as f32 * dt);
                returned |= shot.flip(pivot, tip, to - from);
            }
            shot.v = shot.v.clamp_length_max(5.4);
        }
        self.quiet = if shot.v.length_squared() < 0.06 { self.quiet + 1 } else { 0 };
        self.rally = if returned { 0 } else { self.rally.saturating_add(1) };
        // Nudge a ball balanced on a post off its crown without relocating it.
        if self.quiet >= 35 {
            shot.v = Vec2::new(if shot.p.x < 56.5 { 0.95 } else { -0.95 }, -0.55);
            self.quiet = 0;
        }
        let travel = shot.p - self.position();
        let direction = if travel.x.abs() > travel.y.abs() { travel.x } else { travel.y };
        let turns = travel.length().copysign(direction) / (TAU * RADIUS);
        self.roll = self.roll.wrapping_add_signed((turns * 65536.0).round() as i16);
        self.position = fixed(shot.p);
        self.velocity = fixed(shot.v);
        contacts
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec2;

    use super::{Ball, Layout, Shot, bat, fixed};

    const LAYOUTS: [Layout; 5] = [
        Layout::Lake,
        Layout::Foundry,
        Layout::Garden,
        Layout::Rapids,
        Layout::Forge,
    ];

    #[test]
    fn every_spring_setting_clears_the_gate_and_returns_to_the_table() {
        for layout in LAYOUTS {
            for power in 1..=3 {
                for variation in [0, 8, 16] {
                    let mut ball = Ball::launch(power, variation);
                    for _ in 0..70 {
                        ball.step([0; 2], [0; 2], layout);
                        if ball.position().x < 105.0 {
                            break;
                        }
                    }
                    assert!(!ball.in_lane());
                    assert!(ball.position().x < 105.0, "{layout:?} {power} {variation}");
                }
            }
        }
    }

    #[test]
    fn old_rally_keeps_rolling_through_the_open_lower_field() {
        for layout in LAYOUTS {
            let start = Vec2::new(44.0, 84.0);
            let mut ball = Ball {
                position: fixed(start),
                velocity: fixed(Vec2::X),
                rally: 60 * 20 - 1,
                ..Ball::default()
            };
            assert_eq!(ball.step([0; 2], [0; 2], layout), 0);
            assert!(ball.position().distance(start + Vec2::X) < 0.05);
            assert_ne!(ball.angle(), 0);
        }
    }

    #[test]
    fn both_bats_can_cross_shoot_and_backhand() {
        for side in 0..2 {
            let across = if side == 0 { 1.0 } else { -1.0 };
            for (frame, direction) in [(2, across), (5, -across)] {
                let (base, tip) = bat(side, frame);
                let (_, prior) = bat(side, frame - 1);
                let mut shot = Shot {
                    p: base.lerp(tip, 0.6) - Vec2::Y * 4.5,
                    v: Vec2::Y,
                };
                assert!(shot.flip(base, tip, tip - prior));
                assert!(shot.v.y < -3.5);
                assert!(shot.v.x * direction > 0.8);
            }
        }
    }
}

pub(super) fn plunger(power: u8) -> Point {
    (116, 107 + 5 * i32::from(power))
}

fn fixed(v: Vec2) -> [i32; 2] {
    (v * SCALE).round().as_ivec2().to_array()
}

fn vector([x, y]: [i32; 2]) -> Vec2 {
    Vec2::new(x as f32, y as f32) / SCALE
}

struct Shot {
    p: Vec2,
    v: Vec2,
}

impl Shot {
    // Separate overlapping shapes even when the ball is already moving away,
    // but only a fresh impact reflects velocity or fires a scoring switch.
    fn contact(&mut self, center: Vec2, radius: f32, surface: Vec2) -> Option<(Vec2, f32)> {
        let offset = self.p - center;
        let gap = RADIUS + radius;
        if offset.length_squared() >= gap * gap {
            return None;
        }
        let normal = offset.try_normalize().unwrap_or(Vec2::NEG_Y);
        self.p = center + normal * gap;
        let closing = (surface - self.v).dot(normal);
        (closing > 0.0).then_some((normal, closing))
    }

    fn post(&mut self, at: Point, radius: f32, bounce: f32, kick: f32) -> bool {
        let Some((normal, speed)) = self.contact(point(at), radius, Vec2::ZERO) else {
            return false;
        };
        self.v += normal * (speed + (bounce * speed).max(kick));
        speed > 0.28 || kick > 0.28
    }

    fn rail(&mut self, a: Point, b: Point, bounce: f32) -> bool {
        let a = point(a);
        let axis = point(b) - a;
        let t = ((self.p - a).dot(axis) / axis.length_squared()).clamp(0.0, 1.0);
        let Some((normal, speed)) = self.contact(a + t * axis, 1.1, Vec2::ZERO) else {
            return false;
        };
        self.v += normal * speed * (1.0 + bounce);
        speed > 0.28
    }

    fn flip(&mut self, base: Vec2, end: Vec2, sweep: Vec2) -> bool {
        let axis = end - base;
        let t = ((self.p - base).dot(axis) / axis.length_squared()).clamp(0.0, 1.0);
        let surface = sweep * t;
        let Some((normal, speed)) = self.contact(base + axis * t, 2.25, surface) else {
            return false;
        };
        if sweep.y >= 0.0 || normal.y >= -0.28 {
            self.v += normal * (1.29 * speed);
            return false;
        }
        // Resolve the powered contact along the bat face. Hitting early
        // on the rising stroke shoots cross-table. Near full lift a player
        // can backhand the same side. Keep some incoming tangential speed.
        let tangent = self.v - normal * self.v.dot(normal);
        let face = axis.y * axis.x.signum() / axis.length();
        let aim = 0.75 * face + 0.25 * normal.x + axis.x.signum() * (0.25 - 0.17 * t);
        let launch = 4.45 + 0.85 * t;
        self.v.x = (launch * aim + 0.32 * tangent.x).clamp(-3.2, 3.2);
        self.v.y = -(launch * launch - self.v.x * self.v.x).sqrt().max(3.75);
        true
    }
}
