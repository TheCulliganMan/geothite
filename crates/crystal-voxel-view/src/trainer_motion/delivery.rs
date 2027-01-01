//! Overhand throw sampled on either trainer's release clock. The rear
//! foot pushes through the toe as the lead shoe steps into the throw.
//! Hips lead the shoulder and the wrist carries through the release.

use bevy::math::{Quat, Vec2, Vec3, vec3};

use super::{Gesture, TrainerPose, ease};

/// First source sample with a free ball. Align the initial flight point
/// with the actual hand at that tick rather than a fraction between poses.
pub(crate) const THROW_RELEASE: f32 = 16. / 26.;

#[derive(Clone, Copy)]
pub(crate) struct Delivery {
    pub(crate) entry: f32,
    pub(crate) step: Vec3,
    pub(crate) hip_turn: f32,
    pub(crate) heel: f32,
    pub(crate) forward: f32,
    pub(crate) lean: f32,
    pub(crate) arm: [Vec3; 2],
    pub(crate) wrist: Quat,
    pub(crate) grip: f32,
    pub(crate) spread: f32,
}

impl TrainerPose {
    /// Sample the inertia of the load from the same clock as the shoulders.
    /// A held release frame must stay still. The knot trails the yoke, then
    /// the loose ends swing past it once as the chest comes back upright.
    pub(super) fn throw_swing(self) -> Option<(Vec2, Vec2)> {
        let p = self.throw_progress?;
        let trail = |t| {
            let back = pulse(t, 0.06, 0.27, 0.41);
            let drive = pulse(t, 0.34, 0.57, 0.79);
            let settle = pulse(t, 0.66, 0.82, 0.94);
            Vec2::new(0.31 * back + drive + 0.28 * settle, -0.57 * back + drive - 0.58 * settle)
        };
        Some((
            Vec2::new(0.027, 0.039) * trail(p),
            Vec2::new(0.095, 0.151) * trail(p - 0.058),
        ))
    }

    pub(crate) fn delivery(self) -> Option<Delivery> {
        let p = self.throw_progress?;
        let load = pulse(p, 0., 0.264, 0.505);
        let stride = pulse(p, 0.255, 0.55, 1.12);
        let follow = pulse(p, 0.43, 0.754, 1.19);
        let snap = pulse(p, 0.55, 0.682, 0.92);
        // Lift before moving the shoe. Plant on frame 12, four ticks
        // before release, then recover to the persistent battle stance.
        let recovery = ease((1. - p) * 26. / 7.);
        let lift = pulse(p, 4. / 26., 8. / 26., 12. / 26.)
            + 0.46 * pulse(p, 19. / 26., 22. / 26., 1.);
        let plant = ease((26. * p - 7.) / 5.) * recovery;
        let grip = 1. - ease((p - 0.559) / 0.096);
        let arm = swing(p);
        let roll = 0.36 * pulse(p, 0.155, 0.445, 0.62) - 0.65 * snap;
        let flex = 0.55 * snap - 0.32 * pulse(p, 0.20, 0.511, 0.64);
        Some(Delivery {
            entry: entry(p),
            step: vec3(0.016 * plant, 0.086 * lift, 0.095 * plant - 0.048 * lift),
            hip_turn: (-0.29 * load + 0.40 * stride) * recovery,
            heel: 0.59 * pulse(p, 0.371, 0.67, 0.995),
            forward: (-0.066 * load + 0.129 * stride + 0.059 * follow) * recovery,
            lean: (-0.09 * load + 0.073 * stride + 0.295 * follow) * recovery,
            arm,
            wrist: Quat::from_rotation_x(flex) * Quat::from_axis_angle(arm[1], roll),
            grip,
            spread: pulse(p, 0.576, 0.663, 0.954),
        })
    }
}

fn pulse(p: f32, start: f32, peak: f32, end: f32) -> f32 {
    ease((p - start) / (peak - start)) * ease((end - p) / (end - peak))
}

fn entry(progress: f32) -> f32 {
    ease(progress * 26. / 5.) * ease((1. - progress) * 26. / 7.)
}

