//! Geometry shared by the painted cabinet, aiming guide and ball simulation.
//! Positions and velocities use LCD pixels and fixed simulation steps.
//! Playback speed never changes the contacts, path, landing or prize.

use std::f32::consts::TAU;

use bevy::prelude::Vec2;

pub(super) const LEFT: u8 = 6;
pub(super) const WIDTH: u8 = 12;
pub(super) const GATES: [u16; 9] = [0, 2, 0, 1, 5, 1, 0, 2, 0];
pub(super) const RIGHT: u8 = LEFT + GATES.len() as u8 * WIDTH;
pub(super) const MOUTH: u8 = 96;
pub(super) const LANDING: u8 = 102;
pub(super) const START: (u8, u8) = (60, 24);
pub(super) const BELLS: [(u8, u8); 3] = [(21, 49), (60, 54), (99, 49)];
pub(super) const ALL: u8 = (1 << BELLS.len()) - 1;
// The short top row leaves a clear bank shot at either outside bell.
#[rustfmt::skip]
pub(super) const PINS: &[(u8, u8)] = &[
    (42, 39), (54, 39), (66, 39), (78, 39),
    (36, 51), (48, 51), (72, 51), (84, 51),
    (14, 63), (24, 63), (36, 63), (48, 63), (72, 63), (84, 63), (96, 63), (106, 63),
    (18, 74), (30, 74), (42, 74), (54, 74), (66, 74), (78, 74), (90, 74), (102, 74),
    (14, 85), (24, 85), (36, 85), (48, 85), (60, 85), (72, 85), (84, 85), (96, 85),
    (106, 85),
];

