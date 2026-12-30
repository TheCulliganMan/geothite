//! Carry a departing pose into the first fraction of a mount or dismount.
//! The field owns the position and heading. Only the skeleton changes here.

use bevy::math::{Mat4, Quat, Vec3};
use bevy::prelude::Transform;

use super::{PaddleStroke, Person, PersonRig, Ride};
use crate::human_idle::arm_reach;
use crate::human_locomotion::{HumanLocomotion, rotate_world, world};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Foot,
    Bike,
    Canoe,
}

impl Mode {
    pub(crate) fn for_mount(bicycle: bool, canoe: bool) -> Self {
        if canoe {
            Self::Canoe
        } else if bicycle {
            Self::Bike
        } else {
            Self::Foot
        }
    }

    fn height(self) -> f32 {
        if self == Self::Canoe { PaddleStroke::BENCH_HEIGHT } else { 0. }
    }
}

#[derive(Default)]
pub(super) struct Handoff {
    previous: Vec<Transform>,
    interval: f32,
    current: Option<Box<Transition>>,
}

struct Transition {
    age: f32,
    boarding: bool,
    water: bool,
    support: Option<usize>,
    paddle_motion: Option<Transform>,
    departure: Vec<(Quat, Vec3)>,
    contacts: Contacts,
    velocity: Velocity,
}

#[derive(Default)]
struct Velocity {
    hips: Vec3,
    feet: [Vec3; 2],
    wrists: [Vec3; 2],
}

#[derive(Clone, Copy)]
struct Contacts {
    hips: Vec3,
    feet: [(Vec3, Quat); 2],
    arms: [(Vec3, Vec3, Quat); 2],
}

impl Contacts {
    fn velocity(self, last: Self, dt: f32, scale: Vec3) -> Velocity {
        // A contact solve replaces the blended joint rotations. Preserve
        // the outgoing swing at the wrist and ankle in that solve too.
        // Limit travel in actor units for unusually short publications.
        let rate = |delta: Vec3, limit| {
            (delta * scale / dt.max(1. / 240.)).clamp_length_max(limit) / scale
        };
        Velocity {
            hips: rate(self.hips - last.hips, 0.62),
            feet: std::array::from_fn(|i| rate(self.feet[i].0 - last.feet[i].0, 2.1)),
            wrists: std::array::from_fn(|i| rate(self.arms[i].1 - last.arms[i].1, 1.8)),
        }
    }