/// Dialogue can release the throw during the first command or after it
/// settles. Use the current incoming pose through the first five ticks.
pub(super) fn from_command(p: f32, ready: impl FnOnce() -> Gesture) -> Gesture {
    let mut cast = throw_gesture(p);
    let weight = entry(p);
    if weight == 1. {
        return cast;
    }
    let start = ready();
    let mix = |a: f32, b: f32| a + (b - a) * weight;
    // Ease the opponent's signature hand pose out and back with the arm.
    cast.challenge.draw = mix(start.challenge.draw, 0.);
    cast.challenge.drive = mix(start.challenge.drive, 0.);
    cast.challenge.extend = mix(start.challenge.extend, 0.);
    cast.challenge.open = mix(start.challenge.open, 0.);
    cast.challenge.recover = mix(start.challenge.recover, 0.);
    cast.shift = mix(start.shift, cast.shift);
    cast.dip = mix(start.dip, cast.dip);
    cast.shoulder = mix(start.shoulder, cast.shoulder);
    cast.look = mix(start.look, cast.look);
    cast.nod = mix(start.nod, cast.nod);
    for side in 0..2 {
        cast.reach[side] = mix(start.reach[side], cast.reach[side]);
        cast.signal[side] = mix(start.signal[side], cast.signal[side]);
    }
    cast
}

fn throw_gesture(p: f32) -> Gesture {
    let gather = pulse(p, 0., 0.255, 0.54);
    let wind = pulse(p, 0.033, 0.35, 0.56);
    let drive = pulse(p, 0.38, 0.654, 1.);
    let follow = pulse(p, THROW_RELEASE, 0.776, 1.);
    let guard = pulse(p, 0.023, 0.38, 0.635);
    // In model space the throwing shoulder is on -X. Positive yaw
    // brings it forward along +Z. Keep the eyes on the intended target.
    let shoulder = -0.55 * wind + 0.56 * drive + 0.136 * follow;
    Gesture {
        shift: -0.085 * gather + 0.081 * drive + 0.034 * follow,
        dip: 0.078 * gather + 0.061 * follow,
        look: -shoulder * 0.94,
        nod: 0.065 * gather - 0.212 * drive - 0.122 * follow,
        shoulder,
        reach: [0.20 + 0.73 * guard, 0.20 + 0.64 * wind + 0.49 * follow],
        signal: [0.82 * guard, 0.32 * wind + 0.96 * drive],
        ..Gesture::default()
    }
}

struct Key {
    frame: f32,
    upper: Vec3,
    forearm: Vec3,
}

// Directions in trainer space. Keep a bend in the elbow through the
// release. The hand circles outside the shoulder on the backswing and
// crosses the chest on recovery instead of retracing its outward path.
static ARC: [Key; 10] = [
    Key { frame: 0., upper: vec3(-0.28, -0.96, -0.08), forearm: vec3(0.02, -0.90, 0.45) },
    Key { frame: 4., upper: vec3(-0.44, -0.84, -0.32), forearm: vec3(-0.57, -0.29, 0.77) },
    Key { frame: 7., upper: vec3(-0.64, -0.34, -0.69), forearm: vec3(-0.56, 0.79, 0.27) },
    Key { frame: 9., upper: vec3(-0.66, 0.04, -0.75), forearm: vec3(-0.20, 0.94, -0.26) },
    Key { frame: 12., upper: vec3(-0.96, 0.24, -0.12), forearm: vec3(-0.11, 0.65, -0.75) },
    Key { frame: 14., upper: vec3(-0.54, 0.33, 0.78), forearm: vec3(-0.29, 0.94, -0.16) },
    Key { frame: 16., upper: vec3(-0.20, 0.19, 0.96), forearm: vec3(0.07, 0.38, 0.93) },
    Key { frame: 18., upper: vec3(0.10, -0.13, 0.99), forearm: vec3(0.42, -0.58, 0.71) },
    Key { frame: 21., upper: vec3(0.36, -0.60, 0.72), forearm: vec3(0.74, -0.65, 0.20) },
    Key { frame: 26., upper: vec3(-0.055, -0.89, 0.46), forearm: vec3(0.14, -0.964, 0.23) },
];