const LIMIT: usize = 420;
const RADIUS: f32 = 2.5;
const GRAVITY: f32 = 0.047;
const SUBSTEPS: usize = 3;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Contact {
    Pin(usize),
    Bell(usize),
    Divider(usize),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Frame {
    pub(super) x: u8,
    pub(super) y: u8,
    pub(super) angle: u8,
    pub(super) lit: u8,
    pub(super) contact: Option<Contact>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Track {
    pub(super) frames: Vec<Frame>,
    pub(super) gate: Option<usize>,
}

struct Ball {
    point: Vec2,
    velocity: Vec2,
    nudge: f32,
    rim_speed: f32,
    turns: f32,
}

impl Ball {
    fn launch(aim: i8, power: u8, offset: i8) -> Self {
        // The plunger has a small amount of play. The same variation also
        // breaks a perfectly vertical drop balanced on the crown of a pin.
        let force = f32::from(power);
        let drift = f32::from(offset) / 400.;
        let velocity = Vec2::new(
            f32::from(aim) * (0.20 + force * 0.10) + drift,
            0.4 + force * 0.075,
        );
        Self {
            point: Vec2::new(f32::from(START.0), f32::from(START.1)),
            velocity,
            nudge: if offset < 0 { -1. } else { 1. },
            // The ball rolls along one side of the chute before release.
            rim_speed: velocity.length().copysign(velocity.x),
            turns: 0.,
        }
    }

    fn frame(&self, lit: u8, contact: Option<Contact>) -> Frame {
        Frame {
            x: self.point.x.round() as u8,
            y: self.point.y.round() as u8,
            angle: (self.turns * 256.).round().rem_euclid(256.) as u8,
            lit,
            contact,
        }
    }

    // The tangent points clockwise around the obstacle. Friction spins
    // the ball toward rolling contact, limited by the normal impulse.
    // Keep this separate from the board's existing rebound and nudge.
    fn roll_against(&mut self, normal: Vec2, impact: f32) {
        let tangent = Vec2::new(-normal.y, normal.x);
        let slip = self.velocity.dot(tangent) - self.rim_speed;
        let limit = 0.55 * impact;
        self.rim_speed += (slip * (5. / 7.)).clamp(-limit, limit);
    }

    fn bump(&mut self, center: Vec2, radius: f32, rebound: f32) -> bool {
        let delta = self.point - center;
        let reach = radius + RADIUS;
        if delta.length_squared() >= reach * reach {
            return false;
        }
        let normal = delta.try_normalize().unwrap_or(Vec2::NEG_Y);
        self.point = center + normal * reach;
        let approach = self.velocity.dot(normal);
        if approach >= 0. {
            return false;
        }
        self.roll_against(normal, -approach);
        let tangent = self.velocity - normal * approach;
        self.velocity = tangent * 0.97 - normal * (approach * rebound);
        if normal.y < -0.9 && self.velocity.x.abs() < 0.12 {
            self.velocity.x = 0.16 * self.nudge;
        }
        self.nudge = -self.nudge;
        true
    }

    fn step(&mut self) -> Option<Contact> {
        let mut contact = None;
        let mut bell = None;
        // Even at maximum launch speed the ball moves less than its radius
        // per substep, so it cannot pass through a peg or a thin gate wall.
        for _ in 0..SUBSTEPS {
            self.velocity.y += GRAVITY / SUBSTEPS as f32;
            self.point += self.velocity / SUBSTEPS as f32;
            self.turns += self.rim_speed / (TAU * RADIUS * SUBSTEPS as f32);
            let low = f32::from(LEFT) + RADIUS;
            let high = f32::from(RIGHT) - RADIUS;
            if !(low..=high).contains(&self.point.x) {
                let normal = if self.point.x < low { Vec2::X } else { Vec2::NEG_X };
                self.roll_against(normal, self.velocity.x.abs());
                self.point.x = self.point.x.clamp(low, high);
                self.velocity.x *= -0.73;
            }
            if self.point.y < 18. {
                self.roll_against(Vec2::Y, self.velocity.y.abs());
                self.point.y = 18.;
                self.velocity.y = self.velocity.y.abs() * 0.65;
            }
            for (i, &(x, y)) in PINS.iter().enumerate() {
                if self.bump(Vec2::new(f32::from(x), f32::from(y)), 1.5, 0.61) {
                    contact = Some(Contact::Pin(i));
                }
            }
            for (i, (x, y)) in BELLS.into_iter().enumerate() {
                if self.bump(Vec2::new(f32::from(x), f32::from(y)), 4.5, 0.84) {
                    bell = Some(Contact::Bell(i));
                }
            }
            // Each divider has a rounded cap followed by a vertical rail.
            for i in 1..GATES.len() {
                let x = f32::from(LEFT + WIDTH * i as u8);
                let y = self.point.y.max(f32::from(MOUTH));
                if self.bump(Vec2::new(x, y), 1.5, 0.52) {
                    contact = Some(Contact::Divider(i));
                }
            }
        }
        // A peg hit later in the same frame must not erase a bell strike.
        bell.or(contact)
    }
}

/// Show the nominal launch up to the first collision, before plunger variation.
pub(super) fn guide(aim: i8, power: u8) -> impl Iterator<Item = Frame> {
    let mut ball = Ball::launch(aim, power, 0);
    (1..=30)
        .map(move |_| {
            let contact = ball.step();
            ball.frame(0, contact)
        })
        .take_while(|frame| frame.contact.is_none())
        .skip(4)
        .step_by(4)
}

pub(super) fn release(aim: i8, power: u8, offset: i8, mut lit: u8) -> Track {
    let mut ball = Ball::launch(aim, power, offset);
    let mut frames = Vec::with_capacity(128);
    frames.push(ball.frame(lit, None));
    for _ in 0..LIMIT {
        let contact = ball.step();
        if let Some(Contact::Bell(i)) = contact {
            lit |= 1 << i;
        }
        ball.point.y = ball.point.y.min(f32::from(LANDING));
        frames.push(ball.frame(lit, contact));
        if ball.point.y >= f32::from(LANDING) {
            let gate = (ball.point.x - f32::from(LEFT)) / f32::from(WIDTH);
            return Track {
                frames,
                gate: Some(gate as usize),
            };
        }
    }
    // A trapped ball voids the shot instead of inventing a payout.
    Track { frames, gate: None }
}