    fn sample(rig: &PersonRig, pose: &[Transform], offset: Vec3) -> Self {
        let joint = |node| {
            let (_, rotation, point) = world(rig, pose, node).to_scale_rotation_translation();
            (point + offset, rotation)
        };
        Self {
            hips: joint(rig.skin_nodes[rig.hips_joint]).0,
            feet: rig.leg_joints.map(|[_, shin]| {
                let foot = rig.skin_nodes.iter().copied()
                    .find(|&node| rig.parents[node] == Some(rig.skin_nodes[shin]))
                    .expect("rider shin requires a foot");
                joint(foot)
            }),
            arms: rig.arm_chains().map(|[_, elbow, wrist]| {
                let (point, rotation) = joint(wrist);
                (joint(elbow).0, point, rotation)
            }),
        }
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Person {
    /// Keep the short step on and off a mount at the moving pose rate.
    pub(crate) fn transferring(&self) -> bool {
        self.handoff.current.is_some()
    }

    /// Guide the paddle onto the rails with the remaining gripping hand.
    pub(crate) fn stow_paddle(&mut self, motion: Transform) {
        if let Some(step) = &mut self.handoff.current {
            step.paddle_motion = Some(motion);
        }
    }

    /// An outgoing bike still supports the rider after the controller has
    /// switched to walking. A cut or reduced motion drops it immediately.
    pub(crate) fn bike_transfer(&self) -> Option<f32> {
        let step = self.handoff.current.as_deref()?;
        (!step.water).then(|| Ride::opacity(step.age, step.boarding))
    }

    /// Match the first pedal to the shoe that is already leaving the road.
    /// A rider introduced partway through travel has no approach step.
    pub(crate) fn begin_ride(&mut self) -> &mut Ride {
        self.bicycle.get_or_insert_with(|| {
            self.handoff.current.as_ref()
                .filter(|step| step.boarding && !step.water)
                .and_then(|step| step.support)
                .map_or_else(Ride::default, Ride::ready)
        })
    }

    /// Progress of the visible step between the bank and the bench. A
    /// fresh spawn already aboard has no crossing to animate.
    pub(crate) fn water_transfer(&self) -> Option<f32> {
        let transfer = self.handoff.current.as_deref()?;
        transfer.water.then(|| transfer.age / transfer.duration())
    }

    /// Call before switching the mount, with the last displayed pose still
    /// in place. Discontinuities and actions with their own contacts opt out.
    pub(crate) fn prepare_travel(&mut self, incoming: Option<Mode>, dt: f32) {
        let Some(incoming) = incoming.filter(|_| (0.0..0.25).contains(&dt)) else {
            self.handoff.previous.clear();
            self.handoff.current = None;
            return;
        };
        let from = Mode::for_mount(self.bicycle.is_some(), self.canoe.is_some());
        let history = &mut self.handoff;
        if incoming != from {
            // Work in the incoming rig's coordinates. In a canoe the root
            // sits on the bench instead of at water level.
            let offset = Vec3::Y * ((from.height() - incoming.height()) / self.model_scale.y);
            let departure = self.posed.iter().enumerate().map(|(index, node)| {
                let now = node.rotation;
                let speed = history.previous.get(index).map_or(Vec3::ZERO, |last| {
                    let delta = now * last.rotation.inverse();
                    let delta = if delta.w < 0. { -delta } else { delta };
                    (delta.to_scaled_axis() / history.interval.max(1. / 240.)).clamp_length_max(8.)
                });
                (now, speed)
            }).collect();
            let contacts = Contacts::sample(&self.rig, &self.posed, offset);
            let velocity = if history.previous.is_empty() {
                Velocity::default()
            } else {
                let last = Contacts::sample(&self.rig, &history.previous, offset);
                contacts.velocity(last, history.interval, self.model_scale)
            };
            let support = if from == Mode::Foot && incoming == Mode::Bike {
                // Let a departing walking step choose its planted side.
                // At rest the slight difference between soles is incidental.
                let [left, right] = contacts.feet;
                Some(usize::from((left.0.y - right.0.y) * self.model_scale.y >= -0.016))
            } else {
                self.bicycle.and_then(|ride| (0..2).find(|&side| ride.brace(side) > 0.5))
            };
            history.current = Some(Box::new(Transition {
                age: 0.,
                boarding: incoming != Mode::Foot,
                water: from == Mode::Canoe || incoming == Mode::Canoe,
                support,
                paddle_motion: None,
                departure,
                contacts,
                velocity,
            }));
        }
        if let Some(transfer) = &mut history.current {
            transfer.paddle_motion = None;
            transfer.age += dt;
            if transfer.age >= transfer.duration() {
                history.current = None;
            }
        }
        history.previous.clone_from(&self.posed);
        history.interval = dt;
    }
}

impl Handoff {
    pub(super) fn apply(
        &self,
        rig: &PersonRig,
        gait: &HumanLocomotion,
        scale: Vec3,
        pose: &mut [Transform],
    ) {
        if let Some(transition) = &self.current {
            transition.apply(rig, gait, scale, pose);
        }
    }
}

impl Transition {
    fn duration(&self) -> f32 {
        if self.water { PaddleStroke::TRANSFER_TIME } else { Ride::TRANSFER_TIME }
    }

    fn apply(
        &self,
        rig: &PersonRig,
        gait: &HumanLocomotion,
        scale: Vec3,
        pose: &mut [Transform],
    ) {
        let goal = Contacts::sample(rig, pose, Vec3::ZERO);
        let t = self.age / self.duration();
        let blend = ease(t);
        // Exponentially decay the outgoing angular velocity. A change
        // halfway through another transfer samples that visible pose.
        let drift = (1. - (-28. * self.age).exp()) / 28.;
        for (node, &(start, speed)) in pose.iter_mut().zip(&self.departure) {
            let carried = Quat::from_scaled_axis(speed * drift) * start;
            node.rotation = carried.slerp(node.rotation, blend).normalize();
        }
        let hips = rig.skin_nodes[rig.hips_joint];
        let start = self.contacts.hips + self.velocity.hips * drift;
        let landing = self.water && !self.boarding;
        let dismount = !self.water && !self.boarding;
        let push_off = !self.water && self.boarding;
        let rise = if landing { ease(t / 0.67) } else { blend };
        let mut center = start.lerp(goal.hips, rise);
        let lift = if landing { 0.073 } else if self.boarding { 0.031 } else { 0.019 };
        center.y += 4. * rise * (1. - rise) * lift / scale.y;
        let pitch = if push_off {
            // Carry the weight over the supporting shoe while the other
            // knee rises. Settle back over the crank after the first push.
            let load = ease(t / 0.36) * ease((0.85 - t) / 0.49);
            let side = if self.support == Some(0) { 1. } else { -1. };
            center.x += side * 0.035 * load / scale.x;
            center.z += 0.033 * load / scale.z;
            center.y -= 0.033 * load / scale.y;
            0.15 * load
        } else if landing {
            // Bring the chest over the supporting boot before standing.
            let push = 4. * rise * (1. - rise);
            center.z += 0.034 * push / scale.z;
            center.x -= 0.036 * push / scale.x;
            0.24 * push
        } else {
            0.
        };
        if pitch != 0. {
            let lean = Quat::from_rotation_x(pitch);
            rotate_world(rig, pose, rig.skin_nodes[rig.chest_joint], lean);
            rotate_world(rig, pose, rig.skin_nodes[rig.head_joint], lean.inverse());
        }
        let parent = rig.parents[hips].map_or(Mat4::IDENTITY, |node| world(rig, pose, node));
        pose[hips].translation = parent.inverse().transform_point3(center);

        // One shoe clears the gunwale or top tube before the other. On
        // landing the first sole can take weight while the hips rise.
        let feet = std::array::from_fn(|side| {
            let sign = if side == 0 { 1. } else { -1. };
            let start = self.contacts.feet[side];
            let end = goal.feet[side];
            let step = if landing {
                // Lift the near boot first, then bring the other one
                // across as the bow swings clear of the incoming stride.
                if side == 1 { ease(t / 0.68) } else { ease((t - 0.14) / 0.74) }
            } else if push_off {
                // Both grips and the forward pedal take the load before
                // the road shoe comes up to meet the returning pedal.
                if self.support == Some(side) { ease((t - 0.46) / 0.54) } else { ease(t / 0.46) }
            } else if dismount && self.support.is_some() {
                // A stopped rider already has a toe on the road. Keep
                // weight on it until the raised shoe meets the ground.
                if self.support == Some(side) { ease((t - 0.50) / 0.50) } else { ease(t / 0.61) }
            } else {
                ease((t - side as f32 * 0.11) / 0.89)
            };
            let arc = 4. * step * (1. - step);
            let path = if landing {
                if side == 1 {
                    Vec3::new(-0.101, 0.282, -0.065)
                } else {
                    Vec3::new(0.041, 0.277, -0.078)
                }
            } else if self.water {
                Vec3::new(sign * 0.036, 0.107, 0.036)
            } else if dismount && self.support == Some(side) {
                Vec3::new(sign * 0.011, 0.004, 0.)
            } else if dismount {
                Vec3::new(sign * 0.094, 0.014, 0.033)
            } else if self.support == Some(side) {
                Vec3::new(sign * 0.054, 0.021, -0.031)
            } else {
                Vec3::new(sign * 0.081, 0.048, 0.044)
            };
            let carried = start.0 + self.velocity.feet[side] * drift;
            let mut point = carried.lerp(end.0, step) + path * arc / scale;
            point.y = point.y.max(start.0.y.min(end.0.y));
            (point, start.1.slerp(end.1, step))
        });
        gait.plant_idle(rig, &feet, pose);

        // Reach the bar or paddle before settling on the seat. Solve from
        // the newly blended shoulders so the hands can stay on the prop.
        for (side, chain) in rig.arm_chains().into_iter().enumerate() {
            let grip = if dismount {
                let release = if self.support == Some(side) { 0.22 } else { 0.09 };
                ease((t - release) / (1. - release))
            } else if push_off {
                let reach = if self.support == Some(side) { 0.43 } else { 0.36 };
                ease(t / reach)
            } else if self.boarding && self.water {
                // Take the shaft first, then close the other hand on top.
                ease(t / if side == 0 { 0.42 } else { 0.50 })
            } else {
                ease(t)
            };
            let sign = if side == 0 { 1. } else { -1. };
            let (elbow, point, hand) = self.contacts.arms[side];
            let (to_elbow, to_point, to_hand) = goal.arms[side];
            let arc = 4. * grip * (1. - grip);
            let path = Vec3::new(0.049 * sign, 0.020, 0.044) * arc / scale;
            let shoulder = world(rig, pose, chain[0]).w_axis.truncate();
            let pole = elbow.lerp(to_elbow, grip) + path - shoulder;
            let carried = point + self.velocity.wrists[side] * drift;
            let mut target = carried.lerp(to_point, grip) + path;
            let mut palm = hand.slerp(to_hand, grip);
            if let Some(delta) = self.paddle_motion {
                // Let the top hand go first to clear the stepping knee.
                // The other hand guides the shaft down until the rail
                // takes the weight. Never lengthen a bone to follow it.
                let release = if side == 0 { 0.27 } else { 0.14 };
                let hold = 1. - ease((t - release) / 0.22);
                let floor = Vec3::Y * rig.floor;
                let attached = delta.transform_point((point - floor) * scale) / scale + floor;
                target = target.lerp(attached, hold);
                palm = palm.slerp(delta.rotation * hand, hold);
            }
            arm_reach::place_wrist(rig, pose, chain, target, pole);
            let current = world(rig, pose, chain[2]).to_scale_rotation_translation().1;
            rotate_world(rig, pose, chain[2], palm * current.inverse());
        }
    }
}