/// Use a common tangent on both sides of each key, including release.
/// Easing each pair separately brought the arm to rest at every key.
fn swing(progress: f32) -> [Vec3; 2] {
    let t = 26. * progress;
    let end = ARC.partition_point(|k| k.frame < t).clamp(1, ARC.len() - 1);
    let [a, b, c, d] = [end.saturating_sub(2), end - 1, end, (end + 1).min(ARC.len() - 1)]
        .map(|i| &ARC[i]);
    let span = c.frame - b.frame;
    let u = (t - b.frame) / span;
    let interpolate = |v: fn(&Key) -> Vec3| {
        let incoming = (v(c) - v(a)) * (span / (c.frame - a.frame));
        let outgoing = (v(d) - v(b)) * (span / (d.frame - b.frame));
        let tangent = incoming * (1. - u) - outgoing * u;
        (v(b).lerp(v(c), ease(u)) + u * (1. - u) * tangent).normalize_or(v(b))
    };
    [interpolate(|k| k.upper), interpolate(|k| k.forearm)]
}

#[cfg(test)]
mod tests {
    use super::{THROW_RELEASE, TrainerPose, swing, throw_gesture};
    use crystal_render_api::VisualBattleSide;

    #[test]
    fn entry_inherits_the_live_command_until_the_backswing() {
        for seconds in [0., 0.27, 0.54, 1.8, 3.7] {
            let sample = |t: TrainerPose| t.gesture(seconds, 5.2, 0.79, 0.1);
            for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
                let stance = TrainerPose::battle(side);
                let incoming = sample(stance);
                for t in [0., 1.] {
                    let edge = sample(stance.with_throw(t));
                    assert_eq!(edge.shift, incoming.shift);
                    assert_eq!(edge.shoulder, incoming.shoulder);
                    assert_eq!(edge.reach, incoming.reach);
                    assert_eq!(edge.signal, incoming.signal);
                    assert_eq!(edge.challenge.open, incoming.challenge.open);
                }
                let loaded = sample(stance.with_throw(6. / 26.));
                assert_eq!(loaded.shoulder, throw_gesture(6. / 26.).shoulder);
            }
        }
    }

    #[test]
    fn native_throw_clock_has_anticipation_release_and_recovery() {
        let start = throw_gesture(0.);
        let wind = throw_gesture(0.35);
        let release = throw_gesture(THROW_RELEASE);
        let finish = throw_gesture(1.);
        assert!(wind.dip > 0.02 && wind.shoulder < -0.12);
        assert!(release.signal[1] > 0.90 && release.shoulder > 0.25);
        assert!(release.signal[0] < 0.28);
        assert_eq!(finish.signal, start.signal);
        assert_eq!(finish.dip, 0.);
        for frame in 1..=26 {
            let before = throw_gesture((frame - 1) as f32 / 26.);
            let next = throw_gesture(frame as f32 / 26.);
            assert!((next.signal[1] - before.signal[1]).abs() < 0.30);
        }
    }

    #[test]
    fn elbow_leads_wrist_and_hand_carries_through_release() {
        let delivery = |t| TrainerPose::battle(VisualBattleSide::Player).with_throw(t).delivery().expect("throwing pose");
        let wind = delivery(0.35);
        let drive = delivery(14. / 26.);
        let launch = delivery(THROW_RELEASE);
        let follow = delivery(0.79);
        assert!(wind.arm[0].z < -0.5 && wind.arm[1].y > 0.8);
        assert!(wind.grip > 0.99 && follow.grip < 0.01);
        assert!(wind.heel < 0.005 && launch.heel > 0.36);
        assert!(follow.heel > 0.2 && follow.lean > drive.lean);
        assert_eq!(delivery(1.).heel, 0.);
        let load = |t| TrainerPose::battle(VisualBattleSide::Player).with_throw(t).follow_through();
        assert_eq!(load(0.), load(1.));
        assert!(load(0.27).0.y < 0. && load(THROW_RELEASE).0.y > 0.);
        assert!(load(0.82).1.y < 0.);
        assert!(drive.arm[0].z > drive.arm[1].z);
        assert!(launch.arm[0].z > 0.90 && launch.arm[1].z > 0.90);
        assert!(follow.arm[1].x > 0. && follow.arm[1].y < 0.);
        let before = swing(THROW_RELEASE - 0.001)[1];
        let after = swing(THROW_RELEASE + 0.001)[1];
        assert!(before.y - after.y > 0.01);
        for tick in 0..=26 {
            for arm in swing(tick as f32 / 26.) {
                assert!(arm.is_finite() && (arm.length() - 1.).abs() < 1e-5);
            }
        }
    }
}
